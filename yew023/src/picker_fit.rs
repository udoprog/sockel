//! The width of a popup that is as wide as its widest option.

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// Holds the popup at a width, in place of its content's.
pub(crate) const FIT_WIDTH: &str = "--picker-popup-fit-width";

/// How wide `popup` is for its content, whatever width it is held at.
pub(crate) fn content_width(popup: &Element) -> Option<f64> {
    let held = popup.dyn_ref::<HtmlElement>()?.style();
    let width = held.remove_property(FIT_WIDTH).unwrap_or_default();
    // The computed width, as its entrance scales its box.
    let content = web_sys::window()
        .and_then(|w| w.get_computed_style(popup).ok()?)
        .and_then(|style| style.get_property_value("width").ok());

    if !width.is_empty() {
        _ = held.set_property(FIT_WIDTH, &width);
    }

    let content = content?.strip_suffix("px")?.parse::<f64>().ok()?;
    Some(content.ceil())
}

/// The width of a popup held at `held` once its options have changed: it only
/// ever grows, so that a search does not make it jump. One that is held at
/// none yet is still to be measured.
pub(crate) fn grown(held: Option<f64>, content: f64) -> Option<f64> {
    held.map(|held| held.max(content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_width_only_grows() {
        assert_eq!(grown(Some(256.0), 364.0), Some(364.0));
        assert_eq!(grown(Some(364.0), 256.0), Some(364.0));
        assert_eq!(grown(None, 364.0), None);
    }
}
