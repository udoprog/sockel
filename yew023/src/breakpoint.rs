//! The breakpoints of `style/_tokens.scss` for code: their widths and a
//! hook that follows one, or any media query.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use yew::prelude::*;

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

fn styled(name: &str) -> Option<String> {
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

/// Whether the window is at least as wide as the breakpoint `name`
/// (`"tablet"`), as `above($name)` styles it, re-rendering when that
/// changes. False for an unknown name, and when rendered on a server.
#[hook]
pub fn use_breakpoint(name: &str) -> bool {
    let query = use_memo(name.to_owned(), |name| above_query(name));
    use_media((*query).clone())
}

/// Whether the user asks for less motion, following the setting. False when
/// rendered on a server.
#[cfg(feature = "cast-player")]
#[hook]
pub(crate) fn use_reduced_motion() -> bool {
    use_media(Some("(prefers-reduced-motion: reduce)".to_owned()))
}

/// Whether the media query holds, re-rendering when that changes. False for
/// none, and when rendered on a server.
#[hook]
fn use_media(query: Option<String>) -> bool {
    let list = use_memo(query, |query| {
        if !cfg!(target_arch = "wasm32") {
            return None;
        }
        query
            .as_deref()
            .and_then(|q| web_sys::window()?.match_media(q).ok().flatten())
    });
    let matches = use_state_eq(|| list.as_ref().as_ref().is_some_and(|l| l.matches()));

    {
        let matches = matches.clone();
        use_effect_with(list, move |list| {
            let listening = list.as_ref().as_ref().map(|list| {
                matches.set(list.matches());
                let closure = Closure::<dyn Fn(web_sys::MediaQueryListEvent)>::new(
                    move |event: web_sys::MediaQueryListEvent| matches.set(event.matches()),
                );
                _ = list
                    .add_event_listener_with_callback("change", closure.as_ref().unchecked_ref());
                (list.clone(), closure)
            });
            move || {
                if let Some((list, closure)) = listening {
                    _ = list.remove_event_listener_with_callback(
                        "change",
                        closure.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    *matches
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

    #[test]
    fn a_server_render_is_below_every_breakpoint() {
        #[function_component]
        fn Shown() -> Html {
            let wide = use_breakpoint("tablet");
            html! { { if wide { "wide" } else { "narrow" } } }
        }
        let html = futures::executor::block_on(yew::LocalServerRenderer::<Shown>::new().render());
        assert!(html.contains(">narrow<"), "{html}");
    }
}
