use std::sync::Arc;
use std::time::Duration;

use leptos::prelude::*;
use sockel_leptos08::{
    Align, Cast, CastPlayback, CastPlayer, CastPlayerHandle, Cluster, class::BASIS_LG, class::GROW,
};

use super::Fields;
use crate::pages::cast_player::{Both, GARDEN, PLAIN, Shown, TITLE};

fn parse(text: &str) -> Option<Arc<Cast>> {
    Cast::parse(text).ok().map(Arc::new)
}

pub fn player(state: ArcRwSignal<Shown>, on: Callback<String>) -> AnyView {
    let set = Fields::new(state);
    let shown = parse(GARDEN).map(|cast| {
        view! {
            <CastPlayer cast at=set.get(|s| s.at.map(Duration::from_millis))
                ignore_theme=set.get(|s| s.ignore_theme)
                start=set.get(|s| Duration::from_millis(s.start)) speed=set.get(|s| s.speed)
                idle_limit=set.get(|s| s.idle_limit) autoplay=set.get(|s| s.autoplay)
                looped=set.get(|s| s.looped) controls=set.get(|s| s.controls)
                on_playback=move |playback: CastPlayback| on.run(format!("{playback:?}"))
                title=set.get(|s| s.titled.then(|| TITLE.to_owned())) testid="cast-player" />
        }
    });
    shown.into_any()
}

/// Two recordings of one run side by side, on one handle.
pub fn together(state: ArcRwSignal<Both>, on: Callback<(usize, String)>) -> AnyView {
    let set = Fields::new(state);
    let handle = CastPlayerHandle::new();
    let class = [GROW, BASIS_LG].join(" ");
    let plain = {
        let (handle, class) = (handle.clone(), class.clone());
        let cast = parse(PLAIN);
        move || {
            let cast = cast.clone()?;
            let on_playback = move |playback: CastPlayback| on.run((1, format!("{playback:?}")));
            Some(view! {
                <CastPlayer cast handle=handle.clone() controls=set.get(|s| s.controls) on_playback
                    ignore_theme=true class=class.clone() testid="cast-plain" />
            })
        }
    };
    let shows = set.get(|s| s.plain);
    let live = parse(GARDEN).map(|cast| {
        let on_playback = move |playback: CastPlayback| on.run((0, format!("{playback:?}")));
        view! {
            <CastPlayer cast handle on_playback ignore_theme=true class testid="cast-live" />
        }
    });
    view! { <Cluster align=Align::Top>{live} {move || shows.get().then(&plain)}</Cluster> }
        .into_any()
}
