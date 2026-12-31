use yew::prelude::*;

use sockel_yew023::{
    Gap, ReorderItem, ReorderList, ReorderSpot, ReorderTree, ReorderTreeHandle, ReorderTreeMove,
    Stack,
};

use super::leptos::reorder_tree as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const GROUPS: &[(&str, &[&str])] = &[
    ("Fruit", &["Apple", "Banana", "Cherry"]),
    ("Roots", &["Beet", "Carrot"]),
    ("Empty", &[]),
];

#[derive(Clone, PartialEq)]
pub struct Shown {
    pub groups: Vec<(String, Vec<String>)>,
    pub disabled: bool,
    pub titles: bool,
    pub body_drag: bool,
}

/// What a Leptos tree tells its page.
pub enum Told {
    Move(ReorderTreeMove),
    Aim(Option<ReorderTreeMove>),
}

type Groups = Vec<(AttrValue, Vec<AttrValue>)>;

/// Applies a move: a group among the groups, an entry within or between
/// groups.
fn apply(groups: &mut Groups, m: &ReorderTreeMove) {
    let (from, to) = (&m.from, &m.to);
    if from.list == "groups" {
        let group = groups.remove(from.index);
        groups.insert(to.index.min(groups.len()), group);
        return;
    }
    let find = |groups: &Groups, list: &AttrValue| groups.iter().position(|(n, _)| n == list);
    let (Some(a), Some(b)) = (find(groups, &from.list), find(groups, &to.list)) else {
        return;
    };
    let entry = groups[a].1.remove(from.index);
    let into = &mut groups[b].1;
    into.insert(to.index.min(into.len()), entry);
}

/// The rows of a tree as the Leptos components take them.
const LEPTOS_GROUPS: &str = r#"let entry = |name: String| {
    ReorderItem::new(name.clone(), name.clone())
        .content(move || view! { <ReorderTreeHandle />{name.clone()} })
};
let group = move |group: Group| {
    let Group { name, entries } = group;
    ReorderItem::new(name.clone(), name.clone()).content(move || {
        let items = entries.iter().cloned().map(entry).collect::<Vec<_>>();
        view! {
            <ReorderTreeHandle />{name.clone()}
            <ReorderList id=name.clone() items />
        }
    })
};
let groups = Signal::derive(move || {
    board.get().into_iter().map(group).collect::<Vec<_>>()
});"#;

