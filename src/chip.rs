//! Chip, ChipToggle and ChipList (`style/_chip.scss`).

use crate::l10n::id;
use crate::l10n::use_phrases_with;
use crate::l10n::{CATALOG, label};
use crate::testid::with_testid;
use crate::{Glyph, Icon, class};
use yew::prelude::*;

#[derive(Properties, Default, PartialEq)]
pub struct ChipProps {
    #[prop_or_default]
    pub class: Classes,
    /// Makes the chip a link, which the app's [`Navigate`](crate::Navigate)
    /// follows when it provides one.
    #[prop_or_default]
    pub href: Option<AttrValue>,
    /// Makes the chip a `<button>`; with `href`, called when the link is
    /// clicked, before an app's [`Navigate`](crate::Navigate).
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
    /// Only for a button.
    #[prop_or_default]
    pub disabled: bool,
    /// Leads the chip in its round start (`lead-media`): an avatar or a
    /// portrait, sized by the chip (`--media-size`, which an `Avatar`
    /// takes) with an even `$chip-media-inset` ring.
    #[prop_or_default]
    pub media: Option<Html>,
    /// Leads the label (`lead-icon`): an icon in the muted ink,
    /// `$chip-icon-inset` from the edge when set.
    #[prop_or_default]
    pub icon: Option<Html>,
    /// After the label and never cut with it: a number or a badge.
    #[prop_or_default]
    pub after: Html,
    /// Gives a chip that is neither a link nor a button a remove cross,
    /// called when it is pressed.
    #[prop_or_default]
    pub on_remove: Option<Callback<MouseEvent>>,
    /// The cross's name and tooltip (`sockel-chip-remove-label`: "Remove").
    #[prop_or_default]
    pub remove_label: Option<AttrValue>,
    #[prop_or_default]
    pub remove_testid: Option<AttrValue>,
    /// A `data-tip`.
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    /// Custom properties the app's class reads (a colour).
    #[prop_or_default]
    pub style: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// More `data-*` attributes (`("data-group", ..)`) the app's code reads.
    #[prop_or_default]
    pub data: Vec<(&'static str, AttrValue)>,
    /// Cuts the label to the room its cell leaves (`trim`) rather than
    /// widening an auto table's column or a phone card.
    #[prop_or_default]
    pub trim: bool,
    /// The label, cut with an ellipsis when the chip is out of room.
    #[prop_or_default]
    pub children: Html,
}

class_options! {
    /// A [`Chip`]'s classes, for markup that is not one: `chip`, `static`
    /// unless `clickable` (a link or a button), `lead-media` with `media`,
    /// `lead-icon` with an `icon` and no `media`, and `trim`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ChipFace {
        pub clickable: bool,
        pub media: bool,
        pub icon: bool,
        pub trim: bool,
    }
}

impl ChipFace {
    pub fn classes(&self) -> Classes {
        classes!(
            class::CHIP,
            (!self.clickable).then_some(class::STATIC),
            self.media.then_some(class::LEAD_MEDIA),
            (self.icon && !self.media).then_some(class::LEAD_ICON),
            self.trim.then_some(class::TRIM)
        )
    }
}

impl ChipProps {
    fn options(&self) -> ChipFace {
        ChipFace::default()
            .clickable(self.href.is_some() || self.onclick.is_some())
            .media(self.media.is_some())
            .icon(self.icon.is_some())
            .trim(self.trim)
    }
}

