//! The line typed at a terminal's prompt, the keys that edit it, the lines
//! typed before it and the lines pasted after it.

use std::collections::{HashSet, VecDeque};
use std::mem;

use unicode_width::UnicodeWidthChar;

/// The most lines the history keeps.
const HISTORY: usize = 500;

/// What a key does at the prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Edit(Edit),
    /// Enter: the line is done.
    Submit,
    /// Ctrl+C: the line is dropped, or the app's work stopped while it is busy.
    Cancel,
    /// Up: the line submitted before the one shown.
    Older,
    /// Down: the line submitted after the one shown, or the one being typed.
    Newer,
    /// Tab: the word before the caret completed.
    Complete,
    /// Ctrl+L: the screen cleared, the line kept.
    ClearScreen,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    /// Text typed or pasted at the caret.
    Insert(String),
    /// Text an input method is composing at the caret, not yet typed.
    Compose(String),
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    /// Ctrl+U: all before the caret.
    KillStart,
    /// Ctrl+K: all after the caret.
    KillEnd,
    /// Ctrl+W or Alt+Backspace: the word before the caret, and the spaces
    /// after it.
    KillWord,
}

/// The modifiers held with a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub shift: bool,
}

/// What the key a keyboard event names (`key`, and `code` for the letter of a
/// layout that has none) does, if anything. Typed characters come as input,
/// not as keys.
pub(crate) fn key(key: &str, code: &str, mods: Mods) -> Option<Key> {
    let Mods {
        ctrl,
        alt,
        meta,
        shift,
    } = mods;
    if alt || meta {
        // Ctrl+W is the browser's in some.
        let word = alt && !ctrl && !meta && key == "Backspace";
        return word.then_some(Key::Edit(Edit::KillWord));
    }
    if ctrl {
        let letter = match key.chars().next() {
            Some(c) if c.is_ascii_alphabetic() && key.len() == 1 => c.to_ascii_lowercase(),
            _ => code
                .strip_prefix("Key")?
                .chars()
                .next()?
                .to_ascii_lowercase(),
        };
        return Some(match letter {
            'a' => Key::Edit(Edit::Home),
            'e' => Key::Edit(Edit::End),
            'u' => Key::Edit(Edit::KillStart),
            'k' => Key::Edit(Edit::KillEnd),
            'w' => Key::Edit(Edit::KillWord),
            'c' => Key::Cancel,
            'l' => Key::ClearScreen,
            _ => return None,
        });
    }
    Some(match key {
        "Enter" => Key::Submit,
        "Backspace" => Key::Edit(Edit::Backspace),
        "Delete" => Key::Edit(Edit::Delete),
        "ArrowLeft" => Key::Edit(Edit::Left),
        "ArrowRight" => Key::Edit(Edit::Right),
        "Home" => Key::Edit(Edit::Home),
        "End" => Key::Edit(Edit::End),
        "ArrowUp" => Key::Older,
        "ArrowDown" => Key::Newer,
        // Shift+Tab is left to move the focus back.
        "Tab" if !shift => Key::Complete,
        _ => return None,
    })
}

/// What an `InputEvent`'s `inputType` does that no key did, for keyboards
/// that send no keys of their own (most on phones).
pub(crate) fn input(kind: &str) -> Option<Key> {
    Some(match kind {
        "deleteContentBackward" => Key::Edit(Edit::Backspace),
        "deleteContentForward" => Key::Edit(Edit::Delete),
        "deleteWordBackward" => Key::Edit(Edit::KillWord),
        "deleteSoftLineBackward" | "deleteHardLineBackward" => Key::Edit(Edit::KillStart),
        "deleteSoftLineForward" | "deleteHardLineForward" => Key::Edit(Edit::KillEnd),
        "insertLineBreak" | "insertParagraph" => Key::Submit,
        _ => return None,
    })
}

/// The screen a line is drawn on, after its prompt.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Room<'a> {
    pub cols: u16,
    pub rows: u16,
    pub prompt: &'a str,
}

