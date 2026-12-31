//! Signals that follow a breakpoint, or any media query.

use leptos::prelude::*;

use crate::local::hold;
use crate::media::{MediaWatch, above_query, media};
use crate::props::get;

/// Whether the window is at least as wide as the breakpoint `name`
/// (`"tablet"`), as `above($name)` styles it. False for an unknown name, and
/// when rendered on a server.
pub fn use_breakpoint(name: impl Into<Signal<String>>) -> Signal<bool> {
    let name = name.into();
    use_media(Signal::derive(move || above_query(&get(name))))
}

/// Whether the user asks for less motion, following the setting. False when
/// rendered on a server.
#[cfg(feature = "cast-player")]
pub(crate) fn use_reduced_motion() -> Signal<bool> {
    use_media(Signal::stored(Some(
        "(prefers-reduced-motion: reduce)".to_owned(),
    )))
}

/// Whether the media query holds. False for none, and when rendered on a
/// server.
fn use_media(query: Signal<Option<String>>) -> Signal<bool> {
    let matches = RwSignal::new(false);
    let query = Memo::new(move |_| get(query));
    Effect::new(move |_| {
        let list = media(query.get().as_deref());
        let now = list.as_ref().is_some_and(web_sys::MediaQueryList::matches);
        tell(matches, now);
        hold(list.map(|list| MediaWatch::new(list, move |on| tell(matches, on))));
    });
    matches.into()
}

fn tell(matches: RwSignal<bool>, on: bool) {
    if matches.try_get_untracked().is_some_and(|was| was != on) {
        matches.try_set(on);
    }
}
