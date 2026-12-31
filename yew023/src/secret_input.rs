//! SecretInput (`style/_inputs.scss`).

use crate::testid::with_testid;
use std::rc::Rc;

use crate::input::{InputBox, InputSize};
use crate::l10n::id;
use crate::l10n::label;
use crate::l10n::use_translator;
use crate::secret_draft::Draft;
use crate::timeout::use_timeout;
use crate::{Glyph, Icon, class, use_field};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlInputElement;
use yew::prelude::*;

/// How long a revealed secret stays visible, in milliseconds.
pub(crate) const REVEAL_MS: u32 = 3000;

/// Whether the secret is shown. Each show has a generation, so an expiry
/// that belongs to an earlier show does not hide a later one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reveal {
    pub shown: bool,
    pub generation: u32,
}

impl Reveal {
    pub fn show(self) -> Self {
        Self {
            shown: true,
            generation: self.generation.wrapping_add(1),
        }
    }

    pub fn hide(self) -> Self {
        Self {
            shown: false,
            ..self
        }
    }

    /// The hide the timer of `generation` asks for.
    pub fn expire(self, generation: u32) -> Self {
        if self.shown && self.generation == generation {
            self.hide()
        } else {
            self
        }
    }
}

enum RevealAction {
    Toggle,
    Hide,
    Expire(u32),
}

#[derive(Default)]
struct RevealState(Reveal);

impl Reducible for RevealState {
    type Action = RevealAction;

    fn reduce(self: Rc<Self>, action: RevealAction) -> Rc<Self> {
        let reveal = self.0;
        Rc::new(RevealState(match action {
            RevealAction::Toggle if reveal.shown => reveal.hide(),
            RevealAction::Toggle => reveal.show(),
            RevealAction::Hide => reveal.hide(),
            RevealAction::Expire(generation) => reveal.expire(generation),
        }))
    }
}

enum DraftAction {
    Typed { shown: AttrValue, text: AttrValue },
    Given,
    Committed(AttrValue),
    Left,
}

#[derive(Default)]
struct DraftState {
    draft: Draft,
}

impl Reducible for DraftState {
    type Action = DraftAction;

    fn reduce(self: Rc<Self>, action: DraftAction) -> Rc<Self> {
        let draft = self.draft.clone();
        Rc::new(DraftState {
            draft: match action {
                DraftAction::Typed { shown, text } => draft.typed(shown, text),
                DraftAction::Given => draft.given(),
                DraftAction::Committed(text) => draft.committed(text),
                DraftAction::Left => draft.left(),
            },
        })
    }
}

