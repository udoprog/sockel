//! A code editor's text: its completions, gutter and edits, and the textarea
//! they are made in. Offsets are UTF-8 byte offsets into the text; an offset
//! past the end is clamped to the end and one inside a character floors to
//! its start, so none panics.

use std::ops::Range;

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlDocument, HtmlTextAreaElement, KeyboardEvent};

use crate::code::{Diagnostic, Severity, floor};
use crate::{Str, class};

/// One completion: what the list shows, and the whole text and the
/// selection accepting it leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Completion {
    pub label: Str,
    pub detail: Option<Str>,
    pub text: String,
    /// The selection after accepting, as UTF-8 byte offsets into `text`;
    /// past the end clamps, off a char boundary floors.
    pub select: Range<usize>,
}

impl Completion {
    /// A completion listed as `label` that leaves `text`, with `select`
    /// selected in it.
    #[must_use]
    pub fn new(label: impl Into<Str>, text: impl Into<String>, select: Range<usize>) -> Self {
        Self {
            label: label.into(),
            detail: None,
            text: text.into(),
            select,
        }
    }

    /// Muted after the label.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<Str>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// The completions at the cursor, the list anchored at `start`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Completions {
    /// A UTF-8 byte offset into the text; past the end clamps, off a char
    /// boundary floors.
    pub start: usize,
    pub items: Vec<Completion>,
}

impl Completions {
    #[must_use]
    pub fn new(start: usize, items: Vec<Completion>) -> Self {
        Self { start, items }
    }
}

/// What completions are asked for: the text, the cursor, and whether they
/// were asked for (Ctrl+Space) rather than offered while typing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CompletionQuery {
    pub text: String,
    /// The cursor as a UTF-8 byte offset into `text`, always on a char
    /// boundary.
    pub cursor: usize,
    pub forced: bool,
}

impl CompletionQuery {
    /// A query for `text` with the cursor at `cursor`, a UTF-8 byte offset
    /// into it; `forced` when asked for rather than offered while typing.
    /// For testing a completion function.
    pub fn new(text: impl Into<String>, cursor: usize, forced: bool) -> Self {
        Self {
            text: text.into(),
            cursor,
            forced,
        }
    }
}

/// Each line's worst severity and its messages, one per line of `source`.
pub(crate) fn gutter(
    source: &str,
    diagnostics: &[Diagnostic],
) -> Vec<(Option<Severity>, Option<String>)> {
    let mut lines = vec![(None, None::<String>); source.split('\n').count()];

    for d in diagnostics {
        let Some((severity, notes)) = lines.get_mut(line_of(source, d.range.start)) else {
            continue;
        };

        *severity = (*severity).max(Some(d.severity));

        match notes {
            Some(notes) => {
                notes.push('\n');
                notes.push_str(&d.message);
            }
            None => *notes = Some(d.message.to_string()),
        }
    }

    lines
}

/// The line, from zero, byte `at` is on.
pub(crate) fn line_of(text: &str, at: usize) -> usize {
    text.get(..floor(text, at.min(text.len())))
        .unwrap_or_default()
        .matches('\n')
        .count()
}

/// The byte offset of `utf16` units into `text`, as the DOM counts.
fn byte_offset(text: &str, utf16: u32) -> usize {
    let mut count = 0u32;

    for (index, c) in text.char_indices() {
        if count >= utf16 {
            return index;
        }

        count = count.saturating_add(u32::try_from(c.len_utf16()).unwrap_or(2));
    }

    text.len()
}

/// The UTF-16 units of `text` up to byte `at`.
fn utf16_at(text: &str, at: usize) -> u32 {
    let units = text
        .get(..floor(text, at.min(text.len())))
        .unwrap_or_default()
        .encode_utf16()
        .count();
    u32::try_from(units).unwrap_or(u32::MAX)
}

pub(crate) fn cursor(area: &HtmlTextAreaElement) -> usize {
    let at = area.selection_start().ok().flatten().unwrap_or(0);
    byte_offset(&area.value(), at)
}

