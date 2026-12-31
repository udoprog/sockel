//! Chip, ChipToggle and ChipList (`style/_chip.scss`).

use crate::l10n::{id, use_phrases};
use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon, class, use_navigate};
use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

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
    pub fn classes(&self) -> String {
        classes!(
            class::CHIP,
            (!self.clickable).then_some(class::STATIC),
            self.media.then_some(class::LEAD_MEDIA),
            (self.icon && !self.media).then_some(class::LEAD_ICON),
            self.trim.then_some(class::TRIM)
        )
    }
}

/// A count's classes: `chip-count`, and `zero` for none.
pub fn chip_count(count: u32) -> String {
    classes!(class::CHIP_COUNT, (count == 0).then_some(class::ZERO))
}

/// A chip that is not a toggle: a link, a button or an item, led by an
/// avatar or an icon, an item removable by a cross. One height whatever it
/// holds, as a [`ChipToggle`]'s. Other events and attributes, such as a
/// `style` of custom properties, reach it as `on:` and `attr:`.
#[component]
pub fn Chip(
    /// Makes the chip a link, which the app's [`Navigate`](crate::Navigate)
    /// follows when it provides one.
    #[prop(into, optional)]
    href: Option<Signal<String>>,
    /// Makes the chip a `<button>`; with `href`, called when the link is
    /// clicked, before an app's [`Navigate`](crate::Navigate).
    #[prop(into, optional)]
    on_click: Option<Callback<MouseEvent>>,
    /// Only for a button.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Leads the chip in its round start (`lead-media`): an avatar or a
    /// portrait, sized by the chip (`--media-size`).
    #[prop(into, optional)]
    media: Option<ViewFn>,
    /// Leads the label (`lead-icon`): an icon in the muted ink.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// After the label and never cut with it: a number or a badge.
    #[prop(into, optional)]
    after: Option<ViewFn>,
    /// Gives a chip that is neither a link nor a button a remove cross,
    /// called when it is pressed.
    #[prop(into, optional)]
    on_remove: Option<Callback<MouseEvent>>,
    /// The cross's name and tooltip (`sockel-chip-remove-label`: "Remove").
    #[prop(into, optional)]
    remove_label: MaybeProp<String>,
    #[prop(into, optional)] remove_testid: MaybeProp<String>,
    /// A `data-tip`.
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    /// Cuts the label to the room its cell leaves (`trim`) rather than
    /// widening an auto table's column or a phone card.
    #[prop(optional)]
    trim: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The label, cut with an ellipsis when the chip is out of room.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let phrases = use_phrases();
    let navigate = use_navigate();
    let still = href.is_none() && on_click.is_none();
    let options = ChipFace::default()
        .clickable(!still)
        .media(media.is_some())
        .icon(icon.is_some())
        .trim(trim);
    let classes = move || classes!(options.classes(), own(class));

    let remove = on_remove.filter(|_| still).map(|on_remove| {
        let name = phrases.label(remove_label, id!("sockel-chip-remove-label"));
        view! {
            <button type="button" class=class::CHIP_REMOVE aria-label=move || get(name)
                data-tip=move || get(name)
                on:click=move |e| { on_remove.try_run(e); }
                {..custom_attribute(ATTR, text(remove_testid))}>
                <Icon glyph=Glyph::Close />
            </button>
        }
    });
    let children = children.map(|children| children());
    let children = if trim {
        view! { <span class=class::CHIP_TEXT>{children}</span> }.into_any()
    } else {
        children.into_any()
    };
    let content = view! {
        {media.map(|media| view! { <span class=class::CHIP_MEDIA>{media.run()}</span> })}
        {icon.map(|icon| view! { <span class=class::CHIP_ICON aria-hidden="true">{icon.run()}</span> })}
        <span class=class::CHIP_LABEL>{children}</span>
        {after.map(|after| after.run())}
        {remove}
    };
    let click = move |e: MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.try_run(e.clone());
        }
        if let (Some(href), Some(navigate)) = (href, navigate)
            && let Some(href) = href.try_get_untracked()
        {
            navigate.follow(&href, &e);
        }
    };

    match href {
        Some(href) => view! {
            <a href=move || get(href) class=classes data-tip=text(tip) on:click={click}
                {..custom_attribute(ATTR, text(testid))}>{content}</a>
        }
        .into_any(),
        None if on_click.is_some() => view! {
            <button type="button" class=classes data-tip=text(tip) disabled=is(disabled)
                on:click={click} {..custom_attribute(ATTR, text(testid))}>{content}</button>
        }
        .into_any(),
        None => view! {
            <span class=classes data-tip=text(tip) {..custom_attribute(ATTR, text(testid))}>{content}</span>
        }
        .into_any(),
    }
}

/// A filter chip: a toggle button of one height, its label and optional
/// count, the same box on or off.
#[component]
pub fn ChipToggle(
    /// Whether the filter is on (`aria-pressed`): marked by its fill, never
    /// its weight.
    #[prop(into)]
    on: Signal<bool>,
    /// How many items it filters to, in a field two figures wide.
    #[prop(into, optional)]
    count: MaybeProp<u32>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Called with the new state when clicked.
    #[prop(into)]
    on_toggle: Callback<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The label, cut with an ellipsis when the chip is out of room.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let count =
        move || own(count).map(|count| view! { <span class=chip_count(count)>{count}</span> });
    view! {
        <button type="button" class=move || classes!(class::CHIP, own(class))
            aria-pressed=move || get(on).to_string()
            disabled=is(disabled)
            on:click=move |_| {
                on_toggle.try_run(!on.try_get_untracked().unwrap_or_default());
            }
            {..custom_attribute(ATTR, text(testid))}>
            <span class=class::CHIP_LABEL>{children.map(|children| children())}</span>
            {count}
        </button>
    }
}

/// Chips that wrap, in a row at least one chip high, so an empty list
/// does not collapse and grow as chips arrive.
#[component]
pub fn ChipList(
    /// What the chips filter (`aria-label`).
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div role="group" class=move || classes!(class::CHIP_LIST, own(class))
            aria-label=move || get(label)>
            {children.map(|children| children())}
        </div>
    }
}
