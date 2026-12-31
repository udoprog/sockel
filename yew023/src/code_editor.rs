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

use crate::testid::with_testid;
use crate::use_field;
use std::rc::Rc;

use crate::l10n::id;
use crate::l10n::use_translator;
use web_sys::{Element, HtmlTextAreaElement};
use yew::prelude::*;

use crate::code::{CodeSpan, Diagnostic, Piece, Severity, pieces, token_class};
use crate::code_edit::{
    CompletionQuery, Completions, OfferKey, accept, cursor, follow_caret, gutter, insert, keydown,
    line_of, offer_key,
};
use crate::ids::next_id;
use crate::input::size_class;
use crate::l10n::label;
use crate::{
    Dismiss, InputSize, PopoverAlign, Side, class, listbox, listbox_option, option_id,
    use_overlays, use_popover,
};

/// A code editor's classes: `code-editor`, `invalid` while a diagnostic is
/// an error.
pub fn code_editor(invalid: bool) -> Classes {
    classes!(class::CODE_EDITOR, invalid.then_some(class::INVALID))
}

/// A one-line code editor's classes, as tall as an input of `size`:
/// `code-editor`, `compact`, the size's, `invalid` while a diagnostic is an
/// error.
pub fn code_editor_compact(size: InputSize, invalid: bool) -> Classes {
    classes!(
        class::CODE_EDITOR,
        class::COMPACT,
        size_class(size),
        invalid.then_some(class::INVALID)
    )
}

