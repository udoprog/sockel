use leptos::prelude::*;
use sockel_leptos08::{Change, DiffView, TextDiff};
use sockel_yew023 as y;

use super::{Fields, Twin};
use crate::pages::diff_view::{Set, changes};
use crate::pages::text_diff::{Shown, sample};

pub fn text_diff(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    view! {
        <TextDiff old=set.get(|s| sample(s.sample).old.map(str::to_owned))
            new=set.get(|s| sample(s.sample).new.map(str::to_owned))
            context=set.get(|s| s.context) max_lines=set.get(|s| sample(s.sample).max_lines)
            label=set.get(|s| sample(s.sample).label.to_owned()) testid="text-diff" />
    }
    .into_any()
}

fn change(change: &y::Change) -> Change {
    let mut out = Change::new(change.path.to_string(), change.kind.twin());
    out.from = change.from.as_ref().map(ToString::to_string);
    out.old = change.old.as_ref().map(ToString::to_string);
    out.new = change.new.as_ref().map(ToString::to_string);
    let details = change.details.iter();
    out.details = details
        .map(|(old, new)| (old.to_string(), new.to_string()))
        .collect();
    out
}

pub fn diff_view(state: ArcRwSignal<Set>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let changes = set.get(|set| changes(*set).iter().map(change).collect::<Vec<_>>());
    view! { <DiffView changes testid="diff-view" /> }.into_any()
}
