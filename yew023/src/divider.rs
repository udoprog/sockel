//! A seam's divider: the shares of its box a pointer or a key asks for.

use web_sys::{Element, PointerEvent};

/// Which way a seam divides its box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SeamAxis {
    /// Side by side, the divider upright.
    #[default]
    Columns,
    /// One over the other, the divider across.
    Rows,
}

/// A seam's box along its axis, in CSS pixels: where it starts, how long it
/// is, the divider's length and each pane's least length.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Span {
    pub origin: f64,
    pub length: f64,
    pub grip: f64,
    pub min_start: f64,
    pub min_end: f64,
}

impl Span {
    /// `at` (the first pane's share of the room beside the divider) kept
    /// within `min` and `max` and leaving each pane its least length; when
    /// the box is too short for both, the first pane keeps its own.
    pub(crate) fn clamp(&self, at: f64, min: f64, max: f64) -> f64 {
        let room = self.length - self.grip;
        if room <= 0.0 {
            return min.clamp(0.0, 1.0);
        }
        let low = min.max(self.min_start / room);
        let high = max.min(1.0 - self.min_end / room);
        at.min(high).max(low).clamp(0.0, 1.0)
    }

    /// The share a pointer at `pointer` asks for, its divider centred on it.
    pub(crate) fn at(&self, pointer: f64, min: f64, max: f64) -> f64 {
        let room = (self.length - self.grip).max(f64::MIN_POSITIVE);
        self.clamp((pointer - self.origin - self.grip / 2.0) / room, min, max)
    }
}

/// The share one arrow key moves the divider by.
const STEP: f64 = 0.05;

/// The share a press of `key` asks for from `at`, before it is clamped; none
/// for a key the divider leaves alone.
pub(crate) fn key_share(key: &str, axis: SeamAxis, at: f64) -> Option<f64> {
    Some(match (key, axis) {
        ("ArrowLeft", SeamAxis::Columns) | ("ArrowUp", SeamAxis::Rows) => at - STEP,
        ("ArrowRight", SeamAxis::Columns) | ("ArrowDown", SeamAxis::Rows) => at + STEP,
        ("Home", _) => 0.0,
        ("End", _) => 1.0,
        _ => return None,
    })
}

/// A length in pixels from a computed style (`"128px"`).
fn pixels(value: &str) -> f64 {
    value.trim_end_matches("px").parse().unwrap_or(0.0)
}

fn least(pane: &Element, axis: SeamAxis) -> f64 {
    let property = match axis {
        SeamAxis::Columns => "min-width",
        SeamAxis::Rows => "min-height",
    };
    web_sys::window()
        .and_then(|window| window.get_computed_style(pane).ok().flatten())
        .and_then(|style| style.get_property_value(property).ok())
        .map_or(0.0, |value| pixels(&value))
}

pub(crate) fn measure(
    root: &Element,
    grip: &Element,
    panes: [&Element; 2],
    axis: SeamAxis,
) -> Span {
    let rect = root.get_bounding_client_rect();
    let grip = grip.get_bounding_client_rect();
    let (origin, length, grip) = match axis {
        SeamAxis::Columns => (rect.left(), rect.width(), grip.width()),
        SeamAxis::Rows => (rect.top(), rect.height(), grip.height()),
    };
    let [start, end] = panes;
    Span {
        origin,
        length,
        grip,
        min_start: least(start, axis),
        min_end: least(end, axis),
    }
}

/// The pointer's coordinate along `axis`.
pub(crate) fn along(e: &PointerEvent, axis: SeamAxis) -> f64 {
    f64::from(match axis {
        SeamAxis::Columns => e.client_x(),
        SeamAxis::Rows => e.client_y(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPAN: Span = Span {
        origin: 100.0,
        length: 1010.0,
        grip: 10.0,
        min_start: 100.0,
        min_end: 200.0,
    };

    #[test]
    fn a_pointer_divides_the_room_beside_the_divider() {
        assert_eq!(SPAN.at(605.0, 0.0, 1.0), 0.5);
        assert_eq!(SPAN.at(405.0, 0.0, 1.0), 0.3);
    }

    #[test]
    fn each_pane_keeps_its_least_length() {
        assert_eq!(SPAN.at(100.0, 0.0, 1.0), 0.1);
        assert_eq!(SPAN.at(-5000.0, 0.0, 1.0), 0.1);
        assert_eq!(SPAN.at(1110.0, 0.0, 1.0), 0.8);
        assert_eq!(SPAN.at(9000.0, 0.0, 1.0), 0.8);
    }

    #[test]
    fn the_share_keeps_within_min_and_max() {
        assert_eq!(SPAN.clamp(0.15, 0.25, 0.6), 0.25);
        assert_eq!(SPAN.clamp(0.7, 0.25, 0.6), 0.6);
        assert_eq!(SPAN.clamp(0.05, 0.0, 1.0), 0.1);
    }

    #[test]
    fn a_box_too_short_for_both_panes_keeps_the_first() {
        let short = Span {
            length: 210.0,
            ..SPAN
        };
        assert_eq!(short.clamp(0.9, 0.0, 1.0), 0.5);
        let none = Span {
            length: 5.0,
            ..SPAN
        };
        assert_eq!(none.clamp(0.9, 0.2, 1.0), 0.2);
    }

    #[test]
    fn a_computed_length_reads_as_pixels() {
        assert_eq!(pixels("128px"), 128.0);
        assert_eq!(pixels("0px"), 0.0);
        assert_eq!(pixels("auto"), 0.0);
    }

    #[test]
    fn a_key_moves_the_divider_along_its_axis_only() {
        let key = |key, axis| key_share(key, axis, 0.5);
        assert_eq!(key("ArrowLeft", SeamAxis::Columns), Some(0.45));
        assert_eq!(key("ArrowRight", SeamAxis::Columns), Some(0.55));
        assert_eq!(key("ArrowUp", SeamAxis::Columns), None);
        assert_eq!(key("ArrowUp", SeamAxis::Rows), Some(0.45));
        assert_eq!(key("ArrowDown", SeamAxis::Rows), Some(0.55));
        assert_eq!(key("Home", SeamAxis::Rows), Some(0.0));
        assert_eq!(key("End", SeamAxis::Columns), Some(1.0));
        assert_eq!(key("Tab", SeamAxis::Columns), None);
    }
}