#[derive(Properties, PartialEq)]
pub struct SecretInputProps {
    pub value: AttrValue,
    /// Each edit, with the new text; `""` when cleared. With `commit`, only
    /// the finished edit.
    pub on_input: Callback<String>,
    /// Calls `on_input` once an edit is finished (the field loses focus, or
    /// Enter), not on every keystroke, for a value that is saved as it
    /// changes. Clearing still calls it at once. A `value` that changes
    /// meanwhile leaves the text being typed as it is.
    #[prop_or_default]
    pub commit: bool,
    /// Repeats each slot's accessible name as its tooltip (`title`).
    #[prop_or_default]
    pub titles: bool,
    /// The accessible name when there is no label for `id`.
    pub label: AttrValue,
    /// The secret, once the copy button has put it on the clipboard; not
    /// told where the page may not write to it (one served over plain http).
    #[prop_or_default]
    pub on_copy: Callback<String>,
    #[prop_or_default]
    pub show_label: Option<AttrValue>,
    #[prop_or_default]
    pub hide_label: Option<AttrValue>,
    #[prop_or_default]
    pub copy_label: Option<AttrValue>,
    #[prop_or_default]
    pub clear_label: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    /// Milliseconds a shown secret stays shown.
    #[prop_or(REVEAL_MS)]
    pub reveal_ms: u32,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub size: InputSize,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub autofocus: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl Default for SecretInputProps {
    fn default() -> Self {
        Self {
            value: Default::default(),
            on_input: Default::default(),
            commit: Default::default(),
            titles: Default::default(),
            label: Default::default(),
            on_copy: Default::default(),
            show_label: Default::default(),
            hide_label: Default::default(),
            copy_label: Default::default(),
            clear_label: Default::default(),
            placeholder: Default::default(),
            reveal_ms: ::yew::html::IntoPropValue::into_prop_value(REVEAL_MS),
            id: Default::default(),
            size: Default::default(),
            invalid: Default::default(),
            disabled: Default::default(),
            busy: Default::default(),
            autofocus: Default::default(),
            class: Default::default(),
            testid: Default::default(),
        }
    }
}

/// Puts `text` on the clipboard and tells `copied` once it is there.
fn copy_text(text: &AttrValue, copied: Callback<String>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    // Undefined outside a secure context, whatever its type says.
    let clipboard = window.navigator().clipboard();
    if AsRef::<JsValue>::as_ref(&clipboard).is_undefined() {
        return;
    }
    let written = JsFuture::from(clipboard.write_text(text));
    let text = text.to_string();
    yew::platform::spawn_local(async move {
        if written.await.is_ok() {
            copied.emit(text);
        }
    });
}

/// A password field with three slots after the text: show or hide (the
/// secret hides itself after `reveal_ms`, and when cleared), copy and
/// clear. The text, the slots and the box keep their size whether the
/// secret is dots or text, and while the field is empty (the slots only
/// hidden), so showing, copying or typing moves nothing.
#[function_component]
pub fn SecretInput(props: &SecretInputProps) -> Html {
    let (field_id, describedby, invalid) =
        use_field()
            .unwrap_or_default()
            .control(&props.id, &None, props.invalid);
    let phrases = use_translator();
    let show_label = label(&phrases, &props.show_label, id!("sockel-secret-input-show"));
    let hide_label = label(&phrases, &props.hide_label, id!("sockel-secret-input-hide"));
    let copy_label = label(&phrases, &props.copy_label, id!("sockel-secret-input-copy"));
    let clear_label = label(
        &phrases,
        &props.clear_label,
        id!("sockel-secret-input-clear"),
    );
    let state = use_reducer(RevealState::default);
    let reveal = state.0;
    // With `commit`, what is typed and not yet committed: the field shows
    // it (a render puts the field's value back) and the slots follow it.
    let drafts = use_reducer(DraftState::default);
    {
        let drafts = drafts.dispatcher();
        use_effect_with(props.value.clone(), move |_| {
            drafts.dispatch(DraftAction::Given)
        });
    }
    let value = drafts.draft.text().unwrap_or(&props.value).clone();
    let empty = value.is_empty();
    let shown = reveal.shown && !empty;

    use_timeout(
        shown,
        reveal.generation,
        props.reveal_ms,
        Callback::from({
            let dispatcher = state.dispatcher();
            move |generation| dispatcher.dispatch(RevealAction::Expire(generation))
        }),
    );

    let typed = |e: &Event| e.target_unchecked_into::<HtmlInputElement>().value();
    let (oninput, onchange, onblur) = if props.commit {
        let oninput = {
            let (drafts, shown) = (drafts.dispatcher(), value.clone());
            Callback::from(move |e: InputEvent| {
                drafts.dispatch(DraftAction::Typed {
                    shown: shown.clone(),
                    text: typed(&e).into(),
                });
            })
        };
        let onchange = {
            let (drafts, on_input) = (drafts.dispatcher(), props.on_input.clone());
            Callback::from(move |e: Event| {
                let text = typed(&e);
                drafts.dispatch(DraftAction::Committed(text.clone().into()));
                on_input.emit(text);
            })
        };
        let onblur = {
            let drafts = drafts.dispatcher();
            Callback::from(move |_: FocusEvent| drafts.dispatch(DraftAction::Left))
        };
        (oninput, Some(onchange), Some(onblur))
    } else {
        let oninput = props.on_input.reform(move |e: InputEvent| typed(&e));
        (oninput, None, None)
    };
    let toggle = {
        let dispatcher = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatcher.dispatch(RevealAction::Toggle))
    };
    let copy = {
        let value = value.clone();
        let on_copy = props.on_copy.clone();
        Callback::from(move |_: MouseEvent| {
            copy_text(&value, on_copy.clone());
        })
    };
    let clear = {
        let on_input = props.on_input.clone();
        let dispatcher = state.dispatcher();
        let drafts = drafts.dispatcher();
        let commit = props.commit;
        Callback::from(move |_: MouseEvent| {
            dispatcher.dispatch(RevealAction::Hide);
            if commit {
                drafts.dispatch(DraftAction::Committed(AttrValue::Static("")));
            }
            on_input.emit(String::new());
        })
    };

