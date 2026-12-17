//! The line typed at a terminal's prompt, and the keys that edit it.

use unicode_width::UnicodeWidthChar;

/// What a key does at the prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Edit(Edit),
    /// Enter: the line is done.
    Submit,
    /// Ctrl+C: the line is dropped, or the app's work stopped while it is busy.
    Cancel,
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
    /// Ctrl+W: the word before the caret, and the spaces after it.
    KillWord,
}

/// The modifiers held with a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

/// What the key a keyboard event names (`key`, and `code` for the letter of a
/// layout that has none) does, if anything. Typed characters come as input,
/// not as keys.
pub(crate) fn key(key: &str, code: &str, mods: Mods) -> Option<Key> {
    let Mods { ctrl, alt, meta } = mods;
    if alt || meta {
        return None;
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
        for c in self.prompt.chars().chain(chars) {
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
        assert_eq!(key("Tab", "Tab", none), None);
        assert_eq!(key("ArrowUp", "ArrowUp", none), None);
        assert_eq!(key("x", "KeyX", ctrl), None);
        assert_eq!(key("Control", "ControlLeft", ctrl), None);
        let alt = Mods { alt: true, ..none };
        let meta = Mods { meta: true, ..none };
        assert_eq!(key("Enter", "Enter", alt), None);
        assert_eq!(key("c", "KeyC", meta), None);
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
}
