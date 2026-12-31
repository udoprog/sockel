//! Chords: a key and its modifiers, read from text, matched against a press
//! and drawn as keycaps.

use std::sync::OnceLock;

use web_sys::KeyboardEvent;

use crate::l10n::{Id, id};

/// A key and the modifiers held with it, as `KeyboardEvent.key` names the
/// key.
///
/// [`Chord::parse`] reads it from text: `"?"`, `"n"`, `"S"` (Shift and s),
/// `"Mod+Enter"` (Ctrl, or Cmd on Apple platforms), `"Ctrl+Shift+k"`,
/// `"Escape"`, `"ArrowDown"`, `"Space"`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Chord {
    /// The key, a letter in lower case.
    pub key: String,
    /// Ctrl, or Cmd on Apple platforms: the platform's command key.
    pub primary: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

/// The key's name in a chord's text, as `KeyboardEvent.key` has it.
fn key_name(word: &str) -> String {
    match word.to_ascii_lowercase().as_str() {
        "esc" | "escape" => "Escape".into(),
        "space" | "spacebar" => " ".into(),
        "enter" | "return" => "Enter".into(),
        "tab" => "Tab".into(),
        "up" | "arrowup" => "ArrowUp".into(),
        "down" | "arrowdown" => "ArrowDown".into(),
        "left" | "arrowleft" => "ArrowLeft".into(),
        "right" | "arrowright" => "ArrowRight".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "pageup" => "PageUp".into(),
        "pagedown" => "PageDown".into(),
        "backspace" => "Backspace".into(),
        "del" | "delete" => "Delete".into(),
        _ => word.into(),
    }
}

impl Chord {
    /// A press of `key` (as `KeyboardEvent.key` names it, a letter in lower
    /// case) with no modifiers.
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn primary(mut self, primary: bool) -> Self {
        self.primary = primary;
        self
    }

    #[must_use]
    pub fn ctrl(mut self, ctrl: bool) -> Self {
        self.ctrl = ctrl;
        self
    }

    #[must_use]
    pub fn alt(mut self, alt: bool) -> Self {
        self.alt = alt;
        self
    }

    #[must_use]
    pub fn shift(mut self, shift: bool) -> Self {
        self.shift = shift;
        self
    }

    #[must_use]
    pub fn meta(mut self, meta: bool) -> Self {
        self.meta = meta;
        self
    }