#[function_component]
pub fn ReorderTreePage() -> Html {
    let framework = use_framework();
    let groups = use_state(|| {
        GROUPS
            .iter()
            .map(|(name, entries)| {
                (
                    AttrValue::from(*name),
                    entries.iter().map(|e| AttrValue::from(*e)).collect(),
                )
            })
            .collect::<Groups>()
    });
    let disabled = use_state(|| false);
    let titles = use_state(|| false);
    let body_drag = use_state(|| false);
    let moved = use_state(String::new);
    let aimed = use_state(|| None::<ReorderTreeMove>);
    let on_aim = {
        let aimed = aimed.clone();
        Callback::from(move |m| aimed.set(m))
    };

    let on_move = {
        let groups = groups.clone();
        let moved = moved.clone();
        Callback::from(move |m: ReorderTreeMove| {
            let mut next = (*groups).clone();
            apply(&mut next, &m);
            groups.set(next);
            moved.set(format!(
                "{} {} → {} {}",
                m.from.list, m.from.index, m.to.list, m.to.index
            ));
        })
    };
    // Groups stay among the groups, entries in a group.
    let accepts =
        Callback::from(|m: ReorderTreeMove| (m.from.list == "groups") == (m.to.list == "groups"));

    let controls = html! {
        <>
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="titles" value={*titles} on_change={bind(&titles)} />
            <Toggle label="body_drag" value={*body_drag} on_change={bind(&body_drag)} />
        </>
    };
    let lets = match framework {
        Framework::Yew023 => Vec::new(),
        Framework::Leptos08 => LEPTOS_GROUPS.lines().map(str::to_owned).collect(),
    };
    let code = snippet_in(
        framework,
        &lets,
        El::new("ReorderTree")
            .expr("on_move", "on_move.clone()")
            .expr("on_aim", "on_aim.clone()")
            .expr(
                "accepts",
                match framework {
                    Framework::Yew023 => "Some(accepts)",
                    Framework::Leptos08 => "accepts",
                },
            )
            .flag("disabled", *disabled)
            .flag("titles", *titles)
            .flag("body_drag", *body_drag)
            .child(match framework {
                Framework::Yew023 => El::new("ReorderList")
                    .text("id", "groups")
                    .line("{ for groups.iter().map(|group| html_nested! {")
                    .line("    <ReorderItem id={group.name.clone()} name={group.name.clone()}>")
                    .line("        <ReorderTreeHandle /> { group.name.clone() }")
                    .line("        <ReorderList id={group.name.clone()}>")
                    .line("            { for group.entries.iter().map(entry) }")
                    .line("        </ReorderList>")
                    .line("    </ReorderItem>")
                    .line("}) }"),
                Framework::Leptos08 => El::new("ReorderList")
                    .text("id", "groups")
                    .expr("items", "groups"),
            }),
    );
    let spot = ReorderSpot::new("groups", 0);

    let sample = match framework {
        Framework::Yew023 => html! {
                <ReorderTree {on_move} {on_aim} accepts={Some(accepts)} disabled={*disabled} titles={*titles} body_drag={*body_drag}>
                    <ReorderList id="groups" class={class::REORDER_ITEMS}>
                        { for groups.iter().map(|(name, entries)| html_nested! {
                            <ReorderItem id={name.clone()} name={name.clone()} class={class::REORDER_GROUP}>
                                <div class={class::REORDER_ITEM}>
                                    <ReorderTreeHandle />
                                    <strong>{ name.clone() }</strong>
                                </div>
                                <ReorderList id={name.clone()} class={class::REORDER_ENTRIES}>
                                    { for entries.iter().map(|entry| html_nested! {
                                        <ReorderItem id={entry.clone()} name={entry.clone()} class={class::REORDER_ITEM}>
                                            <ReorderTreeHandle />
                                            <span>{ entry.clone() }</span>
                                        </ReorderItem>
                                    }) }
                                </ReorderList>
                            </ReorderItem>
                        }) }
                    </ReorderList>
                </ReorderTree>
        },
        Framework::Leptos08 => {
            let own = |(name, entries): &(AttrValue, Vec<AttrValue>)| {
                (
                    name.to_string(),
                    entries.iter().map(ToString::to_string).collect(),
                )
            };
            let state = Shown {
                groups: groups.iter().map(own).collect(),
                disabled: *disabled,
                titles: *titles,
                body_drag: *body_drag,
            };
            let on_event = Callback::from(move |told| match told {
                Told::Move(m) => on_move.emit(m),
                Told::Aim(m) => on_aim.emit(m),
            });
            html! {
                <Island<Shown, Told> {state} {on_event} view={leptos::reorder_tree as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `ReorderTree` when items can move both within a list and across \
                   nested `ReorderList` containers, such as groups containing child entries. Give \
                   each `ReorderList` a unique `id` (and optional `name` for screen-reader \
                   announcements), render each draggable row as a `ReorderItem` containing a \
                   `ReorderTreeHandle`, and handle moves in `on_move` (`ReorderTreeMove` gives \
                   `from` and `to` `ReorderSpot`s). `on_aim` hears where a lifted row would land, \
                   as it changes, and `None` once it is set down. Pass `accepts` to restrict which lists may \
                   receive a row (for example, keeping groups at the top level and entries inside \
                   groups), `body_drag=true` to drag rows from anywhere off their controls with a \
                   mouse, and `disabled` or `titles` as needed. Keyboard users press Space to \
                   lift a handle, arrow keys to step into and out of nested lists, Space to drop, \
                   and Escape to cancel. Try reordering below and copy the generated markup \
                   from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                <p class={class::CONTROL_LABEL}>
                    { if let Some(m) = &*aimed {
                        format!("Aims at: {} {}", m.to.list, m.to.index)
                    } else if moved.is_empty() {
                        "No moves yet. Drag a handle or press Space on one to reorder.".to_owned()
                    } else {
                        format!("Last move: {}", *moved)
                    } }
                </p>
                <code class={class::CLASS_CALL}>
                    { format!("{spot:?}") }
                </code>
            </Demo>
        </Stack>
    }
}
