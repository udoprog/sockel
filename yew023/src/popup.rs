//! A popup while it is open: its place, its dismissal and the focus.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::follow::Follow;
use crate::layer::Layer;
use crate::leaving::Shown;
use crate::listener::Listener;
use crate::modal::focus;
use crate::placement::{
    Dismiss, Fit, Placed, PopoverAlign, Rect, Side, clippers, focus_lost, hands_back,
    natural_height, out_of_sight, place_kept, placement_bounds,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, Node};

/// An open popover's Escape, for the keys of its anchor and surface: they
/// reach the app's handlers on their ancestors before the document, so Escape
/// is taken there and its default prevented, letting those handlers check
/// `defaultPrevented`.
#[derive(Clone, Default)]
pub(crate) struct Escape(Rc<RefCell<Option<Keyed>>>);

type Keyed = Rc<dyn Fn(&web_sys::Event)>;

impl Escape {
    pub(crate) fn on(&self, e: &web_sys::KeyboardEvent) {
        let keyed = self.0.borrow().clone();
        if let Some(keyed) = keyed {
            keyed(e);
        }
    }
}

/// How a popup stands beside its anchor.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Stance {
    pub(crate) side: Side,
    pub(crate) align: PopoverAlign,
    pub(crate) fit: Fit,
    /// A selector for the anchor's ancestor it stays inside.
    pub(crate) within: Option<String>,
    /// It never keeps what is beneath it from being dismissed.
    pub(crate) tip: bool,
}

/// Finds an element that may come late or be replaced.
pub(crate) type Find = Rc<dyn Fn() -> Option<Element>>;

/// What had the focus, and whether it was ever inside, kept while an open
/// popup is placed anew.
pub(crate) struct Kept {
    opener: Option<HtmlElement>,
    inside: bool,
}

/// Disconnected when dropped.
struct Resizes {
    observer: web_sys::ResizeObserver,
    _resized: Closure<dyn Fn()>,
}

impl Drop for Resizes {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// A popup while it is open: placed before it is seen and as anything moves,
/// dismissed by a press outside or Escape while nothing opened after it.
pub(crate) struct Popup {
    anchor: Find,
    popover: Find,
    /// Why it was dismissed: whether that returns focus.
    refocus: Rc<Cell<Option<bool>>>,
    /// Whether focus or a press was ever inside it.
    inside: Rc<Cell<bool>>,
    /// What had focus inside the anchor (the button of a row it lines up
    /// with), to hand focus back to rather than the anchor.
    opener: Option<HtmlElement>,
    /// What its exit plays on once closed; a tip just goes.
    shown: Option<Shown>,
    escape: Escape,
    held: Vec<Listener>,
    /// Told as the anchor moves with what is around it.
    follow: Option<Follow>,
    resizes: Option<Resizes>,
}

impl Popup {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn open(
        anchor: Find,
        popover: Find,
        stance: Stance,
        layer: Layer,
        escape: Escape,
        kept: Option<Kept>,
        placed: impl Fn(Placed) + 'static,
        dismiss: impl Fn(Dismiss) + 'static,
    ) -> Self {
        let Stance {
            side,
            align,
            fit,
            within,
            tip,
        } = stance;
        let refocus = Rc::new(Cell::new(None::<bool>));
        let inside = Rc::new(Cell::new(false));
        let mut held: Vec<Listener> = Vec::new();
        let mut resizes = None;
        let mut shown = None;
        let dismiss: Rc<dyn Fn(Dismiss)> = {
            let refocus = refocus.clone();
            Rc::new(move |why: Dismiss| {
                refocus.set(Some(why.returns_focus()));
                dismiss(why);
            })
        };

        let mut opener = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element())
            .filter(|a| anchor().is_some_and(|n| n.contains(Some(a))))
            .and_then(|a| a.dyn_into::<HtmlElement>().ok());
        if let Some(kept) = kept {
            opener = kept.opener;
            inside.set(kept.inside);
        }
        if let Some(element) = popover() {
            shown = (!tip).then(|| Shown::of(element.clone())).flatten();
            for kind in ["focusin", "pointerdown"] {
                let inside = inside.clone();
                held.push(Listener::new(
                    element.clone().into(),
                    kind,
                    true,
                    move |_| inside.set(true),
                ));
            }
        }
        let layer = Rc::new(layer);
        let clipped = anchor().map(|a| clippers(&a)).unwrap_or_default();
        let measure: Rc<dyn Fn()> = {
            let (anchor, popover) = (anchor.clone(), popover.clone());
            let (dismiss, clipped) = (dismiss.clone(), clipped.clone());
            let last = Cell::new(None::<Placed>);
            let gone = Cell::new(false);
            Rc::new(move || {
                let pop = popover().and_then(|p| p.dyn_into::<HtmlElement>().ok());
                let (Some(at), Some(pop)) = (anchor(), pop) else {
                    return;
                };
                let Some(bounds) = placement_bounds(&at, within.as_deref()) else {
                    return;
                };
                // Its anchor scrolled away or hidden: nothing to stand
                // beside, so it goes.
                if out_of_sight(&at, &clipped) {
                    if !gone.replace(true) {
                        dismiss(Dismiss::Outside);
                    }
                    return;
                }
                let height = natural_height(
                    f64::from(pop.offset_height()),
                    f64::from(pop.client_height()),
                    f64::from(pop.scroll_height()),
                    last.get().map(|l| l.max_height),
                );
                let size = (f64::from(pop.offset_width()), height);
                let kept = last.get().map(|l| l.side);
                let next = place_kept(Rect::of(&at), size, bounds, side, align, fit, kept);
                if last.get().is_none_or(|l| !l.near(&next)) {
                    last.set(Some(next));
                    placed(next);
                }
            })
        };
        measure();