/// The part of `old` to replace, and the text to put there, to make `new`.
fn difference<'a>(old: &str, new: &'a str) -> (Range<usize>, &'a str) {
    let prefix = old
        .char_indices()
        .zip(new.chars())
        .find(|&((_, a), b)| a != b)
        .map_or(old.len().min(new.len()), |((i, _), _)| i);

    let suffix = old
        .get(prefix..)
        .unwrap_or_default()
        .chars()
        .rev()
        .zip(new.get(prefix..).unwrap_or_default().chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();

    let old_end = old.len().saturating_sub(suffix).max(prefix);
    let new_end = new.len().saturating_sub(suffix).max(prefix);
    (
        prefix..old_end,
        new.get(prefix..new_end).unwrap_or_default(),
    )
}

/// An edit: `replace` (bytes of the text before) becomes `text`, and then
/// `select` (bytes of the text after) is selected.
#[derive(Debug, PartialEq, Eq)]
struct Edit {
    replace: Range<usize>,
    text: String,
    select: Range<usize>,
}

/// The edit for Tab (`shift`: Shift+Tab) on the selection `start..end` of
/// `value`: a tab at the cursor, or the selected lines indented or
/// outdented. `None` when nothing changes.
fn indent(value: &str, start: usize, end: usize, shift: bool) -> Option<Edit> {
    let selected = value.get(start..end)?;
    let multiline = selected.contains('\n');

    if !shift && !multiline {
        let at = start.saturating_add(1);
        return Some(Edit {
            replace: start..end,
            text: "\t".to_owned(),
            select: at..at,
        });
    }

    let line_start = value
        .get(..start)?
        .rfind('\n')
        .map_or(0, |i| i.saturating_add(1));

    let block_end = if end > start && value.get(..end)?.ends_with('\n') {
        end.saturating_sub(1)
    } else {
        value
            .get(end..)?
            .find('\n')
            .map_or(value.len(), |i| end.saturating_add(i))
    };

    let block = value.get(line_start..block_end)?;
    let mut removed = 0usize;

    let lines = block
        .split('\n')
        .enumerate()
        .map(|(n, line)| {
            if !shift {
                return format!("\t{line}");
            }

            let strip = if line.starts_with('\t') {
                1
            } else {
                line.len()
                    .saturating_sub(line.trim_start_matches(' ').len())
                    .min(4)
            };

            if n == 0 {
                removed = strip;
            }

            line.get(strip..).unwrap_or(line).to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n");

    if lines == block {
        return None;
    }

    let select = if multiline {
        line_start..line_start.saturating_add(lines.len())
    } else {
        let at = start.saturating_sub(removed).max(line_start);
        at..at
    };

    Some(Edit {
        replace: line_start..block_end,
        text: lines,
        select,
    })
}

/// The edit for Enter at the selection `start..end`: a new line keeping
/// the indent of the one the cursor is on.
fn newline(value: &str, start: usize, end: usize) -> Option<Edit> {
    let line_start = value
        .get(..start)?
        .rfind('\n')
        .map_or(0, |i| i.saturating_add(1));
    let line = value.get(line_start..start)?;
    let indent = line
        .get(
            ..line
                .len()
                .saturating_sub(line.trim_start_matches([' ', '\t']).len()),
        )
        .unwrap_or_default();
    let text = format!("\n{indent}");
    let at = start.saturating_add(text.len());

    Some(Edit {
        replace: start..end,
        text,
        select: at..at,
    })
}

/// Handle the keys which edit beyond inserting a character. Whether the
/// browser's own action is to be prevented.
pub(crate) fn keydown(area: &HtmlTextAreaElement, event: &KeyboardEvent) -> bool {
    if event.is_composing() || event.ctrl_key() || event.meta_key() || event.alt_key() {
        return false;
    }

    let value = area.value();
    let s16 = area.selection_start().ok().flatten().unwrap_or(0);
    let e16 = area.selection_end().ok().flatten().unwrap_or(s16);
    let (start, end) = (byte_offset(&value, s16), byte_offset(&value, e16));

    let edit = match event.key().as_str() {
        "Tab" => {
            let Some(edit) = indent(&value, start, end, event.shift_key()) else {
                return true;
            };
            edit
        }
        "Enter" if !event.shift_key() => match newline(&value, start, end) {
            Some(edit) => edit,
            None => return false,
        },
        _ => return false,
    };

    apply(area, &value, &edit);
    true
}

/// What a key does to an open list of completions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OfferKey {
    /// Moves to the completion at this index.
    Move(usize),
    Accept,
    Close,
}

/// What `key` does to a list of `count` completions, `active` the one
/// under the keyboard; `None` leaves the key to the editor.
pub(crate) fn offer_key(key: &str, active: usize, count: usize) -> Option<OfferKey> {
    match key {
        "ArrowDown" => Some(OfferKey::Move(
            active.saturating_add(1).checked_rem(count).unwrap_or(0),
        )),
        "ArrowUp" => Some(OfferKey::Move(
            active.checked_sub(1).unwrap_or(count.saturating_sub(1)),
        )),
        "Enter" | "Tab" => Some(OfferKey::Accept),
        "Escape" => Some(OfferKey::Close),
        _ => None,
    }
}

/// Makes the text of `area` that of `item`, selecting what it says, and
/// gives the editor the keyboard.
pub(crate) fn accept(area: &HtmlTextAreaElement, item: &Completion) {
    let value = area.value();
    let (replace, text) = difference(&value, &item.text);
    let edit = Edit {
        replace,
        text: text.to_owned(),
        select: item.select.clone(),
    };
    apply(area, &value, &edit);
    let _ = area.focus();
}

/// Puts `text` in place of the selection, the cursor after it. `false`, and
/// nothing done, for an `area` that is not mounted or is `readonly`.
pub(crate) fn insert(area: &HtmlTextAreaElement, text: &str) -> bool {
    if !area.is_connected() || area.read_only() {
        return false;
    }

    let _ = area.focus();
    let value = area.value();
    let s16 = area.selection_start().ok().flatten().unwrap_or(0);
    let e16 = area.selection_end().ok().flatten().unwrap_or(s16);
    let (start, end) = (byte_offset(&value, s16), byte_offset(&value, e16));
    let (start, end) = (start.min(end), start.max(end));
    let after = start.saturating_add(text.len());

    let edit = Edit {
        replace: start..end,
        text: text.to_owned(),
        select: after..after,
    };

    apply(area, &value, &edit);
    true
}

/// Make `edit` through the browser's editing commands, so that it lands on
/// its undo stack and fires `input` as typing does.
fn apply(area: &HtmlTextAreaElement, value: &str, edit: &Edit) {
    let from = utf16_at(value, edit.replace.start);
    let to = utf16_at(value, edit.replace.end);
    let _ = area.set_selection_range(from, to);

    let document = area
        .owner_document()
        .and_then(|d| d.dyn_into::<HtmlDocument>().ok());

    let done = match document {
        Some(document) if edit.text.is_empty() => {
            from == to || document.exec_command("delete").unwrap_or(false)
        }
        Some(document) => document
            .exec_command_with_show_ui_and_value("insertText", false, &edit.text)
            .unwrap_or(false),
        None => false,
    };

    if !done {
        let _ = area.set_range_text(&edit.text);

        if let Ok(event) = web_sys::InputEvent::new("input") {
            let _ = area.dispatch_event(&event);
        }
    }

    let after = area.value();
    let _ = area.set_selection_range(
        utf16_at(&after, edit.select.start),
        utf16_at(&after, edit.select.end),
    );
}

/// Scroll the frame so that the caret can be seen: the textarea is as
/// large as its text and never scrolls itself, so the browser does not do
/// this on its own.
pub(crate) fn follow_caret(frame: &Element) {
    let Ok(Some(caret)) = frame.query_selector(&format!(".{}", class::CODE_EDITOR_CARET)) else {
        return;
    };

    let gutter = frame
        .query_selector(&format!(".{}", class::CODE_EDITOR_GUTTER))
        .ok()
        .flatten()
        .map_or(0.0, |g| g.get_bounding_client_rect().width());

    let view = frame.get_bounding_client_rect();
    let at = caret.get_bounding_client_rect();
    let margin = at.height().max(16.0) * 2.0;

    let left = view.left() + gutter + margin;
    let right = view.right() - margin;

    let by = if at.left() < left {
        at.left() - left
    } else if at.left() > right {
        at.left() - right
    } else {
        return;
    };

    frame.set_scroll_left(frame.scroll_left().saturating_add(by.round() as i32));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_round_trips() {
        let text = "a😀é\nb";
        assert_eq!(utf16_at(text, 1), 1);
        assert_eq!(utf16_at(text, 5), 3);
        assert_eq!(utf16_at(text, 7), 4);
        assert_eq!(byte_offset(text, 3), 5);
        assert_eq!(byte_offset(text, 4), 7);
        assert_eq!(byte_offset(text, 99), text.len());
    }

    #[test]
    fn lines() {
        assert_eq!(line_of("a\nb\nc", 0), 0);
        assert_eq!(line_of("a\nb\nc", 2), 1);
        assert_eq!(line_of("a\nb\nc", 99), 2);
    }

    #[test]
    fn the_gutter_takes_each_lines_worst() {
        let diagnostics = [
            Diagnostic::new(0..1, Severity::Warning, "w"),
            Diagnostic::new(2..3, Severity::Info, "i"),
            Diagnostic::new(2..2, Severity::Error, "e"),
        ];
        assert_eq!(
            gutter("a\nb\nc", &diagnostics),
            [
                (Some(Severity::Warning), Some("w".to_owned())),
                (Some(Severity::Error), Some("i\ne".to_owned())),
                (None, None),
            ]
        );
    }

    #[test]
    fn differences() {
        assert_eq!(difference("a + wi", "a + wits"), (6..6, "ts"));
        assert_eq!(difference("a.le + 1", "a.len() + 1"), (4..4, "n()"));
        assert_eq!(difference("x.[", "x[\"a b\"]"), (1..3, "[\"a b\"]"));
        assert_eq!(difference("same", "same"), (4..4, ""));
    }

    #[test]
    fn tab_inserts_a_tab() {
        assert_eq!(
            indent("ab", 1, 1, false),
            Some(Edit {
                replace: 1..1,
                text: "\t".into(),
                select: 2..2
            })
        );
    }

    #[test]
    fn tab_indents_selected_lines() {
        assert_eq!(
            indent("a\nb\nc", 0, 3, false),
            Some(Edit {
                replace: 0..3,
                text: "\ta\n\tb".into(),
                select: 0..5
            })
        );
    }

    #[test]
    fn shift_tab_outdents() {
        assert_eq!(
            indent("x\n    ab", 7, 7, true),
            Some(Edit {
                replace: 2..8,
                text: "ab".into(),
                select: 3..3
            })
        );
        assert_eq!(
            indent("\ta\n\tb", 0, 5, true),
            Some(Edit {
                replace: 0..5,
                text: "a\nb".into(),
                select: 0..3
            })
        );
        assert_eq!(indent("ab", 1, 1, true), None);
        assert_eq!(indent("ab", 3, 1, false), None);
    }

    #[test]
    fn enter_keeps_the_indent() {
        assert_eq!(
            newline("  a", 3, 3),
            Some(Edit {
                replace: 3..3,
                text: "\n  ".into(),
                select: 6..6
            })
        );
        assert_eq!(newline("é", 1, 1), None);
    }

    #[test]
    fn keys_of_an_open_list() {
        assert_eq!(offer_key("ArrowDown", 0, 2), Some(OfferKey::Move(1)));
        assert_eq!(offer_key("ArrowDown", 1, 2), Some(OfferKey::Move(0)));
        assert_eq!(offer_key("ArrowUp", 0, 2), Some(OfferKey::Move(1)));
        assert_eq!(offer_key("ArrowUp", 0, 0), Some(OfferKey::Move(0)));
        assert_eq!(offer_key("Tab", 0, 2), Some(OfferKey::Accept));
        assert_eq!(offer_key("Escape", 0, 2), Some(OfferKey::Close));
        assert_eq!(offer_key("a", 0, 2), None);
    }
}
