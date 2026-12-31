//! Choice (`style/_choice.scss`).

use crate::class;
use crate::props::{get, live, own, text};
use crate::roving::{self, Arrows};
use crate::testid::ATTR;
use leptos::attr::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::attr::custom::custom_attribute;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;

/// How a [`Choice`]'s options share its width: all of them the width of
/// the widest unless set, so no selection changes any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChoiceFit {
    #[default]
    Equal,
    /// The group fills its container, the options equal in it (`STRETCH`).
    Stretch,
    /// Each option `--choice-width`, its label cut with an ellipsis
    /// (`FIXED`).
    Fixed,
}

/// Whether a [`Choice`]'s options sit in a row or one under the other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChoiceStack {
    #[default]
    Never,
    /// One option to a row, across the container, labels wrapping
    /// (`STACKED`).
    Always,
    /// Stacked below `$choice-stack-breakpoint`, a row from it up
    /// (`STACK_NARROW`).
    Narrow,
}

impl ChoiceStack {
    pub fn class(self) -> Option<&'static str> {
        match self {
            ChoiceStack::Never => None,
            ChoiceStack::Always => Some(class::STACKED),
            ChoiceStack::Narrow => Some(class::STACK_NARROW),
        }
    }
}

class_options! {
    /// A [`Choice`]'s classes, for markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ChoiceBox {
        pub fit: ChoiceFit,
        pub small: bool,
        pub invalid: bool,
        pub disabled: bool,
        pub stack: ChoiceStack,
    }
}

impl ChoiceBox {
    pub fn classes(&self) -> String {
        let fit = match self.fit {
            ChoiceFit::Equal => None,
            ChoiceFit::Stretch => Some(class::STRETCH),
            ChoiceFit::Fixed => Some(class::FIXED),
        };
        classes!(
            class::CHOICE,
            fit,
            self.small.then_some(class::SMALL),
            self.invalid.then_some(class::INVALID),
            self.disabled.then_some(class::DISABLED),
            self.stack.class()
        )
    }
}

