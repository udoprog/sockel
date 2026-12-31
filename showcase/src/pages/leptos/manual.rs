use leptos::prelude::*;
use sockel_leptos08::{Manual, ManualRef};

use super::{Fields, Twin};
use crate::pages::manual::{Shown, sample};

pub fn manual(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let ready = set.get(|s| s.state.is_none());
    let manual = Signal::derive_local(move || ManualRef::from(ready.get().then(sample).flatten()));
    view! {
        <Manual manual route=set.get(|s| s.route.clone())
            state=set.get(|s| s.state.map(Twin::twin))
            error_cause=set.get(|s| s.error_cause.map(str::to_owned)) />
    }
    .into_any()
}
