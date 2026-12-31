//! What keeps the focus in a modal layer and the rest of the page out of reach.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::class;
use crate::layer::{Layer, ScrollLock};
use crate::leaving::Shown;
use crate::listener::Listener;
use crate::placement::focus_lost;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// What Tab reaches: not disabled, and not a roving option held at `-1`.
pub(crate) const FOCUSABLE: &str = "button:not(:disabled):not([tabindex='-1']), \
         input:not(:disabled):not([type=hidden]):not([tabindex='-1']), \
         select:not(:disabled):not([tabindex='-1']), textarea:not(:disabled):not([tabindex='-1']), \
         a[href]:not([tabindex='-1']), summary:not([tabindex='-1']), [tabindex]:not([tabindex='-1'])";

/// The enabled controls in `root` that Tab reaches, in order.
pub(crate) fn focusable(root: &Element) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(FOCUSABLE) else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<HtmlElement>().ok())
        .filter(|e| e.offset_parent().is_some())
        .collect()
}

/// Where Tab goes to stay in a dialog, if the browser's own move would leave it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Wrap {
    First,
    Last,
}

/// The panel itself holding the focus (a dialog with no control at open) counts
/// as before the first control, as does anything outside it.
pub(crate) fn wrap_target(
    shift: bool,
    at_first: bool,
    at_last: bool,
    inside: bool,
    at_root: bool,
) -> Option<Wrap> {
    let before_first = !inside || at_root;
    if shift && (at_first || before_first) {
        Some(Wrap::Last)
    } else if !shift && (at_last || before_first) {
        Some(Wrap::First)
    } else {
        None
    }
}

/// Keeps Tab inside `root`: from its last control to its first, and Shift+Tab
/// the other way; from outside it or from `root` itself, into it. A control
/// that took the key (one that indents or completes on it) keeps it.
pub(crate) fn wrap_tab(root: &Element, e: &web_sys::KeyboardEvent) {
    if e.default_prevented() {
        return;
    }
    let all = focusable(root);
    let (Some(first), Some(last)) = (all.first(), all.last()) else {
        e.prevent_default();
        return;
    };
    let active = root.owner_document().and_then(|d| d.active_element());
    let at = |el: &Element| active.as_ref().is_some_and(|a| el.is_same_node(Some(a)));
    let inside = active.as_ref().is_some_and(|a| root.contains(Some(a)));
    match wrap_target(e.shift_key(), at(first), at(last), inside, at(root)) {
        Some(Wrap::Last) => {
            e.prevent_default();
            focus(last);
        }
        Some(Wrap::First) => {
            e.prevent_default();
            focus(first);
        }
        None => {}
    }
}

pub(crate) fn focus(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    _ = element.focus_with_options(&options);
}

pub(crate) fn has(element: &Element, class: &str) -> bool {
    element.class_list().contains(class)
}

/// Everything outside `layer` it puts out of reach that was not already:
/// the page around the path from `<body>` to it, the overlays open before
/// it in its own host, and those open in any other host. Toasts stay live.
pub(crate) fn outside(layer: &Element) -> Vec<Element> {
    let mut out = Vec::new();
    let mut on_path = layer.clone();
    while let Some(parent) = on_path.parent_element() {
        let own_host = has(&parent, class::OVERLAY_HOST);
        let children = parent.children();
        for element in (0..children.length()).filter_map(|i| children.item(i)) {
            if element.is_same_node(Some(&on_path)) {
                if own_host {
                    break;
                }
            } else if has(&element, class::OVERLAY_HOST) {
                let overlays = element.children();
                out.extend((0..overlays.length()).filter_map(|i| overlays.item(i)));
            } else {
                out.push(element);
            }
        }
        if parent.tag_name() == "BODY" {
            break;
        }
        on_path = parent;
    }
    out.retain(|e| !e.has_attribute("inert") || Inert::holds(e));
    #[cfg(feature = "toasts")]
    out.retain(|e| !has(e, class::TOAST_HOST));
    out
}

thread_local! {
    /// What modal layers made inert, and how many hold each: one may open
    /// before another it takes over from has closed.
    static INERT: RefCell<Vec<(Element, usize)>> = const { RefCell::new(Vec::new()) };
    /// The open dialogs' layers and what had the focus before each.
    static ORIGINS: RefCell<Vec<(Element, HtmlElement)>> = const { RefCell::new(Vec::new()) };
}