/// A chip that is not a toggle: a link, a button or an item, led by an
/// avatar or an icon, an item removable by a cross. One height whatever it
/// holds, as a [`ChipToggle`]'s.
#[function_component]
pub fn Chip(props: &ChipProps) -> Html {
    let phrases = use_phrases_with(&CATALOG);
    let navigate = crate::use_navigate();
    let still = props.href.is_none() && props.onclick.is_none();
    let class = classes!(props.options().classes(), props.class.clone());

    let remove = props.on_remove.as_ref().filter(|_| still).map(|on_remove| {
        let name = label(&phrases, &props.remove_label, id!("sockel-chip-remove-label"));

        with_testid(html! {
            <button type="button" class={class::CHIP_REMOVE} aria-label={name.clone()} data-tip={name} onclick={on_remove.clone()}>
                <Icon glyph={Glyph::Close} />
            </button>
        }, props.remove_testid.clone())
    });

    let content = html! {
        <>
            { for props.media.clone().map(|media| html! { <span class={class::CHIP_MEDIA}>{ media }</span> }) }
            { for props.icon.clone().map(|icon| html! { <span class={class::CHIP_ICON} aria-hidden="true">{ icon }</span> }) }
            <span class={class::CHIP_LABEL}>
                if props.trim {
                    <span class={class::CHIP_TEXT}>{ props.children.clone() }</span>
                } else {
                    { props.children.clone() }
                }
            </span>
            { props.after.clone() }
            { for remove }
        </>
    };

    let (testid, tip, style) = (props.testid.clone(), props.tip.clone(), props.style.clone());
    let mut node = match (&props.href, &props.onclick) {
        (Some(href), onclick) => with_testid(
            html! {
                <a href={href.clone()} {class} {style} data-tip={tip}
                    onclick={crate::navigate::link_click(onclick.clone(), Some(href), navigate.as_ref())}>{ content }</a>
            },
            testid,
        ),
        (None, Some(onclick)) => with_testid(
            html! {
                <button type="button" {class} {style} data-tip={tip}
                    disabled={props.disabled} onclick={onclick.clone()}>{ content }</button>
            },
            testid,
        ),
        (None, None) => with_testid(
            html! {
                <span {class} {style} data-tip={tip}>{ content }</span>
            },
            testid,
        ),
    };

    if let Html::VTag(tag) = &mut node {
        for (name, value) in &props.data {
            std::rc::Rc::make_mut(tag).add_attribute(name, value.clone());
        }
    }

    node
}

#[derive(Properties, Default, PartialEq)]
pub struct ChipToggleProps {
    #[prop_or_default]
    pub class: Classes,
    /// Whether the filter is on (`aria-pressed`): marked by its fill, never
    /// its weight.
    pub on: bool,
    /// How many items it filters to, in a field two figures wide.
    #[prop_or_default]
    pub count: Option<u32>,
    #[prop_or_default]
    pub disabled: bool,
    /// Called with the new state when clicked.
    pub on_toggle: Callback<bool>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The label, cut with an ellipsis when the chip is out of room.
    #[prop_or_default]
    pub children: Html,
}

/// A count's classes: `chip-count`, and `zero` for none.
pub fn chip_count(count: u32) -> Classes {
    classes!(class::CHIP_COUNT, (count == 0).then_some(class::ZERO))
}

