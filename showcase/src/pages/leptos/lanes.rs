use leptos::prelude::*;
use sockel_leptos08::{
    Button, ButtonSize, ButtonVariant, GroupedLanes, Lane, LaneCell, LaneGroup, LaneHead, Lanes,
    MenuItem, ReorderItem, ReorderList, ReorderTreeHandle, ReorderTreeMove,
};

use super::{Fields, moved};
use crate::class;
use crate::controls::Text;
use crate::pages::lanes::{BOX, BOX_LIST, GROUPS, GroupsShown, LANES, Shown, Told};

fn card(row: String, text: Signal<Text>) -> ReorderItem {
    ReorderItem::new(row.clone(), row.clone())
        .class(class::LANE_CARD)
        .content(move || {
            let row = row.clone();
            view! { <ReorderTreeHandle /> <span>{move || text.get().of(&row)}</span> }
        })
}

pub fn lanes(state: ArcRwSignal<Shown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let (text, guarded) = (set.get(|s| s.text), set.get(|s| s.guarded));
    let lane = move |name: &'static str| {
        let rows = set.get(move |s| {
            let own = s.board.iter().find(|(lane, _)| lane == name);
            own.map(|(_, rows)| rows.clone()).unwrap_or_default()
        });
        let items = Signal::derive(move || {
            let rows = rows.get().into_iter();
            rows.map(|row| card(row, text)).collect::<Vec<_>>()
        });
        view! {
            <Lane id=name name items empty=move || text.get().of("Nothing here")
                end=|| view! { <button type="button" class=class::BUTTON>"+"</button> } />
        }
    };
    let on_aim = move |m: Option<ReorderTreeMove>| on.run(Told::Aim(m.map(moved)));
    view! {
        <Lanes on_move=move |m| on.run(Told::Move(moved(m)))
            on_aim
            accepts=move |m: ReorderTreeMove| !guarded.get_untracked() || m.to.list != "Done"
            body_drag=set.get(|s| s.body_drag) disabled=set.get(|s| s.disabled)>
            {LANES.iter().map(|(name, _)| lane(name)).collect_view()}
        </Lanes>
    }
    .into_any()
}

pub fn grouped(state: ArcRwSignal<GroupsShown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let (text, guarded) = (set.get(|s| s.text), set.get(|s| s.guarded));
    let (menu, foot) = (set.get(|s| s.menu), set.get(|s| s.foot));
    let (cells, boxed) = (set.get(|s| s.cells.clone()), set.get(|s| s.boxed.clone()));
    let say = move |words: String| on.run(Told::Said(words));
    let lanes = Signal::derive(move || {
        let lane = |name: &'static str| {
            let lane = LaneHead::new(name, name);
            if !foot.get() || !matches!(name, "Todo" | "Done") {
                return lane;
            }
            lane.foot(move || {
                view! {
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Small
                        on_click=move |_| say(format!("More: {name}"))>
                        {move || text.get().of("Show more")}
                    </Button>
                }
            })
        };
        LANES.iter().map(|(name, _)| lane(name)).collect::<Vec<_>>()
    });
    let items = move |name: &'static str| {
        view! {
            <MenuItem on_click=move |_| say(format!("New: {name}"))>"New row here"</MenuItem>
            <MenuItem on_click=move |_| say(format!("Edit: {name}"))>"Edit…"</MenuItem>
        }
    };
    let inside = Signal::derive(move || {
        let rows = boxed.get().into_iter();
        rows.map(|row| card(row, text)).collect::<Vec<_>>()
    });
    let item = move |row: String| {
        if row != BOX.0 {
            return card(row, text);
        }
        ReorderItem::new(row.clone(), row.clone())
            .class(class::REORDER_GROUP)
            .content(move || {
                let name = row.clone();
                view! {
                    <div class=class::LANE_CARD>
                        <ReorderTreeHandle />
                        <strong>{move || text.get().of(&name)}</strong>
                    </div>
                    <ReorderList id=BOX_LIST name=row.clone() class=class::REORDER_ENTRIES
                        items=inside />
                }
            })
    };
    let groups = Signal::derive(move || {
        let group =
            |((id, name, accent, _), rows): (&crate::pages::lanes::Group, Vec<Vec<String>>)| {
                let name = *name;
                let mut group = LaneGroup::new(*id, text.get().of(name));
                if let Some(accent) = accent {
                    group = group.accent(*accent);
                }
                if menu.get() {
                    group = group.menu(move || items(name));
                }
                LANES
                    .iter()
                    .zip(rows)
                    .fold(group, |group, ((lane, _), rows)| {
                        group.cell(LaneCell::new(*lane).items(rows.into_iter().map(item)))
                    })
            };
        GROUPS
            .iter()
            .zip(cells.get())
            .map(group)
            .collect::<Vec<_>>()
    });
    let on_aim = move |m: Option<ReorderTreeMove>| on.run(Told::Aim(m.map(moved)));
    view! {
        <GroupedLanes lanes groups on_move=move |m| on.run(Told::Move(moved(m)))
            on_aim
            accepts=move |m: ReorderTreeMove| !guarded.get_untracked() || m.to.list != "Done" />
    }
    .into_any()
}
