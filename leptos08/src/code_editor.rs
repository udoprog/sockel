//! CodeEditor: a code editor that knows no language. An uncontrolled
//! textarea, so the browser keeps its undo, under an `aria-hidden` `<pre>`
//! repeating its text in highlighted spans, beside a gutter of line numbers
//! marking the lines with diagnostics (`style/_code-editor.scss`). The
//! highlighting, the diagnostics and the completions come in through props.
//! Offsets are UTF-8 byte offsets into the text; an offset past the end is
//! clamped to the end and one inside a character floors to its start, so
//! none panics. An app whose analyser counts characters converts with
//! [`char_to_byte`](crate::char_to_byte).
//!
//! Colours are the `--code-*` custom properties, see
//! [`CodeToken`](crate::CodeToken).
//!
//! With a `size` it is one line as tall as a [`TextInput`](crate::TextInput)
//! of that size, without the gutter, to sit in a row of inputs.

use leptos::attr::custom::custom_attribute;
use leptos::ev::{Event, KeyboardEvent, MouseEvent};
use leptos::html::{Div, Textarea};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::Element;

use crate::code::{CodeSpan, Diagnostic, Piece, Severity, pieces, token_class};
use crate::code_edit::{
    self, Completion, CompletionQuery, Completions, OfferKey, cursor, follow_caret, line_of,
    offer_key,
};
use crate::code_snippet::highlighted;
use crate::ids::next_id;
use crate::input::size_class;
use crate::l10n::{id, use_phrases};
use crate::local::after_render;
use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{
    Dismiss, ElementRef, InputSize, PopoverAlign, Side, class, listbox, listbox_option, option_id,
    use_field, use_overlays, use_popover,
};

/// A code editor's classes: `code-editor`, `invalid` while a diagnostic is
/// an error.
pub fn code_editor(invalid: bool) -> String {
    classes!(class::CODE_EDITOR, invalid.then_some(class::INVALID))
}

/// A one-line code editor's classes, as tall as an input of `size`:
/// `code-editor`, `compact`, the size's, `invalid` while a diagnostic is an
/// error.
pub fn code_editor_compact(size: InputSize, invalid: bool) -> String {
    classes!(
        class::CODE_EDITOR,
        class::COMPACT,
        size_class(size),
        invalid.then_some(class::INVALID)
    )
}

