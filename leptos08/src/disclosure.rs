//! Disclosure (`style/_disclosure.scss`).

use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{Glyph, HeadLevel, Icon, class};
use leptos::attr::custom::custom_attribute;
use leptos::html::custom;
use leptos::prelude::*;

/// A disclosure's toggle: `heading` when it is in one.
pub fn disclosure_summary(heading: bool) -> String {
    classes!(class::DISCLOSURE_SUMMARY, heading.then_some(class::HEADING))
}

/// A disclosure's classes: `disclosure`, and `open` while its body shows.
pub fn disclosure(open: bool) -> String {
    classes!(class::DISCLOSURE, open.then_some(class::OPEN))
}

/// A summary row that toggles its body (`aria-expanded`). The row is one
/// height shut or open: the mark turns inside its box, and the summary
/// is cut to one line, so only the body adds height.
#[component]
pub fn Disclosure(
    #[prop(into)] title: ViewFn,
    /// What the section holds, beside the title while it is shut.
    #[prop(into, optional)]
    summary: Option<ViewFn>,
    /// Controls at the row's end, outside the toggle.
    #[prop(into, optional)]
    actions: Option<ViewFn>,
    /// Whether the body shows, held by the caller (who sets it from
    /// `on_toggle`). Ignored with `default_open`.
    #[prop(into, optional)]
    open: Signal<bool>,
    /// Holds its own state, starting open or shut as given: a section the
    /// app need not track. `open` is then ignored; `on_toggle` still hears
    /// each change.
    #[prop(optional)]
    default_open: Option<bool>,
    /// Called with the state a press asks for.
    #[prop(into, optional)]
    on_toggle: Option<Callback<bool>>,
    /// The body's id, which the toggle's `aria-controls` names.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// The toggle in a heading of this level, its title at a list head's
    /// size: a section whose title is a heading.
    #[prop(optional)]
    level: Option<HeadLevel>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let held = RwSignal::new(default_open.unwrap_or_default());
    let open = match default_open {
        Some(_) => held.into(),
        None => open,
    };
    let click = move |_| {
        let next = !open.try_get_untracked().unwrap_or_default();
        held.try_set(next);
        if let Some(on_toggle) = on_toggle {
            on_toggle.try_run(next);
        }
    };
    let detail = move || {
        summary.clone().filter(|_| !get(open)).map(|summary| {
            view! { <span class=class::DISCLOSURE_DETAIL>{summary.run()}</span> }
        })
    };
    let row = view! {
        <button type="button" class=disclosure_summary(level.is_some())
            aria-expanded=move || get(open).to_string()
            aria-controls=move || own(id).filter(|_| get(open))
            disabled=is(disabled) on:click={click}>
            <span class=move || classes!(class::DISCLOSURE_MARK, get(open).then_some(class::OPEN))
                aria-hidden="true">
                <Icon glyph=Glyph::ChevronRight />
            </span>
            <span class=class::DISCLOSURE_TITLE>{title.run()}</span>
            {detail}
        </button>
    };
    let heading = match level {
        Some(level) => custom(level.tag())
            .class(class::DISCLOSURE_HEADING)
            .child(row)
            .into_any(),
        None => row.into_any(),
    };
    let body = move || {
        get(open).then(|| {
            view! {
                <div class=class::DISCLOSURE_BODY id=text(id)>
                    {children.as_ref().map(|children| children())}
                </div>
            }
        })
    };
    view! {
        <div class=move || classes!(disclosure(get(open)), own(class)) {..custom_attribute(ATTR, text(testid))}>
            <div class=class::DISCLOSURE_HEAD>
                {heading}
                <span class=class::DISCLOSURE_ACTIONS>{actions.map(|actions| actions.run())}</span>
            </div>
            {body}
        </div>
    }
}