/// A filter chip: a toggle button of one height, its label and optional
/// count, the same box on or off.
#[function_component]
pub fn ChipToggle(props: &ChipToggleProps) -> Html {
    let onclick = {
        let on_toggle = props.on_toggle.clone();
        let on = props.on;
        Callback::from(move |_: MouseEvent| on_toggle.emit(!on))
    };

    with_testid(
        html! {
            <button type="button" class={classes!(class::CHIP, props.class.clone())}
                aria-pressed={props.on.to_string()}
                disabled={props.disabled}
                {onclick}>
                <span class={class::CHIP_LABEL}>{ props.children.clone() }</span>
                { for props.count.map(|count| html! { <span class={chip_count(count)}>{ count }</span> }) }
            </button>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct ChipListProps {
    #[prop_or_default]
    pub class: Classes,
    /// What the chips filter (`aria-label`).
    pub label: AttrValue,
    #[prop_or_default]
    pub children: Html,
}

/// Chips that wrap, in a row at least one chip high, so an empty list
/// does not collapse and grow as chips arrive.
#[function_component]
pub fn ChipList(props: &ChipListProps) -> Html {
    html! {
        <div role="group" class={classes!(class::CHIP_LIST, props.class.clone())}
            aria-label={props.label.clone()}>
            { props.children.clone() }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_of_none_is_zero() {
        let names = |c: Classes| c.into_iter().map(|c| c.to_string()).collect::<Vec<_>>();
        assert_eq!(names(chip_count(3)), [class::CHIP_COUNT]);
        assert_eq!(names(chip_count(0)), [class::CHIP_COUNT, class::ZERO]);
    }

    fn render(props: ChipProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Chip>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn an_item_chip_is_static_and_a_link_is_not() {
        let names = |p: ChipProps| {
            p.options()
                .classes()
                .into_iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
        };
        let href = || Some(AttrValue::from("/x"));
        let lead = || Some(Html::default());
        assert_eq!(names(ChipProps::default()), [class::CHIP, class::STATIC]);
        assert_eq!(
            names(ChipProps {
                href: href(),
                ..Default::default()
            }),
            [class::CHIP]
        );
        assert_eq!(
            names(ChipProps {
                href: href(),
                media: lead(),
                icon: lead(),
                ..Default::default()
            }),
            [class::CHIP, class::LEAD_MEDIA]
        );
        assert_eq!(
            names(ChipProps {
                onclick: Some(Callback::noop()),
                icon: lead(),
                trim: true,
                ..Default::default()
            }),
            [class::CHIP, class::LEAD_ICON, class::TRIM]
        );

        let link = render(yew::props!(ChipProps {
            href: Some(AttrValue::from("/x")),
            media: Some(html! { <img alt="" /> }),
            children: html! { "Ada" }
        }));
        assert!(link.starts_with("<a href=\"/x\""), "{link}");
        assert!(!link.contains(class::STATIC), "{link}");
        assert!(link.contains(class::LEAD_MEDIA), "{link}");
        assert!(link.contains(class::CHIP_MEDIA), "{link}");
    }

    #[test]
    fn an_item_chip_has_a_named_cross() {
        let item = render(yew::props!(ChipProps {
            on_remove: Some(Callback::noop()),
            remove_label: Some(AttrValue::from("Remove Ada")),
            remove_testid: Some(AttrValue::from("x")),
            data: vec![("data-group", AttrValue::from("g"))],
            children: html! { "Ada" }
        }));
        assert!(item.starts_with("<span"), "{item}");
        assert!(item.contains("data-group=\"g\""), "{item}");
        assert!(item.contains(class::CHIP_REMOVE), "{item}");
        assert!(item.contains("aria-label=\"Remove Ada\""), "{item}");

        let link = render(yew::props!(ChipProps {
            href: Some(AttrValue::from("/x")),
            on_remove: Some(Callback::noop()),
            children: html! { "Ada" }
        }));
        assert!(!link.contains(class::CHIP_REMOVE), "{link}");
    }

    #[test]
    fn a_trimmed_chip_wraps_its_text() {
        let plain = render(yew::props!(ChipProps {
            children: html! { "Ada" }
        }));
        assert!(!plain.contains(class::TRIM), "{plain}");
        assert!(!plain.contains(class::CHIP_TEXT), "{plain}");

        let trimmed = render(yew::props!(ChipProps {
            trim: true,
            children: html! { "Ada" }
        }));
        assert!(trimmed.contains(class::TRIM), "{trimmed}");
        assert!(
            trimmed.contains(&format!("<span class=\"{}\">Ada</span>", class::CHIP_TEXT)),
            "{trimmed}"
        );
    }

    #[test]
    fn a_chip_reports_its_state_and_count() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<ChipToggle>::with_props(yew::props!(ChipToggleProps {
                on: true,
                count: Some(4),
                on_toggle: Callback::noop(),
                children: html! { "Mine" }
            }))
            .hydratable(false)
            .render(),
        );
        assert!(html.contains("aria-pressed=\"true\""), "{html}");
        assert!(html.contains(">4<"), "{html}");
    }
}
