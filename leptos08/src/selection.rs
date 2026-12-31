//! SelectionBar and ActionRow (`style/_rows.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, own, text};
use crate::testid::ATTR;

class_options! {
    /// A [`SelectionBar`]'s classes, for markup that is not one: `idle` while
    /// nothing is picked, `inset` and `sticky`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SelectionBarBox {
        pub idle: bool,
        pub inset: bool,
        pub sticky: bool,
    }
}

impl SelectionBarBox {
    pub fn classes(&self) -> String {
        classes!(
            class::SELECTION_BAR,
            self.idle.then_some(class::IDLE),
            self.inset.then_some(class::INSET),
            self.sticky.then_some(class::STICKY)
        )
    }
}

/// The band under a list: the picked count, then the actions on them. It is
/// always in the page's flow at one height, hidden while nothing is picked,
/// so picking never moves the list. Events, such as `on:keydown`, reach it as
/// `on:`.
#[component]
pub fn SelectionBar(
    /// How many are picked; none leaves the bar's room, empty.
    #[prop(into)]
    count: Signal<usize>,
    /// The count as text ("3 selected").
    #[prop(into)]
    label: Signal<String>,
    /// Its sides level with a row list's rows.
    #[prop(into, optional)]
    inset: Signal<bool>,
    /// Stays at the bottom of its scroll container.
    #[prop(into, optional)]
    sticky: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The count's test id, on its span.
    #[prop(into, optional)]
    count_testid: MaybeProp<String>,
    /// Whether nothing is picked, when `count` cannot say (a count shown as
    /// a phrase); unset takes it from `count == 0`.
    #[prop(into, optional)]
    idle: MaybeProp<bool>,
    /// The actions on the picked rows.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = SelectionBarBox::default()
            .idle(own(idle).unwrap_or_else(|| get(count) == 0))
            .inset(get(inset))
            .sticky(get(sticky));
        classes!(options.classes(), own(class))
    };
    view! {
        <div class={classes} {..custom_attribute(ATTR, text(testid))}>
            <span class=class::SELECTION_BAR_COUNT role="status"
                {..custom_attribute(ATTR, text(count_testid))}>
                {move || get(label)}
            </span>
            {children.map(|children| children())}
        </div>
    }
}

class_options! {
    /// An [`ActionRow`]'s classes, for markup that is not one: `overlay` and
    /// `nowrap`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ActionRowBox {
        pub overlay: bool,
        pub nowrap: bool,
    }
}

impl ActionRowBox {
    pub fn classes(&self) -> String {
        classes!(
            class::ACTION_ROW,
            self.overlay.then_some(class::OVERLAY),
            self.nowrap.then_some(class::NOWRAP)
        )
    }
}

/// The actions that act on what stands above or around them, wrapping when
/// crowded. As an overlay it takes no room: it lies over its row's end.
#[component]
pub fn ActionRow(
    /// Over the end of the row it stands in, invisible and inert until the
    /// row is hovered or has focus.
    #[prop(into, optional)]
    overlay: Signal<bool>,
    /// One line, never shrinking.
    #[prop(into, optional)]
    nowrap: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = ActionRowBox::default()
            .overlay(get(overlay))
            .nowrap(get(nowrap));
        classes!(options.classes(), own(class))
    };
    view! { <div class={classes} {..custom_attribute(ATTR, text(testid))}>{children.map(|children| children())}</div> }
}
