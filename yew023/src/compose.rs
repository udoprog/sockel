//! What a composer sends, and what it keeps until then.

use std::cell::RefCell;
use std::collections::HashMap;

use wasm_bindgen::JsCast;
use web_sys::{File, HtmlElement, HtmlTextAreaElement};

use crate::Str;

thread_local! {
    static DRAFTS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// The draft kept for `key`, if any: what a [`Composer`](crate::Composer) with that
/// `draft_key` held when it was last left.
pub fn composer_draft(key: &str) -> Option<String> {
    DRAFTS.with_borrow(|d| d.get(key).cloned())
}

/// Sets (or with an empty text, drops) the draft kept for `key`: an app
/// restoring drafts it saved itself, or clearing one.
pub fn set_composer_draft(key: &str, text: &str) {
    DRAFTS.with_borrow_mut(|d| {
        if text.is_empty() {
            d.remove(key);
        } else {
            d.insert(key.to_owned(), text.to_owned());
        }
    });
}

/// What Enter does in a composer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum ComposeKey {
    Send,
    /// A newline (Shift or Alt+Enter, or Enter when it does not send).
    Newline,
    /// Any other key, left to the field.
    Type,
}

/// What a press of `key` does: with `enter_sends`, Enter sends and Shift
/// or Alt+Enter is a newline (terminals and keyboards differ, so both);
/// without it Enter is a newline and Ctrl or Cmd+Enter sends. A press
/// while composing is the input method's.
pub(crate) fn compose_key(
    key: &str,
    enter_sends: bool,
    shift: bool,
    alt: bool,
    mod_held: bool,
    composing: bool,
) -> ComposeKey {
    match key {
        "Enter" if composing => ComposeKey::Type,
        "Enter" if mod_held => ComposeKey::Send,
        "Enter" if enter_sends && !shift && !alt => ComposeKey::Send,
        "Enter" => ComposeKey::Newline,
        _ => ComposeKey::Type,
    }
}

/// The chord that sends, as [`Chord::parse`](crate::Chord::parse) reads it:
/// `Enter` with `enter_sends`, else `Mod+Enter`.
pub fn send_chord(enter_sends: bool) -> &'static str {
    if enter_sends { "Enter" } else { "Mod+Enter" }
}

/// What a composer sends: its text, trimmed of its ends' blank lines, and
/// the files attached.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ComposerMessage {
    pub text: String,
    pub files: Vec<File>,
}

/// The text a composer sends: `text` without blank lines at its ends.
pub fn composed(text: &str) -> String {
    text.trim_matches(|c: char| c == '\n' || c == '\r')
        .trim_end()
        .to_owned()
}

/// The files attached, by `draft_key`: another conversation has its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Attached(Vec<(Option<Str>, Vec<File>)>);

pub(crate) enum Attach {
    Add(Option<Str>, Vec<File>),
    Remove(Option<Str>, usize),
    Clear(Option<Str>),
}

impl Attached {
    pub(crate) fn of(&self, key: &Option<Str>) -> &[File] {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map_or(&[], |(_, files)| files.as_slice())
    }

    pub(crate) fn change(&mut self, action: Attach) {
        match action {
            Attach::Add(key, files) => match self.0.iter_mut().find(|(k, _)| *k == key) {
                Some((_, all)) => all.extend(files),
                None => self.0.push((key, files)),
            },
            Attach::Remove(key, at) => {
                if let Some((_, all)) = self.0.iter_mut().find(|(k, _)| *k == key)
                    && at < all.len()
                {
                    all.remove(at);
                }
            }
            Attach::Clear(key) => self.0.retain(|(k, _)| *k != key),
        }
    }
}

/// Fits a textarea's height to its text, up to the CSS `max-height`
/// (`--composer-max-height`), past which it scrolls.
///
/// Measuring takes the field down to one line. Its parent is held at its
/// height meanwhile: were it to shrink, a scroller sharing the column would
/// grow, and one at its end be moved up for good.
pub(crate) fn fit(area: &HtmlTextAreaElement) {
    let style = area.style();
    let around = area.parent_element().and_then(|parent| {
        let height = web_sys::window()?
            .get_computed_style(&parent)
            .ok()??
            .get_property_value("height")
            .ok()?;
        let style = parent.dyn_into::<HtmlElement>().ok()?.style();
        let before = style.get_property_value("min-height").unwrap_or_default();
        _ = style.set_property("min-height", &height);
        Some((style, before))
    });
    _ = style.set_property("height", "auto");
    _ = style.set_property(
        "height",
        &format!("{}px", area.scroll_height().saturating_add(2)),
    );
    if let Some((style, before)) = around {
        _ = style.set_property("min-height", &before);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_sends_unless_shifted_or_composing() {
        assert_eq!(
            compose_key("Enter", true, false, false, false, false),
            ComposeKey::Send
        );
        assert_eq!(
            compose_key("Enter", true, true, false, false, false),
            ComposeKey::Newline
        );
        assert_eq!(
            compose_key("Enter", true, false, true, false, false),
            ComposeKey::Newline
        );
        assert_eq!(
            compose_key("Enter", true, false, false, false, true),
            ComposeKey::Type
        );
        assert_eq!(
            compose_key("Enter", false, false, false, false, false),
            ComposeKey::Newline
        );
        assert_eq!(
            compose_key("Enter", false, false, false, true, false),
            ComposeKey::Send
        );
        assert_eq!(
            compose_key("a", true, false, false, false, false),
            ComposeKey::Type
        );
    }

    #[test]
    fn a_draft_is_kept_per_key_and_an_empty_one_dropped() {
        set_composer_draft("a", "hello");
        set_composer_draft("b", "other");
        assert_eq!(composer_draft("a").as_deref(), Some("hello"));
        set_composer_draft("a", "");
        assert_eq!(composer_draft("a"), None);
        assert_eq!(composer_draft("b").as_deref(), Some("other"));
    }

    #[test]
    fn blank_ends_are_not_sent() {
        assert_eq!(composed("\n\nhi\nthere\n\n"), "hi\nthere");
        assert_eq!(composed("  \n"), "");
    }
}