/// Everything outside a modal layer, out of reach until this is dropped.
pub(crate) struct Inert(Vec<Element>);

impl Inert {
    pub(crate) fn around(layer: &Element) -> Self {
        let elements = outside(layer);
        INERT.with_borrow_mut(|held| {
            for element in &elements {
                match held.iter_mut().find(|(e, _)| e == element) {
                    Some((_, count)) => *count = count.saturating_add(1),
                    None => {
                        _ = element.set_attribute("inert", "");
                        held.push((element.clone(), 1));
                    }
                }
            }
        });
        Self(elements)
    }

    fn holds(element: &Element) -> bool {
        INERT.with_borrow(|held| held.iter().any(|(e, _)| e == element))
    }
}

impl Drop for Inert {
    fn drop(&mut self) {
        INERT.with_borrow_mut(|held| {
            for element in &self.0 {
                if let Some((_, count)) = held.iter_mut().find(|(e, _)| e == element) {
                    *count = count.saturating_sub(1);
                }
            }
            held.retain(|(element, count)| {
                if *count == 0 {
                    _ = element.remove_attribute("inert");
                }
                *count > 0
            });
        });
    }
}

/// What had the focus before the dialog this one takes over from, whose
/// layer is gone and with it the focus.
pub(crate) fn handed_on() -> Option<HtmlElement> {
    ORIGINS.with_borrow(|open| {
        open.iter()
            .rev()
            .find(|(layer, _)| !layer.is_connected())
            .map(|(_, before)| before.clone())
    })
}

/// Whether `e` comes from an element outside the dialog's layer (an app's
/// own popup rendered elsewhere, which closes alone); not when nothing has
/// the focus.
pub(crate) fn from_elsewhere(layer: &Element, e: &web_sys::KeyboardEvent) -> bool {
    let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
        return false;
    };
    let nowhere = matches!(target.tag_name().as_str(), "BODY" | "HTML");
    !nowhere && !layer.contains(Some(&target))
}

/// What an overlay focuses first in `surface`: an `[autofocus]` or
/// `[data-autofocus]` element, else the first control of its body, which has
/// the class `body`, else the surface itself.
pub(crate) fn first_of(surface: &HtmlElement, body: &str) -> HtmlElement {
    surface
        .query_selector("[autofocus], [data-autofocus]")
        .ok()
        .flatten()
        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        .or_else(|| {
            let body = surface.query_selector(&format!(".{body}")).ok()??;
            focusable(&body).into_iter().next()
        })
        .unwrap_or_else(|| surface.clone())
}

/// `target` as a control inside `panel`, which is not the panel itself.
fn control_in(panel: &HtmlElement, target: web_sys::EventTarget) -> Option<HtmlElement> {
    let target = target.dyn_into::<HtmlElement>().ok()?;
    (!target.is_same_node(Some(panel)) && panel.contains(Some(&target))).then_some(target)
}

/// A dialog while it is open: the page behind it out of reach and still, its
/// place on the stack, Escape and Tab, and the focus.
pub(crate) struct Modal {
    root: Element,
    panel: HtmlElement,
    /// Its place on the stack, while it is open.
    layer: Option<Rc<Layer>>,
    /// Whether a press began on the scrim.
    pressed: Cell<bool>,
    /// The last control in it that had the focus.
    last: RefCell<Option<HtmlElement>>,
    before: Option<HtmlElement>,
    shown: Option<Shown>,
    keys: Option<Listener>,
    inert: Option<Inert>,
    lock: Option<ScrollLock>,
}

