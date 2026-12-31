//! Following an element that moves on the page.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::{Array, Function};
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

use crate::Rect;

/// The least share of an element to be told of, for one wholly out of sight.
const SLIVER: f64 = 1e-7;
/// How much less than expected may be in sight before it is told of, so that
/// rounding is not taken for moving.
const SLACK: f64 = 0.005;

/// Tells when an element moves with nothing scrolled nor its own size changed,
/// as when what is above it goes, until dropped.
///
/// An `IntersectionObserver` looks only where the element was last, so its
/// moving takes it out of sight there. Nothing is measured until it does.
pub(crate) struct Follow {
    watch: Rc<Watch>,
    _told: Closure<dyn Fn(Array)>,
}

struct Watch {
    element: Element,
    told: RefCell<Option<Function>>,
    observer: RefCell<Option<IntersectionObserver>>,
    /// Where the element was last.
    at: Cell<Rect>,
    /// The share of it expected in sight there.
    share: Cell<f64>,
    /// Whether the observer has told nothing yet: it always tells once.
    fresh: Cell<bool>,
}

impl Follow {
    pub(crate) fn new(element: Element, moved: impl Fn() + 'static) -> Self {
        let watch = Rc::new(Watch {
            element,
            told: RefCell::default(),
            observer: RefCell::default(),
            at: Cell::default(),
            share: Cell::new(1.0),
            fresh: Cell::new(true),
        });
        let told = Closure::<dyn Fn(Array)>::new({
            let watch = Rc::downgrade(&watch);
            move |entries: Array| {
                let (Some(watch), Some(entry)) = (watch.upgrade(), entries.iter().next_back())
                else {
                    return;
                };
                let entry = entry.unchecked_into::<IntersectionObserverEntry>();
                let fresh = watch.fresh.replace(false);
                let gone = apart(rect(&entry.bounding_client_rect()), watch.at.get());
                let share = entry.intersection_ratio();
                if let Some(share) = next_share(gone, fresh, share, watch.share.get()) {
                    watch.look(share);
                }
                if gone || !fresh {
                    moved();
                }
            }
        });
        let function = told.as_ref().unchecked_ref::<Function>().clone();
        *watch.told.borrow_mut() = Some(function);
        watch.look(1.0);
        Self { watch, _told: told }
    }
}

impl Drop for Follow {
    fn drop(&mut self) {
        self.watch.stop();
    }
}

impl Watch {
    /// Looks where the element is now, to be told once other than `share` of
    /// it is in sight there.
    fn look(&self, share: f64) {
        self.stop();
        let told = self.told.borrow();
        let (Some(told), Some(document)) = (told.as_ref(), self.element.owner_document()) else {
            return;
        };
        let Some(root) = document.document_element() else {
            return;
        };
        let size = (
            f64::from(root.client_width()),
            f64::from(root.client_height()),
        );
        let init = IntersectionObserverInit::new();
        // The document rather than none, which in a frame is the page around
        // it. The binding takes an element only.
        init.set_root(Some(document.unchecked_ref::<Element>()));
        let at = Rect::of(&self.element);
        init.set_root_margin(&margin(at, size));
        init.set_threshold(&(share - SLACK).max(SLIVER).into());
        let Ok(observer) = IntersectionObserver::new_with_options(told, &init) else {
            return;
        };
        observer.observe(&self.element);
        self.at.set(at);
        self.share.set(share);
        self.fresh.set(true);
        *self.observer.borrow_mut() = Some(observer);
    }

    fn stop(&self) {
        if let Some(observer) = self.observer.borrow_mut().take() {
            observer.disconnect();
        }
    }
}

/// The share to expect at a look made afresh, after being told of `share` where
/// `expected` was, or `None` for an element that rests. The first telling
/// (`fresh`) of one still there says only how things stand, as for one partly
/// clipped; one already `gone` by then has none of it in sight, as one wholly
/// clipped has.
fn next_share(gone: bool, fresh: bool, share: f64, expected: f64) -> Option<f64> {
    if gone || !fresh {
        return Some(1.0);
    }
    ((share - expected).abs() >= SLACK).then_some(share)
}

fn rect(of: &web_sys::DomRectReadOnly) -> Rect {
    Rect::new(of.left(), of.top(), of.width(), of.height())
}

/// Whether the two are in other places, but for rounding.
fn apart(a: Rect, b: Rect) -> bool {
    (a.left - b.left).abs() > 0.5 || (a.top - b.top).abs() > 0.5
}

/// The margins that cut a viewport of `size` to `at`, in whole pixels and no
/// smaller than it.
fn margin(at: Rect, (width, height): (f64, f64)) -> String {
    let [top, right, bottom, left] = [at.top, width - at.right(), height - at.bottom(), at.left]
        .map(|inset| 0.0 - inset.floor());
    format!("{top}px {right}px {bottom}px {left}px")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_viewport_is_cut_to_the_element() {
        let at = Rect::new(10.5, 20.0, 30.0, 40.25);
        assert_eq!(margin(at, (100.0, 200.0)), "-20px -59px -139px -10px");
        // Partly out of it.
        let at = Rect::new(-5.0, 190.0, 30.0, 20.0);
        assert_eq!(margin(at, (100.0, 200.0)), "-190px -75px 10px 5px");
    }

    #[test]
    fn an_element_at_rest_is_looked_at_once() {
        assert_eq!(next_share(false, true, 1.0, 1.0), None);
        assert_eq!(next_share(false, true, 0.999, 1.0), None);
        // Partly clipped, then as expected.
        assert_eq!(next_share(false, true, 0.5, 1.0), Some(0.5));
        assert_eq!(next_share(false, true, 0.5, 0.5), None);
        // Wholly clipped.
        assert_eq!(next_share(false, true, 0.0, 1.0), Some(0.0));
        assert_eq!(next_share(false, true, 0.0, 0.0), None);
    }

    #[test]
    fn an_element_that_moves_is_looked_at_afresh() {
        assert_eq!(next_share(true, false, 0.4, 1.0), Some(1.0));
        assert_eq!(next_share(false, false, 0.2, 0.0), Some(1.0));
        // Gone before the first look, which a clipped one looks like.
        assert_eq!(next_share(true, true, 0.0, 1.0), Some(1.0));
        assert_eq!(next_share(true, true, 0.0, 0.0), Some(1.0));
    }

    #[test]
    fn rounding_is_no_moving() {
        let at = Rect::new(10.0, 20.0, 30.0, 40.0);
        assert!(!apart(at, Rect::new(10.2, 19.8, 30.0, 40.0)));
        assert!(apart(at, Rect::new(10.0, 21.0, 30.0, 40.0)));
        assert!(apart(at, Rect::new(9.0, 20.0, 30.0, 40.0)));
    }
}
