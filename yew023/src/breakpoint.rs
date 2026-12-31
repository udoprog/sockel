//! Hooks that follow a breakpoint, or any media query.

use yew::prelude::*;

use crate::media::{MediaWatch, above_query, media};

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
    let list = use_memo(query, |query| media(query.as_deref()));
    let matches = use_state_eq(|| list.as_ref().as_ref().is_some_and(|l| l.matches()));

    {
        let matches = matches.clone();
        use_effect_with(list, move |list| {
            let watch = list.as_ref().clone().map(|list| {
                matches.set(list.matches());
                MediaWatch::new(list, move |on| matches.set(on))
            });
            move || drop(watch)
        });
    }

    *matches
}

#[cfg(test)]
mod tests {
    use super::*;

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