impl Modal {
    /// `panel` in its layer `root`; `escape` is told of an Escape, and says
    /// itself whether that closes it.
    pub(crate) fn open(
        layer: Layer,
        lock: ScrollLock,
        root: Element,
        panel: HtmlElement,
        escape: impl Fn() + 'static,
    ) -> Self {
        let layer = Rc::new(layer);
        let document = web_sys::window().and_then(|w| w.document());
        let mut before = document
            .as_ref()
            .and_then(|d| d.active_element())
            .and_then(|e| e.dyn_into::<HtmlElement>().ok());
        if focus_lost()
            && let Some(handed) = handed_on()
        {
            before = Some(handed);
        }
        if let Some(before) = &before {
            ORIGINS.with_borrow_mut(|open| open.push((root.clone(), before.clone())));
        }
        let shown = Shown::of(root.clone());
        let inert = Inert::around(&root);
        focus(&first_of(&panel, class::DIALOG_BODY));
        // Its owner has no `Modal` yet to tell of that focus.
        let focused = document
            .as_ref()
            .and_then(|d| d.active_element())
            .and_then(|e| control_in(&panel, e.into()));

        let keys = document.map(|document| {
            let (top, root, panel) = (layer.clone(), root.clone(), panel.clone());
            Listener::active(document.into(), "keydown", false, move |e| {
                if !top.is_top() {
                    return;
                }
                let e = e.unchecked_ref::<web_sys::KeyboardEvent>();
                // An input method's own keys.
                if e.is_composing() {
                    return;
                }
                match e.key().as_str() {
                    "Escape" if !e.default_prevented() && !from_elsewhere(&root, e) => escape(),
                    "Tab" => wrap_tab(&panel, e),
                    _ => {}
                }
            })
        });
        Self {
            root,
            panel,
            layer: Some(layer),
            pressed: Cell::new(false),
            last: RefCell::new(focused),
            before,
            shown,
            keys,
            inert: Some(inert),
            lock: Some(lock),
        }
    }

    fn is_top(&self) -> bool {
        self.layer.as_ref().is_some_and(|layer| layer.is_top())
    }

    fn on_scrim(&self, e: &web_sys::Event) -> bool {
        let target = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        self.root.is_same_node(target.as_ref())
    }

    pub(crate) fn press(&self, e: &web_sys::Event) {
        self.pressed.set(self.is_top() && self.on_scrim(e));
    }

    /// Whether a click was pressed and let go on the scrim, so a drag out of
    /// a field does not close it.
    pub(crate) fn clicked_scrim(&self, e: &web_sys::Event) -> bool {
        self.pressed.replace(false) && self.on_scrim(e)
    }

    /// Something in it took the focus.
    pub(crate) fn focused(&self, e: &web_sys::Event) {
        if let Some(control) = e.target().and_then(|t| control_in(&self.panel, t)) {
            *self.last.borrow_mut() = Some(control);
        }
    }

    /// While it is the topmost overlay, focus that fell to the page (what had
    /// it was removed or disabled) comes back to the last control in it that
    /// had it, else to the box.
    pub(crate) fn come_back(&self) {
        if !self.is_top() || !focus_lost() {
            return;
        }
        let back = self.last.borrow().clone().filter(|l| {
            l.is_connected()
                && l.offset_parent().is_some()
                && !l.matches(":disabled").unwrap_or(true)
        });
        focus(back.as_ref().unwrap_or(&self.panel));
    }

    /// Closes it, the focus back where it was. What it showed is to
    /// [`leave`](Shown::leave) once it is out of the document.
    pub(crate) fn close(&mut self) -> Option<Shown> {
        self.keys.take();
        // An app that hears of the focus finds it closed.
        self.layer.take();
        self.inert.take();
        ORIGINS.with_borrow_mut(|open| open.retain(|(layer, _)| *layer != self.root));
        self.lock.take();
        let within = self
            .root
            .owner_document()
            .and_then(|d| d.active_element())
            .is_some_and(|a| self.root.contains(Some(&a)));
        if let Some(before) = self.before.take().filter(|b| b.is_connected())
            && (within || focus_lost())
        {
            focus(&before);
        }
        self.shown.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_focusable_clause_skips_a_roving_tabindex() {
        assert!(
            FOCUSABLE.split(", ").all(|c| c.contains("[tabindex='-1']")),
            "{FOCUSABLE}"
        );
    }

    #[test]
    fn focusable_reaches_a_summary() {
        assert!(FOCUSABLE.contains("summary:not([tabindex='-1'])"));
    }

    #[test]
    fn the_panel_itself_is_before_the_first_control() {
        // (shift, at_first, at_last, inside, at_root)
        assert_eq!(
            wrap_target(true, false, false, true, true),
            Some(Wrap::Last)
        );
        assert_eq!(
            wrap_target(false, false, false, true, true),
            Some(Wrap::First)
        );
        assert_eq!(
            wrap_target(true, false, false, false, false),
            Some(Wrap::Last)
        );
        assert_eq!(
            wrap_target(false, false, true, true, false),
            Some(Wrap::First)
        );
        assert_eq!(
            wrap_target(true, true, false, true, false),
            Some(Wrap::Last)
        );
        assert_eq!(wrap_target(true, false, false, true, false), None);
        assert_eq!(wrap_target(false, false, false, true, false), None);
    }
}
