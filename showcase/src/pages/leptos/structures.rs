use leptos::prelude::*;
use sockel_leptos08::Seam;

use super::Fields;
use crate::class;
use crate::pages::structures::{SeamShown, SeamTold};

pub fn seam(state: ArcRwSignal<SeamShown>, on: Callback<SeamTold>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text);
    let pane = move |name: &'static str| move || view! { <div class=class::SAMPLE>{move || text.get().of(name)}</div> };
    view! {
        <Seam class=class::SEAM_BOX at=set.get(|s| s.at)
            on_change=move |share| on.run(SeamTold::Changed(share))
            on_settle=move |share| on.run(SeamTold::Settled(share))
            axis=set.twin(|s| s.axis) min=set.get(|s| s.min) max=set.get(|s| s.max)
            start=pane("Start pane") end=pane("End pane") />
    }
    .into_any()
}
