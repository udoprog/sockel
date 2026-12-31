use leptos::prelude::*;
use sockel_leptos08::{ReorderItem, ReorderList, ReorderTree, ReorderTreeHandle, ReorderTreeMove};

use super::{Fields, moved};
use crate::class;
use crate::pages::reorder_tree::{Shown, Told};

pub fn reorder_tree(state: ArcRwSignal<Shown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let entry = |name: String| {
        ReorderItem::new(name.clone(), name.clone())
            .class(class::REORDER_ITEM)
            .content(move || view! { <ReorderTreeHandle /> <span>{name.clone()}</span> })
    };
    let entries = move |group: String| {
        let entries = set.get(move |s| {
            let mut groups = s.groups.iter();
            let own = groups.find(|(name, _)| *name == group);
            own.map(|(_, entries)| entries.clone()).unwrap_or_default()
        });
        Signal::derive(move || entries.get().into_iter().map(entry).collect::<Vec<_>>())
    };
    let group = move |name: String| {
        ReorderItem::new(name.clone(), name.clone())
            .class(class::REORDER_GROUP)
            .content(move || {
                view! {
                    <div class=class::REORDER_ITEM>
                        <ReorderTreeHandle />
                        <strong>{name.clone()}</strong>
                    </div>
                    <ReorderList id=name.clone() class=class::REORDER_ENTRIES
                        items=entries(name.clone()) />
                }
            })
    };
    let names = set.get(|s| {
        s.groups
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>()
    });
    let groups = Signal::derive(move || names.get().into_iter().map(group).collect::<Vec<_>>());
    // Groups stay among the groups, entries in a group.
    let accepts = |m: ReorderTreeMove| (m.from.list == "groups") == (m.to.list == "groups");
    let on_aim = move |m: Option<ReorderTreeMove>| on.run(Told::Aim(m.map(moved)));
    view! {
        <ReorderTree on_move=move |m| on.run(Told::Move(moved(m)))
            on_aim accepts
            disabled=set.get(|s| s.disabled) titles=set.get(|s| s.titles)
            body_drag=set.get(|s| s.body_drag)>
            <ReorderList id="groups" class=class::REORDER_ITEMS items=groups />
        </ReorderTree>
    }
    .into_any()
}
