//! The overlay layer: [`OverlayHost`], the [`Overlays`] it provides, and
//! the fallback without one (`style/_popover.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use send_wrapper::SendWrapper;
use wasm_bindgen::JsCast;
use web_sys::Element;

use crate::field_context::FieldSlot;
use crate::layer::{Layer, ScrollLock, Stack};
use crate::listener::Listener;
use crate::local::hold;
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{ElementRef, class};

/// The id of the fallback overlay layer, the last child of `<body>`.
pub const OVERLAY_ID: &str = class::OVERLAY;

/// Where overlays render and their stack: an [`OverlayHost`]'s, or without
/// one the fallback, a layer at the end of `<body>` with one stack per page.
/// Get it with [`use_overlays`].
#[derive(Clone, Debug)]
pub struct Overlays {
    host: Host,
    /// None on a server, where nothing opens.
    stack: Option<SendWrapper<Stack>>,
}

#[derive(Clone, Copy, Debug)]
enum Host {
    /// The fallback's `#sockel-overlay`, made on first use.
    Body,
    Element(ElementRef),
    InPlace,
}

thread_local! {
    static FALLBACK: Stack = Stack::default();
}

impl Overlays {
    fn new(host: Host, stack: impl FnOnce() -> Stack) -> Self {
        Self {
            host,
            stack: cfg!(target_arch = "wasm32").then(|| SendWrapper::new(stack())),
        }
    }

    /// Without an [`OverlayHost`].
    pub fn fallback() -> Self {
        Self::new(Host::Body, || FALLBACK.with(Clone::clone))
    }

    /// Overlays that render where they stand, on a server too, as in a page
    /// that is never hydrated or a test of its markup: `provide_context` them.
    pub fn in_place() -> Self {
        Self::new(Host::InPlace, Stack::default)
    }

    /// `content` rendered in the overlay layer for as long as what calls this
    /// is there, so no scrolling or clipping box around its owner cuts it.
    /// Its events bubble through the layer, not through its owner. Nothing on
    /// a server but for [`Overlays::in_place`].
    pub fn portal<V>(&self, content: impl FnOnce() -> V + Send + 'static) -> AnyView
    where
        V: IntoView + 'static,
    {
        // What opens beside or over a field's control is not that control.
        let content = move || {
            let slot = FieldSlot { field: None };
            view! { <Provider value=slot>{content()}</Provider> }.into_any()
        };
        let host = match self.host {
            Host::InPlace => return content(),
            Host::Body => None,
            Host::Element(host) => Some(host),
        };
        let mut content = Some(content);
        // Not before what a server rendered is hydrated.
        Effect::new(move |_| {
            let host = match host {
                Some(host) => host.get_untracked(),
                None => body_host(),
            };
            let (Some(host), Some(content)) = (host, content.take()) else {
                return;
            };
            let mut shown = untrack(content).build();
            shown.mount(&host, None);
            let shown = SendWrapper::new(shown);
            on_cleanup(move || shown.take().unmount());
        });
        ().into_any()
    }

    /// Whether anything but a tip is open on this stack: a popover, menu,
    /// list or dialog, or an overlay of the app's own ([`use_overlay`]). An
    /// app's own keyboard shortcuts can stand aside while one is.
    pub fn any_open(&self) -> bool {
        self.stack
            .as_ref()
            .is_some_and(|stack| stack.borrow().any_open())
    }

    fn stack(&self) -> Stack {
        self.stack
            .as_ref()
            .map(|stack| (**stack).clone())
            .unwrap_or_default()
    }

    pub(crate) fn layer(&self) -> Layer {
        Layer::open(&self.stack(), false)
    }

    pub(crate) fn tip_layer(&self) -> Layer {
        Layer::open(&self.stack(), true)
    }

    pub(crate) fn lock_scroll(&self) -> ScrollLock {
        ScrollLock::take()
    }
}

/// The fallback layer, made on first use.
fn body_host() -> Option<Element> {
    let document = web_sys::window()?.document()?;
    if let Some(host) = document.get_element_by_id(OVERLAY_ID) {
        return Some(host);
    }
    let host = document.create_element("div").ok()?;
    host.set_id(OVERLAY_ID);
    host.set_class_name(class::OVERLAY_HOST);
    document.body()?.append_child(&host).ok()?;
    Some(host)
}

/// The nearest [`OverlayHost`]'s overlays, or the fallback without one.
pub fn use_overlays() -> Overlays {
    use_context::<Overlays>().unwrap_or_else(Overlays::fallback)
}

/// Puts an overlay of the app's own (a full-screen panel, a drawer) on the
/// stack while `open`, so the overlays opened over it close first: Escape
/// calls `on_escape` only while nothing opened after it is open, and not
/// when an element in it acted on the key itself (prevented its default).
pub fn use_overlay<M>(
    open: impl Into<Signal<bool>>,
    on_escape: impl IntoReactiveValue<Callback<()>, M>,
) {
    let (open, on_escape) = (open.into(), on_escape.into_reactive_value());
    let overlays = SendWrapper::new(use_overlays());
    let open = Memo::new(move |_| get(open));
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let layer = overlays.layer();
        hold(Listener::new(document.into(), "keydown", false, move |e| {
            let e = e.unchecked_ref::<web_sys::KeyboardEvent>();
            if e.key() == "Escape" && !e.default_prevented() && layer.is_top() {
                on_escape.try_run(());
            }
        }));
    });
}

/// A host's classes: `overlay-host` and the app's.
pub fn overlay_host(classes: &str) -> String {
    classes!(class::OVERLAY_HOST, classes)
}

/// Where the overlays of everything inside it render: a layer after its
/// children, so they inherit what the element it stands in sets (colours,
/// theme), with their own stack, so Escape and a press outside close the
/// innermost. Optional: without one, overlays use a layer at the end of
/// `<body>`. It adds no box of its own.
///
/// An overlay of the app's own renders in it with
/// [`use_overlays`]`().portal(..)`, rather than finding the host in the
/// DOM, and [`place`](crate::place) or [`place_fit`](crate::place_fit)
/// put it beside its anchor.
#[component]
pub fn OverlayHost(
    /// On the host element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let host = ElementRef::new();
    // One app keeps one stack, that of the provider it is inside.
    let outer = use_context::<Overlays>();
    let overlays = Overlays::new(Host::Element(host), || {
        outer.map(|outer| outer.stack()).unwrap_or_default()
    });
    view! {
        <Provider value=overlays>{children.map(|children| children())}</Provider>
        <div node_ref=host class=move || overlay_host(&own(class).unwrap_or_default()) {..custom_attribute(ATTR, text(testid))}></div>
    }
}
