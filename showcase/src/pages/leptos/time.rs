use leptos::prelude::*;
use sockel_leptos08::{Time, TimeText, now_seconds, time_next, time_text, use_wake_at};

use super::Fields;
use crate::class;
use crate::pages::time::{MOMENTS, Shown, said};

pub fn times(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let at = set.get(|s| s.at);
    let style = set.twin(|s| s.style);
    let now = MaybeProp::from(set.get(|s| s.now));
    let end = set.get(|s| s.end);
    let moments = MOMENTS
        .iter()
        .map(|(name, offset)| {
            view! {
                <li>
                    <Time at=set.get(move |s| s.opened + offset) style now end />
                    {format!(" {name}")}
                </li>
            }
        })
        .collect_view();
    let clock = use_wake_at(move |now| time_next(style.get(), at.get(), now));
    let ticks = move || {
        clock.track();
        said!(time_text(style.get(), at.get(), now_seconds()), TimeText)
    };
    view! {
        <span class=class::CONTROL_LABEL>
            "Updated " <Time at style now end inline=set.get(|s| s.inline) />
            " · the text after it stays in place as time ticks"
        </span>
        <ul class=class::SAMPLE>{moments}</ul>
        <span class=class::CONTROL_LABEL>{ticks}</span>
    }
    .into_any()
}