    let action = |glyph: Glyph, label: &AttrValue, onclick: Callback<MouseEvent>| {
        html! {
            <button type="button" class={classes!(class::INPUT_ACTION, empty.then_some(class::EMPTY))}
                aria-label={label.clone()} title={props.titles.then(|| label.clone())}
                disabled={props.disabled || empty}
                aria-hidden={empty.then_some("true")} tabindex={empty.then_some("-1")} {onclick}>
                <Icon {glyph} />
            </button>
        }
    };
    let (glyph, label) = if shown {
        (Glyph::EyeOff, &hide_label)
    } else {
        (Glyph::Eye, &show_label)
    };

    html! {
        <span class={classes!(
            InputBox::default().size(props.size).invalid(invalid).disabled(props.disabled).busy(props.busy).classes(),
            props.class.clone()
        )} aria-busy={props.busy.then_some("true")}>
            { with_testid(html! { <input class={class::INPUT_CONTROL} type={if shown { "text" } else { "password" }}
                id={field_id} value={value.clone()}
                placeholder={props.placeholder.clone()} aria-label={props.label.clone()}
                aria-describedby={describedby} aria-invalid={invalid.then_some("true")} disabled={props.disabled}
                autocomplete="off" spellcheck="false" autocapitalize="off"
                data-autofocus={props.autofocus.then_some("")} {oninput} {onchange} {onblur} /> }, props.testid.clone()) }
            { action(glyph, label, toggle) }
            { action(Glyph::Copy, &copy_label, copy) }
            { action(Glyph::Close, &clear_label, clear) }
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(props: SecretInputProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<SecretInput>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props(value: &str) -> SecretInputProps {
        SecretInputProps {
            value: value.to_owned().into(),
            on_input: Callback::noop(),
            commit: false,
            titles: false,
            label: "Key".into(),
            on_copy: Callback::noop(),
            show_label: None,
            hide_label: None,
            copy_label: None,
            clear_label: None,
            placeholder: None,
            reveal_ms: REVEAL_MS,
            id: None,
            size: InputSize::Regular,
            invalid: false,
            disabled: false,
            busy: false,
            autofocus: false,
            class: Classes::new(),
            testid: None,
        }
    }

    #[test]
    fn a_shown_secret_hides_when_its_timer_expires() {
        let shown = Reveal::default().show();
        assert!(shown.shown);
        assert!(!shown.expire(shown.generation).shown);
    }

    #[test]
    fn showing_again_restarts_the_timer() {
        let first = Reveal::default().show();
        let again = first.show();
        assert_ne!(first.generation, again.generation);
        assert!(again.expire(first.generation).shown);
        assert!(!again.expire(again.generation).shown);
    }

    #[test]
    fn a_late_expiry_does_not_show_or_hide_a_hidden_secret() {
        let hidden = Reveal::default().show().hide();
        assert_eq!(hidden.expire(hidden.generation), hidden);
    }

    #[test]
    fn the_slots_keep_their_room_empty_or_filled() {
        let empty = render(props(""));
        let filled = render(props("s3cret"));
        for html in [&empty, &filled] {
            assert_eq!(html.matches(class::INPUT_ACTION).count(), 3, "{html}");
            assert!(html.contains("type=\"password\""), "{html}");
        }
        assert_eq!(empty.matches(class::EMPTY).count(), 3, "{empty}");
        assert!(!filled.contains(class::EMPTY), "{filled}");
        assert!(filled.contains("aria-label=\"Show\""), "{filled}");
        assert!(!filled.contains("title="), "{filled}");
    }

    #[test]
    fn titles_repeat_the_slots_names() {
        let html = render(SecretInputProps {
            titles: true,
            ..props("s3cret")
        });
        assert!(html.contains("title=\"Show\""), "{html}");
        assert!(html.contains("title=\"Copy\""), "{html}");
        assert!(html.contains("title=\"Clear\""), "{html}");
    }
}