#[derive(Properties, PartialEq)]
pub struct CodeEditorProps {
    pub value: AttrValue,
    /// Each edit, with the new text.
    pub on_input: Callback<String>,
    /// The highlighted spans of `value`, in order and not overlapping.
    #[prop_or_default]
    pub spans: Rc<[CodeSpan]>,
    #[prop_or_default]
    pub diagnostics: Rc<[Diagnostic]>,
    /// Asked for the completions as the text is typed and on Ctrl+Space;
    /// none, no list.
    #[prop_or_default]
    pub complete: Option<Callback<CompletionQuery, Option<Rc<Completions>>>>,
    /// The lines it is tall at least; one with a `size`.
    #[prop_or(4)]
    pub rows: u32,
    /// One line, as tall as a [`TextInput`](crate::TextInput) of this size
    /// and with its padding, for a row of inputs: no gutter, and Enter and
    /// Tab are not edits (Enter is left to an ancestor's `onkeydown`, Tab
    /// moves on). Diagnostics and completions are as without. Text with a
    /// newline in it (pasted, or a `value`) still shows its first line only.
    #[prop_or_default]
    pub size: Option<InputSize>,
    #[prop_or_default]
    pub readonly: bool,
    /// The accessible name, when there is no label for `id`.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// The completion list's name, else the catalog's.
    #[prop_or_default]
    pub completions_label: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    /// `field_describedby`, the ids of the field's hint and error.
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// Set to the textarea, for [`code_editor_insert`]. The ref given on
    /// the first render is the one kept.
    #[prop_or_default]
    pub node_ref: NodeRef,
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
/// the textarea; to change its text, set a different `value`. Keep the text
/// as an [`AttrValue`] (`text.set(value.into())`), so passing it on is an
/// `Rc` clone, and derive `spans` and `diagnostics` with `use_memo` keyed on
/// it, so they are worked out once per edit rather than once per render.
///
/// ```
/// use std::rc::Rc;
///
/// use sockel_yew023::{CodeEditor, CodeSpan, Diagnostic};
/// use yew::prelude::*;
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
/// #[function_component]
/// fn Expression() -> Html {
///     let text = use_state(AttrValue::default);
///     let spans = use_memo((*text).clone(), |text| Rc::<[CodeSpan]>::from(highlight(text)));
///     let diagnostics = use_memo((*text).clone(), |text| Rc::<[Diagnostic]>::from(check(text)));
///
///     let on_input = {
///         let text = text.clone();
///         Callback::from(move |value: String| text.set(value.into()))
///     };
///
///     html! {
///         <CodeEditor value={(*text).clone()} {on_input} label="Expression"
///             spans={(*spans).clone()} diagnostics={(*diagnostics).clone()} />
///     }
/// }
/// ```
#[function_component]
pub fn CodeEditor(props: &CodeEditorProps) -> Html {
    let phrases = use_translator();
    let field = use_field().unwrap_or_default();
    let ids = use_state(|| (next_id("code-editor-list"), next_id("code-editor-notes")));
    let (list_id, notes_id) = (ids.0.clone(), ids.1.clone());
    let area = (*use_state(|| props.node_ref.clone())).clone();
    let frame = use_node_ref();
    let anchor = use_node_ref();
    let list = use_node_ref();
    let offers = use_state(|| None::<Rc<Completions>>);
    let active = use_state(|| 0usize);
    let caret = use_state(|| 0usize);
    // Set while an accepted completion is inserted, so its `input` does not
    // offer completions again.
    let accepting = use_mut_ref(|| false);
    // The text the last `input` emitted, taken by the value effect: a
    // `value` equal to it is already in the textarea.
    let emitted = use_mut_ref(|| None::<String>);
    let overlays = use_overlays();

    let open = offers.is_some();

    let close = {
        let offers = offers.clone();
        Callback::from(move |_: Dismiss| offers.set(None))
    };

    let placed = use_popover(
        open,
        anchor.clone(),
        list.clone(),
        Side::Below,
        PopoverAlign::Start,
        close,
    );

    // The textarea is uncontrolled: only a value from outside is written
    // into it, which typing never needs. The text it just emitted is not
    // read back to compare.
    {
        let (area, emitted) = (area.clone(), emitted.clone());
        use_effect_with(props.value.clone(), move |value| {
            if emitted.borrow_mut().take().as_deref() == Some(value.as_str()) {
                return;
            }

            if let Some(el) = area.cast::<HtmlTextAreaElement>()
                && el.value() != value.as_str()
            {
                el.set_value(value);
            }
        });
    }

    {
        let (frame, caret) = (frame.clone(), *caret);
        use_effect_with((caret, props.value.clone()), move |_| {
            if let Some(frame) = frame.cast::<Element>() {
                follow_caret(&frame);
            }
        });
    }

    let track = {
        let (area, caret) = (area.clone(), caret.clone());
        Rc::new(move || {
            if let Some(el) = area.cast::<HtmlTextAreaElement>() {
                caret.set(cursor(&el));
            }
        })
    };

    let refresh = {
        let (area, offers, active, complete) = (
            area.clone(),
            offers.clone(),
            active.clone(),
            props.complete.clone(),
        );
        Rc::new(move |forced: bool| {
            let (Some(el), Some(complete)) = (area.cast::<HtmlTextAreaElement>(), &complete) else {
                return;
            };

            let query = CompletionQuery {
                cursor: cursor(&el),
                text: el.value(),
                forced,
            };

            active.set(0);
            offers.set(complete.emit(query).filter(|c| !c.items.is_empty()));
        })
    };

    let accept = {
        let (area, offers, accepting) = (area.clone(), offers.clone(), accepting.clone());
        Rc::new(move |index: usize| {
            let (Some(el), Some(at)) = (area.cast::<HtmlTextAreaElement>(), (*offers).clone())
            else {
                return;
            };
            let Some(item) = at.items.get(index) else {
                return;
            };

            *accepting.borrow_mut() = true;
            accept(&el, item);
            *accepting.borrow_mut() = false;
            offers.set(None);
        })
    };

    let on_input = {
        let (on_input, refresh, track, accepting, emitted) = (
            props.on_input.clone(),
            refresh.clone(),
            track.clone(),
            accepting.clone(),
            emitted.clone(),
        );
        Callback::from(move |e: InputEvent| {
            let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() else {
                return;
            };

            let text = el.value();
            *emitted.borrow_mut() = Some(text.clone());
            on_input.emit(text);
            track();

            if !*accepting.borrow() {
                refresh(false);
            }
        })
    };

    let compact = props.size.is_some();

    let on_keydown = {
        let (area, offers, active, refresh, accept, readonly) = (
            area.clone(),
            offers.clone(),
            active.clone(),
            refresh.clone(),
            accept.clone(),
            props.readonly,
        );
        Callback::from(move |e: KeyboardEvent| {
            if readonly {
                return;
            }

            // An input method's own keys.
            if e.is_composing() {
                return;
            }

            let key = e.key();

            if e.ctrl_key() && key == " " {
                e.prevent_default();
                refresh(true);
                return;
            }

            let taken = offers
                .as_ref()
                .and_then(|at| offer_key(&key, *active, at.items.len()));

            if let Some(taken) = taken {
                e.prevent_default();

                match taken {
                    OfferKey::Move(to) => active.set(to),
                    OfferKey::Accept => accept(*active),
                    OfferKey::Close => offers.set(None),
                }

                return;
            }

            if compact {
                // One line: Enter is no newline, and goes on to the host;
                // Tab moves the focus as in any other input.
                if key == "Enter" && !e.is_composing() {
                    e.prevent_default();
                }
                return;
            }

            if let Some(el) = area.cast::<HtmlTextAreaElement>()
                && keydown(&el, &e)
            {
                e.prevent_default();
            }
        })
    };

    let on_caret = {
        let track = track.clone();
        Callback::from(move |_: Event| track())
    };

    let on_blur = {
        let offers = offers.clone();
        Callback::from(move |_: FocusEvent| offers.set(None))
    };

    // The textarea is as large as its text and never scrolls; the frame
    // does.
    let on_scroll = Callback::from(|e: Event| {
        if let Some(el) = e.target_dyn_into::<Element>() {
            el.set_scroll_top(0);
            el.set_scroll_left(0);
        }
    });

    let popup = offers.as_ref().map(|at| {
        let style = placed.map(|p| {
            p.style()
        });

        let rows = at.items.iter().enumerate().map(|(index, item)| {
            let onclick = {
                let accept = accept.clone();
                Callback::from(move |_: MouseEvent| accept(index))
            };
            let onmousemove = {
                let active = active.clone();
                Callback::from(move |_: MouseEvent| {
                    if *active != index {
                        active.set(index);
                    }
                })
            };

            html! {
                <div id={option_id(&list_id, index)} role="option"
                    class={listbox_option(index == *active)}
                    aria-selected={(index == *active).then_some("true")}
                    {onclick} {onmousemove}>
                    <span class={class::LISTBOX_OPTION_TEXT}>
                        <span class={classes!(class::LISTBOX_OPTION_LABEL, class::CODE_EDITOR_OPTION)}>
                            { item.label.clone() }
                        </span>
                        if let Some(detail) = &item.detail {
                            <span class={class::LISTBOX_OPTION_DESCRIPTION}>{ detail.clone() }</span>
                        }
                    </span>
                </div>
            }
        });

        // A press in the list keeps the keyboard in the textarea.
        let onmousedown = Callback::from(|e: MouseEvent| e.prevent_default());

        overlays.portal(html! {
            <div ref={list.clone()} id={list_id.clone()} role="listbox"
                aria-label={label(&phrases, &props.completions_label, id!("sockel-code-editor-completions"))}
                class={listbox(placed.is_some())} {style} {onmousedown}>
                { for rows }
            </div>
        })
    });

    let source = props.value.as_str();
    let marks = props
        .diagnostics
        .iter()
        .map(|d| (d.range.clone(), d.severity))
        .collect::<Vec<_>>();
    let anchor_at = offers.as_ref().map(|at| at.start);
    let pieces = pieces(source, &props.spans, &marks, &[Some(*caret), anchor_at]);

    let code = pieces.into_iter().map(|piece| match piece {
        Piece::Text { range, span, mark } => {
            let text = source.get(range).unwrap_or_default().to_owned();
            let token = token_class(&props.spans, span);
            let html = match token {
                Some(class) => html! { <span class={class}>{ text }</span> },
                None => html! { { text } },
            };

            match mark {
                Some(severity) => html! {
                    <span class={classes!(class::CODE_EDITOR_MARK, severity.class())}>{ html }</span>
                },
                None => html,
            }
        }
        Piece::Point(0) => html! { <span class={class::CODE_EDITOR_CARET}></span> },
        Piece::Point(_) => html! { <span ref={anchor.clone()}></span> },
        Piece::EmptyMark(severity) => html! {
            <span class={classes!(class::CODE_EDITOR_MARK, class::CODE_EDITOR_EMPTY_MARK, severity.class())}></span>
        },
    });

    let lines = if compact {
        Vec::new()
    } else {
        gutter(source, &props.diagnostics)
    };
    let gutter = lines.iter().enumerate().map(|(line, (severity, notes))| {
        let number = line.saturating_add(1);

        match severity {
            Some(severity) => html! {
                <div class={classes!(class::CODE_EDITOR_LINE, severity.class())} title={notes.clone()}>
                    <span class={class::CODE_EDITOR_MARKER}></span>{ number }
                </div>
            },
            None => html! { <div class={class::CODE_EDITOR_LINE}>{ number }</div> },
        }
    });

    let errors = props
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error);
    let (id, describedby, invalid) = field.control(&props.id, &props.describedby, errors);
    let has_notes = !props.diagnostics.is_empty();
    let describedby = [
        describedby.map(|d| d.to_string()),
        has_notes.then(|| notes_id.to_string()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let describedby = (!describedby.is_empty()).then(|| describedby.join(" "));
    let rows = if compact { 1 } else { props.rows.max(1) };
    let style = format!("--code-editor-rows: {rows};");
    let classes = match props.size {
        Some(size) => code_editor_compact(size, invalid),
        None => code_editor(invalid),
    };

    with_testid(
        html! {
            <div ref={frame} class={classes!(classes, props.class.clone())} {style}>
                // First: yew matches unkeyed children from the end, so the
                // list coming and going there would rebuild the textarea.
                { for popup }
                if !compact {
                    <div class={class::CODE_EDITOR_GUTTER} aria-hidden="true">{ for gutter }</div>
                }
                // The spare line keeps the textarea's text inside its box,
                // so that it never has anything to scroll; one line has no
                // room for it, and no line to add.
                <pre class={class::CODE_EDITOR_CODE} aria-hidden="true">
                    { for code }{ (!compact).then_some("\n ") }
                </pre>
                <textarea ref={area} class={class::CODE_EDITOR_INPUT}
                    id={id}
                    aria-label={props.label.clone()}
                    aria-describedby={describedby}
                    aria-invalid={invalid.then_some("true")}
                    aria-autocomplete={props.complete.is_some().then_some("list")}
                    aria-controls={open.then(|| list_id.clone())}
                    aria-activedescendant={open.then(|| option_id(&list_id, *active))}
                    readonly={props.readonly}
                    rows="1" wrap="off" spellcheck="false" autocapitalize="off" autocomplete="off"
                    oninput={on_input} onkeydown={on_keydown}
                    onkeyup={on_caret.reform(|e: KeyboardEvent| e.into())}
                    onclick={on_caret.reform(|e: MouseEvent| e.into())}
                    onselect={on_caret.clone()}
                    onblur={on_blur} onscroll={on_scroll} />
                if has_notes {
                    <ul id={notes_id.clone()} class={class::VISUALLY_HIDDEN}>
                        { for props.diagnostics.iter().map(|d| html! {
                            <li>{ format!("{}: {}", line_of(source, d.range.start).saturating_add(1), d.message) }</li>
                        }) }
                    </ul>
                }
            </div>
        },
        props.testid.clone(),
    )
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
/// use sockel_yew023::{CodeEditor, code_editor_insert};
/// use yew::prelude::*;
///
/// #[function_component]
/// fn Expression() -> Html {
///     let text = use_state(AttrValue::default);
///     let editor = use_node_ref();
///
///     let on_input = {
///         let text = text.clone();
///         Callback::from(move |value: String| text.set(value.into()))
///     };
///
///     let onclick = {
///         let editor = editor.clone();
///         Callback::from(move |_: MouseEvent| {
///             code_editor_insert(&editor, "price");
///         })
///     };
///
///     html! {
///         <>
///             <CodeEditor value={(*text).clone()} {on_input} label="Expression"
///                 node_ref={editor} />
///             <button {onclick}>{ "price" }</button>
///         </>
///     }
/// }
/// ```
pub fn code_editor_insert(node_ref: &NodeRef, text: &str) -> bool {
    node_ref
        .cast::<HtmlTextAreaElement>()
        .is_some_and(|area| insert(&area, text))
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::*;
    use crate::CodeToken;

    fn span(range: Range<usize>, token: CodeToken) -> CodeSpan {
        CodeSpan::new(range, token)
    }

    #[test]
    fn its_classes() {
        assert_eq!(code_editor(false).to_string(), class::CODE_EDITOR);
        assert_eq!(
            code_editor(true).to_string(),
            format!("{} {}", class::CODE_EDITOR, class::INVALID)
        );
        assert_eq!(
            code_editor_compact(InputSize::Regular, false).to_string(),
            format!("{} {}", class::CODE_EDITOR, class::COMPACT)
        );
        assert_eq!(
            code_editor_compact(InputSize::Small, true).to_string(),
            format!(
                "{} {} {} {}",
                class::CODE_EDITOR,
                class::COMPACT,
                class::SMALL,
                class::INVALID
            )
        );
    }

    #[test]
    fn inserting_without_an_editor_does_nothing() {
        assert!(!code_editor_insert(&NodeRef::default(), "x"));
    }

    fn render(props: CodeEditorProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<CodeEditor>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn renders_spans_marks_and_the_gutter() {
        let html = render(CodeEditorProps {
            value: "let x\n1".into(),
            on_input: Callback::noop(),
            spans: Rc::from([
                span(0..3, CodeToken::Keyword),
                span(6..7, CodeToken::Class("app-number")),
            ]),
            diagnostics: Rc::from([Diagnostic::new(6..7, Severity::Error, "bad")]),
            complete: None,
            rows: 2,
            size: None,
            readonly: false,
            label: Some("Code".into()),
            completions_label: None,
            id: None,
            describedby: None,
            class: Classes::new(),
            testid: Some("editor".into()),
            node_ref: NodeRef::default(),
        });
        assert!(
            html.contains("class=\"sockel-code-editor sockel-invalid\""),
            "{html}"
        );
        assert!(html.contains("--code-editor-rows: 2;"), "{html}");
        assert!(
            html.contains("<span class=\"sockel-code-token-keyword\">let</span>"),
            "{html}"
        );
        assert!(
            html.contains("<span class=\"sockel-code-editor-mark sockel-error\"><span class=\"app-number\">1</span></span>"),
            "{html}"
        );
        assert!(
            html.contains("<div title=\"bad\" class=\"sockel-code-editor-line sockel-error\">"),
            "{html}"
        );
        assert!(html.contains("aria-invalid=\"true\""), "{html}");
        assert!(html.contains(">2: bad</li>"), "{html}");
        assert!(html.contains("data-testid=\"editor\""), "{html}");
        assert!(html.contains(class::CODE_EDITOR_GUTTER), "{html}");
        assert!(html.contains("\n </pre>"), "{html}");
    }

    #[test]
    fn a_compact_one_is_one_line_without_the_gutter() {
        let html = render(CodeEditorProps {
            value: "a + b".into(),
            on_input: Callback::noop(),
            spans: Rc::from([]),
            diagnostics: Rc::from([Diagnostic::new(4..5, Severity::Error, "bad")]),
            complete: None,
            rows: 4,
            size: Some(InputSize::Small),
            readonly: false,
            label: Some("Value".into()),
            completions_label: None,
            id: None,
            describedby: None,
            class: Classes::new(),
            testid: None,
            node_ref: NodeRef::default(),
        });
        let classes = code_editor_compact(InputSize::Small, true).to_string();
        assert!(html.contains(&format!("class=\"{classes}\"")), "{html}");
        assert!(html.contains("--code-editor-rows: 1;"), "{html}");
        assert!(!html.contains(class::CODE_EDITOR_GUTTER), "{html}");
        assert!(!html.contains("\n </pre>"), "{html}");
        assert!(html.contains(class::CODE_EDITOR_MARK), "{html}");
        assert!(html.contains(">1: bad</li>"), "{html}");
    }
}
