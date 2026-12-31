//! When a tip shows, what it says and what it describes.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::class;
use crate::listener::Listener;
use crate::timer::Timer;
use wasm_bindgen::JsCast;
use web_sys::Element;

/// How long a pointer rests on the anchor before a tooltip shows, in
/// milliseconds.
pub(crate) const TOOLTIP_DELAY: u32 = 250;

/// How long a hover card waits to open, and to close after the pointer left
/// the anchor and the card.
pub const HOVER_CARD_DELAY: u32 = 400;

/// How long to wait before the shown state flips: to open when the
/// pointer enters a closed anchor, to close when it leaves an open one;
/// none when there is nothing to change.
pub(crate) fn wait(open: bool, entering: bool, open_ms: u32, close_ms: u32) -> Option<u32> {
    match (open, entering) {
        (false, true) => Some(open_ms),
        (true, false) => Some(close_ms),
        _ => None,
    }
}

/// `list` (an `aria-describedby`) with `id` in it.
pub(crate) fn describe(list: Option<&str>, id: &str) -> String {
    match list {
        Some(list) if list.split_whitespace().any(|t| t == id) => list.to_owned(),
        Some(list) if !list.trim().is_empty() => format!("{} {id}", list.trim()),
        _ => id.to_owned(),
    }
}

/// `list` without `id`; none when nothing is left.
pub(crate) fn undescribe(list: Option<&str>, id: &str) -> Option<String> {
    let rest: Vec<_> = list?.split_whitespace().filter(|t| *t != id).collect();
    (!rest.is_empty()).then(|| rest.join(" "))
}

pub(crate) fn is_touch(e: &web_sys::Event) -> bool {
    e.dyn_ref::<web_sys::PointerEvent>()
        .is_some_and(|p| p.pointer_type() == "touch")
}

pub(crate) fn position(left: f64, top: f64) -> String {
    format!("--tooltip-left: {left}px; --tooltip-top: {top}px;")
}

/// The tip a [`ReasonButton`](crate::ReasonButton) shows: its reason, else, while busy, what it
/// is doing.
pub fn reason_text(reason: Option<&str>, busy: bool, working: Option<&str>) -> String {
    reason
        .or(busy.then_some(working).flatten())
        .unwrap_or_default()
        .to_owned()
}

/// The tip an element asks for with `data-tip`: none when empty, when the
/// element already shows it (a folded button hides its label), or while its
/// menu is open, which the tip would cover.
pub(crate) fn data_tip(element: &Element) -> Option<String> {
    let tip = element.get_attribute("data-tip")?;
    let says = element.text_content().unwrap_or_default();
    let expanded = element.get_attribute("aria-expanded").as_deref() == Some("true");
    wanted(&tip, &says, || label_hidden(element), expanded).then_some(tip)
}

/// Whether the button label in `element` is visually hidden, which leaves it
/// a box of at most one pixel: measured, since an app folds at any breakpoint.
pub(crate) fn label_hidden(element: &Element) -> bool {
    element
        .query_selector(&format!(".{}", class::BUTTON_LABEL))
        .ok()
        .flatten()
        .is_some_and(|label| {
            let rect = label.get_bounding_client_rect();
            rect.width() <= 1.0 && rect.height() <= 1.0
        })
}

pub(crate) fn wanted(tip: &str, says: &str, hidden: impl FnOnce() -> bool, expanded: bool) -> bool {
    !tip.trim().is_empty() && !expanded && (says.trim() != tip.trim() || hidden())
}

/// `id` in an element's `aria-describedby` until this is dropped.
pub(crate) struct Described {
    element: Element,
    id: String,
}

impl Described {
    pub(crate) fn new(element: Element, id: String) -> Self {
        let list = element.get_attribute("aria-describedby");
        _ = element.set_attribute("aria-describedby", &describe(list.as_deref(), &id));
        Self { element, id }
    }
}

impl Drop for Described {
    fn drop(&mut self) {
        let list = self.element.get_attribute("aria-describedby");
        match undescribe(list.as_deref(), &self.id) {
            Some(rest) => _ = self.element.set_attribute("aria-describedby", &rest),
            None => _ = self.element.remove_attribute("aria-describedby"),
        }
    }
}

type Heard = Box<dyn Fn(&Rc<Hover>, &web_sys::Event)>;

