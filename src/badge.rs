//! Pill, Badge, Dot and Count (`style/_badges.scss`): short marks of a fixed
//! box.

use crate::class;
use crate::testid::with_testid;
use yew::prelude::*;

/// The one tone vocabulary of marks and messages: a modifier class that
/// only sets `--tone` (from `--accent`, `--success`, `--warning` or
/// `--danger`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Tone {
    /// The muted text colour; no class.
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
    /// The accent, its dot pulsing while the work runs.
    Busy,
    /// A value that is not set: outlined, no fill.
    Unset,
}

impl Tone {
    pub(crate) fn class(self) -> Option<&'static str> {
        match self {
            Tone::Neutral => None,
            Tone::Accent => Some(class::ACCENT),
            Tone::Success => Some(class::SUCCESS),
            Tone::Warning => Some(class::WARNING),
            Tone::Danger => Some(class::DANGER),
            Tone::Busy => Some(class::BUSY),
            Tone::Unset => Some(class::UNSET),
        }
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct PillProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub tone: Tone,
    /// No leading dot.
    #[prop_or_default]
    pub plain: bool,
    /// An icon leading the label in place of the dot, its own flex item.
    #[prop_or_default]
    pub icon: Option<Html>,
    /// Makes the pill a `<button>`, called when clicked.
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
    /// Only for a pill with `onclick`.
    #[prop_or_default]
    pub disabled: bool,
    /// `pill-button` without an `onclick`, for a `<button>` of the app's own
    /// that wears a pill's classes. A [`Pill`] is a button only with
    /// `onclick`.
    #[prop_or_default]
    pub button: bool,
    /// A native `title`: the full text of a cut label, or what it means.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// A `data-tip`.
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The label, cut with an ellipsis when the pill is out of room.
    #[prop_or_default]
    pub children: Html,
}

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
    pub fn classes(&self) -> Classes {
        classes!(
            class::PILL,
            self.tone.class(),
            self.plain.then_some(class::PLAIN),
            self.button.then_some(class::PILL_BUTTON)
        )
    }
}

impl PillProps {
    fn options(&self) -> PillFace {
        PillFace::default()
            .tone(self.tone)
            .plain(self.plain || self.icon.is_some())
            .button(self.button || self.onclick.is_some())
    }
}

