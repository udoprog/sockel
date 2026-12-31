//! OptionCard (`style/_checkbox.scss`).

use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon, class};
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

/// Whether an [`OptionCard`] is one of a pick-one set or picked on its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OptionCardKind {
    /// A native radio; cards sharing a `name` are one group.
    #[default]
    Radio,
    Checkbox,
}

class_options! {
    /// An [`OptionCard`]'s classes, for markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct OptionCardBox {
        pub checked: bool,
        pub disabled: bool,
        pub invalid: bool,
    }
}

impl OptionCardBox {
    pub fn classes(&self) -> String {
        classes!(
            class::OPTION_CARD,
            self.checked.then_some(class::ON),
            self.disabled.then_some(class::DISABLED),
            self.invalid.then_some(class::INVALID)
        )
    }
}

/// A radio or checkbox drawn as a card: the [`Checkbox`](crate::Checkbox)'s
/// mark (round for a radio), the label and a description line. Checked,
/// hovered, focused or disabled change colours only, so the card keeps its
/// box. Controlled: it shows `checked`.
#[component]
pub fn OptionCard(
    #[prop(optional)] kind: OptionCardKind,
    #[prop(into)] checked: Signal<bool>,
    /// The input's `name`: radios of one group share it.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    /// The new `checked` (a radio only ever reports `true`).
    #[prop(into)]
    on_change: Callback<bool>,
    /// The card's first line, in the text's weight.
    #[prop(into)]
    label: Signal<String>,
    /// A line below the label, in `--muted`.
    #[prop(into, optional)]
    description: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let radio = kind == OptionCardKind::Radio;
    let classes = move || {
        let options = OptionCardBox::default()
            .checked(get(checked))
            .disabled(get(disabled))
            .invalid(get(invalid));
        classes!(options.classes(), own(class))
    };
    let on_input = move |e: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&e);
        let next = input.checked();
        // The browser toggled it; it shows what the owner says. A radio
        // has unset the others of its group, so it is left.
        if !radio {
            input.set_checked(checked.try_get_untracked().unwrap_or_default());
        }
        on_change.try_run(next);
    };
    view! {
        <label class=classes>
            <span class=class::CHECKBOX_MARK>
                <input type=if radio { "radio" } else { "checkbox" }
                    class=classes!(class::CHECKBOX_INPUT, radio.then_some(class::RADIO))
                    name=text(name) value=text(value)
                    checked=is(checked) prop:checked=is(checked) disabled=is(disabled)
                    aria-invalid=move || get(invalid).then_some("true")
                    on:change={on_input}
                    {..custom_attribute(ATTR, text(testid))} />
                {move || {
                    (get(checked) && !radio)
                        .then(|| view! { <Icon glyph=Glyph::Check class=class::CHECKBOX_GLYPH /> })
                }}
            </span>
            <span class=class::OPTION_CARD_TEXT>
                <span class=class::OPTION_CARD_LABEL>{move || get(label)}</span>
                {move || {
                    own(description).map(|text| {
                        view! { <span class=class::OPTION_CARD_DESCRIPTION>{text}</span> }
                    })
                }}
            </span>
        </label>
    }
}
