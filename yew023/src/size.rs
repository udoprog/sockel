//! An element's width as a hook.

use web_sys::Element;
use yew::prelude::*;

use crate::frame::WidthWatch;

/// How wide `node`'s element is (its border box, in CSS pixels): `0.0` until
/// the first measurement, then at most one new value per animation frame, and
/// only when it changed, so a component laid out against it renders once per
/// frame of a resize. The element may attach after the first render (drawn
/// through a portal) or be replaced; the observer follows it.
#[hook]
pub fn use_width(node: &NodeRef) -> f64 {
    let width = use_state_eq(|| 0.0f64);
    let observing = use_mut_ref(|| None::<WidthWatch>);

    {
        let width = width.clone();
        let observing = observing.clone();
        let node = node.clone();
        use_effect(move || {
            let element = node.cast::<Element>();
            let current = observing.borrow().as_ref().map(|o| o.element.clone());
            if element != current {
                let next =
                    element.and_then(|element| WidthWatch::new(element, move |w| width.set(w)));
                *observing.borrow_mut() = next;
            }
        });
    }

    use_effect_with((), move |_| {
        move || {
            observing.borrow_mut().take();
        }
    });

    *width
}
