//! A terminal's screen: the terminal emulated, and its rows as runs of one
//! look.

use std::fmt;

use avt::ansi::Function;
use avt::{Cell, Color, Observation, Observer, Operation, Pen};

/// The output fed at once, in characters. Rows scrolled off are let go only
/// between feeds, so this bounds the memory they take.
const FEED: usize = 64;

/// A terminal's columns and rows, at least one of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Size {
    pub cols: u16,
    pub rows: u16,
}

impl Size {
    /// The widest and tallest terminal drawn: larger ones are cut to it.
    pub(crate) const MOST: Self = Self {
        cols: 1000,
        rows: 500,
    };

    pub(crate) fn held(cols: u64, rows: u64) -> Self {
        let side = |side: u64, most: u16| u16::try_from(side).unwrap_or(most).clamp(1, most);
        Self {
            cols: side(cols, Self::MOST.cols),
            rows: side(rows, Self::MOST.rows),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rgb(pub u8, pub u8, pub u8);

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

/// A terminal that is fed output for as long as there is work left for it.
pub(crate) struct Emulator {
    pub terminal: avt::Terminal,
    pub work: Work,
}

impl Emulator {
    pub(crate) fn new(size: Size, work: Work) -> Option<Self> {
        Some(Self {
            terminal: avt::Terminal::new(size.cols.into(), size.rows.into()).ok()?,
            work,
        })
    }

    /// Feeds it `text`, and gives back what there was no work left for.
    pub(crate) fn feed<'a>(&mut self, mut text: &'a str) -> &'a str {
        while self.work.left() && !text.is_empty() {
            let end = text.char_indices().nth(FEED).map_or(text.len(), |(n, _)| n);
            let (now, rest) = text.split_at_checked(end).unwrap_or((text, ""));
            self.terminal.feed_with(now, &mut self.work);
            self.work.take(now.len());
            text = rest;
        }
        text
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

/// The work a terminal may still do, about the cells it writes: each
/// operation's cost is taken from it.
pub(crate) struct Work(pub u64);

impl Work {
    pub(crate) fn left(&self) -> bool {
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
pub(crate) mod tests {
    use super::*;

    /// The screen of a terminal of this size after `output`.
    fn after(cols: u16, rows: u16, output: &str) -> Vec<Vec<Run>> {
        let mut emulator = Emulator::new(Size { cols, rows }, Work(u64::MAX)).unwrap();
        assert_eq!(emulator.feed(output), "");
        emulator.rows()
    }

    /// The rows of `output` with the cursor hidden.
    fn rows(output: &str) -> Vec<Vec<Run>> {
        after(10, 3, &format!("\x1b[?25l{output}"))
    }

    pub(crate) fn text(rows: &[Vec<Run>]) -> Vec<String> {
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
        let shown = |output: &str| after(4, 1, output).remove(0);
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
    fn it_stops_when_its_work_is_done() {
        let mut emulator = Emulator::new(Size::held(80, 24), Work(5_000)).unwrap();
        let text = "0123456789".repeat(1_000);
        let rest = emulator.feed(&text);
        assert!(!emulator.work.left());
        assert!(text.ends_with(rest) && (1..text.len()).contains(&rest.len()));
        // With more work it goes on from there.
        emulator.work = Work(u64::MAX);
        assert_eq!(emulator.feed(rest), "");
        assert_eq!(emulator.rows(), after(80, 24, &text));
    }
}
