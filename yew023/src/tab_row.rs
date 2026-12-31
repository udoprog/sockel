//! What `Tabs` measure, scroll to and focus.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, ResizeObserver};

use crate::class;
use crate::overflow::{Room, SLACK, pixels};

/// Where to set a scroll offset `scroll` of a bar `view` wide so that the
/// span from `start` to `end` (in the bar's content) shows, or none when it
/// already does. A span wider than the bar shows its start.
fn reveal(start: f64, end: f64, scroll: f64, view: f64) -> Option<f64> {
    if start < scroll || end - start > view {
        Some(start)
    } else if end > scroll + view {
        Some(end - view)
    } else {
        None
    }
}

/// Scrolls the list's own bar, never the page, to the tab matching `selector`.
pub(crate) fn reveal_tab(list: &Element, selector: &str) {
    let Ok(Some(tab)) = list.query_selector(selector) else {
        return;
    };
    let bar = list.get_bounding_client_rect();
    let rect = tab.get_bounding_client_rect();
    let scroll = f64::from(list.scroll_left());
    let start = rect.left() - bar.left() - f64::from(list.client_left()) + scroll;
    let view = f64::from(list.client_width());

    if let Some(to) = reveal(start, start + rect.width(), scroll, view) {
        list.set_scroll_left(to.round() as i32);
    }
}

/// Gives the list's selected tab focus.
pub(crate) fn focus_selected(list: &Element) {
    if let Some(tab) = list
        .query_selector(SELECTED_TAB)
        .ok()
        .flatten()
        .and_then(|tab| tab.dyn_into::<HtmlElement>().ok())
    {
        _ = tab.focus();
    }
}

pub(crate) const SELECTED_TAB: &str = "[role=tab][aria-selected=true]";

pub(crate) fn measure(list: &Element) -> Option<Room> {
    let style = web_sys::window()?.get_computed_style(list).ok()??;
    let width = |node: web_sys::Node| {
        node.dyn_into::<Element>()
            .map_or(0.0, |e| e.get_bounding_client_rect().width())
    };
    let tabs = list.query_selector_all(":scope > [role=tab]").ok()?;
    let more = list
        .query_selector(&format!(":scope > .{}", class::TAB_MORE))
        .ok()
        .flatten()
        .map_or(0.0, |e| width(e.into()));
    let edges = [
        "padding-left",
        "padding-right",
        "border-left-width",
        "border-right-width",
    ];
    let inside = list.get_bounding_client_rect().width()
        - edges.iter().map(|e| pixels(&style, e)).sum::<f64>();
    Some(Room {
        items: (0..tabs.length())
            .filter_map(|i| tabs.item(i))
            .map(width)
            .collect(),
        gap: pixels(&style, "column-gap"),
        more,
        inside,
        most: inside,
        slack: SLACK,
    })
}

/// Measures an overflowing list whenever it or a part of it changes size, which
/// the browser tells of between laying the page out and painting it: there is
/// no layout to wait for then.
pub(crate) struct Measuring {
    /// The list, then its tabs and More.
    pub(crate) parts: Vec<Element>,
    observer: ResizeObserver,
    _callback: Closure<dyn FnMut()>,
}

impl Measuring {
    pub(crate) fn parts(list: &Element) -> Vec<Element> {
        let children = list.children();
        let children = (0..children.length()).filter_map(|i| children.item(i));
        std::iter::once(list.clone()).chain(children).collect()
    }

    pub(crate) fn new(parts: Vec<Element>, measure: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::<dyn FnMut()>::new(measure);
        let observer = ResizeObserver::new(callback.as_ref().unchecked_ref()).ok()?;
        for part in &parts {
            observer.observe(part);
        }
        Some(Self {
            parts,
            observer,
            _callback: callback,
        })
    }
}

impl Drop for Measuring {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_scrolls_only_as_far_as_the_span_needs() {
        // Already in view.
        assert_eq!(reveal(10.0, 50.0, 0.0, 100.0), None);
        // Past the end: its end meets the bar's.
        assert_eq!(reveal(593.0, 637.0, 0.0, 292.0), Some(345.0));
        // Before the start: its start meets the bar's.
        assert_eq!(reveal(20.0, 60.0, 100.0, 100.0), Some(20.0));
        // Wider than the bar: its start shows.
        assert_eq!(reveal(50.0, 250.0, 0.0, 100.0), Some(50.0));
    }
}