/// A tinted label of one height, led by a dot in its tone. Its box does not
/// change with its tone or hover.
#[function_component]
pub fn Pill(props: &PillProps) -> Html {
    let class = classes!(props.options().classes(), props.class.clone());
    let (title, tip) = (props.title.clone(), props.tip.clone());
    let label = html! {
        <>
            if let Some(icon) = &props.icon {
                <span class={class::PILL_ICON} aria-hidden="true">{ icon.clone() }</span>
            }
            <span class={class::PILL_LABEL}>{ props.children.clone() }</span>
        </>
    };

    match &props.onclick {
        Some(onclick) => with_testid(
            html! {
                <button type="button" {class} {title} data-tip={tip}
                    disabled={props.disabled} onclick={onclick.clone()}>
                    { label }
                </button>
            },
            props.testid.clone(),
        ),
        None => with_testid(
            html! {
                <span {class} {title} data-tip={tip}>{ label }</span>
            },
            props.testid.clone(),
        ),
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct BadgeProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub tone: Tone,
    /// Filled with the tone (the accent unless set).
    #[prop_or_default]
    pub solid: bool,
    /// Over the top end corner of its positioned parent.
    #[prop_or_default]
    pub corner: bool,
    /// A native `title`: what the figure or text stands for.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// A `data-tip`.
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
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
    pub fn classes(&self) -> Classes {
        classes!(
            class::BADGE,
            self.solid.then_some(class::SOLID),
            self.corner.then_some(class::CORNER),
            self.tone.class()
        )
    }
}

impl BadgeProps {
    fn options(&self) -> BadgeFace {
        BadgeFace::default()
            .solid(self.solid)
            .corner(self.corner)
            .tone(self.tone)
    }
}

/// A short text or figure in a bordered pill, as wide as tall at least.
#[function_component]
pub fn Badge(props: &BadgeProps) -> Html {
    with_testid(
        html! {
            <span class={classes!(props.options().classes(), props.class.clone())}
                title={props.title.clone()} data-tip={props.tip.clone()}>
                { props.children.clone() }
            </span>
        },
        props.testid.clone(),
    )
}

/// A [`Dot`]'s classes: `dot`, its tone and `on` when filled.
pub fn dot(tone: Tone, on: bool) -> Classes {
    classes!(class::DOT, tone.class(), on.then_some(class::ON))
}

#[derive(Properties, PartialEq)]
pub struct DotProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub tone: Tone,
    /// Filled; otherwise an empty ring of the same box.
    #[prop_or(true)]
    pub on: bool,
    /// What it says to a screen reader; without one the dot is decoration.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// A native `title`, for a pointer resting on it.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// A `data-tip`.
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl Default for DotProps {
    fn default() -> Self {
        Self {
            class: Default::default(),
            tone: Default::default(),
            on: ::yew::html::IntoPropValue::into_prop_value(true),
            label: Default::default(),
            title: Default::default(),
            tip: Default::default(),
            testid: Default::default(),
        }
    }
}

/// A small status circle of `--dot-size`, filled or a ring in the same box.
#[function_component]
pub fn Dot(props: &DotProps) -> Html {
    with_testid(
        html! {
            <span class={classes!(dot(props.tone, props.on), props.class.clone())}
                role={props.label.is_some().then_some("img")}
                aria-label={props.label.clone()}
                aria-hidden={props.label.is_none().then_some("true")}
                title={props.title.clone()} data-tip={props.tip.clone()} />
        },
        props.testid.clone(),
    )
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
pub fn count(value: u32, hide_zero: bool) -> Classes {
    classes!(
        class::COUNT,
        (value == 0).then_some(class::ZERO),
        (value == 0 && hide_zero).then_some(class::HIDDEN)
    )
}

#[derive(Properties, PartialEq)]
pub struct CountProps {
    #[prop_or_default]
    pub class: Classes,
    pub value: u32,
    /// The largest value shown whole, above it `max+`. The count's box
    /// holds that many digits and a `+`, whatever it shows.
    #[prop_or(99)]
    pub max: u32,
    /// Hides a count of none without removing its box, so what is beside it
    /// does not move when the first one arrives.
    #[prop_or_default]
    pub hide_zero: bool,
    /// Drawn in its parent's ink on a tint of it, not muted on a grey fill:
    /// for a count inside a control whose fill changes (a selected button),
    /// so the figure keeps the control's own contrast.
    #[prop_or_default]
    pub inherit: bool,
    /// A native `title`: what is counted.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// A `data-tip`.
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl Default for CountProps {
    fn default() -> Self {
        Self {
            class: Default::default(),
            value: Default::default(),
            max: ::yew::html::IntoPropValue::into_prop_value(99),
            hide_zero: Default::default(),
            inherit: Default::default(),
            title: Default::default(),
            tip: Default::default(),
            testid: Default::default(),
        }
    }
}

/// A figure on a soft fill, its width reserved for `max`'s digits.
#[function_component]
pub fn Count(props: &CountProps) -> Html {
    let hidden = props.hide_zero && props.value == 0;
    let digits = props.max.to_string().len();

    with_testid(
        html! {
            <span class={classes!(
                    count(props.value, props.hide_zero),
                    props.inherit.then_some(class::INHERIT),
                    props.class.clone()
                )}
                style={format!("--count-digits: {digits}")}
                aria-hidden={hidden.then_some("true")}
                title={props.title.clone()} data-tip={props.tip.clone()}>
                { count_text(props.value, props.max) }
            </span>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(c: Classes) -> Vec<String> {
        c.into_iter().map(|c| c.to_string()).collect()
    }

    fn pill(tone: Tone, plain: bool, button: bool) -> Classes {
        PillFace::default()
            .tone(tone)
            .plain(plain)
            .button(button)
            .classes()
    }

    fn badge(tone: Tone, solid: bool, corner: bool) -> Classes {
        BadgeFace::default()
            .tone(tone)
            .solid(solid)
            .corner(corner)
            .classes()
    }

    fn render<C: BaseComponent>(props: C::Properties) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn every_tone_is_its_own_class() {
        let tones = [
            (Tone::Neutral, None),
            (Tone::Accent, Some(class::ACCENT)),
            (Tone::Success, Some(class::SUCCESS)),
            (Tone::Warning, Some(class::WARNING)),
            (Tone::Danger, Some(class::DANGER)),
            (Tone::Busy, Some(class::BUSY)),
            (Tone::Unset, Some(class::UNSET)),
        ];
        for (tone, expected) in tones {
            assert_eq!(tone.class(), expected);
            assert_eq!(
                names(pill(tone, false, false)),
                [Some(class::PILL), expected]
                    .into_iter()
                    .flatten()
                    .map(String::from)
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn a_pill_marks_plain_and_button() {
        assert_eq!(names(pill(Tone::Neutral, false, false)), [class::PILL]);
        assert_eq!(
            names(pill(Tone::Neutral, true, true)),
            [class::PILL, class::PLAIN, class::PILL_BUTTON]
        );
    }

    #[test]
    fn a_pill_icon_takes_the_dots_place() {
        let html = render::<Pill>(PillProps {
            icon: Some(html! { <svg /> }),
            children: html! { "Ready" },
            ..Default::default()
        });
        assert!(html.contains(class::PLAIN), "{html}");
        let icon = format!(
            "<span aria-hidden=\"true\" class=\"{}\"><svg",
            class::PILL_ICON
        );
        let at = html
            .find(&icon)
            .unwrap_or_else(|| panic!("no icon span in {html}"));
        let label = html.find(class::PILL_LABEL).expect("a label span");
        assert!(at < label, "{html}");

        let html = render::<Pill>(PillProps {
            children: html! { "Ready" },
            ..Default::default()
        });
        assert!(!html.contains(class::PLAIN), "{html}");
        assert!(!html.contains(class::PILL_ICON), "{html}");
    }

    #[test]
    fn a_badge_marks_solid_and_corner() {
        assert_eq!(names(badge(Tone::Neutral, false, false)), [class::BADGE]);
        assert_eq!(
            names(badge(Tone::Danger, true, true)),
            [class::BADGE, class::SOLID, class::CORNER, class::DANGER]
        );
    }

    #[test]
    fn a_dot_marks_on() {
        assert_eq!(
            names(dot(Tone::Success, false)),
            [class::DOT, class::SUCCESS]
        );
        assert_eq!(
            names(dot(Tone::Success, true)),
            [class::DOT, class::SUCCESS, class::ON]
        );
    }

    #[test]
    fn a_count_marks_zero_and_hidden() {
        assert_eq!(names(count(3, true)), [class::COUNT]);
        assert_eq!(names(count(0, false)), [class::COUNT, class::ZERO]);
        assert_eq!(
            names(count(0, true)),
            [class::COUNT, class::ZERO, class::HIDDEN]
        );
    }

    #[test]
    fn a_count_caps_at_its_max() {
        assert_eq!(count_text(0, 99), "0");
        assert_eq!(count_text(99, 99), "99");
        assert_eq!(count_text(100, 99), "99+");
        assert_eq!(count_text(5, 9), "5");
        assert_eq!(count_text(10, 9), "9+");
    }

    #[test]
    fn an_inheriting_count_takes_its_parents_ink() {
        let html = render::<Count>(yew::props!(CountProps {
            value: 2,
            inherit: true
        }));
        assert!(html.contains(class::INHERIT), "{html}");
        let html = render::<Count>(yew::props!(CountProps { value: 2 }));
        assert!(!html.contains(class::INHERIT), "{html}");
    }

    #[test]
    fn a_count_reserves_its_digits_and_a_hidden_one_keeps_its_box() {
        let html = render::<Count>(yew::props!(CountProps {
            value: 0,
            max: 1000,
            hide_zero: true
        }));
        assert!(html.contains("--count-digits: 4"), "{html}");
        assert!(html.contains(class::HIDDEN), "{html}");
        assert!(html.contains(">0<"), "{html}");
    }

    #[test]
    fn marks_carry_a_title_and_a_tip() {
        let title = || Some(AttrValue::from("Full text"));
        let tip = || Some(AttrValue::from("A tip"));
        let pages = [
            render::<Pill>(yew::props!(PillProps {
                title: title(),
                tip: tip()
            })),
            render::<Pill>(yew::props!(PillProps {
                title: title(),
                tip: tip(),
                onclick: Some(Callback::noop())
            })),
            render::<Badge>(yew::props!(BadgeProps {
                title: title(),
                tip: tip()
            })),
            render::<Dot>(yew::props!(DotProps {
                title: title(),
                tip: tip()
            })),
            render::<Count>(yew::props!(CountProps {
                value: 1,
                title: title(),
                tip: tip()
            })),
        ];
        for html in pages {
            assert!(html.contains("title=\"Full text\""), "{html}");
            assert!(html.contains("data-tip=\"A tip\""), "{html}");
        }
        let html = render::<Badge>(BadgeProps::default());
        assert!(!html.contains("title="), "{html}");
    }

    #[test]
    fn a_button_pill_has_its_class_without_on_click() {
        let classes = names(PillFace::default().button(true).classes());
        assert!(
            classes.contains(&class::PILL_BUTTON.to_string()),
            "{classes:?}"
        );
    }

    #[test]
    fn a_pill_with_on_click_is_a_button() {
        let html = render::<Pill>(yew::props!(PillProps {
            onclick: Some(Callback::noop()),
            children: html! { "Core" }
        }));
        assert!(html.starts_with("<button"), "{html}");
        let html = render::<Pill>(yew::props!(PillProps {
            children: html! { "Core" }
        }));
        assert!(html.starts_with("<span"), "{html}");
    }
}