impl Room<'_> {
    /// Whether the prompt and `chars` fit on the screen from any column the
    /// prompt may start in, so that the prompt never scrolls off it: one row
    /// is kept for that.
    fn fits(&self, chars: impl IntoIterator<Item = char>) -> bool {
        let cols = usize::from(self.cols);
        let most = usize::from(self.rows).saturating_sub(1).max(1);
        let (mut col, mut rows) = (0_usize, 1_usize);
        for c in visible(self.prompt).chain(chars) {
            let width = width(c);
            if col.saturating_add(width) > cols {
                rows = rows.saturating_add(1);
                col = 0;
                if rows > most || width > cols {
                    return false;
                }
            }
            col = col.saturating_add(width);
        }
        true
    }
}

/// The characters of `text` that take cells, without its escape sequences
/// and other control characters.
fn visible(text: &str) -> impl Iterator<Item = char> + '_ {
    #[derive(Clone, Copy)]
    enum In {
        Text,
        Escape,
        Csi,
        Osc,
    }
    let mut at = In::Text;
    text.chars().filter(move |&c| {
        let (next, shown) = match (at, c) {
            (_, '\x1b') => (In::Escape, false),
            (In::Text, c) => (In::Text, !c.is_control()),
            (In::Escape, '[') => (In::Csi, false),
            (In::Escape, ']') => (In::Osc, false),
            // An intermediate byte, as in `ESC ( B`.
            (In::Escape, ' '..='/') => (In::Escape, false),
            (In::Escape, _) | (In::Csi, '\x40'..='\x7e') | (In::Osc, '\x07') => (In::Text, false),
            (In::Csi | In::Osc, _) => (at, false),
        };
        at = next;
        shown
    })
}

/// The cells a terminal gives `c`: two for a wide character, else one.
fn width(c: char) -> usize {
    if c <= '~' || c.width() != Some(2) {
        1
    } else {
        2
    }
}

/// The line being typed, edited by char at the caret. It holds what fits on
/// the screen with its prompt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Line {
    before: Vec<char>,
    /// After the caret, the last first.
    after: Vec<char>,
    composing: Vec<char>,
}

impl Line {
    pub(crate) fn before(&self) -> String {
        self.before.iter().collect()
    }

    pub(crate) fn after(&self) -> String {
        self.after.iter().rev().collect()
    }

    pub(crate) fn composing(&self) -> String {
        self.composing.iter().collect()
    }

    pub(crate) fn text(&self) -> String {
        self.before.iter().chain(self.after.iter().rev()).collect()
    }

    /// Where the caret is, in chars from the start.
    pub(crate) fn caret(&self) -> usize {
        self.before.len()
    }

    /// A line of `text`, as much of it as fits, the caret at its end.
    fn of(text: &str, room: Room<'_>) -> Self {
        let mut line = Self::default();
        line.edit(Edit::Insert(text.to_owned()), room);
        line
    }

    /// The line typed, leaving it empty.
    pub(crate) fn take(&mut self) -> String {
        let text = self.text();
        *self = Self::default();
        text
    }

    pub(crate) fn edit(&mut self, edit: Edit, room: Room<'_>) {
        match edit {
            Edit::Insert(text) => {
                self.composing.clear();
                let text = typed(&text);
                let fit = self.most(&text, false, room);
                self.before.extend(text.iter().take(fit));
            }
            Edit::Compose(text) => {
                self.composing.clear();
                let text = typed(&text);
                let fit = self.most(&text, true, room);
                self.composing.extend(text.iter().take(fit));
            }
            Edit::Backspace => {
                self.before.pop();
            }
            Edit::Delete => {
                self.after.pop();
            }
            Edit::Left => {
                if let Some(c) = self.before.pop() {
                    self.after.push(c);
                }
            }
            Edit::Right => {
                if let Some(c) = self.after.pop() {
                    self.before.push(c);
                }
            }
            Edit::Home => self.after.extend(self.before.drain(..).rev()),
            Edit::End => self.before.extend(self.after.drain(..).rev()),
            Edit::KillStart => self.before.clear(),
            Edit::KillEnd => self.after.clear(),
            Edit::KillWord => {
                while self.before.pop_if(|c| c.is_whitespace()).is_some() {}
                while self.before.pop_if(|c| !c.is_whitespace()).is_some() {}
            }
        }
    }

