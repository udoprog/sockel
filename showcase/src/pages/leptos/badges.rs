use leptos::children::ToChildren;
use leptos::prelude::*;
use sockel_leptos08::{Badge, Cluster, Count, Dot, Glyph, Icon, Pill, PillProps, StatusLabel};

use super::Fields;
use crate::class;
use crate::pages::badges::{BadgeShown, CountShown, PillShown, StatusShown};

pub fn pill(state: ArcRwSignal<PillShown>, on: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let shape = set.get(|s| (s.icon, s.button));
    let pill = move || {
        let (icon, button) = shape.get();
        let text = set.get(|s| s.text);
        let mut props = PillProps::builder()
            .tone(set.twin(|s| s.tone))
            .plain(set.get(|s| s.plain))
            .disabled(set.get(|s| s.disabled))
            .children(ToChildren::to_children(move || {
                move || text.get().of("Synced")
            }))
            .build();
        props.icon = icon.then(|| ViewFn::from(|| view! { <Icon glyph=Glyph::Check /> }));
        props.on_click = button.then(|| Callback::new(move |_| on.run(())));
        Pill(props)
    };
    view! { <Cluster>{pill}</Cluster> }.into_any()
}

pub fn badge(state: ArcRwSignal<BadgeShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let tone = set.twin(|s| s.tone);
    let text = set.get(|s| s.text);
    view! {
        <Cluster>
            <span class=class::ANCHOR>
                "Inbox"
                <Badge tone solid=set.get(|s| s.solid) corner=set.get(|s| s.corner)>
                    {move || text.get().of("3")}
                </Badge>
            </span>
            <Dot tone on=set.get(|s| s.on)
                label=set.get(|s| s.label.then(|| "Online".to_owned())) />
        </Cluster>
    }
    .into_any()
}

pub fn count(state: ArcRwSignal<CountShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    view! {
        <Cluster>
            <span>"Notices"</span>
            <Count value=set.get(|s| s.value) max=set.get(|s| s.max)
                hide_zero=set.get(|s| s.hide_zero) />
            <span>"beside it (stays put as the count changes)"</span>
        </Cluster>
    }
    .into_any()
}

pub fn status_label(state: ArcRwSignal<StatusShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let states = vec![
        "Loading...".to_owned(),
        "Saved".to_owned(),
        "Not saved, change reverted".to_owned(),
    ];
    view! {
        <Cluster>
            <StatusLabel states current=set.get(|s| s.current) tone=set.twin(|s| s.tone)
                spinner=set.get(|s| s.spinner) busy=set.get(|s| s.busy)
                pill=set.get(|s| s.pill) />
            <span>"beside it (stays put as the state changes)"</span>
        </Cluster>
    }
    .into_any()
}
