use leptos::prelude::*;
use sockel_leptos08::{
    Button, ButtonSize, ButtonVariant, EmptyState, Reorder, ReorderHandle, ReorderItem, ReorderRow,
    ReorderText, Textarea, use_reorder_text,
};

use super::Fields;
use crate::class;
use crate::pages::reorder::{HEADING, PageShown, Shown, Told, name_of};

/// `class` and those of `more` that are set.
fn classes(class: &str, more: Option<&str>) -> String {
    [Some(class), more]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn reorder(state: ArcRwSignal<Shown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let entries = set.get(|s| s.entries.clone());
    let (text, mixed, grid) = (
        set.get(|s| s.text),
        set.get(|s| s.mixed),
        set.get(|s| s.grid),
    );
    let (has_detail, has_end) = (set.get(|s| s.detail), set.get(|s| s.end));
    let (picked, fixed) = (set.get(|s| s.picked), set.get(|s| s.fixed));
    let (disabled, quick_keys) = (set.get(|s| s.disabled), set.get(|s| s.quick_keys));
    let (titles, body_drag) = (set.get(|s| s.titles), set.get(|s| s.body_drag));
    let auto_scroll = set.get(|s| s.auto_scroll);
    let fallback = use_reorder_text();
    let say = move |t: ReorderText| {
        let quiet = matches!(t, ReorderText::Handle { .. } | ReorderText::Hint);
        let words = fallback.run(t);
        if !quiet {
            on.run(Told::Said(words.clone()));
        }
        words
    };
    let edits = move |i: usize| mixed.get() && i % 3 == 1;
    let detail = move |i: usize| {
        if edits(i) {
            view! { <Textarea value="An open editor" on_input=|_| {} rows=4 /> }.into_any()
        } else {
            format!("Step {}", i + 1).into_any()
        }
    };
    let edit =
        || view! { <Button variant=ButtonVariant::Quiet size=ButtonSize::Small>"Edit"</Button> };

    let rows = Signal::derive(move || {
        let row = |i: usize| {
            let name = name_of(i);
            let mut row = ReorderRow::new(name.clone(), text.get().of(&name));
            if edits(i) || has_detail.get() {
                row = row.detail(move || detail(i));
            }
            if has_end.get() { row.end(edit) } else { row }
        };
        entries.get().into_iter().map(row).collect::<Vec<_>>()
    });
    let items = Signal::derive(move || {
        let heading = || {
            ReorderItem::new("later", "Later")
                .fixed(true)
                .class(class::REORDER_ITEM)
                .content(|| view! { <strong>"Later"</strong> })
        };
        let item = |i: usize| {
            if i == HEADING {
                return heading();
            }
            let name = name_of(i);
            let shown = Memo::new(move |_| text.get().of(&name_of(i)));
            ReorderItem::new(name.clone(), text.get().of(&name))
                .picked(picked.get() && matches!(name.as_str(), "Bravo" | "Delta"))
                .class(classes(class::REORDER_ITEM, grid.get().then_some(class::REORDER_TILE)))
                .content(move || {
                    view! {
                        <ReorderHandle />
                        <strong>{shown}</strong>
                        {move || (edits(i) || has_detail.get()).then(|| view! { <span>{detail(i)}</span> })}
                        {move || has_end.get().then(edit)}
                    }
                })
        };
        let end = fixed.get().then(|| {
            ReorderItem::new("end", "End")
                .fixed(true)
                .lifted_only(true)
                .class(class::REORDER_ITEM)
                .content(|| "Drop here")
        });
        entries
            .get()
            .into_iter()
            .map(item)
            .chain(end)
            .collect::<Vec<_>>()
    });
    let mode = set.get(|s| (s.entries.iter().all(|i| *i == HEADING), s.as_items));
    let scroll = move || auto_scroll.get().then_some(class::REORDER_SCROLL);
    let on_move = move |m| on.run(Told::Move(m));
    let list = move || match mode.get() {
        (true, _) => view! { <EmptyState compact=true title="Nothing to order" /> }.into_any(),
        (_, true) => view! {
            <div class=scroll>
                <Reorder items on_move on_move_picked=move |m| on.run(Told::MovePicked(m)) text=say
                    disabled quick_keys titles body_drag auto_scroll grid
                    class=Signal::derive(move || {
                        let tiles = grid.get();
                        if tiles { class::REORDER_TILES } else { class::REORDER_ITEMS }.to_owned()
                    }) />
            </div>
        }
        .into_any(),
        _ => view! {
            <div class=scroll>
                <Reorder rows on_move text=say divided=set.get(|s| s.divided)
                    boxed=set.get(|s| s.boxed) disabled quick_keys titles body_drag auto_scroll />
            </div>
        }
        .into_any(),
    };
    list.into_any()
}

pub fn paged(state: ArcRwSignal<PageShown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let entries = set.get(|s| s.entries.clone());
    let picked = set.get(|s| s.picked);
    let ends = set.get(|s| (s.first, s.last));
    let items = Signal::derive(move || {
        let item = |i: usize| {
            let name = name_of(i);
            ReorderItem::new(name.clone(), name.clone())
                .class(class::REORDER_ITEM)
                .picked(picked.get() && matches!(name.as_str(), "Alpha" | "Charlie"))
                .content(move || view! { <ReorderHandle /> <strong>{name.clone()}</strong> })
        };
        entries.get().into_iter().map(item).collect::<Vec<_>>()
    });
    let past_end = move |(rows, down): (Vec<usize>, bool)| {
        let (first, last) = ends.get_untracked();
        let more = if down { !last } else { !first };
        if more {
            on.run(Told::PastEnd((rows, down)));
        }
        more
    };
    view! {
        <Reorder items on_move=move |m| on.run(Told::Move(m))
            on_move_picked=move |m| on.run(Told::MovePicked(m))
            on_past_end=move |(row, down)| past_end((vec![row], down)) on_past_end_picked=past_end
            quick_keys=set.get(|s| s.quick_keys) class=class::REORDER_ITEMS />
    }
    .into_any()
}
