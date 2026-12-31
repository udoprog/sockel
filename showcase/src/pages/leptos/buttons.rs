use leptos::children::ToChildren;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use sockel_leptos08::{Badge, Button, ButtonProps, Cluster, Glyph, Icon};

use super::Fields;
use crate::class;
use crate::pages::buttons::{Placement, Shown};

pub fn button(state: ArcRwSignal<Shown>, on: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text.of("Save the draft"));
    // What the button is made of, rather than what it says or how it looks.
    let shape = set.get(|s| {
        let label = !s.text.of("Save the draft").is_empty();
        (s.placement, label, s.labelled, s.badge, s.link)
    });
    let button = move || {
        let (placement, label, labelled, badge, link) = shape.get();
        let mut props = ButtonProps::builder()
            .variant(set.twin(|s| s.variant))
            .size(set.twin(|s| s.size))
            .fold(set.get(|s| s.fold))
            .fold_wide(set.get(|s| s.fold_wide))
            .justify(set.get(|s| s.justify))
            .labelled(labelled)
            .trailing(placement == Placement::Trailing)
            .pressed(set.get(|s| s.pressed))
            .selected(set.get(|s| s.selected))
            .link(set.get(|s| s.link_look))
            .busy(set.get(|s| s.busy))
            .disabled(set.get(|s| s.disabled))
            .title("Save the draft")
            .label(set.get(|s| {
                let text = s.text.of("Save the draft");
                text.is_empty().then(|| "Save the draft".to_owned())
            }))
            .on_click(move |e: MouseEvent| {
                e.prevent_default();
                on.run(());
            })
            .build();
        props.icon = (placement != Placement::None)
            .then(|| ViewFn::from(|| view! { <Icon glyph=Glyph::Check /> }));
        props.after = badge.then(|| ViewFn::from(|| view! { <Badge>"3"</Badge> }));
        props.href = link.then(|| Signal::stored("#button".to_owned()));
        props.children = label.then(|| ToChildren::to_children(move || move || text.get()));
        Button(props)
    };
    let clicks = set.get(|s| s.clicks);
    view! {
        <Cluster>
            {button}
            <span class=class::CONTROL_LABEL>
                {move || format!("Clicked {} times", clicks.get())}
            </span>
        </Cluster>
    }
    .into_any()
}
