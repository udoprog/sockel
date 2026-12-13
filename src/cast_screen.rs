//! A cast's screen: the terminal emulated up to any of its events, and its
//! rows as runs of one look.

use std::rc::Rc;

use avt::ansi::Function;
use avt::{Cell, Color, Observation, Observer, Operation, Pen, Terminal};

use crate::cast::{Cast, Change, Event, Rgb, Size};

/// The output fed at once, in characters. Rows scrolled off are let go only
/// between feeds, so this bounds the memory they take.
const FEED: usize = 64;

/// The work a terminal does before it stops, about the cells it writes: a
/// recording of tens of megabytes, and a few seconds of one made to take
/// forever. It is counted from the recording's start, so the screen after an
/// event is the same however it was reached.
const WORK: u64 = 1_000_000_000;

/// The snapshots kept, and the bytes they may take together.
const SNAPSHOTS: usize = 32;
const SNAPSHOT_BYTES: usize = 16 << 20;

/// The work between two snapshots, until there are too many.
const SPACING: u64 = 10_000_000;

/// The screen after any number of a cast's events. Going back starts from a
/// snapshot, so it costs no more than the work between two.
pub(crate) struct Screens {
    cast: Rc<Cast>,
    emulator: Option<Emulator>,
    /// In the order of their events.
    snapshots: Vec<Snapshot>,
    spacing: u64,
}

struct Snapshot {
    fed: usize,
    work: u64,
    size: (usize, usize),
    /// What draws the screen on a new terminal of that size.
    dump: String,
}

impl Screens {
    pub(crate) fn new(cast: Rc<Cast>) -> Self {
        Self {
            emulator: Emulator::new(&cast),
            cast,
            snapshots: Vec::new(),
            spacing: SPACING,
        }
    }

    /// Goes to the screen after the first `count` events.
    pub(crate) fn seek(&mut self, count: usize) {
        let fed = self.emulator.as_ref().map_or(0, |emulator| emulator.fed);
        let after = self.snapshots.partition_point(|s| s.fed <= count);
        let nearest = after.checked_sub(1).and_then(|n| self.snapshots.get(n));

        if count < fed || nearest.is_some_and(|s| s.fed > fed) {
            self.emulator = match nearest {
                Some(snapshot) => Emulator::restore(snapshot),
                None => Emulator::new(&self.cast),
            };
        }

        let Some(emulator) = &mut self.emulator else {
            return;
        };
        for Event { change, .. } in self.cast.events().iter().take(count).skip(emulator.fed) {
            emulator.apply(change);

            let last = self.snapshots.last().map_or(WORK, |s| s.work);
            if last.saturating_sub(emulator.work.0) >= self.spacing {
                self.snapshots.push(emulator.snapshot());
                while self.snapshots.len() > SNAPSHOTS
                    || self.snapshots.iter().map(|s| s.dump.len()).sum::<usize>() > SNAPSHOT_BYTES
                {
                    let mut kept = true;
                    self.snapshots.retain(|_| {
                        kept = !kept;
                        kept
                    });
                    self.spacing = self.spacing.saturating_mul(2);
                }
            }
        }
    }

    pub(crate) fn rows(&self) -> Vec<Vec<Run>> {
        self.emulator.as_ref().map_or_else(Vec::new, Emulator::rows)
    }
}

/// A terminal that a cast's events are fed to, in order.
struct Emulator {
    terminal: Terminal,
    /// The events fed so far.
    fed: usize,
    work: Work,
}

