//! EmptyState (`style/_notices.scss`).

use crate::class;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

/// An empty state's classes: `empty-state`, `compact` for one row.
pub fn empty_state(compact: bool) -> String {
    classes!(class::EMPTY_STATE, compact.then_some(class::COMPACT))
}

/// What stands where a list or page has nothing: an icon, a title, a hint
/// and actions. Compact, it is one row high whatever it says, its text cut.
#[component]
pub fn EmptyState(
    /// What there is none of; left out when empty (the hint alone then says it).
    #[prop(into)]
    title: Signal<String>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    /// The icon is its own picture: no box, disc or fill round it, and no gap below.
    #[prop(into, optional)]
    bare_icon: Signal<bool>,
    /// What to do about it.
    #[prop(into, optional)]
    hint: Option<ViewFn>,
    /// One row high (`--control-height`), for inside a list or a table.
    #[prop(into, optional)]
    compact: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The actions (buttons), after the text.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let icon = icon.map(|icon| {
        let classes = move || {
            classes!(
                class::EMPTY_STATE_ICON,
                get(bare_icon).then_some(class::BARE)
            )
        };
        view! { <span class=classes aria-hidden="true">{live(icon)}</span> }
    });
    let title = move || {
        Some(get(title))
            .filter(|title| !title.is_empty())
            .map(|title| view! { <p class=class::EMPTY_STATE_TITLE>{title}</p> })
    };
    view! {
        <div class=move || classes!(empty_state(get(compact)), own(class)) {..custom_attribute(ATTR, text(testid))}>
            {icon}
            {title}
            {hint.map(|hint| view! { <p class=class::EMPTY_STATE_HINT>{live(hint)}</p> })}
            {children.map(|children| view! { <div class=class::EMPTY_STATE_ACTIONS>{children()}</div> })}
        </div>
    }
}