    /// The chars of the word before the caret.
    fn word(&self) -> usize {
        let word = self.before.iter().rev().take_while(|c| !c.is_whitespace());
        word.count()
    }

    /// Puts `with` in place of the word before the caret, if the line fits.
    fn replace_word(&mut self, with: &[char], room: Room<'_>) -> bool {
        let keep = self.before.len().saturating_sub(self.word());
        let before: Vec<char> = self.before.iter().take(keep).chain(with).copied().collect();
        if !room.fits(before.iter().chain(self.after.iter().rev()).copied()) {
            return false;
        }
        self.before = before;
        self.composing.clear();
        true
    }

    /// Completes the word before the caret from the app's `candidates`, as a
    /// shell does: one replaces it, several extend it as far as they agree,
    /// and asked `again` without that, they are to be listed.
    pub(crate) fn complete(&mut self, candidates: Vec<String>, again: bool, room: Room<'_>) -> Tab {
        let mut seen = HashSet::new();
        let candidates: Vec<Vec<char>> = candidates
            .iter()
            .map(|candidate| typed(candidate))
            .filter(|candidate| !candidate.is_empty() && seen.insert(candidate.clone()))
            .collect();
        match candidates.as_slice() {
            [] => Tab::Nothing,
            [one] if self.replace_word(one, room) => Tab::Completed,
            [_] => Tab::Nothing,
            many => {
                let prefix = common_prefix(many);
                if prefix.len() > self.word() && self.replace_word(&prefix, room) {
                    Tab::Extended
                } else if again {
                    Tab::List(candidates.iter().map(|c| c.iter().collect()).collect())
                } else {
                    Tab::Ambiguous
                }
            }
        }
    }

    /// How much of `text` fits at the caret, the composition kept when
    /// `composing`.
    fn most(&self, text: &[char], composing: bool, room: Room<'_>) -> usize {
        let fits = |n: usize| {
            let composition = self.composing.iter().filter(|_| composing);
            room.fits(
                self.before
                    .iter()
                    .chain(text.iter().take(n))
                    .chain(composition)
                    .chain(self.after.iter().rev())
                    .copied(),
            )
        };
        // The most that fits, found by halves: a paste may be long.
        let (mut low, mut high) = (0, text.len());
        while low < high {
            let mid = low.saturating_add(high.saturating_sub(low).div_ceil(2));
            if fits(mid) {
                low = mid;
            } else {
                high = mid.saturating_sub(1);
            }
        }
        low
    }
}

/// What a Tab did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Tab {
    /// No candidate, or none that fits.
    Nothing,
    /// The one candidate replaced the word.
    Completed,
    /// Several candidates, and the word was extended to where they differ.
    Extended,
    /// Several candidates that do not extend the word.
    Ambiguous,
    /// The candidates, to be listed, as Tab was pressed again.
    List(Vec<String>),
}

fn common_prefix(candidates: &[Vec<char>]) -> Vec<char> {
    let mut candidates = candidates.iter();
    let mut prefix = candidates.next().cloned().unwrap_or_default();
    for candidate in candidates {
        let same = prefix.iter().zip(candidate).take_while(|(a, b)| a == b);
        prefix.truncate(same.count());
    }
    prefix
}

/// `items` in columns as `ls` lays them out, down and then across, as many
/// as fit in `cols`; each row ends with `\r\n`.
pub(crate) fn columns(items: &[String], cols: usize) -> String {
    let widths: Vec<usize> = items
        .iter()
        .map(|item| item.chars().map(width).fold(0, usize::saturating_add))
        .collect();
    let cell = widths.iter().max().copied().unwrap_or(0).saturating_add(2);
    let across = cols.saturating_add(2).checked_div(cell).unwrap_or(1).max(1);
    let down = items.len().div_ceil(across);
    let mut out = String::new();
    for row in 0..down {
        let mut pad = 0;
        let mut at = row;
        while let (Some(item), Some(width)) = (items.get(at), widths.get(at)) {
            out.extend(std::iter::repeat_n(' ', pad));
            out.push_str(item);
            pad = cell.saturating_sub(*width);
            at = at.saturating_add(down);
        }
        out.push_str("\r\n");
    }
    out
}

