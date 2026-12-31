use yew::prelude::*;

use sockel_yew023::{
    Button, ButtonSize, ButtonVariant, Gap, GroupedLanes, Lane, LaneCell, LaneGroup, LaneHead,
    Lanes, MenuItem, ReorderItem, ReorderList, ReorderSpot, ReorderTreeHandle, ReorderTreeMove,
    Stack,
};

use super::leptos::lanes as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

pub const LANES: &[(&str, &[&str])] = &[
    ("Todo", &["Write the brief", "Book the room", "Order paper"]),
    ("Doing", &["Draft the plan"]),
    ("Review", &[]),
    ("Done", &["Pick a date", "Ask the team"]),
];

#[derive(Clone, PartialEq)]
pub struct Shown {
    pub board: Vec<(String, Vec<String>)>,
    pub body_drag: bool,
    pub disabled: bool,
    pub guarded: bool,
    pub text: Text,
}

#[derive(Clone, PartialEq)]
pub struct GroupsShown {
    /// Each group's rows by lane.
    pub cells: Vec<Vec<Vec<String>>>,
    pub boxed: Vec<String>,
    pub menu: bool,
    pub foot: bool,
    pub guarded: bool,
    pub text: Text,
}

/// What Leptos lanes tell their page.
pub enum Told {
    Move(ReorderTreeMove),
    Aim(Option<ReorderTreeMove>),
    Said(String),
}

fn strings(rows: &[AttrValue]) -> Vec<String> {
    rows.iter().map(ToString::to_string).collect()
}

type Board = Vec<(AttrValue, Vec<AttrValue>)>;

fn board() -> Board {
    LANES
        .iter()
        .map(|(name, rows)| {
            (
                AttrValue::from(*name),
                rows.iter().map(|r| AttrValue::from(*r)).collect(),
            )
        })
        .collect()
}

/// Applies a move within or between lanes.
fn apply(board: &mut Board, m: &ReorderTreeMove) {
    let find = |board: &Board, id: &AttrValue| board.iter().position(|(n, _)| n == id);
    let (Some(a), Some(b)) = (find(board, &m.from.list), find(board, &m.to.list)) else {
        return;
    };
    let row = board[a].1.remove(m.from.index);
    let into = &mut board[b].1;
    into.insert(m.to.index.min(into.len()), row);
}

const ACCEPTS: &[(&str, bool)] = &[("Every lane", false), ("Block Done", true)];

/// A place, its group first if it is in one.
fn spot(s: &ReorderSpot) -> String {
    match &s.group {
        Some(group) => format!("{group}/{}:{}", s.list, s.index),
        None => format!("{}:{}", s.list, s.index),
    }
}

/// Where the lifted row aims, under the lanes so that it moves nothing.
fn aim_text(aimed: Option<&ReorderTreeMove>) -> Html {
    let text = match aimed {
        Some(m) => format!("Aims at {}", spot(&m.to)),
        None => "No row is lifted.".to_owned(),
    };
    html! { <p class={class::CONTROL_LABEL}>{ text }</p> }
}