/// Whether a tip or card shows, and its timers.
pub(crate) struct Hover {
    /// The pointer is over the card itself.
    over: Cell<bool>,
    /// It has just closed, which may hand the focus back to the anchor.
    closing: Cell<bool>,
    closed: RefCell<Option<Timer>>,
    show: Box<dyn Fn(bool)>,
    open: Cell<bool>,
    open_ms: Cell<u32>,
    close_ms: Cell<u32>,
    timer: RefCell<Option<Timer>>,
}

impl Hover {
    /// Tells `show` as it opens, `open_ms` after a pointer enters, and closes,
    /// `close_ms` after it leaves.
    pub(crate) fn new(open_ms: u32, close_ms: u32, show: impl Fn(bool) + 'static) -> Rc<Self> {
        Rc::new(Self {
            over: Cell::new(false),
            closing: Cell::new(false),
            closed: RefCell::new(None),
            show: Box::new(show),
            open: Cell::new(false),
            open_ms: Cell::new(open_ms),
            close_ms: Cell::new(close_ms),
            timer: RefCell::new(None),
        })
    }

    pub(crate) fn waits(&self, open_ms: u32, close_ms: u32) {
        self.open_ms.set(open_ms);
        self.close_ms.set(close_ms);
    }

    pub(crate) fn cancel(&self) {
        self.timer.take();
    }

    pub(crate) fn now(self: &Rc<Self>, open: bool) {
        self.cancel();
        self.set(open);
    }

    fn set(self: &Rc<Self>, open: bool) {
        if !open {
            self.over.set(false);
        }
        if self.open.replace(open) && !open {
            self.closing.set(true);
            let this = self.clone();
            *self.closed.borrow_mut() = Timer::start(0, move || this.closing.set(false));
        }
        (self.show)(open);
    }

    fn pointer(self: &Rc<Self>, entering: bool) {
        self.cancel();
        let (open_ms, close_ms) = (self.open_ms.get(), self.close_ms.get());
        match wait(self.open.get(), entering, open_ms, close_ms) {
            Some(0) => self.now(entering),
            Some(ms) => {
                let this = self.clone();
                *self.timer.borrow_mut() = Timer::start(ms, move || this.set(entering));
            }
            None => {}
        }
    }

    /// The pointer entered or left the card itself.
    pub(crate) fn card(self: &Rc<Self>, entering: bool) {
        self.over.set(entering);
        self.pointer(entering);
    }

    /// Shows it for `anchor`: after the pointer rests on it (not a touch), at
    /// once on keyboard focus, hidden when either leaves and on a press. An
    /// anchor already under the pointer or focused counts as entered.
    pub(crate) fn listen(self: &Rc<Self>, anchor: &Element) -> Vec<Listener> {
        let on = |kind: &'static str, f: Heard| {
            let this = self.clone();
            Listener::new(anchor.clone().into(), kind, false, move |e| f(&this, &e))
        };
        let target = anchor.clone();
        let held = vec![
            on(
                "pointerenter",
                Box::new(|this, e| {
                    if !is_touch(e) {
                        this.pointer(true);
                    }
                }),
            ),
            on("pointerleave", Box::new(|this, _| this.pointer(false))),
            on(
                "focusin",
                Box::new(move |this, _| {
                    if !this.closing.get() && target.matches(":focus-visible").unwrap_or(false) {
                        this.now(true);
                    }
                }),
            ),
            on(
                "focusout",
                Box::new(|this, _| {
                    // A press in the card takes the focus from the anchor,
                    // and must not take the card from under it.
                    if !this.over.get() {
                        this.now(false);
                    }
                }),
            ),
            on("pointerdown", Box::new(|this, _| this.now(false))),
        ];
        if anchor.matches(":focus-visible").unwrap_or(false) {
            self.now(true);
        } else if anchor.matches(":hover").unwrap_or(false) {
            self.pointer(true);
        }
        held
    }
}

/// An element whose `data-tip` is asked for.
#[derive(Clone, PartialEq)]
pub(crate) struct Tipped {
    key: usize,
    pub(crate) element: Element,
    /// Where it was when the tip was asked for: left, top, width, height.
    rect: (f64, f64, f64, f64),
}