/// The lines submitted before, oldest first, and where stepping back
/// through them is.
#[derive(Clone, Debug, Default)]
pub(crate) struct History {
    lines: VecDeque<String>,
    /// The line shown, while stepping.
    at: Option<usize>,
    /// The line being typed when stepping began.
    draft: Line,
}

impl History {
    /// Starts over with `lines`, oldest first.
    pub(crate) fn seed<'a>(&mut self, lines: impl IntoIterator<Item = &'a str>) {
        *self = Self::default();
        for line in lines {
            self.add(line);
        }
    }

    /// Keeps `line`, unless it is blank or the same as the newest, and
    /// stops stepping.
    pub(crate) fn add(&mut self, line: &str) {
        self.reset();
        if line.trim().is_empty() || self.lines.back().is_some_and(|newest| newest == line) {
            return;
        }
        if self.lines.len() >= HISTORY {
            self.lines.pop_front();
        }
        self.lines.push_back(line.to_owned());
    }

    /// Stops stepping, forgetting the line being typed when it began.
    pub(crate) fn reset(&mut self) {
        self.at = None;
        self.draft = Line::default();
    }

    /// Shows the line before the one shown in `line`.
    pub(crate) fn older(&mut self, line: &mut Line, room: Room<'_>) {
        let at = match self.at {
            None => {
                let Some(newest) = self.lines.len().checked_sub(1) else {
                    return;
                };
                self.draft = mem::take(line);
                newest
            }
            Some(at) => {
                let Some(at) = at.checked_sub(1) else {
                    return;
                };
                at
            }
        };
        self.show(at, line, room);
    }

    /// Shows the line after the one shown in `line`, past the newest the
    /// one being typed when stepping began.
    pub(crate) fn newer(&mut self, line: &mut Line, room: Room<'_>) {
        let Some(at) = self.at else {
            return;
        };
        match at.checked_add(1).filter(|&at| at < self.lines.len()) {
            Some(at) => self.show(at, line, room),
            None => {
                self.at = None;
                *line = mem::take(&mut self.draft);
            }
        }
    }

    fn show(&mut self, at: usize, line: &mut Line, room: Room<'_>) {
        if let Some(text) = self.lines.get(at) {
            self.at = Some(at);
            *line = Line::of(text, room);
        }
    }
}

/// Pasted lines waiting to be submitted one at a time, as a shell reads
/// them, the last one left to edit when no line break ends it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pasted {
    lines: VecDeque<String>,
    /// Whether the last line is ended.
    ended: bool,
}