#[function_component]
pub fn LanesPage() -> Html {
    let framework = use_framework();
    let board = use_state(board);
    let body_drag = use_state(|| true);
    let disabled = use_state(|| false);
    let guarded = use_state(|| false);
    let text = use_state(|| Text::Short);
    let moved = use_state(String::new);
    let aimed = use_state(|| None::<ReorderTreeMove>);
    let on_aim = {
        let aimed = aimed.clone();
        Callback::from(move |m| aimed.set(m))
    };

    let controls = html! {
        <>
            <Toggle label="body_drag" value={*body_drag} on_change={bind(&body_drag)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Select<bool> label="accepts" options={ACCEPTS} value={*guarded} on_change={bind(&guarded)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <span class={class::CONTROL_LABEL}>{ (*moved).clone() }</span>
        </>
    };

    let on_move = {
        let board = board.clone();
        let moved = moved.clone();
        Callback::from(move |m: ReorderTreeMove| {
            let mut next = (*board).clone();
            apply(&mut next, &m);
            moved.set(format!("Moved {} to {}", spot(&m.from), spot(&m.to)));
            board.set(next);
        })
    };
    let accepts = guarded.then(|| Callback::from(|m: ReorderTreeMove| m.to.list != "Done"));

    let leptos_code = || {
        let lanes = El::new("Lanes")
            .expr("on_move", "on_move")
            .expr("on_aim", "on_aim")
            .flag("body_drag", !*body_drag)
            .flag("disabled", *disabled)
            .expr_if(
                *guarded,
                "accepts",
                "|m: ReorderTreeMove| m.to.list != \"Done\"",
            )
            .line("<For each=move || lanes.get() key=|lane| lane.id.clone() let:lane>")
            .line(
                "    <Lane id=lane.id name=lane.name items=lane.rows empty=|| \"Nothing here\" />",
            )
            .line("</For>");
        let setup = [
            "// Each row of a lane:".to_owned(),
            "ReorderItem::new(row.id, row.name.clone())".to_owned(),
            "    .content(move || view! { <ReorderTreeHandle /> {row.name.clone()} })".to_owned(),
        ];
        snippet_in(Framework::Leptos08, &setup, lanes)
    };
    let yew_code = || {
        snippet_in(
        Framework::Yew023,
        &["let board = use_state(board);".to_owned()],
        El::new("Lanes")
            .expr("on_move", "apply_to(&board)")
            .expr("on_aim", "on_aim")
            .flag("body_drag", !*body_drag)
            .flag("disabled", *disabled)
            .expr_if(
                *guarded,
                "accepts",
                "Some(Callback::from(|m: ReorderTreeMove| m.to.list != \"Done\"))",
            )
            .line("{ for board.iter().map(|(id, rows)| html_nested! {")
            .line("    <Lane id={id.clone()} name={id.clone()} empty={html! { \"Nothing here\" }}>")
            .line("        { for rows.iter().map(|row| html_nested! {")
            .line("            <ReorderItem id={row.clone()} name={row.clone()}>")
            .line("                <ReorderTreeHandle /> { row.clone() }")
            .line("            </ReorderItem>")
            .line("        }) }")
            .line("    </Lane>")
            .line("}) }"),
    )
    };

    let code = match framework {
        Framework::Yew023 => yew_code(),
        Framework::Leptos08 => leptos_code(),
    };

    let text = *text;
    let sample = match framework {
        Framework::Yew023 => html! {
                    <Lanes {on_move} {on_aim} {accepts} body_drag={*body_drag} disabled={*disabled}>
                        { for board.iter().map(|(id, rows)| html_nested! {
                            <Lane id={id.clone()} name={id.clone()}
                                empty={html! { { text.of("Nothing here") } }}
                                end={html! { <button type="button" class={class::BUTTON}>{ "+" }</button> }}>
                                { for rows.iter().map(|row| html_nested! {
                                    <ReorderItem id={row.clone()} name={row.clone()} class={class::LANE_CARD}>
                                        <ReorderTreeHandle />
                                        <span>{ text.of(row) }</span>
                                    </ReorderItem>
                                }) }
                            </Lane>
                        }) }
                    </Lanes>
        },
        Framework::Leptos08 => {
            let own =
                |(name, rows): &(AttrValue, Vec<AttrValue>)| (name.to_string(), strings(rows));
            let state = Shown {
                board: board.iter().map(own).collect(),
                body_drag: *body_drag,
                disabled: *disabled,
                guarded: *guarded,
                text,
            };
            let on_event = Callback::from(move |told| match told {
                Told::Move(m) => on_move.emit(m),
                Told::Aim(m) => on_aim.emit(m),
                Told::Said(_) => {}
            });
            html! {
                <Island<Shown, Told> {state} {on_event} view={leptos::lanes as fn(_, _) -> _} />
            }
        }
    };
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Lanes` with `Lane` children to build board layouts whose items \
                   move within and across columns. Pass `on_move` to update your state from each \
                   `ReorderTreeMove`, `on_aim` to hear where a lifted row would land, optional \
                   `accepts` to forbid specific destination lanes, \
                   and `body_drag` (enabled by default so mouse users can drag anywhere on a card \
                   off its controls, while touch users drag by the `ReorderTreeHandle`). Each \
                   `Lane` takes a unique `id`, `name`, optional `count` (defaults to the number \
                   of child `ReorderItem`s), `end` header controls, `empty` placeholder, and \
                   `foot` content. With a focused handle, press Space to lift, Up/Down to move \
                   within a lane, Left/Right to move across lanes, Space to drop, Escape to \
                   cancel, or Alt+Arrow to move immediately. Try dragging or using the controls \
                   below, then copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <div class={class::LANES_BOX}>
                    { sample }
                </div>
                { aim_text((*aimed).as_ref()) }
            </Demo>
            <Grouped />
        </Stack>
    }
}

/// A group's id, name, colour and rows by lane.
pub type Group = (
    &'static str,
    &'static str,
    Option<&'static str>,
    [&'static [&'static str]; 4],
);

pub const GROUPS: &[Group] = &[
    (
        "beta",
        "Public beta",
        Some("#2f8f83"),
        [
            &["Write the guide", "Invite testers", "Record a tour"],
            &["Fix the sign-up"],
            &["Check the wording"],
            &["Set up the list", "Pick a name"],
        ],
    ),
    (
        "launch",
        "Launch",
        Some("#b4562f"),
        [
            &["Book the venue", "Order posters"],
            &[],
            &["Press release"],
            &[],
        ],
    ),
    ("later", "Later", None, [&["Translate it"], &[], &[], &[]]),
];

/// The row with a list of its own, and that list's rows at first.
pub const BOX: (&str, &[&str]) = ("Fix the sign-up", &["Check the form", "Test the mail"]);
pub const BOX_LIST: &str = "sign-up";

#[derive(Clone)]
struct Rows {
    /// Each group's by lane.
    cells: Vec<[Vec<AttrValue>; 4]>,
    /// Those in [`BOX`].
    boxed: Vec<AttrValue>,
}

impl Rows {
    fn new() -> Self {
        let own = |rows: &&[&'static str]| rows.iter().map(|r| AttrValue::from(*r)).collect();
        Self {
            cells: GROUPS
                .iter()
                .map(|(.., lanes)| lanes.each_ref().map(own))
                .collect(),
            boxed: own(&BOX.1),
        }
    }

    fn list(&mut self, spot: &ReorderSpot) -> Option<&mut Vec<AttrValue>> {
        let Some(group) = &spot.group else {
            return (spot.list == BOX_LIST).then_some(&mut self.boxed);
        };
        let group = GROUPS.iter().position(|g| *group == g.0)?;
        let lane = LANES.iter().position(|(name, _)| spot.list == *name)?;
        self.cells.get_mut(group)?.get_mut(lane)
    }

    /// Applies a move within or between the groups, the lanes and the box.
    fn apply(&mut self, m: &ReorderTreeMove) {
        if self.list(&m.to).is_none() {
            return;
        }
        let from = self.list(&m.from).filter(|rows| m.from.index < rows.len());
        let Some(row) = from.map(|rows| rows.remove(m.from.index)) else {
            return;
        };
        if let Some(into) = self.list(&m.to) {
            into.insert(m.to.index.min(into.len()), row);
        }
    }
}

#[function_component]
fn Grouped() -> Html {
    let framework = use_framework();
    let rows = use_state(Rows::new);
    let menu = use_state(|| true);
    let foot = use_state(|| true);
    let guarded = use_state(|| false);
    let text = use_state(|| Text::Short);
    let said = use_state(String::new);
    let aimed = use_state(|| None::<ReorderTreeMove>);
    let on_aim = {
        let aimed = aimed.clone();
        Callback::from(move |m| aimed.set(m))
    };

    let controls = html! {
        <>
            <Toggle label="menu" value={*menu} on_change={bind(&menu)} />
            <Toggle label="foot" value={*foot} on_change={bind(&foot)} />
            <Select<bool> label="accepts" options={ACCEPTS} value={*guarded} on_change={bind(&guarded)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <span class={class::CONTROL_LABEL}>{ (*said).clone() }</span>
        </>
    };
    let on_move = {
        let (rows, said) = (rows.clone(), said.clone());
        Callback::from(move |m: ReorderTreeMove| {
            let mut next = (*rows).clone();
            next.apply(&m);
            said.set(format!("Moved {} to {}", spot(&m.from), spot(&m.to)));
            rows.set(next);
        })
    };
    let accepts = guarded.then(|| Callback::from(|m: ReorderTreeMove| m.to.list != "Done"));

    let leptos_code = || {
        let lanes = El::new("GroupedLanes")
            .expr("lanes", "lanes")
            .expr("groups", "groups")
            .expr("on_move", "on_move")
            .expr("on_aim", "on_aim")
            .expr_if(
                *guarded,
                "accepts",
                "|m: ReorderTreeMove| m.to.list != \"done\"",
            );
        let setup = [
            "// Each group:".to_owned(),
            "LaneGroup::new(group.id, group.name)".to_owned(),
            format!(
                "    .accent(group.colour){}",
                if *menu { ".menu(group_menu)" } else { "" }
            ),
            "    .cell(LaneCell::new(\"todo\").items(todo))".to_owned(),
            "    .cell(LaneCell::new(\"done\").items(done))".to_owned(),
        ];
        snippet_in(Framework::Leptos08, &setup, lanes)
    };
    let yew_code = || {
        snippet_in(
            Framework::Yew023,
            &[format!(
                "let lanes = vec![LaneHead::new(\"todo\", \"Todo\"), LaneHead::new(\"done\", \"Done\"){}];",
                if *foot { ".foot(more)" } else { "" }
            )],
            El::new("GroupedLanes")
                .expr("lanes", "lanes")
                .expr("on_move", "apply_to(&groups)")
                .expr("on_aim", "on_aim")
                .expr_if(
                    *guarded,
                    "accepts",
                    "Some(Callback::from(|m: ReorderTreeMove| m.to.list != \"done\"))",
                )
                .line("{ for groups.iter().map(|group| html_nested! {")
                .line("    <LaneGroup id={group.id.clone()} name={group.name.clone()}")
                .line_if(*menu, "        menu={group_menu(group)}")
                .line("        accent={group.colour.clone()}>")
                .line("        { for group.lanes.iter().map(|(lane, rows)| html_nested! {")
                .line("            <LaneCell lane={lane.clone()}>")
                .line("                { for rows.iter().map(row) }")
                .line("            </LaneCell>")
                .line("        }) }")
                .line("    </LaneGroup>")
                .line("}) }"),
        )
    };

    let code = match framework {
        Framework::Yew023 => yew_code(),
        Framework::Leptos08 => leptos_code(),
    };

    let text = *text;
    let boxed = &rows.boxed;
    let lanes: Vec<LaneHead> = LANES
        .iter()
        .map(|(name, _)| {
            let lane = LaneHead::new(*name, *name);
            if !*foot || !matches!(*name, "Todo" | "Done") {
                return lane;
            }
            let said = said.clone();
            let onclick = Callback::from(move |_| said.set(format!("More: {name}")));
            lane.foot(html! {
                <Button variant={ButtonVariant::Ghost} size={ButtonSize::Small} {onclick}>
                    { text.of("Show more") }
                </Button>
            })
        })
        .collect();
    let items = |name: &'static str| {
        let pick = |what: &'static str| {
            let said = said.clone();
            Callback::from(move |_| said.set(format!("{what}: {name}")))
        };
        html! {
            <>
                <MenuItem onclick={pick("New")}>{ "New row here" }</MenuItem>
                <MenuItem onclick={pick("Edit")}>{ "Edit…" }</MenuItem>
            </>
        }
    };
    let card = |row: &AttrValue| {
        html_nested! {
            <ReorderItem id={row.clone()} name={row.clone()} class={class::LANE_CARD}>
                <ReorderTreeHandle />
                <span>{ text.of(row) }</span>
            </ReorderItem>
        }
    };
    let item = |row: &AttrValue| {
        if *row != BOX.0 {
            return card(row);
        }
        html_nested! {
            <ReorderItem id={row.clone()} name={row.clone()} class={class::REORDER_GROUP}>
                <div class={class::LANE_CARD}>
                    <ReorderTreeHandle />
                    <strong>{ text.of(row) }</strong>
                </div>
                <ReorderList id={BOX_LIST} name={row.clone()} class={class::REORDER_ENTRIES}>
                    { for boxed.iter().map(card) }
                </ReorderList>
            </ReorderItem>
        }
    };
    let sample = match framework {
        Framework::Yew023 => html! {
                    <GroupedLanes {lanes} {on_move} {on_aim} {accepts}>
                        { for GROUPS.iter().zip(&rows.cells).map(|((id, name, accent, _), rows)| html_nested! {
                            <LaneGroup id={*id} name={text.of(name)} accent={accent.map(AttrValue::from)}
                                menu={if *menu { items(name) } else { Html::default() }}>
                                { for LANES.iter().zip(rows).map(|((lane, _), rows)| html_nested! {
                                    <LaneCell lane={*lane}>
                                        { for rows.iter().map(&item) }
                                    </LaneCell>
                                }) }
                            </LaneGroup>
                        }) }
                    </GroupedLanes>
        },
        Framework::Leptos08 => {
            let own =
                |group: &[Vec<AttrValue>; 4]| group.iter().map(|rows| strings(rows)).collect();
            let state = GroupsShown {
                cells: rows.cells.iter().map(own).collect(),
                boxed: strings(&rows.boxed),
                menu: *menu,
                foot: *foot,
                guarded: *guarded,
                text,
            };
            let said = said.clone();
            let on_event = Callback::from(move |told| match told {
                Told::Move(m) => on_move.emit(m),
                Told::Aim(m) => on_aim.emit(m),
                Told::Said(words) => said.set(words),
            });
            html! {
                <Island<GroupsShown, Told> {state} {on_event} view={leptos::grouped as fn(_, _) -> _} />
            }
        }
    };
    html! {
        <>
            <p class={class::PROSE}>
                { prose("`GroupedLanes` puts the rows of the same lanes in groups: each `LaneGroup` \
                   is a band across them, with a `LaneCell` of rows per lane, an `accent` and a \
                   `menu` its head also opens by right-click or long press. A `LaneHead`'s `foot` \
                   follows the lane's last group. Below the phone \
                   breakpoint each lane lists the groups it has rows of, under headings that \
                   stay while their rows scroll, and while a row is lifted the rest too, as \
                   places to drop it. One `on_move` hears every move, its `from` and \
                   `to` naming the lane (`list`) and the `group`; `on_aim` names where a lifted row \
                   would land in the same way. From the keyboard, Left/Right \
                   go to the same group in the next lane, and Up/Down past a group's rows to the \
                   group above or below. A row can hold a `ReorderList` of its own, whose `id` \
                   names it in the moves, without a `group`; Left/Right step through it too.") }
            </p>
            <Demo {controls} {code}>
                <div class={class::LANES_BOX}>
                    { sample }
                </div>
                { aim_text((*aimed).as_ref()) }
            </Demo>
        </>
    }
}