impl Tipped {
    /// The place of the tip's stand-in for the element.
    pub(crate) fn style(&self) -> String {
        let (left, top, width, height) = self.rect;
        format!(
            "--tip-left: {left}px; --tip-top: {top}px; --tip-width: {width}px; --tip-height: {height}px;"
        )
    }

    pub(crate) fn tip(&self) -> Option<String> {
        data_tip(&self.element)
    }
}

/// Watches the page for elements with a `data-tip`, telling `current` which
/// the pointer or the focus is on, and shows `hover` for it.
pub(crate) fn watch_tips(
    hover: &Rc<Hover>,
    current: impl Fn(Option<Tipped>) + Clone + 'static,
) -> Vec<Listener> {
    let Some(window) = web_sys::window() else {
        return Vec::new();
    };
    let count = Rc::new(Cell::new(0usize));
    let last = Rc::new(RefCell::new(None::<Tipped>));
    let find = {
        let last = last.clone();
        move |e: &web_sys::Event| -> Option<bool> {
            let found = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|t| t.closest("[data-tip]").ok().flatten())
                .filter(|t| data_tip(t).is_some());
            let mut last = last.borrow_mut();
            if last.as_ref().map(|t| &t.element) == found.as_ref() {
                return None;
            }
            *last = found.map(|element| {
                count.set(count.get().wrapping_add(1));
                let r = element.get_bounding_client_rect();
                Tipped {
                    key: count.get(),
                    rect: (r.left(), r.top(), r.width(), r.height()),
                    element,
                }
            });
            current(last.clone());
            Some(last.is_some())
        }
    };
    let on = |kind: &'static str, f: Heard| {
        let hover = hover.clone();
        Listener::new(window.clone().into(), kind, true, move |e| f(&hover, &e))
    };
    let over = find.clone();
    let mut held = vec![
        on(
            "pointerover",
            Box::new(move |hover, e| {
                if let Some(some) = over(e) {
                    hover.now(false);
                    if some && !is_touch(e) {
                        hover.pointer(true);
                    }
                }
            }),
        ),
        // Out of the window, no `pointerover` says it left.
        on(
            "pointerout",
            Box::new(move |hover, e| {
                if e.dyn_ref::<web_sys::PointerEvent>()
                    .is_some_and(|p| p.related_target().is_none())
                {
                    hover.now(false);
                    last.take();
                }
            }),
        ),
        on(
            "focusin",
            Box::new(move |hover, e| {
                let Some(focused) = find(e) else {
                    return;
                };
                hover.now(false);
                let visible = e
                    .target()
                    .and_then(|t| t.dyn_into::<Element>().ok())
                    .is_some_and(|t| t.matches(":focus-visible").unwrap_or(false));
                if focused && visible {
                    hover.now(true);
                }
            }),
        ),
        on(
            "keydown",
            Box::new(|hover, e| {
                if e.dyn_ref::<web_sys::KeyboardEvent>()
                    .is_some_and(|k| k.key() == "Escape")
                {
                    hover.now(false);
                }
            }),
        ),
    ];
    for kind in ["pointerdown", "scroll", "focusout"] {
        held.push(on(kind, Box::new(|hover, _| hover.now(false))));
    }
    held
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_data_tip_is_wanted_only_where_it_adds_something() {
        assert!(wanted("Delete", "", || false, false));
        assert!(!wanted(" ", "", || false, false));
        assert!(!wanted("Delete", " Delete ", || false, false));
        assert!(wanted("Delete", " Delete ", || true, false));
        assert!(!wanted("More", "", || false, true));
        assert!(!wanted("More", "More", || true, true));
    }

    #[test]
    fn the_pointer_waits_to_open_and_to_close() {
        assert_eq!(wait(false, true, 250, 0), Some(250));
        assert_eq!(wait(true, false, 250, 400), Some(400));
        assert_eq!(wait(true, true, 250, 400), None);
        assert_eq!(wait(false, false, 250, 400), None);
    }

    #[test]
    fn the_anchor_names_the_tip_once() {
        assert_eq!(describe(None, "t"), "t");
        assert_eq!(describe(Some("a"), "t"), "a t");
        assert_eq!(describe(Some("a t"), "t"), "a t");
        assert_eq!(undescribe(Some("a t"), "t").as_deref(), Some("a"));
        assert_eq!(undescribe(Some("t"), "t"), None);
    }
}
