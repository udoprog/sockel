//! Pill, Badge, Dot and Count (`style/_badges.scss`): short marks of a fixed
//! box.

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::Tone;
use crate::class;
use crate::props::{get, is, live, own, text};
use crate::testid::ATTR;

class_options! {
    /// A [`Pill`]'s classes, for markup that is not one: `pill`, its tone,
    /// `plain` without the dot (a pill with an `icon` is plain) and `pill-button`
    /// for one that is a button (as is a pill with an `onclick`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct PillFace {
        pub tone: Tone,
        pub plain: bool,
        pub button: bool,
    }
}

impl PillFace {
    pub fn classes(&self) -> String {
        classes!(
            class::PILL,
            self.tone.class(),
            self.plain.then_some(class::PLAIN),
            self.button.then_some(class::PILL_BUTTON)
        )
    }
}

class_options! {
    /// A [`Badge`]'s classes, for markup that is not one: `badge`, `solid`,
    /// `corner` and its tone.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct BadgeFace {
        pub solid: bool,
        pub corner: bool,
        pub tone: Tone,
    }
}

impl BadgeFace {
    pub fn classes(&self) -> String {
        classes!(
            class::BADGE,
            self.solid.then_some(class::SOLID),
            self.corner.then_some(class::CORNER),
            self.tone.class()
        )
    }
}

/// A [`Dot`]'s classes: `dot`, its tone and `on` when filled.
pub fn dot(tone: Tone, on: bool) -> String {
    classes!(class::DOT, tone.class(), on.then_some(class::ON))
}

/// The text of `value` in a [`Count`]: `max+` above `max`.
pub fn count_text(value: u32, max: u32) -> String {
    if value > max {
        format!("{max}+")
    } else {
        value.to_string()
    }
}

/// A [`Count`]'s classes: `count`, `zero` for none and `hidden` when it is
/// hidden. [`Count`]'s `inherit` adds `inherit`.
pub fn count(value: u32, hide_zero: bool) -> String {
    classes!(
        class::COUNT,
        (value == 0).then_some(class::ZERO),
        (value == 0 && hide_zero).then_some(class::HIDDEN)
    )
}

/// A tinted label of one height, led by a dot in its tone. Its box does not
/// change with its tone or hover.
#[component]
pub fn Pill(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tone: Signal<Tone>,
    /// No leading dot.
    #[prop(into, optional)]
    plain: Signal<bool>,
    /// An icon leading the label in place of the dot, its own flex item.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Makes the pill a `<button>`, called when clicked.
    #[prop(into, optional)]
    on_click: Option<Callback<leptos::ev::MouseEvent>>,
    /// Only for a pill with `on_click`.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// A native `title`: the full text of a cut label, or what it means.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// A `data-tip`.
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The label, cut with an ellipsis when the pill is out of room.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let (has_icon, button) = (icon.is_some(), on_click.is_some());
    let classes = move || {
        let options = PillFace::default()
            .tone(get(tone))
            .plain(get(plain) || has_icon)
            .button(button);
        classes!(options.classes(), own(class))
    };
    let label = view! {
        {icon.map(|icon| view! { <span class=class::PILL_ICON aria-hidden="true">{live(icon)}</span> })}
        <span class=class::PILL_LABEL>{children.map(|children| children())}</span>
    };
    match on_click {
        Some(on_click) => view! {
            <button type="button" class=classes title=text(title) data-tip=text(tip)
                disabled=is(disabled)
                on:click=move |e| { on_click.try_run(e); }
                {..custom_attribute(ATTR, text(testid))}>
                {label}
            </button>
        }
        .into_any(),
        None => view! {
            <span class=classes title=text(title) data-tip=text(tip)
                {..custom_attribute(ATTR, text(testid))}>
                {label}
            </span>
        }
        .into_any(),
    }
}

/// A short text or figure in a bordered pill, as wide as tall at least.
#[component]
pub fn Badge(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tone: Signal<Tone>,
    /// Filled with the tone (the accent unless set).
    #[prop(into, optional)]
    solid: Signal<bool>,
    /// Over the top end corner of its positioned parent.
    #[prop(into, optional)]
    corner: Signal<bool>,
    /// A native `title`: what the figure or text stands for.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// A `data-tip`.
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = BadgeFace::default()
            .solid(get(solid))
            .corner(get(corner))
            .tone(get(tone));
        classes!(options.classes(), own(class))
    };
    view! {
        <span class=classes title=text(title) data-tip=text(tip)
            {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
        </span>
    }
}

/// A small status circle of `--dot-size`, filled or a ring in the same box.
#[component]
pub fn Dot(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tone: Signal<Tone>,
    /// Filled; otherwise an empty ring of the same box.
    #[prop(into, default = true.into())]
    on: Signal<bool>,
    /// What it says to a screen reader; without one the dot is decoration.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// A native `title`, for a pointer resting on it.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// A `data-tip`.
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span class=move || classes!(dot(get(tone), get(on)), own(class))
            role=move || own(label).map(|_| "img")
            aria-label=text(label)
            aria-hidden=move || own(label).is_none().then_some("true")
            title=text(title) data-tip=text(tip)
            {..custom_attribute(ATTR, text(testid))}></span>
    }
}

/// A figure on a soft fill, its width reserved for `max`'s digits.
#[component]
pub fn Count(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] value: Signal<u32>,
    /// The largest value shown whole, above it `max+`. The count's box
    /// holds that many digits and a `+`, whatever it shows.
    #[prop(into, default = 99.into())]
    max: Signal<u32>,
    /// Hides a count of none without removing its box, so what is beside it
    /// does not move when the first one arrives.
    #[prop(into, optional)]
    hide_zero: Signal<bool>,
    /// Drawn in its parent's ink on a tint of it, not muted on a grey fill:
    /// for a count inside a control whose fill changes (a selected button),
    /// so the figure keeps the control's own contrast.
    #[prop(into, optional)]
    inherit: Signal<bool>,
    /// A native `title`: what is counted.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// A `data-tip`.
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        classes!(
            count(get(value), get(hide_zero)),
            get(inherit).then_some(class::INHERIT),
            own(class)
        )
    };
    view! {
        <span class=classes
            style=move || format!("--count-digits: {}", get(max).to_string().len())
            aria-hidden=move || (get(hide_zero) && get(value) == 0).then_some("true")
            title=text(title) data-tip=text(tip)
            {..custom_attribute(ATTR, text(testid))}>
            {move || count_text(get(value), get(max))}
        </span>
    }
}
