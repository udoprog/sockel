//! An element's width as a signal.

use leptos::prelude::*;

use crate::ElementRef;
use crate::frame::WidthWatch;
use crate::local::hold;

/// How wide `node`'s element is (its border box, in CSS pixels): `0.0` until
/// the first measurement, then at most one new value per animation frame, and
/// only when it changed. The element may come later or be replaced; the
/// observer follows it.
pub fn use_width(node: impl Into<ElementRef>) -> Signal<f64> {
    let node = node.into();
    let width = RwSignal::new(0.0f64);
    Effect::new(move |_| {
        hold(node.get().and_then(|element| {
            WidthWatch::new(element, move |w| {
                width.try_set(w);
            })
        }));
    });
    width.into()
}
