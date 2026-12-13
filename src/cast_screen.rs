//! A cast's screen: the terminal emulated up to a time, and its rows as runs
//! of one look.

use std::time::Duration;

use avt::ansi::Function;
use avt::{Cell, Color, Observation, Observer, Operation, Pen, Terminal};

use crate::cast::{Cast, Change, Event, Rgb, Size};

/// The output fed at once, in characters. Rows scrolled off are let go only
/// between feeds, so this bounds the memory they take.
const FEED: usize = 64;

/// The work a terminal does before it stops, about the cells it writes: a
/// recording of tens of megabytes, and a few seconds of one made to take
/// forever.
const WORK: u64 = 1_000_000_000;

/// A terminal that a cast's events are fed to, in order.
pub(crate) struct Emulator {
    terminal: Terminal,
    /// The events fed so far.
    fed: usize,
    work: Work,
}

impl Emulator {
    /// The terminal as `cast` starts.
    pub(crate) fn new(cast: &Cast) -> Option<Self> {
        let Size { cols, rows } = cast.size();

        Some(Self {
            terminal: Terminal::new(cols.into(), rows.into()).ok()?,
            fed: 0,
            work: Work(WORK),
        })
    }

    /// Feeds the events of `cast` not fed yet, up to `until` and with it.
    pub(crate) fn advance(&mut self, cast: &Cast, until: Duration) {
        let events = cast.events().iter().skip(self.fed);

        for Event { change, .. } in events.take_while(|event| event.at <= until) {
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
    }

    fn feed(&mut self, mut text: &str) {
        while self.work.left() && !text.is_empty() {
            let end = text.char_indices().nth(FEED).map_or(text.len(), |(n, _)| n);
            let (now, rest) = text.split_at_checked(end).unwrap_or((text, ""));
            self.terminal.feed_with(now, &mut self.work);
            text = rest;
        }
    }

    /// The rows on the screen, the cursor's cell inverted while it is shown.
    pub(crate) fn rows(&self) -> Vec<Vec<Run>> {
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
                Function::Rep(count) => print((*count).into()),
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
        self.0 = self.0.saturating_sub(cost.try_into().unwrap_or(u64::MAX));
    }

    fn end(&mut self, _: &mut Observation<'_>) {}
}

/// Neighbouring characters of one look.
#[derive(Clone, Debug, PartialEq)]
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

    fn at(cast: &Cast, seconds: u64) -> Vec<Vec<Run>> {
        let mut emulator = Emulator::new(cast).unwrap();
        emulator.advance(cast, Duration::from_secs(seconds));
        emulator.rows()
    }

    /// The rows of `output` with the cursor hidden.
    fn rows(output: &str) -> Vec<Vec<Run>> {
        at(&cast(10, 3, &[("o", "\x1b[?25l"), ("o", output)]), 9)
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
    fn shows_the_events_up_to_a_time_and_with_it() {
        let cast = cast(10, 2, &[("o", "a"), ("i", "x"), ("o", "b"), ("o", "\r\nc")]);
        assert_eq!(text(&at(&cast, 0)), ["a ", ""]);
        assert_eq!(text(&at(&cast, 1)), ["a ", ""]);
        assert_eq!(text(&at(&cast, 2)), ["ab ", ""]);
        assert_eq!(text(&at(&cast, 9)), ["ab", "c "]);

        // Advancing goes on from where it was.
        let mut emulator = Emulator::new(&cast).unwrap();
        for seconds in [0, 2, 2, 9] {
            emulator.advance(&cast, Duration::from_secs(seconds));
            assert_eq!(emulator.rows(), at(&cast, seconds));
        }
    }

    #[test]
    fn a_resize_changes_the_rows() {
        let cast = cast(10, 2, &[("o", "a"), ("r", "20x4"), ("r", "5x1")]);
        assert_eq!(at(&cast, 0).len(), 2);
        assert_eq!(at(&cast, 1).len(), 4);
        assert_eq!(at(&cast, 2).len(), 1);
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
        let shown = |output: &str| at(&cast(4, 1, &[("o", output)]), 0).remove(0);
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
        emulator.advance(&cast, Duration::MAX);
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
            for seconds in 0..20 {
                emulator.advance(&cast, Duration::from_secs(seconds));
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
        }
    }
}
