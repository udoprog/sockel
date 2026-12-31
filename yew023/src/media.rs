//! The breakpoints of `style/_tokens.scss` for code, and media queries.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{MediaQueryList, MediaQueryListEvent};

/// sockel's breakpoints by name and width, as `style/_tokens.scss`
/// sets them. An app's `$breakpoints` may move or add some: read the
/// one in force with [`breakpoint`].
// Written out, as the Sass is in another package; a test compares them.
pub const BREAKPOINTS: &[(&str, &str)] = &[
    ("narrow", "30rem"),
    ("small", "36rem"),
    ("phone", "40rem"),
    ("medium", "48rem"),
    ("large", "60rem"),
    ("tablet", "64rem"),
    ("compact", "52rem"),
    ("regular", "56rem"),
    ("wide", "84rem"),
    ("broad", "90rem"),
    ("desktop", "100rem"),
];

/// The width of the breakpoint `name` (`"64rem"`), as the page's stylesheet
/// has it (its `--breakpoint-<name>` on `:root`), so an app's
/// `$breakpoints` (a `.with("breakpoints", ..)`) is followed; else sockel's
/// default from [`BREAKPOINTS`]. `None` for a name neither knows.
pub fn breakpoint(name: &str) -> Option<String> {
    styled(name).or_else(|| {
        BREAKPOINTS
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, width)| (*width).to_owned())
    })
}

pub(crate) fn styled(name: &str) -> Option<String> {
    if !cfg!(target_arch = "wasm32") {
        return None;
    }
    let window = web_sys::window()?;
    let root = window.document()?.document_element()?;
    let style = window.get_computed_style(&root).ok()??;
    let width = style
        .get_property_value(&format!("--breakpoint-{name}"))
        .ok()?;
    let width = width.trim();
    (!width.is_empty()).then(|| width.to_owned())
}

/// The media query that holds from the breakpoint `name` up, as Sass's
/// `above($name)`: `(width >= 64rem)`.
pub fn above_query(name: &str) -> Option<String> {
    breakpoint(name).map(|width| format!("(width >= {width})"))
}

/// A media query watched until this is dropped.
pub(crate) struct MediaWatch {
    list: MediaQueryList,
    changed: Closure<dyn Fn(MediaQueryListEvent)>,
}

impl MediaWatch {
    pub(crate) fn new(list: MediaQueryList, tell: impl Fn(bool) + 'static) -> Self {
        let changed = Closure::<dyn Fn(MediaQueryListEvent)>::new(move |e: MediaQueryListEvent| {
            tell(e.matches());
        });
        _ = list.add_event_listener_with_callback("change", changed.as_ref().unchecked_ref());
        Self { list, changed }
    }
}

impl Drop for MediaWatch {
    fn drop(&mut self) {
        _ = self
            .list
            .remove_event_listener_with_callback("change", self.changed.as_ref().unchecked_ref());
    }
}

/// The media query's list; none on a server.
pub(crate) fn media(query: Option<&str>) -> Option<MediaQueryList> {
    if !cfg!(target_arch = "wasm32") {
        return None;
    }
    query.and_then(|q| web_sys::window()?.match_media(q).ok().flatten())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_come_from_the_tokens() {
        let tokens = include_str!("../../style/scss/_tokens.scss");
        let (_, list) = tokens.split_once("$-default-breakpoints: (\n").unwrap();
        let (list, _) = list.split_once("\n);").unwrap();
        assert_eq!(BREAKPOINTS.len(), list.lines().count());
        for (name, width) in BREAKPOINTS {
            assert!(
                tokens.contains(&format!("\"{name}\": {width},")),
                "{name}: {width}"
            );
        }
        assert_eq!(breakpoint("tablet").as_deref(), Some("64rem"));
        assert_eq!(breakpoint("wide").as_deref(), Some("84rem"));
        assert_eq!(breakpoint("nowhere"), None);
        assert_eq!(above_query("phone").as_deref(), Some("(width >= 40rem)"));
    }
}