/// A code editor: the text in a monospace textarea, highlighted by
/// `spans`, with line numbers, `diagnostics` underlined and marked in the
/// gutter, Tab and Shift+Tab indenting and outdenting, Enter keeping the
/// line's indent, and a completion list at the cursor. Edits go through the
/// browser's editing commands, so they are undone as typing is. It grows
/// with the text and scrolls sideways, following the caret.
///
/// The textarea is uncontrolled: the browser keeps the text, and the
/// parent mirrors it from `on_input`. Ignoring an `on_input` does not revert
/// the textarea; to change its text, set a different `value`. Derive `spans`
/// and `diagnostics` from the text with a `Memo`, so they are worked out
/// once per edit.
///
/// ```
/// use leptos::prelude::*;
/// use sockel_leptos08::{CodeEditor, CodeSpan, Diagnostic};
///
/// fn highlight(text: &str) -> Vec<CodeSpan> {
///     // The app's highlighter.
/// #   let _ = text;
///     Vec::new()
/// }
///
/// fn check(text: &str) -> Vec<Diagnostic> {
///     // The app's checker.
/// #   let _ = text;
///     Vec::new()
/// }
///
/// #[component]
/// fn Expression() -> impl IntoView {
///     let text = RwSignal::new(String::new());
///     let spans = Memo::new(move |_| text.with(|text| highlight(text)));
///     let diagnostics = Memo::new(move |_| text.with(|text| check(text)));
///
///     view! {
///         <CodeEditor value=text on_input=move |value| text.set(value)
///             label="Expression" spans diagnostics />
///     }
/// }
/// ```
#[component]
pub fn CodeEditor(
    #[prop(into)] value: Signal<String>,
    /// Each edit, with the new text.
    #[prop(into)]
    on_input: Callback<String>,
    /// The highlighted spans of `value`, in order and not overlapping.
    #[prop(into, optional)]
    spans: Signal<Vec<CodeSpan>>,
    #[prop(into, optional)] diagnostics: Signal<Vec<Diagnostic>>,
    /// Asked for the completions as the text is typed and on Ctrl+Space;
    /// none, no list.
    #[prop(into, optional)]
    complete: Option<Callback<CompletionQuery, Option<Completions>>>,
    /// The lines it is tall at least; one with a `size`.
    #[prop(into, default = 4.into())]
    rows: Signal<u32>,
    /// One line, as tall as a [`TextInput`](crate::TextInput) of this size
    /// and with its padding, for a row of inputs: no gutter, and Enter and
    /// Tab are not edits (Enter is left to an ancestor's `on:keydown`, Tab
    /// moves on). Diagnostics and completions are as without. Text with a
    /// newline in it (pasted, or a `value`) still shows its first line only.
    #[prop(into, optional)]
    size: MaybeProp<InputSize>,
    #[prop(into, optional)] readonly: Signal<bool>,
    /// The accessible name, when there is no label for `id`.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// The completion list's name, else the catalog's.
    #[prop(into, optional)]
    completions_label: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    /// `field_describedby`, the ids of the field's hint and error.
    #[prop(into, optional)]
    describedby: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// Set to the textarea, for [`code_editor_insert`].
    #[prop(optional)]
    node_ref: NodeRef<Textarea>,
) -> impl IntoView {
    let phrases = use_phrases();
    let list_id = StoredValue::new(next_id("code-editor-list"));
    let list_id = move || list_id.try_get_value().unwrap_or_default();
    let notes_id = StoredValue::new(next_id("code-editor-notes"));
    let notes_id = move || notes_id.try_get_value().unwrap_or_default();
    let frame = NodeRef::<Div>::new();
    let (anchor, list) = (ElementRef::new(), ElementRef::new());
    let offers = RwSignal::new(None::<Completions>);
    let active = RwSignal::new(0_usize);
    let caret = RwSignal::new(0_usize);
    // Set while an accepted completion is inserted, so its `input` does not
    // offer completions again.
    let accepting = StoredValue::new(false);
    // The text the last `input` emitted, taken by the value effect: a
    // `value` equal to it is already in the textarea.
    let emitted = StoredValue::new(None::<String>);
    let overlays = use_overlays();
    let area = move || node_ref.try_get_untracked().flatten();

    let value = Memo::new(move |_| get(value));
    let compact = Memo::new(move |_| own(size).is_some());
    let open = Memo::new(move |_| offers.with(Option::is_some));
    let start = Memo::new(move |_| offers.with(|at| at.as_ref().map(|at| at.start)));

    let close = move || {
        if open.try_get_untracked().unwrap_or_default() {
            offers.try_set(None);
        }
    };
    let placed = use_popover(
        open,
        anchor,
        list,
        Side::Below,
        PopoverAlign::Start,
        move |_: Dismiss| close(),
    );
    let is_placed = Memo::new(move |_| get(placed).is_some());

    // The textarea is uncontrolled: only a value from outside is written
    // into it, which typing never needs. The text it just emitted is not
    // read back to compare.
    Effect::new(move |_| {
        let value = value.get();
        let Some(area) = node_ref.try_get().flatten() else {
            return;
        };
        let emitted = emitted.try_update_value(Option::take).flatten();
        if emitted.as_ref() != Some(&value) && area.value() != value {
            area.set_value(&value);
        }
    });
    Effect::new(move |_| {
        value.get();
        caret.get();
        after_render(move || {
            if let Some(frame) = frame.try_get_untracked().flatten() {
                follow_caret(&frame);
            }
        });
    });

    let track = move || {
        let at = area().map(|area| cursor(&area));
        if at.is_some() && at != caret.try_get_untracked() {
            caret.try_set(at.unwrap_or_default());
        }
    };
    let refresh = move |forced: bool| {
        let (Some(area), Some(complete)) = (area(), complete) else {
            return;
        };
        let query = CompletionQuery {
            cursor: cursor(&area),
            text: area.value(),
            forced,
        };
        let found = complete.try_run(query).flatten();
        active.try_set(0);
        offers.try_set(found.filter(|found| !found.items.is_empty()));
    };
    let accept = move |index: usize| {
        let item = offers.try_with_untracked(|at| at.as_ref()?.items.get(index).cloned());
        let (Some(area), Some(item)) = (area(), item.flatten()) else {
            return;
        };
        accepting.try_set_value(true);
        code_edit::accept(&area, &item);
        accepting.try_set_value(false);
        close();
    };

    let input = move |e: Event| {
        let text = event_target_value(&e);
        emitted.try_set_value(Some(text.clone()));
        on_input.try_run(text);
        track();
        if !accepting.try_get_value().unwrap_or_default() {
            refresh(false);
        }
    };
    let keydown = move |e: KeyboardEvent| {
        // An input method's own keys.
        if readonly.try_get_untracked().unwrap_or_default() || e.is_composing() {
            return;
        }
        let key = e.key();
        if e.ctrl_key() && key == " " {
            e.prevent_default();
            refresh(true);
            return;
        }
        let now = active.try_get_untracked().unwrap_or_default();
        let taken = offers
            .try_with_untracked(|at| offer_key(&key, now, at.as_ref()?.items.len()))
            .flatten();
        if let Some(taken) = taken {
            e.prevent_default();
            match taken {
                OfferKey::Move(to) => {
                    active.try_set(to);
                }
                OfferKey::Accept => accept(now),
                OfferKey::Close => close(),
            }
            return;
        }
        if compact.try_get_untracked().unwrap_or_default() {
            // One line: Enter is no newline, and goes on to the host; Tab
            // moves the focus as in any other input.
            if key == "Enter" {
                e.prevent_default();
            }
            return;
        }
        if area().is_some_and(|area| code_edit::keydown(&area, &e)) {
            e.prevent_default();
        }
    };
    // The textarea is as large as its text and never scrolls; the frame
    // does.
    let scrolled = move |e: Event| {
        if let Some(area) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) {
            area.set_scroll_top(0);
            area.set_scroll_left(0);
        }
    };

    let completions_label = phrases.label(completions_label, id!("sockel-code-editor-completions"));
    let option = move |(index, item): (usize, Completion)| {
        let is_active = Memo::new(move |_| active.get() == index);
        let hover = move |_: MouseEvent| {
            if is_active.try_get_untracked() == Some(false) {
                active.try_set(index);
            }
        };
        let detail = item.detail.map(|detail| {
            view! { <span class=class::LISTBOX_OPTION_DESCRIPTION>{detail}</span> }
        });
        view! {
            <div id=option_id(&list_id(), index) role="option"
                class=move || listbox_option(is_active.get())
                aria-selected=move || is_active.get().then_some("true")
                on:click=move |_| accept(index) on:mousemove={hover}>
                <span class=class::LISTBOX_OPTION_TEXT>
                    <span class=classes!(class::LISTBOX_OPTION_LABEL, class::CODE_EDITOR_OPTION)>
                        {item.label}
                    </span>
                    {detail}
                </span>
            </div>
        }
    };
    let options = move || {
        let items = offers.with(|at| at.as_ref().map(|at| at.items.clone()));
        let items = items.unwrap_or_default().into_iter().enumerate();
        items.map(option).collect_view()
    };
    let popup = move || {
        // A press in the list keeps the keyboard in the textarea.
        view! {
            <div node_ref=list id=list_id role="listbox" aria-label=move || get(completions_label)
                class=move || listbox(is_placed.get())
                style=move || get(placed).map(|placed| placed.style())
                on:mousedown=|e: MouseEvent| e.prevent_default()>
                {options}
            </div>
        }
    };
    let popup = move || open.get().then(|| overlays.portal(popup));

    let code = move || {
        let points = |source: &str, spans: &[CodeSpan], marks: &[(_, Severity)]| {
            pieces(source, spans, marks, &[Some(caret.get()), start.get()])
        };
        let piece = |source: &str, spans: &[CodeSpan], piece: Piece| match piece {
            Piece::Text { range, span, mark } => {
                let text = source.get(range).unwrap_or_default().to_owned();
                let text = highlighted(text, token_class(spans, span));
                let Some(severity) = mark else {
                    return text;
                };
                let class = classes!(class::CODE_EDITOR_MARK, severity.class());
                view! { <span class=class>{text}</span> }.into_any()
            }
            Piece::Point(0) => view! { <span class=class::CODE_EDITOR_CARET></span> }.into_any(),
            Piece::Point(_) => view! { <span node_ref=anchor></span> }.into_any(),
            Piece::EmptyMark(severity) => {
                let class = classes!(
                    class::CODE_EDITOR_MARK,
                    class::CODE_EDITOR_EMPTY_MARK,
                    severity.class()
                );
                view! { <span class=class></span> }.into_any()
            }
        };
        let source = value.get();
        let shown = spans.try_with(|spans| {
            let marks = diagnostics.try_with(|found| {
                let marks = found.iter().map(|d| (d.range.clone(), d.severity));
                marks.collect::<Vec<_>>()
            });
            let pieces = points(&source, spans, &marks.unwrap_or_default());
            pieces
                .into_iter()
                .map(|at| piece(&source, spans, at))
                .collect::<Vec<_>>()
        });
        shown.unwrap_or_default()
    };

    let lines = Memo::new(move |_| {
        let source = value.get();
        diagnostics
            .try_with(|found| code_edit::gutter(&source, found))
            .unwrap_or_default()
    });
    let line = |(line, (severity, notes)): (usize, (Option<Severity>, Option<String>))| {
        let number = line.saturating_add(1).to_string();
        match severity {
            Some(severity) => view! {
                <div class=classes!(class::CODE_EDITOR_LINE, severity.class()) title=notes>
                    <span class=class::CODE_EDITOR_MARKER></span>
                    {number}
                </div>
            }
            .into_any(),
            None => view! { <div class=class::CODE_EDITOR_LINE>{number}</div> }.into_any(),
        }
    };
    let gutter = move || {
        (!compact.get()).then(|| {
            let lines = move || lines.get().into_iter().enumerate().map(line).collect_view();
            view! { <div class=class::CODE_EDITOR_GUTTER aria-hidden="true">{lines}</div> }
        })
    };

    let has_notes = Memo::new(move |_| {
        diagnostics
            .try_with(|found| !found.is_empty())
            .unwrap_or_default()
    });
    let notes = move || {
        let source = value.get();
        let note = |d: &Diagnostic| {
            let line = line_of(&source, d.range.start).saturating_add(1);
            view! { <li>{format!("{line}: {}", d.message)}</li> }
        };
        diagnostics
            .try_with(|found| found.iter().map(note).collect_view())
            .unwrap_or_default()
    };
    let notes = move || {
        has_notes.get().then(|| {
            view! { <ul id=notes_id class=class::VISUALLY_HIDDEN>{notes}</ul> }
        })
    };

    let errors = Signal::derive(move || {
        let error = |d: &Diagnostic| d.severity == Severity::Error;
        diagnostics
            .try_with(|found| found.iter().any(error))
            .unwrap_or_default()
    });
    let control = use_field()
        .unwrap_or_default()
        .control(id, describedby, errors);
    let invalid = control.invalid;
    let describedby = move || {
        let ids = [own(control.describedby), has_notes.get().then(notes_id)];
        let ids = ids.into_iter().flatten().collect::<Vec<_>>();
        (!ids.is_empty()).then(|| ids.join(" "))
    };
    let classes = move || {
        let classes = match own(size) {
            Some(size) => code_editor_compact(size, get(invalid)),
            None => code_editor(get(invalid)),
        };
        classes!(classes, own(class))
    };
    let style = move || {
        let rows = if compact.get() { 1 } else { get(rows).max(1) };
        format!("--code-editor-rows: {rows};")
    };

    // The spare line keeps the textarea's text inside its box, so that it
    // never has anything to scroll; one line has no room for it, and no
    // line to add.
    view! {
        <div node_ref=frame class={classes} style={style}
            {..custom_attribute(ATTR, text(testid))}>
            {popup}
            {gutter}
            <pre class=class::CODE_EDITOR_CODE aria-hidden="true">
                {code}
                {move || (!compact.get()).then_some("\n ")}
            </pre>
            <textarea node_ref=node_ref class=class::CODE_EDITOR_INPUT
                id=text(control.id)
                aria-label=text(label)
                aria-describedby={describedby}
                aria-invalid=move || get(invalid).then_some("true")
                aria-autocomplete=complete.is_some().then_some("list")
                aria-controls=move || open.get().then(list_id)
                aria-activedescendant=move || {
                    open.get().then(|| option_id(&list_id(), active.get()))
                }
                readonly=is(readonly)
                rows="1" wrap="off" spellcheck="false" autocapitalize="off" autocomplete="off"
                on:input={input} on:keydown={keydown}
                on:keyup=move |_| track() on:click=move |_| track() on:select=move |_| track()
                on:blur=move |_| close() on:scroll={scrolled}></textarea>
            {notes}
        </div>
    }
}

