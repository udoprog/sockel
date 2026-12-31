//! NavList (`style/_tabs.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::{class, use_navigate};

/// One entry of a [`NavList`].
#[derive(Clone)]
#[non_exhaustive]
pub struct NavItem {
    pub value: String,
    pub label: String,
    /// An icon the app supplies, before the label.
    pub icon: Option<ViewFn>,
    /// A link to this address, which the app's [`Navigate`](crate::Navigate)
    /// follows when it provides one; without one the entry is a button.
    pub href: Option<String>,
    pub disabled: bool,
    /// Its link's or button's `data-testid`.
    pub testid: Option<String>,
}

impl NavItem {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            href: None,
            disabled: false,
            testid: None,
        }
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    #[must_use]
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<String>) -> Self {
        self.testid = Some(testid.into());
        self
    }
}

/// A navigation list's classes.
pub fn nav_list() -> String {
    class::NAV_LIST.to_owned()
}

/// A side or settings navigation: a column of links or buttons, the current
/// one marked by `aria-current` and by colour and background, never weight.
#[component]
pub fn NavList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] items: Signal<Vec<NavItem>>,
    /// The current entry's value (`aria-current="page"`).
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Called with an entry's value when it is pressed.
    #[prop(into, optional)]
    on_select: Option<Callback<String>>,
    /// What the navigation is for (`aria-label` of the `nav`).
    #[prop(into)]
    label: Signal<String>,
    /// Below the phone breakpoint, the column folds into one row that
    /// scrolls sideways ([`class::FOLD`]).
    #[prop(into, optional)]
    fold: Signal<bool>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let navigate = use_navigate();
    let one = move |item: NavItem| {
        let of = item.value.clone();
        let current = move || (own(value).as_ref() == Some(&of)).then_some("page");
        let href = item.href.filter(|_| !item.disabled);
        let click = {
            let href = href.clone();
            move |e: MouseEvent| {
                if let Some(on_select) = on_select {
                    on_select.try_run(item.value.clone());
                }
                if let (Some(href), Some(navigate)) = (&href, navigate) {
                    navigate.follow(href, &e);
                }
            }
        };
        let content = view! {
            {item.icon.map(|icon| view! {
                <span class=class::NAV_ICON aria-hidden="true">{live(icon)}</span>
            })}
            <span class=class::NAV_LABEL>{item.label}</span>
        };
        let testid = custom_attribute(ATTR, item.testid);
        let entry = match href {
            Some(href) => view! {
                <a class=class::NAV_ITEM href=href aria-current={current} on:click={click}
                    {..testid}>
                    {content}
                </a>
            }
            .into_any(),
            None => view! {
                <button type="button" class=class::NAV_ITEM aria-current={current}
                    disabled=item.disabled on:click={click} {..testid}>
                    {content}
                </button>
            }
            .into_any(),
        };
        view! { <li>{entry}</li> }
    };
    let classes = move || classes!(nav_list(), get(fold).then_some(class::FOLD), own(class));
    view! {
        <nav class={classes} aria-label=move || get(label) {..custom_attribute(ATTR, text(testid))}>
            <ul class=class::NAV_LIST_ITEMS>
                {move || get(items).into_iter().map(one).collect_view()}
            </ul>
        </nav>
    }
}
