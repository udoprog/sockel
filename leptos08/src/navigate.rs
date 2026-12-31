//! Router-aware links: [`Navigate`], the context an app provides once so
//! that every sockel link navigates in the app, and [`plain_click`].

use leptos::ev::MouseEvent;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlAnchorElement};

/// A click on a link that the app's router takes over.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct NavigateRequest {
    /// The link's `href`, exactly as the component was given it.
    pub href: String,
    /// The click. Its default (loading the page) is already prevented.
    pub event: MouseEvent,
}

/// An app's router, provided once at its root with `provide_context`.
///
/// With it, a [plain click](plain_click) on a component's link is the
/// router's: the component prevents the default and calls it with the
/// `href`. A click that is not plain (a modifier key, the middle button, a
/// link to another origin, a new tab or a download) and a link to a fragment
/// only (`#…`) are left to the browser, as is every click a component's own
/// `on_click` prevents. Without the context, links are plain links.
#[derive(Clone, Copy)]
pub struct Navigate {
    on_navigate: Callback<NavigateRequest>,
}

impl Navigate {
    /// A router calling `f` with each link click it takes.
    pub fn new(f: impl Fn(NavigateRequest) + Send + Sync + 'static) -> Self {
        Self {
            on_navigate: Callback::new(f),
        }
    }

    /// Takes a click on a link to `href` when it is plain and `href` is not
    /// a fragment only: prevents the default and calls the router. Whether
    /// it took it. For an app's own anchors, with [`use_navigate`].
    pub fn follow(&self, href: &str, event: &MouseEvent) -> bool {
        if href.starts_with('#') || !plain_click(event) {
            return false;
        }

        event.prevent_default();
        self.on_navigate.try_run(NavigateRequest {
            href: href.to_owned(),
            event: event.clone(),
        });
        true
    }
}

/// The app's [`Navigate`], when it provides one.
pub fn use_navigate() -> Option<Navigate> {
    use_context::<Navigate>()
}

/// Whether a click on a link is a plain one, which an app may take as an
/// in-app navigation: the primary button with no modifier key, not
/// prevented already, on an `<a href>` (or inside one) to the page's own
/// origin that opens in the same tab (no `target` but `_self`) and is not a
/// `download`.
pub fn plain_click(event: &MouseEvent) -> bool {
    if event.default_prevented()
        || event.button() != 0
        || event.ctrl_key()
        || event.meta_key()
        || event.shift_key()
        || event.alt_key()
    {
        return false;
    }

    let Some(link) = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .and_then(|target| target.closest("a[href]").ok().flatten())
    else {
        return false;
    };

    if link.has_attribute("download") {
        return false;
    }

    let elsewhere = link
        .get_attribute("target")
        .is_some_and(|target| !(target.is_empty() || target.eq_ignore_ascii_case("_self")));

    if elsewhere {
        return false;
    }

    let Ok(link) = link.dyn_into::<HtmlAnchorElement>() else {
        return false;
    };

    web_sys::window()
        .and_then(|window| window.location().origin().ok())
        .is_some_and(|origin| origin == link.origin())
}