/// One option of a [`Choice`].
#[derive(Clone)]
#[non_exhaustive]
pub struct ChoiceOption {
    pub value: String,
    /// The text, or the accessible name of an icon-only option.
    pub label: String,
    /// An icon the app supplies, before the label.
    pub icon: Option<ViewFn>,
    /// Only the icon is shown; the label is kept as its name.
    pub icon_only: bool,
    pub disabled: bool,
    /// The app's `data-testid` on the option.
    pub testid: Option<String>,
    /// A `data-tip` for the option (an icon-only option's hint).
    pub tip: Option<String>,
    /// The app's classes on the option.
    pub class: String,
    /// More `data-*` attributes (`("data-shape", ..)`) the app's code reads.
    pub data: Vec<(&'static str, String)>,
}

impl ChoiceOption {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            icon_only: false,
            disabled: false,
            testid: None,
            tip: None,
            class: String::new(),
            data: Vec::new(),
        }
    }

    #[must_use]
    pub fn data(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.data.push((name, value.into()));
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<String>) -> Self {
        self.testid = Some(testid.into());
        self
    }

    #[must_use]
    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    #[must_use]
    pub fn icon_only(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self.icon_only = true;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

fn disabled(options: &[ChoiceOption]) -> Vec<bool> {
    options.iter().map(|o| o.disabled).collect()
}

/// A segmented pick-one group (`role="radiogroup"`): options of one width
/// whatever is selected, the selected one a thumb on a sunken track, as on
/// Tabs `segmented`. One tab stop; arrows, Home and End move the selection
/// and focus. With `multiple`, a group of checkboxes, each its own tab stop.
#[component]
pub fn Choice(
    #[prop(into)] options: Signal<Vec<ChoiceOption>>,
    /// The selected option's value; none selected when it matches no option.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Pick several (`role="group"` of checkboxes): the selected values,
    /// `value` unused. Each option is a tab stop and the arrows do nothing.
    #[prop(optional)]
    multiple: bool,
    #[prop(into, optional)] values: Signal<Vec<String>>,
    /// Called with the newly selected value, by click or arrow key; with
    /// `multiple`, with the value clicked, for the app to toggle.
    #[prop(into)]
    on_change: Callback<String>,
    /// What is being chosen (`aria-label` of the group).
    #[prop(into)]
    label: Signal<String>,
    /// The id of the element that names the group (`aria-labelledby`),
    /// instead of `label`, which is then not set.
    #[prop(into, optional)]
    labelled_by: MaybeProp<String>,
    #[prop(into, optional)] fit: Signal<ChoiceFit>,
    #[prop(into, optional)] stack: Signal<ChoiceStack>,
    /// The small control height.
    #[prop(into, optional)]
    small: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let all_disabled = disabled;
    let classes = move || {
        let options = ChoiceBox::default()
            .fit(get(fit))
            .small(get(small))
            .invalid(get(invalid))
            .disabled(get(all_disabled))
            .stack(get(stack));
        classes!(options.classes(), own(class))
    };
    let stop = Memo::new(move |_| {
        let value = own(value);
        let options = get(options);
        let selected = options
            .iter()
            .position(|o| Some(&o.value) == value.as_ref());
        roving::stop(&self::disabled(&options), selected)
    });
    let keydown = move |e: KeyboardEvent| {
        if multiple || all_disabled.try_get_untracked().unwrap_or_default() {
            return;
        }
        let options = options.try_get_untracked().unwrap_or_default();
        let off = self::disabled(&options);
        let stop = stop.try_get_untracked().flatten();
        if let Some(option) =
            roving::keydown(&e, "radiogroup", "radio", &off, stop, Arrows::Both, None)
                .and_then(|next| options.get(next))
        {
            on_change.try_run(option.value.clone());
        }
    };
    let one = move |(i, option): (usize, ChoiceOption)| {
        let picked = option.value.clone();
        let of = option.value.clone();
        let selected = move || {
            if multiple {
                get(values).contains(&of)
            } else {
                own(value).as_ref() == Some(&of)
            }
        };
        let off = option.disabled;
        let data = option.data.into_iter();
        let data = data.map(|(name, value)| custom_attribute(name, value).into_any_attr());
        let data: Vec<AnyAttribute> = data.collect();
        let name = option.label.clone();
        let named = option.icon_only.then(|| name.clone());
        let title = named.clone().filter(|_| option.tip.is_none());
        let tabindex = move || {
            if multiple || stop.get() == Some(i) {
                "0"
            } else {
                "-1"
            }
        };
        view! {
            <button type="button" role=if multiple { "checkbox" } else { "radio" }
                class=classes!(
                    class::CHOICE_OPTION,
                    option.icon_only.then_some(class::ICON),
                    option.class
                )
                aria-checked=move || selected().to_string()
                aria-label=named
                title=title
                data-tip=option.tip
                tabindex=tabindex
                disabled=move || get(all_disabled) || off
                on:click=move |_| { on_change.try_run(picked.clone()); }
                {..custom_attribute(ATTR, option.testid)} {..data}>
                {option.icon.map(|icon| view! {
                    <span class=class::CHOICE_ICON aria-hidden="true">{live(icon)}</span>
                })}
                {(!option.icon_only).then(|| view! { <span class=class::CHOICE_LABEL>{name}</span> })}
            </button>
        }
    };
    view! {
        <div role=if multiple { "group" } else { "radiogroup" } class=classes
            aria-label=move || own(labelled_by).is_none().then(|| get(label))
            aria-labelledby=text(labelled_by)
            aria-invalid=move || get(invalid).then_some("true")
            aria-disabled=move || get(all_disabled).then_some("true")
            on:keydown={keydown}
            {..custom_attribute(ATTR, text(testid))}>
            {move || get(options).into_iter().enumerate().map(one).collect_view()}
        </div>
    }
}