impl Emulator {
    /// The terminal as `cast` starts.
    fn new(cast: &Cast) -> Option<Self> {
        let Size { cols, rows } = cast.size();

        Some(Self {
            terminal: Terminal::new(cols.into(), rows.into()).ok()?,
            fed: 0,
            work: Work(WORK),
        })
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            fed: self.fed,
            work: self.work.0,
            size: self.terminal.size(),
            dump: self.terminal.dump(),
        }
    }

    fn restore(snapshot: &Snapshot) -> Option<Self> {
        let (cols, rows) = snapshot.size;
        let mut terminal = Terminal::new(cols, rows).ok()?;
        terminal.feed(&snapshot.dump);

        Some(Self {
            terminal,
            fed: snapshot.fed,
            work: Work(snapshot.work),
        })
    }

    fn apply(&mut self, change: &Change) {
        match change {
            Change::Output(text) => self.feed(text),
            Change::Resize(Size { cols, rows }) if self.work.left() => {
                self.terminal
                    .resize_with((*cols).into(), (*rows).into(), &mut self.work);
            }
            Change::Resize(..) => {}
        }
        self.fed = self.fed.saturating_add(1);
    }

    fn feed(&mut self, mut text: &str) {
        while self.work.left() && !text.is_empty() {
            let end = text.char_indices().nth(FEED).map_or(text.len(), |(n, _)| n);
            let (now, rest) = text.split_at_checked(end).unwrap_or((text, ""));
            self.terminal.feed_with(now, &mut self.work);
            self.work.take(now.len());
            text = rest;
        }
    }

    /// The rows on the screen, the cursor's cell inverted while it is shown.
    fn rows(&self) -> Vec<Vec<Run>> {
        let cursor = self.terminal.cursor();

        self.terminal
            .screen()
            .visible_rows()
            .enumerate()
            .map(|(n, row)| {
                let cursor = (cursor.visible && cursor.row == n).then_some(cursor.col);
                runs(row.cells(), cursor)
            })
            .collect()
    }
}

/// What is left of [`WORK`], each operation's cost taken from it.
struct Work(u64);

impl Work {
    fn left(&self) -> bool {
        self.0 > 0
    }

    fn take(&mut self, cost: usize) {
        self.0 = self.0.saturating_sub(cost.try_into().unwrap_or(u64::MAX));
    }
}

impl Observer for Work {
    type Output = ();

    fn before(&mut self, context: &mut Observation<'_>, operation: &Operation<'_>) {
        let (cols, rows) = context.terminal().size();
        // Scrolling by a row clears one, and may move them all.
        let scroll = cols.saturating_add(rows);
        let screen = cols.saturating_mul(rows);
        let print = |chars: usize| {
            let wraps = chars.checked_div(cols).unwrap_or(chars).saturating_add(1);
            wraps.saturating_mul(scroll).saturating_add(chars)
        };

        let cost = match operation {
            Operation::Function(function) => match function {
                Function::Print(text) => print(text.len()),
                // Writes its characters one at a time.
                Function::Rep(count) => print((*count).into()).saturating_mul(4),
                Function::Decaln
                | Function::Decrst(..)
                | Function::Decset(..)
                | Function::Dl(..)
                | Function::Ed(..)
                | Function::Il(..)
                | Function::Ris
                | Function::Sd(..)
                | Function::Su(..) => screen,
                _ => scroll,
            },
            Operation::Resize { cols, rows } => cols.saturating_mul(*rows).saturating_add(screen),
        };
        self.take(cost);
    }

    fn end(&mut self, _: &mut Observation<'_>) {}
}

/// Neighbouring characters of one look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub text: String,
    pub look: Look,
    pub fit: Fit,
}