    /// Reads a chord from text: modifiers and the key joined by `+`
    /// (`"Ctrl++"` is Ctrl and plus). A capital letter alone is Shift and
    /// that letter.
    pub fn parse(text: &str) -> Self {
        let mut chord = Chord::default();
        let (mods, key) = match text.strip_suffix("++") {
            Some(mods) => (mods, "+"),
            None => match text.rsplit_once('+') {
                Some((mods, key)) if !key.is_empty() => (mods, key),
                _ => ("", text),
            },
        };
        for part in mods.split('+').filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "mod" | "primary" => chord.primary = true,
                "ctrl" | "control" => chord.ctrl = true,
                "alt" | "option" | "opt" => chord.alt = true,
                "shift" => chord.shift = true,
                "meta" | "cmd" | "command" | "super" => chord.meta = true,
                _ => {}
            }
        }
        let mut chars = key.chars();
        chord.key = match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_alphabetic() => {
                if c.is_uppercase() {
                    chord.shift = true;
                }
                c.to_lowercase().collect()
            }
            (Some(_), None) => key.into(),
            _ => key_name(key),
        };
        chord
    }

    /// Whether the key is one printable character other than a letter
    /// (`?`, `!`, `/`, `1`), which Shift may be needed to type.
    fn symbol(&self) -> bool {
        let mut chars = self.key.chars();
        matches!((chars.next(), chars.next()), (Some(c), None) if !c.is_alphabetic() && c != ' ')
    }

    /// Whether a press of `key` with these modifiers is this chord; `apple`
    /// takes the primary modifier for Cmd rather than Ctrl. Shift is not
    /// asked of a symbol unless the chord names it.
    pub fn matches_parts(
        &self,
        key: &str,
        ctrl: bool,
        alt: bool,
        shift: bool,
        meta: bool,
        apple: bool,
    ) -> bool {
        let want_ctrl = self.ctrl || (self.primary && !apple);
        let want_meta = self.meta || (self.primary && apple);
        let mut chars = key.chars();
        let pressed: String = match (chars.next(), chars.next()) {
            (Some(c), None) => c.to_lowercase().collect(),
            _ => key.into(),
        };
        ctrl == want_ctrl
            && meta == want_meta
            && alt == self.alt
            && (shift == self.shift || (self.symbol() && !self.shift))
            && pressed == self.key
    }

    /// Whether `e` is this chord, on this platform.
    pub fn matches(&self, e: &KeyboardEvent) -> bool {
        self.matches_parts(
            &e.key(),
            e.ctrl_key(),
            e.alt_key(),
            e.shift_key(),
            e.meta_key(),
            is_apple(),
        )
    }

    /// The chord as text [`Chord::parse`] reads back the same: `"mod+enter"`.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for (on, name) in [
            (self.primary, "mod+"),
            (self.ctrl, "ctrl+"),
            (self.alt, "alt+"),
            (self.shift, "shift+"),
            (self.meta, "meta+"),
        ] {
            if on {
                text.push_str(name);
            }
        }
        text.push_str(match self.key.as_str() {
            " " => "space",
            "+" if !text.is_empty() => "+",
            key => key,
        });
        text
    }

    /// The chord as `aria-keyshortcuts` names it: `"Control+Shift+K"`.
    pub fn aria(&self, apple: bool) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl || (self.primary && !apple) {
            parts.push("Control".into());
        }
        if self.alt {
            parts.push("Alt".into());
        }
        if self.shift {
            parts.push("Shift".into());
        }
        if self.meta || (self.primary && apple) {
            parts.push("Meta".into());
        }
        parts.push(match self.key.as_str() {
            " " => "Space".into(),
            key if key.chars().count() == 1 => key.to_uppercase(),
            key => key.into(),
        });
        parts.join("+")
    }

    /// The keycaps the chord is drawn as, in order: Apple's symbols there,
    /// the catalog's words elsewhere. A capital letter stands for Shift
    /// with it when nothing else is held.
    pub(crate) fn caps(&self, text: impl Fn(Id) -> String, apple: bool) -> Vec<String> {
        let letter = self.key.chars().count() == 1 && self.key.chars().all(char::is_alphabetic);
        let lone_shift = letter && !self.ctrl && !self.alt && !self.meta && !self.primary;
        let mut caps = Vec::new();
        if apple {
            if self.ctrl {
                caps.push("⌃".to_owned());
            }
            if self.alt {
                caps.push("⌥".to_owned());
            }
            if self.shift && !lone_shift {
                caps.push("⇧".to_owned());
            }
            if self.meta || self.primary {
                caps.push("⌘".to_owned());
            }
        } else {
            if self.ctrl || self.primary {
                caps.push(text(id!("sockel-key-ctrl")));
            }
            if self.alt {
                caps.push(text(id!("sockel-key-alt")));
            }
            if self.shift && !lone_shift {
                caps.push(text(id!("sockel-key-shift")));
            }
            if self.meta {
                caps.push(text(id!("sockel-key-meta")));
            }
        }
        caps.push(match self.key.as_str() {
            "ArrowUp" => "↑".to_owned(),
            "ArrowDown" => "↓".to_owned(),
            "ArrowLeft" => "←".to_owned(),
            "ArrowRight" => "→".to_owned(),
            " " => text(id!("sockel-key-space")),
            "Enter" => text(id!("sockel-key-enter")),
            "Escape" => text(id!("sockel-key-escape")),
            "Tab" => text(id!("sockel-key-tab")),
            "Backspace" => text(id!("sockel-key-backspace")),
            "Delete" => text(id!("sockel-key-delete")),
            "Home" => text(id!("sockel-key-home")),
            "End" => text(id!("sockel-key-end")),
            "PageUp" => text(id!("sockel-key-page-up")),
            "PageDown" => text(id!("sockel-key-page-down")),
            key if letter && self.shift => key.to_uppercase(),
            key => key.to_owned(),
        });
        caps
    }
}

impl From<&str> for Chord {
    fn from(text: &str) -> Self {
        Chord::parse(text)
    }
}