/// Insert `text` into the [`CodeEditor`] whose `node_ref` is `node_ref`,
/// in place of its selection (at the cursor when nothing is selected),
/// leaving the cursor after it. It goes through the browser's editing
/// commands as typing does, so Ctrl+Z undoes it and `on_input` is called
/// with the new text. The editor takes the keyboard. `false`, and nothing
/// done, when the ref is not on a mounted editor or the editor is
/// `readonly`.
///
/// ```
/// use leptos::html::Textarea;
/// use leptos::prelude::*;
/// use sockel_leptos08::{CodeEditor, code_editor_insert};
///
/// #[component]
/// fn Expression() -> impl IntoView {
///     let text = RwSignal::new(String::new());
///     let editor = NodeRef::<Textarea>::new();
///     let insert = move |_| {
///         code_editor_insert(editor, "price");
///     };
///
///     view! {
///         <CodeEditor value=text on_input=move |value| text.set(value)
///             label="Expression" node_ref=editor />
///         <button on:click=insert>"price"</button>
///     }
/// }
/// ```
pub fn code_editor_insert(node_ref: NodeRef<Textarea>, text: &str) -> bool {
    node_ref
        .try_get_untracked()
        .flatten()
        .is_some_and(|area| code_edit::insert(&area, text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_classes() {
        assert_eq!(code_editor(false), class::CODE_EDITOR);
        assert_eq!(
            code_editor(true),
            [class::CODE_EDITOR, class::INVALID].join(" ")
        );
        assert_eq!(
            code_editor_compact(InputSize::Small, true),
            [
                class::CODE_EDITOR,
                class::COMPACT,
                class::SMALL,
                class::INVALID
            ]
            .join(" ")
        );
    }

    #[test]
    fn inserting_without_an_editor_does_nothing() {
        Owner::new().with(|| assert!(!code_editor_insert(NodeRef::new(), "x")));
    }
}
