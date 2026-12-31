//! What an overlay leaves behind for as long as its exit plays.

use crate::class;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::Element;

/// An overlay as it was shown, and where: once its owner has removed it, a
/// copy plays its exit there (see [`Shown::leave`]).
pub(crate) struct Shown {
    element: Element,
    parent: web_sys::Node,
}

impl Shown {
    pub(crate) fn of(element: Element) -> Option<Self> {
        let parent = element.parent_node()?;
        Some(Self { element, parent })
    }

    /// Once the overlay is out of the document, an inert copy of it, hidden
    /// from assistive technology and without its ids, names and test ids,
    /// takes its place as `.sockel-leaving` for as long as its exit
    /// animation runs. Focus and removal never wait on it; without an
    /// animation (reduced motion, `$omit`) there is no copy.
    pub(crate) fn leave(self) {
        let Self { element, parent } = self;
        if element.is_connected() || !parent.is_connected() {
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(copy) = element
            .clone_node_with_deep(true)
            .ok()
            .and_then(|n| n.dyn_into::<Element>().ok())
        else {
            return;
        };
        let mut named = vec![copy.clone()];
        if let Ok(list) = copy.query_selector_all("[id], [name], [data-testid]") {
            named.extend((0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()));
        }
        for element in named {
            for name in ["id", "name", "data-testid"] {
                _ = element.remove_attribute(name);
            }
        }
        _ = copy.set_attribute("aria-hidden", "true");
        _ = copy.set_attribute("inert", "");
        _ = copy.class_list().add_1(class::LEAVING);
        if parent.append_child(&copy).is_err() {
            return;
        }
        let ms = window
            .get_computed_style(&copy)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("animation-duration").ok())
            .map_or(0.0, |d| longest_ms(&d));
        if ms <= 0.0 {
            copy.remove();
            return;
        }
        let gone = copy.clone();
        let end = Closure::once_into_js(move || gone.remove());
        // At most a second, whatever the stylesheet says.
        let ms = ms.min(1000.0).ceil() as i32;
        if window
            .set_timeout_with_callback_and_timeout_and_arguments_0(end.unchecked_ref(), ms)
            .is_err()
        {
            copy.remove();
        }
    }
}

/// The longest of a computed `animation-duration`'s times, in milliseconds.
pub(crate) fn longest_ms(durations: &str) -> f64 {
    durations
        .split(',')
        .filter_map(|d| {
            let d = d.trim();
            match d.strip_suffix("ms") {
                Some(ms) => ms.parse::<f64>().ok(),
                None => d.strip_suffix('s')?.parse::<f64>().ok().map(|s| s * 1000.0),
            }
        })
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leaving_copy_waits_for_the_longest_animation() {
        assert_eq!(longest_ms("0.12s"), 120.0);
        assert_eq!(longest_ms("0s, 0.22s"), 220.0);
        assert_eq!(longest_ms("80ms"), 80.0);
        assert_eq!(longest_ms("0s"), 0.0);
        assert_eq!(longest_ms(""), 0.0);
    }
}