/// Whether the page runs on an Apple platform, where the primary modifier
/// is Cmd and keys are drawn as symbols; read once.
pub fn is_apple() -> bool {
    static APPLE: OnceLock<bool> = OnceLock::new();
    if !cfg!(target_arch = "wasm32") {
        return false;
    }
    *APPLE.get_or_init(|| {
        let Some(navigator) = web_sys::window().map(|w| w.navigator()) else {
            return false;
        };
        let platform = navigator.platform().unwrap_or_default();
        let platform = if platform.is_empty() {
            navigator.user_agent().unwrap_or_default()
        } else {
            platform
        };
        let platform = platform.to_ascii_lowercase();
        ["mac", "iphone", "ipad", "ipod"]
            .iter()
            .any(|name| platform.contains(name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::l10n::{Args, Msg};

    #[cfg(feature = "l10n")]
    fn english(id: Id) -> Msg {
        id.en
    }

    #[cfg(not(feature = "l10n"))]
    fn english(id: Id) -> Msg {
        id
    }

    #[test]
    fn a_chord_reads_its_modifiers_and_key() {
        let c = Chord::parse("Mod+Enter");
        assert!(c.primary && !c.ctrl && c.key == "Enter");
        let c = Chord::parse("S");
        assert!(c.shift && c.key == "s");
        let c = Chord::parse("Ctrl++");
        assert!(c.ctrl && c.key == "+");
        assert_eq!(Chord::parse("+").key, "+");
        assert_eq!(Chord::parse("Esc").key, "Escape");
        assert_eq!(Chord::parse("Space").key, " ");
        assert_eq!(Chord::parse("?").key, "?");
    }

    #[test]
    fn a_built_chord_is_the_parsed_one() {
        assert_eq!(
            Chord::new("s").primary(true).shift(true),
            Chord::parse("Mod+Shift+s")
        );
        assert_eq!(
            Chord::new("k").ctrl(true).alt(true),
            Chord::parse("Ctrl+Alt+k")
        );
        assert_eq!(Chord::new("x").meta(true), Chord::parse("Cmd+x"));
    }

    #[test]
    fn a_press_matches_by_platform_and_shift() {
        let save = Chord::parse("Mod+Enter");
        assert!(save.matches_parts("Enter", true, false, false, false, false));
        assert!(!save.matches_parts("Enter", true, false, false, false, true));
        assert!(save.matches_parts("Enter", false, false, false, true, true));
        let help = Chord::parse("?");
        assert!(
            help.matches_parts("?", false, false, true, false, false),
            "Shift types ?"
        );
        let n = Chord::parse("n");
        assert!(n.matches_parts("n", false, false, false, false, false));
        assert!(
            !n.matches_parts("N", false, false, true, false, false),
            "S is not s"
        );
        let shut = Chord::parse("S");
        assert!(shut.matches_parts("S", false, false, true, false, false));
        assert!(!shut.matches_parts("s", false, false, false, false, false));
        assert!(
            !n.matches_parts("n", true, false, false, false, false),
            "Ctrl+n is not n"
        );
    }

    #[test]
    fn aria_names_the_chord_in_its_own_words() {
        assert_eq!(Chord::parse("Mod+Enter").aria(false), "Control+Enter");
        assert_eq!(Chord::parse("Mod+Enter").aria(true), "Meta+Enter");
        assert_eq!(Chord::parse("S").aria(false), "Shift+S");
        assert_eq!(Chord::parse("Space").aria(false), "Space");
        for text in [
            "Ctrl+Shift+k",
            "Mod+Enter",
            "S",
            "Space",
            "?",
            "Ctrl++",
            "+",
        ] {
            assert_eq!(
                Chord::parse(&Chord::parse(text).text()),
                Chord::parse(text),
                "{text}"
            );
        }
    }

    #[test]
    fn caps_are_symbols_on_apple_and_words_elsewhere() {
        let words = |id: Id| Msg::render(english(id), &Args::new());
        assert_eq!(
            Chord::parse("Mod+Enter").caps(words, false),
            ["Ctrl", "Enter"]
        );
        assert_eq!(
            Chord::parse("Mod+Shift+k").caps(words, true),
            ["⇧", "⌘", "K"]
        );
        assert_eq!(Chord::parse("S").caps(words, false), ["S"]);
        assert_eq!(Chord::parse("ArrowDown").caps(words, false), ["↓"]);
        assert_eq!(Chord::parse("Escape").caps(words, false), ["Esc"]);
    }
}
