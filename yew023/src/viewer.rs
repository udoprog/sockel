//! What a lightbox's keys, swipes and presses do, and its hold on the page
//! while it is open.

use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::layer::ScrollLock;
use crate::modal::Inert;
use crate::placement::focus_lost;

/// The zoom steps: the image fitted to the screen, then these times as
/// wide.
pub(crate) const LIGHTBOX_ZOOMS: [f64; 5] = [1.0, 1.5, 2.0, 3.0, 4.0];

/// What a key does in a lightbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LightboxKey {
    Previous,
    Next,
    ZoomIn,
    ZoomOut,
    Fit,
}

/// The key's action: the arrows step (only while fitted, as they pan a
/// zoomed image), `+` and `-` zoom, `0` fits.
pub fn lightbox_key(key: &str, zoomed: bool) -> Option<LightboxKey> {
    match key {
        "ArrowLeft" if !zoomed => Some(LightboxKey::Previous),
        "ArrowRight" if !zoomed => Some(LightboxKey::Next),
        "+" | "=" => Some(LightboxKey::ZoomIn),
        "-" | "_" => Some(LightboxKey::ZoomOut),
        "0" => Some(LightboxKey::Fit),
        _ => None,
    }
}

/// The step a swipe of `dx` by `dy` pixels makes: one image back or on for
/// a mostly sideways swipe of at least 48 pixels.
pub(crate) fn swipe_step(dx: f64, dy: f64) -> Option<isize> {
    (dx.abs() >= 48.0 && dx.abs() > dy.abs() * 1.5).then_some(if dx < 0.0 { 1 } else { -1 })
}

/// Whether a click leaves the lightbox: it landed on the dark area (not on
/// the image or a control), was not part of a double-click (`detail` is the
/// click count) and ended within 6 pixels of where the press began, so a
/// swipe or a pan does not close it.
pub fn backdrop_close(on_content: bool, detail: i32, travel: f64) -> bool {
    !on_content && detail <= 1 && travel <= 6.0
}

fn active() -> Option<web_sys::Element> {
    web_sys::window()?.document()?.active_element()
}

/// The page behind out of reach and holding still, for as long as this is
/// held; then the focus goes back where it was.
pub(crate) struct Viewing {
    held: Option<(Inert, ScrollLock)>,
    before: Option<HtmlElement>,
}

impl Viewing {
    pub(crate) fn open(root: &HtmlElement) -> Self {
        let lock = ScrollLock::take();
        let before = active().and_then(|e| e.dyn_into().ok());
        let held = Some((Inert::around(root), lock));
        _ = root.focus();
        Self { held, before }
    }
}

impl Drop for Viewing {
    fn drop(&mut self) {
        drop(self.held.take());
        if let Some(before) = &self.before {
            _ = before.focus();
        }
    }
}

/// Takes the focus back to `root` when a button of its own was disabled with
/// it, and with the focus the keys.
pub(crate) fn keep_focus(root: &HtmlElement) {
    let disabled = active()
        .is_some_and(|a| root.contains(Some(&a)) && a.matches(":disabled").unwrap_or(false));
    if disabled || focus_lost() {
        _ = root.focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_step_only_while_fitted() {
        assert_eq!(
            lightbox_key("ArrowLeft", false),
            Some(LightboxKey::Previous)
        );
        assert_eq!(lightbox_key("ArrowRight", false), Some(LightboxKey::Next));
        assert_eq!(lightbox_key("ArrowRight", true), None, "it pans");
        assert_eq!(lightbox_key("+", true), Some(LightboxKey::ZoomIn));
        assert_eq!(lightbox_key("0", true), Some(LightboxKey::Fit));
        assert_eq!(lightbox_key("x", false), None);
    }

    #[test]
    fn a_sideways_swipe_steps() {
        assert_eq!(swipe_step(-80.0, 10.0), Some(1));
        assert_eq!(swipe_step(80.0, 10.0), Some(-1));
        assert_eq!(swipe_step(20.0, 0.0), None, "too short");
        assert_eq!(swipe_step(60.0, 60.0), None, "not sideways");
    }

    #[test]
    fn a_click_on_the_dark_area_closes() {
        assert!(backdrop_close(false, 1, 0.0));
        assert!(backdrop_close(false, 1, 5.0), "a steady hand");
        assert!(!backdrop_close(true, 1, 0.0), "on the image or a control");
        assert!(!backdrop_close(false, 1, 80.0), "a swipe or a pan");
        assert!(!backdrop_close(false, 2, 0.0), "a double-click");
    }
}
