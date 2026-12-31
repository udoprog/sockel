use std::sync::Arc;

use leptos::prelude::*;
use sockel_leptos08::{Button, ButtonSize, Disclosure, DisclosureProps, HeadLevel};

use super::Fields;
use crate::pages::disclosures::Shown;

pub fn disclosure(state: ArcRwSignal<Shown>, on: Callback<bool>) -> AnyView {
    let set = Fields::new(state);
    let title = set.get(|s| s.title.of("Advanced"));
    let summary = set.get(|s| s.summary.of("3 rules, 1 off"));
    let body = set.get(|s| s.body);
    let open = set.get(|s| s.open);
    let shape = set.get(|s| {
        let summary = !s.summary.of("3 rules, 1 off").is_empty();
        (summary, s.actions, s.own, s.heading)
    });
    (move || {
        let (has_summary, actions, own, heading) = shape.get();
        let lines = move || {
            move || {
                (1..=body.get())
                    .map(|n| view! { <p>{format!("Line {n} of the section")}</p> })
                    .collect_view()
            }
        };
        let mut props = DisclosureProps::builder()
            .title(move || move || title.get())
            .open(open)
            .id("disclosure-body".to_owned())
            .disabled(set.get(|s| s.disabled))
            .class(set.get(|s| s.wrap.then(|| sockel_leptos08::class::WRAP.to_owned())))
            .build();
        props.summary = has_summary.then(|| ViewFn::from(move || move || summary.get()));
        props.actions = actions
            .then(|| ViewFn::from(|| view! { <Button size=ButtonSize::Small>"Edit"</Button> }));
        props.default_open = own.then(|| open.get_untracked());
        props.on_toggle = (!own).then_some(on);
        props.level = heading.then_some(HeadLevel::H3);
        props.children = Some(Arc::new(move || lines().into_any()));
        Disclosure(props)
    })
    .into_any()
}
