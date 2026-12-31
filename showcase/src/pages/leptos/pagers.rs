use leptos::prelude::*;
use sockel_leptos08::{Pager, PagerCounts, PagerSummary};

use super::Fields;
use crate::pages::pagers::Shown;

pub fn pager(state: ArcRwSignal<Shown>, on_page: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let summary = set.get(|s| {
        let first = s.page * 50 + 1;
        s.summary.then(|| {
            PagerSummary::new(
                format!("{first}–{} of {}", s.page * 50 + 50, 50 * s.pages),
                format!("Page {} of {}", s.page + 1, s.pages),
            )
        })
    });
    let counts = set.get(|s| s.counts.then(|| PagerCounts::new(50 * s.pages, 50)));
    view! {
        <Pager page=set.get(|s| s.page) pages=set.get(|s| s.pages) slots=set.get(|s| s.slots)
            edges=set.get(|s| s.edges) phone_steps=set.get(|s| s.phone_steps)
            titles=set.get(|s| s.titles) disabled=set.get(|s| s.disabled)
            busy=set.get(|s| s.busy) summary counts on_page />
    }
    .into_any()
}
