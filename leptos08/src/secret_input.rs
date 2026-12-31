//! SecretInput (`style/_inputs.scss`).

use crate::input::{InputBox, InputSize};
use crate::l10n::{id, use_phrases};
use crate::local::hold;
use crate::props::{get, is, own, text};
use crate::secret_draft::Draft;
use crate::testid::ATTR;
use crate::timer::Timer;
use crate::{Glyph, Icon, class, use_field};
use leptos::attr::custom::custom_attribute;
use leptos::ev::{Event, FocusEvent};
use leptos::prelude::*;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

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

/// Puts `text` on the clipboard and tells `copied` once it is there.
fn copy_text(text: String, copied: Option<Callback<String>>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    // Undefined outside a secure context, whatever its type says.
    let clipboard = window.navigator().clipboard();
    if AsRef::<JsValue>::as_ref(&clipboard).is_undefined() {
        return;
    }
    let written = JsFuture::from(clipboard.write_text(&text));
    leptos::task::spawn_local(async move {
        if let (Ok(_), Some(copied)) = (written.await, copied) {
            copied.try_run(text);
        }
    });
}

/// A password field with three slots after the text: show or hide (the
/// secret hides itself after `reveal_ms`, and when cleared), copy and
/// clear. The text, the slots and the box keep their size whether the
/// secret is dots or text, and while the field is empty (the slots only
/// hidden), so showing, copying or typing moves nothing.
#[component]
pub fn SecretInput(
    #[prop(into)] value: Signal<String>,
    /// Each edit, with the new text; `""` when cleared. With `commit`, only
    /// the finished edit.
    #[prop(into)]
    on_input: Callback<String>,
    /// Calls `on_input` once an edit is finished (the field loses focus, or
    /// Enter), not on every keystroke, for a value that is saved as it
    /// changes. Clearing still calls it at once. A `value` that changes
    /// meanwhile leaves the text being typed as it is.
    #[prop(optional)]
    commit: bool,
    /// Repeats each slot's accessible name as its tooltip (`title`).
    #[prop(into, optional)]
    titles: Signal<bool>,
    /// The accessible name when there is no label for `id`.
    #[prop(into)]
    label: Signal<String>,
    /// The secret, once the copy button has put it on the clipboard; not
    /// told where the page may not write to it (one served over plain http).
    #[prop(into, optional)]
    on_copy: Option<Callback<String>>,
    #[prop(into, optional)] show_label: MaybeProp<String>,
    #[prop(into, optional)] hide_label: MaybeProp<String>,
    #[prop(into, optional)] copy_label: MaybeProp<String>,
    #[prop(into, optional)] clear_label: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    /// Milliseconds a shown secret stays shown.
    #[prop(default = REVEAL_MS)]
    reveal_ms: u32,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<InputSize>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] busy: Signal<bool>,
    #[prop(optional)] autofocus: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let field = use_field()
        .unwrap_or_default()
        .control(id, MaybeProp::default(), invalid);
    let (id, describedby, invalid) = (field.id, field.describedby, field.invalid);
    let phrases = use_phrases();
    let show_label = phrases.label(show_label, id!("sockel-secret-input-show"));
    let hide_label = phrases.label(hide_label, id!("sockel-secret-input-hide"));
    let copy_label = phrases.label(copy_label, id!("sockel-secret-input-copy"));
    let clear_label = phrases.label(clear_label, id!("sockel-secret-input-clear"));

    let reveal = RwSignal::new(Reveal::default());
    // With `commit`, what is typed and not yet committed: the field shows it
    // and the slots follow it.
    let draft = RwSignal::new(Draft::default());
    let redraft = move |next: &dyn Fn(Draft) -> Draft| {
        draft.try_update(|draft| *draft = next(std::mem::take(draft)));
    };
    let given = Memo::new(move |_| get(value));
    Effect::new(move |before: Option<()>| {
        given.track();
        if before.is_some() {
            redraft(&Draft::given);
        }
    });
    let current = Memo::new(move |_| {
        let draft = draft.try_with(|draft| draft.text().cloned()).flatten();
        draft.unwrap_or_else(|| given.get())
    });
    let empty = Memo::new(move |_| current.get().is_empty());
    // Written again whenever the owner answers an edit, even with the text it
    // gave before: the field has what was typed.
    let written = move || {
        get(value);
        current.get()
    };
    let shown =
        Memo::new(move |_| reveal.try_get().is_some_and(|reveal| reveal.shown) && !empty.get());

    Effect::new(move |_| {
        let generation = reveal.try_get().unwrap_or_default().generation;
        let started = shown
            .get()
            .then(|| {
                Timer::start(reveal_ms, move || {
                    reveal.try_update(|reveal| *reveal = reveal.expire(generation));
                })
            })
            .flatten();
        hold(started);
    });

    let input = move |e: Event| {
        let text = event_target_value(&e);
        if commit {
            let shown = current.try_get_untracked().unwrap_or_default();
            redraft(&|draft| draft.typed(shown.clone(), text.clone()));
        } else {
            on_input.try_run(text);
        }
    };
    let change = move |e: Event| {
        if commit {
            let text = event_target_value(&e);
            redraft(&|draft| draft.committed(text.clone()));
            on_input.try_run(text);
        }
    };
    let blur = move |_: FocusEvent| {
        if commit {
            redraft(&Draft::left);
        }
    };
    let toggle = move || {
        reveal.try_update(|reveal| {
            *reveal = if reveal.shown {
                reveal.hide()
            } else {
                reveal.show()
            };
        });
    };
    let copy = move || copy_text(current.try_get_untracked().unwrap_or_default(), on_copy);
    let clear = move || {
        reveal.try_update(|reveal| *reveal = reveal.hide());
        if commit {
            redraft(&|draft| draft.committed(String::new()));
        }
        on_input.try_run(String::new());
    };

    let glyph = Signal::derive(move || {
        Some(if shown.get() {
            Glyph::EyeOff
        } else {
            Glyph::Eye
        })
    });
    let toggle_label = Signal::derive(move || {
        if shown.get() {
            get(hide_label)
        } else {
            get(show_label)
        }
    });
    let action = move |glyph: MaybeProp<Glyph>, label: Signal<String>, act: Callback<()>| {
        view! {
            <button type="button"
                class=move || classes!(class::INPUT_ACTION, empty.get().then_some(class::EMPTY))
                aria-label=move || get(label)
                title=move || get(titles).then(|| get(label))
                disabled=move || get(disabled) || empty.get()
                aria-hidden=move || empty.get().then_some("true")
                tabindex=move || empty.get().then_some("-1")
                on:click=move |_| { act.try_run(()); }>
                <Icon glyph />
            </button>
        }
    };
    let classes = move || {
        let options = InputBox::default()
            .size(get(size))
            .invalid(get(invalid))
            .disabled(get(disabled))
            .busy(get(busy));
        classes!(options.classes(), own(class))
    };
    view! {
        <span class=classes aria-busy=move || get(busy).then_some("true")>
            <input class=class::INPUT_CONTROL
                type=move || if shown.get() { "text" } else { "password" }
                id=text(id) value=move || current.get() prop:value=written
                placeholder=text(placeholder) aria-label=move || get(label)
                aria-describedby=text(describedby)
                aria-invalid=move || get(invalid).then_some("true")
                disabled=is(disabled)
                autocomplete="off" spellcheck="false" autocapitalize="off"
                data-autofocus=autofocus.then_some("")
                on:input={input} on:change={change} on:blur={blur}
                {..custom_attribute(ATTR, text(testid))} />
            {action(glyph.into(), toggle_label, Callback::new(move |()| toggle()))}
            {action(Glyph::Copy.into(), copy_label, Callback::new(move |()| copy()))}
            {action(Glyph::Close.into(), clear_label, Callback::new(move |()| clear()))}
        </span>
    }
}