/// How a run keeps to the cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    /// Characters the code font has, a cell each.
    Text,
    /// One character, perhaps from another font, in a box of one cell.
    Cell,
    /// The same in a box of two.
    Wide,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Look {
    /// None is the terminal's own.
    pub text: Option<Paint>,
    pub ground: Option<Paint>,
    pub bold: bool,
    pub faint: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paint {
    /// The terminal's text colour.
    Text,
    /// The terminal's background.
    Ground,
    /// One of its sixteen colours.
    Palette(u8),
    Rgb(Rgb),
}

impl Look {
    fn new(pen: &Pen, cursor: bool) -> Self {
        let mut text = pen.foreground().map(paint);
        let mut ground = pen.background().map(paint);

        if pen.is_inverse() != cursor {
            (text, ground) = (
                Some(ground.unwrap_or(Paint::Ground)),
                Some(text.unwrap_or(Paint::Text)),
            );
        }

        Self {
            text,
            ground,
            bold: pen.is_bold(),
            faint: pen.is_faint(),
            italic: pen.is_italic(),
            underline: pen.is_underline(),
            strikethrough: pen.is_strikethrough(),
        }
    }
}

/// The terminal's sixteen colours, then a cube of six levels a side, then
/// greys.
fn paint(color: Color) -> Paint {
    let level = |n: u8| match n {
        0 => 0,
        n => n.saturating_mul(40).saturating_add(55),
    };

    match color {
        Color::Indexed(n @ 0..=15) => Paint::Palette(n),
        Color::Indexed(n @ 16..=231) => {
            let n = n.saturating_sub(16);
            Paint::Rgb(Rgb(level(n / 36), level(n / 6 % 6), level(n % 6)))
        }
        Color::Indexed(n @ 232..) => {
            let grey = n.saturating_sub(232).saturating_mul(10).saturating_add(8);
            Paint::Rgb(Rgb(grey, grey, grey))
        }
        Color::RGB(avt::Rgb { r, g, b }) => Paint::Rgb(Rgb(r, g, b)),
    }
}

/// A row's runs, less the blank cells at its end.
fn runs(cells: &[Cell], cursor: Option<usize>) -> Vec<Run> {
    // Past the last column the cursor waits to wrap, and is drawn on it.
    let cursor = cursor.map(|col| col.min(cells.len().saturating_sub(1)));
    let mut runs: Vec<Run> = Vec::new();

    for (col, cell) in cells.iter().enumerate() {
        let wide = cell.width() > 1;
        // The second half of a wide character.
        if cell.width() == 0 {
            continue;
        }
        let here = cursor == Some(col) || wide && cursor == col.checked_add(1);
        let look = Look::new(cell.pen(), here);
        let c = cell.char();

        match runs.last_mut() {
            // The terminal gives a mark a cell of its own; it is drawn on the
            // character before it, in a box of both.
            Some(last) if combines(c) && last.look == look && last.fit != Fit::Wide => {
                let base = match last.fit {
                    Fit::Text => last.text.pop(),
                    _ => None,
                };
                match base {
                    Some(base) => {
                        if last.text.is_empty() {
                            runs.pop();
                        }
                        runs.push(Run {
                            text: String::from_iter([base, c]),
                            look,
                            fit: Fit::Wide,
                        });
                    }
                    None => {
                        last.text.push(c);
                        last.fit = Fit::Wide;
                    }
                }
            }
            Some(last) if last.fit == Fit::Text && last.look == look && !wide && plain(c) => {
                last.text.push(c);
            }
            _ => runs.push(Run {
                text: c.into(),
                look,
                fit: match c {
                    _ if wide => Fit::Wide,
                    c if plain(c) => Fit::Text,
                    _ => Fit::Cell,
                },
            }),
        }
    }

    if let Some(last) = runs.last_mut()
        && last.look == Look::default()
    {
        last.text.truncate(last.text.trim_end_matches(' ').len());
        if last.text.is_empty() {
            runs.pop();
        }
    }
    runs
}

/// Whether a monospace font has `c` itself: Latin letters, and the lines and
/// blocks that must meet their neighbours.
fn plain(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{a1}'..='\u{ac}' | '\u{ae}'..='\u{24f}' | '\u{2500}'..='\u{259f}')
}

/// Whether `c` is drawn on the character before it.
fn combines(c: char) -> bool {
    matches!(
        c,
        '\u{300}'..='\u{36f}'
            | '\u{1ab0}'..='\u{1aff}'
            | '\u{1dc0}'..='\u{1dff}'
            | '\u{200d}'
            | '\u{20d0}'..='\u{20ff}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{fe20}'..='\u{fe2f}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cast(cols: u64, rows: u64, events: &[(&str, &str)]) -> Cast {
        let mut text = format!("{{\"version\": 2, \"width\": {cols}, \"height\": {rows}}}");
        for (n, (code, data)) in events.iter().enumerate() {
            text.push_str(&format!("\n{}", serde_json::json!([n, code, data])));
        }
        Cast::parse(&text).unwrap()
    }

    /// The screen after `count` events, fed one by one.
    fn after(cast: &Cast, count: usize) -> Vec<Vec<Run>> {
        let mut emulator = Emulator::new(cast).unwrap();
        for event in cast.events().iter().take(count) {
            emulator.apply(&event.change);
        }
        emulator.rows()
    }

    /// The rows of `output` with the cursor hidden.
    fn rows(output: &str) -> Vec<Vec<Run>> {
        after(&cast(10, 3, &[("o", "\x1b[?25l"), ("o", output)]), 2)
    }

    fn text(rows: &[Vec<Run>]) -> Vec<String> {
        rows.iter()
            .map(|runs| runs.iter().map(|run| run.text.as_str()).collect())
            .collect()
    }

    fn run(text: &str, look: Look, fit: Fit) -> Run {
        Run {
            text: text.to_owned(),
            look,
            fit,
        }
    }

    #[test]
    fn a_screen_after_some_events() {
        let cast = Rc::new(cast(10, 2, &[("o", "a"), ("o", "b"), ("o", "\r\nc")]));
        assert_eq!(text(&after(&cast, 0)), [" ", ""]);
        assert_eq!(text(&after(&cast, 1)), ["a ", ""]);
        assert_eq!(text(&after(&cast, 3)), ["ab", "c "]);

        let mut screens = Screens::new(cast.clone());
        for count in [0, 2, 2, 3, 1, 9, 0] {
            screens.seek(count);
            assert_eq!(screens.rows(), after(&cast, count), "{count}");
        }
    }

    #[test]
    fn a_resize_changes_the_rows() {
        let cast = cast(10, 2, &[("o", "a"), ("r", "20x4"), ("r", "5x1")]);
        assert_eq!(after(&cast, 1).len(), 2);
        assert_eq!(after(&cast, 2).len(), 4);
        assert_eq!(after(&cast, 3).len(), 1);
    }

    /// Goes through `cast` with a snapshot after every event, then back to
    /// each from its end, and on from there.
    fn goes_back_to_every_event(cast: Cast) {
        let cast = Rc::new(cast);
        let count = cast.events().len();
        let straight: Vec<_> = (0..=count).map(|n| after(&cast, n)).collect();
        let mut screens = Screens::new(cast.clone());
        screens.spacing = 0;

        screens.seek(count);
        for (n, screen) in straight.iter().enumerate().rev() {
            screens.seek(n);
            assert_eq!(screens.rows(), *screen, "back to {n}: {:?}", cast.events());
        }
        for snapshot in &screens.snapshots {
            let mut emulator = Emulator::restore(snapshot).unwrap();
            for (event, screen) in cast
                .events()
                .iter()
                .zip(straight.iter().skip(1))
                .skip(snapshot.fed)
            {
                emulator.apply(&event.change);
                assert_eq!(
                    emulator.rows(),
                    *screen,
                    "from {} to {}: {:?}",
                    snapshot.fed,
                    emulator.fed,
                    cast.events()
                );
            }
        }
    }

    #[test]
    fn going_back_gives_the_screen_of_playing_through() {
        goes_back_to_every_event(cast(
            12,
            4,
            &[
                ("o", "\x1b[1;31mred\x1b[m 日本 e\u{301}"),
                ("o", "\r\nlong enough to wrap here"),
                ("o", "\x1b[?25l"),
                ("r", "20x6"),
                ("o", "\x1b[2;4r\x1b[3;5H\x1b[7minverse"),
                ("o", "\x1b[?1049h\x1b[2J\x1b[Halternate"),
                ("o", "\x1b[?25h\x1b[38;2;1;2;3mhalf an escape \x1b[3"),
                ("o", "2mgreen"),
                ("r", "9x3"),
                ("o", "\x1b(0lqk\x1b(B"),
                ("o", "\x1b[?1049l"),
                ("o", "back"),
                ("r", "12x4"),
                ("o", "\n\n\n\nscrolled"),
            ],
        ));
    }

    #[test]
    fn the_snapshots_are_few() {
        let line = format!("{}\r\n", "x".repeat(40));
        let events = vec![("o", line.as_str()); 2_000];
        let cast = Rc::new(cast(40, 5, &events));
        let mut screens = Screens::new(cast.clone());
        screens.spacing = 1;
        screens.seek(2_000);

        let kept = screens.snapshots.len();
        assert!((SNAPSHOTS / 2 - 1..=SNAPSHOTS).contains(&kept), "{kept}");
        // None is far from the one before it.
        let fed = screens.snapshots.iter().map(|s| s.fed);
        let gaps = fed.clone().zip(fed.skip(1)).map(|(a, b)| b - a);
        assert!(gaps.max() <= Some(2_000 / (SNAPSHOTS / 2) + 1));

        screens.seek(700);
        assert_eq!(screens.rows(), after(&cast, 700));
        // Coming this way again takes none of them twice.
        screens.seek(2_000);
        assert!(screens.snapshots.is_sorted_by(|a, b| a.fed < b.fed));
    }

    /// However often a recording goes round, its work starts over with it.
    #[test]
    fn a_round_does_not_use_up_the_next_one_s_work() {
        let cast = Rc::new(cast(10, 2, &[("o", "a"), ("o", "\x1b[2J"), ("o", "b")]));
        let mut screens = Screens::new(cast);
        let mut left = Vec::new();
        for _ in 0..3 {
            screens.seek(3);
            left.push(screens.emulator.as_ref().unwrap().work.0);
            screens.seek(0);
            assert_eq!(screens.emulator.as_ref().unwrap().work.0, WORK);
        }
        assert!(left.iter().all(|n| *n == left[0] && *n < WORK), "{left:?}");
    }

    #[test]
    fn neighbours_of_one_look_are_one_run() {
        let red = Look {
            text: Some(Paint::Palette(1)),
            bold: true,
            ..Look::default()
        };
        assert_eq!(
            rows("ab \x1b[1;31mcd\x1b[m  e  ")[0],
            [
                run("ab ", Look::default(), Fit::Text),
                run("cd", red, Fit::Text),
                run("  e", Look::default(), Fit::Text),
            ]
        );
        // Blank cells with a background are drawn.
        let ground = Look {
            ground: Some(Paint::Palette(4)),
            ..Look::default()
        };
        assert_eq!(rows("\x1b[44m  ")[0], [run("  ", ground, Fit::Text)]);
    }

    #[test]
    fn attributes_and_inverse() {
        let look = |codes: &str| rows(&format!("\x1b[{codes}mx"))[0][0].look;
        let plain = Look::default();
        assert!(look("2").faint);
        assert!(look("3").italic);
        assert!(look("4").underline);
        assert!(look("9").strikethrough);
        assert_eq!(
            look("7"),
            Look {
                text: Some(Paint::Ground),
                ground: Some(Paint::Text),
                ..plain
            }
        );
        assert_eq!(
            look("7;31;42"),
            Look {
                text: Some(Paint::Palette(2)),
                ground: Some(Paint::Palette(1)),
                ..plain
            }
        );
    }

    #[test]
    fn colours() {
        let rgb = |n| match paint(Color::Indexed(n)) {
            Paint::Rgb(rgb) => rgb.to_string(),
            other => panic!("{n}: {other:?}"),
        };
        assert_eq!(paint(Color::Indexed(0)), Paint::Palette(0));
        assert_eq!(paint(Color::Indexed(15)), Paint::Palette(15));
        assert_eq!(rgb(16), "#000000");
        assert_eq!(rgb(17), "#00005f");
        assert_eq!(rgb(110), "#87afd7");
        assert_eq!(rgb(196), "#ff0000");
        assert_eq!(rgb(231), "#ffffff");
        assert_eq!(rgb(232), "#080808");
        assert_eq!(rgb(255), "#eeeeee");
        assert_eq!(paint(Color::rgb(1, 2, 3)), Paint::Rgb(Rgb(1, 2, 3)));
    }

    #[test]
    fn characters_of_other_fonts_have_boxes() {
        let plain = Look::default();
        assert_eq!(
            rows("a日é┌─⠋b")[0],
            [
                run("a", plain, Fit::Text),
                run("日", plain, Fit::Wide),
                run("é┌─", plain, Fit::Text),
                run("⠋", plain, Fit::Cell),
                run("b", plain, Fit::Text),
            ]
        );
        // A mark and the letter before it, in the two cells they take.
        assert_eq!(
            rows("xe\u{301}y")[0],
            [
                run("x", plain, Fit::Text),
                run("e\u{301}", plain, Fit::Wide),
                run("y", plain, Fit::Text),
            ]
        );
        assert_eq!(rows("e\u{301}")[0], [run("e\u{301}", plain, Fit::Wide)]);
    }

    #[test]
    fn the_cursor_inverts_its_cell() {
        let cursor = Look {
            text: Some(Paint::Ground),
            ground: Some(Paint::Text),
            ..Look::default()
        };
        let shown = |output: &str| after(&cast(4, 1, &[("o", output)]), 1).remove(0);
        let plain = Look::default();
        assert_eq!(shown(""), [run(" ", cursor, Fit::Text)]);
        assert_eq!(
            shown("abc\x1b[2G"),
            [
                run("a", plain, Fit::Text),
                run("b", cursor, Fit::Text),
                run("c", plain, Fit::Text),
            ]
        );
        // Waiting to wrap, it is on the last column.
        assert_eq!(shown("abcd")[1], run("d", cursor, Fit::Text));
        // On either half of a wide character.
        for column in [1, 2] {
            let runs = shown(&format!("日\x1b[{column}G"));
            assert_eq!(runs, [run("日", cursor, Fit::Wide)]);
        }
        // On an inverted cell it is the plain one.
        assert_eq!(
            shown("\x1b[7mab\x1b[1G"),
            [run("a", plain, Fit::Text), run("b", cursor, Fit::Text)]
        );
    }

    #[test]
    fn a_recording_made_to_take_forever_stops() {
        let clears = "\x1b[999Bx\x1b[2J\x1b[999S".repeat(20_000);
        let cast = cast(1000, 500, &[("o", &clears), ("r", "10x10"), ("o", "later")]);
        let mut emulator = Emulator::new(&cast).unwrap();
        emulator.work = Work(10_000_000);
        for event in cast.events() {
            emulator.apply(&event.change);
        }
        assert!(!emulator.work.left());
        assert_eq!(emulator.rows().len(), 500);
    }

    /// Any output and resizes leave a screen whose runs fill no more than
    /// its columns.
    #[test]
    fn arbitrary_output_keeps_to_the_cells() {
        const PIECES: &[&str] = &[
            "a",
            "日",
            "e\u{301}",
            "\u{301}",
            "👩\u{200d}💻",
            "\n",
            "\r",
            "\t",
            "\x08",
            "\x1b[",
            "\x1b]0;",
            "\x07",
            "9",
            "99999",
            ";",
            "H",
            "J",
            "K",
            "L",
            "M",
            "P",
            "S",
            "T",
            "X",
            "b",
            "r",
            "m",
            "@",
            "\x1b[?1049h",
            "\x1b[?1049l",
            "\x1b[?6h",
            "\x1bM",
            "\x1bc",
            "\x1b7",
            "\x1b8",
            "\x1b(0",
            "\u{9b}",
            "─",
        ];
        let mut seed = 1u32;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize % n
        };

        for _ in 0..300 {
            let mut events = Vec::new();
            for _ in 0..10 {
                let text = (0..next(40)).map(|_| PIECES[next(PIECES.len())]).collect();
                events.push(("o", text));
                events.push(("r", format!("{}x{}", next(30), next(10))));
            }
            let events: Vec<_> = events
                .iter()
                .map(|(c, t): &(_, String)| (*c, &t[..]))
                .collect();
            let cast = cast(20, 5, &events);
            let mut emulator = Emulator::new(&cast).unwrap();
            for event in cast.events() {
                emulator.apply(&event.change);
                let (cols, rows) = emulator.terminal.size();
                let drawn = emulator.rows();
                assert_eq!(drawn.len(), rows);
                for runs in drawn {
                    let cells: usize = runs
                        .iter()
                        .map(|run| match run.fit {
                            Fit::Text => run.text.chars().count(),
                            Fit::Cell => 1,
                            Fit::Wide => 2,
                        })
                        .sum();
                    assert!(cells <= cols, "{runs:?}");
                }
            }
            goes_back_to_every_event(cast);
        }
    }
}