impl Pasted {
    pub(crate) fn add(&mut self, text: &str) {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines = text.split('\n');
        if let Some(first) = lines.next() {
            match self.lines.back_mut() {
                Some(last) if !self.ended => last.push_str(first),
                _ => self.lines.push_back(first.to_owned()),
            }
        }
        self.lines.extend(lines.map(str::to_owned));
        // Text after the last line break, if any, is a line not ended.
        self.ended = false;
        if self.lines.back().is_some_and(String::is_empty) {
            self.lines.pop_back();
            self.ended = true;
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// The next line, and whether it is ended.
    pub(crate) fn next(&mut self) -> Option<(String, bool)> {
        let line = self.lines.pop_front()?;
        Some((line, self.ended || !self.lines.is_empty()))
    }
}

/// The characters of typed or pasted `text` a line takes: line breaks and tabs
/// become spaces, and other control characters are dropped.
fn typed(text: &str) -> Vec<char> {
    text.replace("\r\n", "\n")
        .chars()
        .filter_map(|c| match c {
            '\n' | '\r' | '\t' => Some(' '),
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room<'static> = Room {
        cols: 80,
        rows: 24,
        prompt: "$ ",
    };

    fn typed(edits: impl IntoIterator<Item = Edit>) -> Line {
        let mut line = Line::default();
        for edit in edits {
            line.edit(edit, ROOM);
        }
        line
    }

    fn insert(text: &str) -> Edit {
        Edit::Insert(text.to_owned())
    }

    /// The line with its caret as `|`.
    fn shown(line: &Line) -> String {
        format!("{}|{}", line.before(), line.after())
    }

    #[test]
    fn keys() {
        let none = Mods::default();
        let ctrl = Mods { ctrl: true, ..none };
        assert_eq!(key("Enter", "Enter", none), Some(Key::Submit));
        assert_eq!(
            key("Backspace", "Backspace", none),
            Some(Key::Edit(Edit::Backspace))
        );
        assert_eq!(key("Delete", "Delete", none), Some(Key::Edit(Edit::Delete)));
        assert_eq!(
            key("ArrowLeft", "ArrowLeft", none),
            Some(Key::Edit(Edit::Left))
        );
        assert_eq!(
            key("ArrowRight", "ArrowRight", none),
            Some(Key::Edit(Edit::Right))
        );
        assert_eq!(key("Home", "Home", none), Some(Key::Edit(Edit::Home)));
        assert_eq!(key("End", "End", none), Some(Key::Edit(Edit::End)));
        assert_eq!(key("a", "KeyA", ctrl), Some(Key::Edit(Edit::Home)));
        assert_eq!(key("E", "KeyE", ctrl), Some(Key::Edit(Edit::End)));
        assert_eq!(key("u", "KeyU", ctrl), Some(Key::Edit(Edit::KillStart)));
        assert_eq!(key("k", "KeyK", ctrl), Some(Key::Edit(Edit::KillEnd)));
        assert_eq!(key("w", "KeyW", ctrl), Some(Key::Edit(Edit::KillWord)));
        assert_eq!(key("c", "KeyC", ctrl), Some(Key::Cancel));
        // A layout without Latin letters names the key by its place.
        assert_eq!(key("с", "KeyC", ctrl), Some(Key::Cancel));
        // Typed characters are input, and other keys are the browser's.
        assert_eq!(key("a", "KeyA", none), None);
        assert_eq!(key("Escape", "Escape", none), None);
        assert_eq!(key("x", "KeyX", ctrl), None);
        assert_eq!(key("Control", "ControlLeft", ctrl), None);
        let alt = Mods { alt: true, ..none };
        let meta = Mods { meta: true, ..none };
        assert_eq!(key("Enter", "Enter", alt), None);
        assert_eq!(key("c", "KeyC", meta), None);
        assert_eq!(
            key("Backspace", "Backspace", alt),
            Some(Key::Edit(Edit::KillWord))
        );
        assert_eq!(key("Backspace", "Backspace", meta), None);

        assert_eq!(key("ArrowUp", "ArrowUp", none), Some(Key::Older));
        assert_eq!(key("ArrowDown", "ArrowDown", none), Some(Key::Newer));
        assert_eq!(key("Tab", "Tab", none), Some(Key::Complete));
        assert_eq!(key("l", "KeyL", ctrl), Some(Key::ClearScreen));
        // Shift+Tab moves the focus back, and Ctrl+Tab is the browser's.
        let shift = Mods {
            shift: true,
            ..none
        };
        assert_eq!(key("Tab", "Tab", shift), None);
        assert_eq!(key("Tab", "Tab", ctrl), None);
    }

    #[test]
    fn inputs_without_keys() {
        assert_eq!(
            input("deleteContentBackward"),
            Some(Key::Edit(Edit::Backspace))
        );
        assert_eq!(input("deleteWordBackward"), Some(Key::Edit(Edit::KillWord)));
        assert_eq!(input("insertLineBreak"), Some(Key::Submit));
        assert_eq!(input("insertText"), None);
    }

    #[test]
    fn typing_and_moving() {
        let line = typed([insert("echo hi"), Edit::Left, Edit::Left, insert("x ")]);
        assert_eq!(shown(&line), "echo x |hi");
        assert_eq!(line.text(), "echo x hi");
        let line = typed([
            insert("ab"),
            Edit::Home,
            insert(">"),
            Edit::End,
            insert("<"),
        ]);
        assert_eq!(shown(&line), ">ab<|");
        // Moving past either end stays there.
        let line = typed([
            insert("ab"),
            Edit::Right,
            Edit::Left,
            Edit::Left,
            Edit::Left,
        ]);
        assert_eq!(shown(&line), "|ab");
    }

    #[test]
    fn deleting() {
        let line = typed([insert("abcd"), Edit::Left, Edit::Backspace, Edit::Delete]);
        assert_eq!(shown(&line), "ab|");
        let line = typed([
            insert("ab"),
            Edit::Home,
            Edit::Backspace,
            Edit::End,
            Edit::Delete,
        ]);
        assert_eq!(shown(&line), "ab|");
        let line = typed([insert("one two"), Edit::Left, Edit::Left, Edit::KillStart]);
        assert_eq!(shown(&line), "|wo");
        let line = typed([insert("one two"), Edit::Home, Edit::Right, Edit::KillEnd]);
        assert_eq!(shown(&line), "o|");
    }

    #[test]
    fn a_word_goes_with_the_spaces_after_it() {
        let mut line = typed([insert("cp  a.txt   b/c  "), Edit::KillWord]);
        assert_eq!(shown(&line), "cp  a.txt   |");
        line.edit(Edit::KillWord, ROOM);
        assert_eq!(shown(&line), "cp  |");
        line.edit(Edit::KillWord, ROOM);
        line.edit(Edit::KillWord, ROOM);
        assert_eq!(shown(&line), "|");
        let line = typed([insert("ls dir"), Edit::Left, Edit::KillWord]);
        assert_eq!(shown(&line), "ls |r");
    }

    /// Editing is by character, never by byte, whatever the text.
    #[test]
    fn characters_of_any_width() {
        let line = typed([insert("日本é"), Edit::Left, Edit::Backspace, insert("🦀")]);
        assert_eq!(shown(&line), "日🦀|é");
        let line = typed([insert("e\u{301}x"), Edit::Left, Edit::Backspace]);
        assert_eq!(shown(&line), "e|x");
    }

    #[test]
    fn pasted_text_is_one_line() {
        let line = typed([insert("a\r\nb\nc\td\x1b[31m\x07")]);
        assert_eq!(line.text(), "a b c d[31m");
    }

    #[test]
    fn composing_shows_until_typed() {
        let mut line = typed([insert("ab"), Edit::Left]);
        line.edit(Edit::Compose("にほ".to_owned()), ROOM);
        line.edit(Edit::Compose("日本".to_owned()), ROOM);
        assert_eq!(line.composing(), "日本");
        assert_eq!(line.text(), "ab");
        line.edit(insert("日本"), ROOM);
        assert_eq!(line.composing(), "");
        assert_eq!(shown(&line), "a日本|b");
        assert_eq!(line.take(), "a日本b");
        assert_eq!(line, Line::default());
    }

    #[test]
    fn it_holds_what_fits_on_the_screen() {
        // Two rows of ten, one of them kept: the prompt and eight more.
        let room = Room {
            cols: 10,
            rows: 3,
            prompt: "$ ",
        };
        let mut line = Line::default();
        line.edit(insert(&"x".repeat(100)), room);
        assert_eq!(line.text().len(), 18);
        line.edit(insert("y"), room);
        assert_eq!(line.text().len(), 18);
        line.edit(Edit::Backspace, room);
        line.edit(Edit::Home, room);
        line.edit(insert("yz"), room);
        assert_eq!(shown(&line), "y|xxxxxxxxxxxxxxxxx");

        // A wide character does not split across rows: the cell it would
        // have left is lost.
        let mut line = Line::default();
        line.edit(insert(&"日".repeat(20)), room);
        assert_eq!(line.text().chars().count(), 9);
        let mut line = Line::default();
        line.edit(insert("x"), room);
        line.edit(insert(&"日".repeat(20)), room);
        assert_eq!(line.text(), format!("x{}", "日".repeat(8)));

        // A composition is held to what is left.
        line.edit(Edit::Backspace, room);
        line.edit(Edit::Compose("あいう".to_owned()), room);
        assert_eq!(line.composing(), "あ");

        // A screen too small for the prompt takes nothing; one row takes what
        // fits on it.
        let tiny = |cols, rows| Room {
            cols,
            rows,
            prompt: "$ ",
        };
        let mut line = Line::default();
        line.edit(insert("abc"), tiny(2, 1));
        assert_eq!(line.text(), "");
        line.edit(insert("abc"), tiny(4, 1));
        assert_eq!(line.text(), "ab");
        line.edit(Edit::Home, tiny(1, 5));
        line.edit(insert("日"), tiny(1, 5));
        assert_eq!(line.text(), "ab");
    }

    #[test]
    fn a_coloured_prompt_takes_the_cells_it_shows() {
        let room = |prompt| Room {
            cols: 4,
            rows: 2,
            prompt,
        };
        let coloured = "\x1b[1;32m$\x1b[m\x1b]0;title\x07\x1b]0;t\x1b\\\x1b(B ";
        assert_eq!(visible(coloured).collect::<String>(), "$ ");
        let mut line = Line::default();
        line.edit(insert("abcdef"), room(coloured));
        assert_eq!(line.text(), "ab");
    }

    fn line(text: &str) -> Line {
        typed([insert(text)])
    }

    #[test]
    fn history_steps_back_and_forth() {
        let mut history = History::default();
        for text in ["one", "two", "two", "", "  ", "three"] {
            history.add(text);
        }
        let mut typing = typed([insert("draft"), Edit::Left]);
        history.newer(&mut typing, ROOM);
        assert_eq!(shown(&typing), "draf|t");

        let mut seen = Vec::new();
        for _ in 0..4 {
            history.older(&mut typing, ROOM);
            seen.push(shown(&typing));
        }
        assert_eq!(seen, ["three|", "two|", "one|", "one|"]);

        // Editing a line shown, and stepping on, drops the edit.
        typing.edit(insert("!"), ROOM);
        history.newer(&mut typing, ROOM);
        assert_eq!(shown(&typing), "two|");
        history.newer(&mut typing, ROOM);
        history.newer(&mut typing, ROOM);
        // Past the newest, the line being typed is back as it was.
        assert_eq!(shown(&typing), "draf|t");
        history.newer(&mut typing, ROOM);
        assert_eq!(shown(&typing), "draf|t");

        // Adding stops stepping and forgets the line being typed.
        history.older(&mut typing, ROOM);
        history.add("four");
        let mut typing = Line::default();
        history.older(&mut typing, ROOM);
        assert_eq!(shown(&typing), "four|");
        history.newer(&mut typing, ROOM);
        assert_eq!(shown(&typing), "|");

        // Nothing to step to.
        let mut empty = History::default();
        let mut typing = line("x");
        empty.older(&mut typing, ROOM);
        assert_eq!(shown(&typing), "x|");
    }

    #[test]
    fn history_is_bounded_and_seeded() {
        let mut history = History::default();
        let lines: Vec<String> = (0..600).map(|n| format!("line {n}")).collect();
        history.seed(lines.iter().map(String::as_str));
        assert_eq!(history.lines.len(), HISTORY);
        assert_eq!(history.lines.front().map(String::as_str), Some("line 100"));
        history.add("line 600");
        assert_eq!(history.lines.len(), HISTORY);
        assert_eq!(history.lines.front().map(String::as_str), Some("line 101"));

        history.seed(["a", "a", "", "b"]);
        assert_eq!(history.lines, ["a", "b"]);

        // A line too long for the screen is shown as far as it fits.
        let room = Room {
            cols: 10,
            rows: 2,
            prompt: "$ ",
        };
        history.seed(["0123456789"]);
        let mut typing = Line::default();
        history.older(&mut typing, room);
        assert_eq!(shown(&typing), "01234567|");
    }

    fn completed(text: &str, caret: usize, candidates: &[&str], again: bool) -> (Tab, String) {
        let mut line = line(text);
        for _ in caret..text.chars().count() {
            line.edit(Edit::Left, ROOM);
        }
        let candidates = candidates.iter().map(|c| (*c).to_owned()).collect();
        let tab = line.complete(candidates, again, ROOM);
        (tab, shown(&line))
    }

    #[test]
    fn completing_the_word_before_the_caret() {
        // One candidate replaces the word, whatever is after the caret.
        assert_eq!(
            completed("ec", 2, &["echo "], false),
            (Tab::Completed, "echo |".into())
        );
        assert_eq!(
            completed("cat do x", 6, &["docs/"], false),
            (Tab::Completed, "cat docs/| x".into())
        );
        // An empty word, after a space.
        assert_eq!(
            completed("ls ", 3, &["a.txt"], false),
            (Tab::Completed, "ls a.txt|".into())
        );
        assert_eq!(completed("x", 1, &[], false), (Tab::Nothing, "x|".into()));
        assert_eq!(
            completed("x", 1, &["", "\x1b"], false),
            (Tab::Nothing, "x|".into())
        );

        // Several extend the word as far as they agree, and then are listed.
        assert_eq!(
            completed("d", 1, &["docs/", "downloads/"], false),
            (Tab::Extended, "do|".into())
        );
        assert_eq!(
            completed("do", 2, &["docs/", "downloads/"], false),
            (Tab::Ambiguous, "do|".into())
        );
        assert_eq!(
            completed("do", 2, &["docs/", "downloads/", "docs/"], true),
            (
                Tab::List(vec!["docs/".into(), "downloads/".into()]),
                "do|".into()
            )
        );
        // Candidates that agree on less than the word leave it.
        assert_eq!(
            completed("Do", 2, &["docs", "dots"], false),
            (Tab::Ambiguous, "Do|".into())
        );
        // By char, whatever the text.
        assert_eq!(
            completed("cat 日", 5, &["日本語", "日本"], false),
            (Tab::Extended, "cat 日本|".into())
        );
    }

    #[test]
    fn a_completion_that_does_not_fit_is_not_made() {
        let room = Room {
            cols: 10,
            rows: 2,
            prompt: "$ ",
        };
        let mut line = Line::of("ab", room);
        let long = vec!["abcdefghijk".to_owned()];
        assert_eq!(line.complete(long, false, room), Tab::Nothing);
        assert_eq!(shown(&line), "ab|");
    }

    #[test]
    fn listing_in_columns() {
        let items =
            |items: &[&str]| -> Vec<String> { items.iter().map(|i| (*i).to_owned()).collect() };
        let five = items(&["a", "bb", "ccc", "dddd", "e"]);
        // Six cells each, but the last column needs no gap: three across.
        assert_eq!(columns(&five, 16), "a     ccc   e\r\nbb    dddd\r\n");
        assert_eq!(columns(&five, 28), "a     bb    ccc   dddd  e\r\n");
        // Too wide for one column, one each.
        assert_eq!(columns(&five, 2), "a\r\nbb\r\nccc\r\ndddd\r\ne\r\n");
        // Wide characters take two cells.
        assert_eq!(columns(&items(&["日本", "x", "y"]), 12), "日本  y\r\nx\r\n");
        assert_eq!(columns(&[], 80), "");
    }

    #[test]
    fn pasted_lines_come_one_at_a_time() {
        let mut pasted = Pasted::default();
        pasted.add("one\r\ntwo\rthree\nfour");
        let mut lines = Vec::new();
        while let Some(line) = pasted.next() {
            lines.push(line);
        }
        let line = |text: &str, ended| (text.to_owned(), ended);
        assert_eq!(
            lines,
            [
                line("one", true),
                line("two", true),
                line("three", true),
                line("four", false)
            ]
        );
        assert!(pasted.is_empty());

        // More pasted goes on with a line not ended.
        pasted.add("a");
        pasted.add("b\n\nc\n");
        assert_eq!(pasted.next(), Some(line("ab", true)));
        assert_eq!(pasted.next(), Some(line("", true)));
        assert_eq!(pasted.next(), Some(line("c", true)));
        assert_eq!(pasted.next(), None);

        pasted.add("x\ny");
        pasted.clear();
        assert_eq!(pasted.next(), None);
    }
}