        if let Some(window) = web_sys::window() {
            for kind in ["scroll", "resize"] {
                let measure = measure.clone();
                held.push(Listener::new(
                    window.clone().into(),
                    kind,
                    true,
                    move |_| measure(),
                ));
            }
            if let Some(document) = window.document() {
                let pressed = {
                    let (anchor, popover) = (anchor.clone(), popover.clone());
                    let (dismiss, layer) = (dismiss.clone(), layer.clone());
                    move |e: web_sys::Event| {
                        if !layer.is_top() {
                            return;
                        }
                        let target = e.target().and_then(|t| t.dyn_into::<Node>().ok());
                        let within =
                            |e: Option<Element>| e.is_some_and(|e| e.contains(target.as_ref()));
                        if let Some(why) = Dismiss::for_press(within(anchor()), within(popover())) {
                            dismiss(why);
                        }
                    }
                };
                held.push(Listener::new(
                    document.clone().into(),
                    "pointerdown",
                    true,
                    pressed,
                ));
                let keyed: Keyed = Rc::new(move |e: &web_sys::Event| {
                    // Not when what has the focus took the key (a search
                    // field clearing its text).
                    if !layer.is_top() || e.default_prevented() {
                        return;
                    }
                    // Only keydown reaches here; unchecked, as an event from
                    // another frame fails `instanceof`.
                    let e = e.unchecked_ref::<web_sys::KeyboardEvent>();
                    // An input method's own keys.
                    if e.is_composing() {
                        return;
                    }
                    if let Some(why) = Dismiss::for_key(&e.key()) {
                        e.prevent_default();
                        dismiss(why);
                    }
                });
                *escape.0.borrow_mut() = Some(keyed.clone());
                held.push(Listener::active(
                    document.into(),
                    "keydown",
                    false,
                    move |e| keyed(&e),
                ));
            }
        }

        let follow = anchor().map(|at| {
            let measure = measure.clone();
            Follow::new(at, move || measure())
        });
        let resized = Closure::<dyn Fn()>::new(move || measure());
        if let Ok(observer) = web_sys::ResizeObserver::new(resized.as_ref().unchecked_ref()) {
            for element in [anchor(), popover()].into_iter().flatten().chain(clipped) {
                observer.observe(&element);
            }
            resizes = Some(Resizes {
                observer,
                _resized: resized,
            });
        }

        Self {
            anchor,
            popover,
            refocus,
            inside,
            opener,
            shown,
            escape,
            held,
            follow,
            resizes,
        }
    }

    fn end(&mut self) {
        self.escape.0.borrow_mut().take();
        self.held.clear();
        self.follow.take();
        self.resizes.take();
    }

    /// Ends it to be opened anew, as when its side changes.
    pub(crate) fn pause(mut self) -> Kept {
        self.end();
        Kept {
            opener: self.opener,
            inside: self.inside.get(),
        }
    }

    /// Closes it, handing focus back where that is due. What it showed is to
    /// [`leave`](Shown::leave) once it is out of the document.
    pub(crate) fn close(mut self) -> Option<Shown> {
        self.end();
        // Unmounted by its owner, it still holds the focus it is about to drop.
        let holds = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element())
            .is_some_and(|a| (self.popover)().is_some_and(|p| p.contains(Some(&a))));
        if hands_back(self.refocus.get(), self.inside.get())
            && (holds || focus_lost())
            && let Some(target) = self
                .opener
                .filter(|o| o.is_connected())
                .or_else(|| (self.anchor)().and_then(|a| a.dyn_into::<HtmlElement>().ok()))
        {
            // Where the page stands: the anchor may be scrolled away under a
            // sheet.
            focus(&target);
        }
        self.shown
    }
}

/// What a press in a popover that keeps the focus may still focus.
pub(crate) const KEEPS_PRESS: &str =
    "input, button, textarea, select, a[href], [tabindex], [contenteditable]";

/// Keeps the focus where it is through a press in `surface` that is not on a
/// control.
pub(crate) fn keep_focus(surface: Option<&Element>, e: &web_sys::Event) {
    // Not the surface itself, focusable for `focus_first`.
    let on_control = e
        .target()
        .and_then(|t| t.dyn_into::<Element>().ok())
        .and_then(|t| t.closest(KEEPS_PRESS).ok().flatten())
        .is_some_and(|c| Some(&c) != surface);
    if !on_control {
        e.prevent_default();
    }
}
