//! Lanes and Lane: lists side by side whose rows move within and between
//! them, by drag or keyboard, on [`ReorderTree`](crate::ReorderTree);
//! GroupedLanes: the same lanes, their rows in groups across them
//! (`style/_lanes.scss`).

use std::sync::Arc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::l10n::{args, id, use_phrases};
use crate::lane_cells::{Cells, cell_id};
use crate::props::{get, live, own, text};
use crate::reorder_tree::{Options, Trunk};
use crate::testid::ATTR;
use crate::{
    ButtonSize, ButtonVariant, Count, Menu, ReorderItem, ReorderList, ReorderText, ReorderTreeMove,
    class,
};

/// The lanes' classes.
pub fn lanes() -> String {
    class::LANES.to_owned()
}

/// Lists side by side, like a board's columns, whose rows can be dragged
/// within and between them. Each is a [`Lane`] of [`ReorderItem`]s, each
/// with a [`ReorderTreeHandle`](crate::ReorderTreeHandle).
///
/// From the keyboard, Space on a handle lifts the row, the arrows move it
/// (Left and Right to the next lane), Space drops it and Escape cancels.
/// On a narrow screen each lane takes nearly the full width and snaps into
/// view. Nothing reflows until the drop.
#[component]
pub fn Lanes(
    /// A row moved: from which lane and place to which, as
    /// [`ReorderTree`](crate::ReorderTree)'s `on_move` (`to.index` counted
    /// without the row).
    #[prop(into)]
    on_move: Callback<ReorderTreeMove>,
    /// Where a lifted row aims, each time that changes; `None` once it is set
    /// down. As [`ReorderTree`](crate::ReorderTree)'s `on_aim`.
    #[prop(into, optional)]
    on_aim: Option<Callback<Option<ReorderTreeMove>>>,
    /// Whether a row may go to a place; every place when not given.
    #[prop(into, optional)]
    accepts: Option<Callback<ReorderTreeMove, bool>>,
    /// The texts, overriding the catalog's (which name the lane).
    #[prop(into, optional)]
    text: Option<Callback<ReorderText, String>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// A mouse or pen drags a row from anywhere on it off its controls, a
    /// finger only by its handle (on by default).
    #[prop(into, default = true.into())]
    body_drag: Signal<bool>,
    /// Each handle's name is its `data-tip` tooltip too.
    #[prop(into, optional)]
    tips: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The [`Lane`]s.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let trunk = Trunk::new(Options {
        on_move,
        on_aim,
        accepts,
        text,
        disabled,
        titles: false.into(),
        tips,
        side_by_side: true.into(),
        body_drag,
        grid: None,
    });
    let track = move || {
        view! {
            <div class=classes!(class::LANES_TRACK, class::SCROLL_AREA)>
                {children.map(|children| children())}
            </div>
        }
        .into_any()
    };
    trunk.around(
        move || classes!(class::REORDER, lanes(), own(class)),
        testid,
        track,
    )
}

fn count_of(items: &[ReorderItem]) -> u32 {
    u32::try_from(items.len()).unwrap_or(u32::MAX)
}

/// One lane of [`Lanes`]: a head of its name, count and `end`, held at the
/// top while the lanes scroll, over its rows (the drop area, as tall as the
/// tallest lane) and its `foot`.
#[component]
pub fn Lane(
    /// The lane in the moves, unique among the lanes.
    #[prop(into)]
    id: String,
    /// What the lane is called: its head, its name for assistive
    /// technology and in the announcements.
    #[prop(into)]
    name: Signal<String>,
    /// The count in the head; the rows' when not given.
    #[prop(into, optional)]
    count: MaybeProp<u32>,
    /// What ends the head: a menu, an add button.
    #[prop(into, optional)]
    end: Option<ViewFn>,
    /// What shows while the lane has no rows (over its drop area, so a
    /// row can still be dropped there).
    #[prop(into, optional)]
    empty: Option<ViewFn>,
    /// What follows the rows: an add button, a "more" link.
    #[prop(into, optional)]
    foot: Option<ViewFn>,
    /// The lane's own content is current (`aria-current`), as a board's
    /// column a filter picked.
    #[prop(into, optional)]
    current: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The lane's rows.
    #[prop(into)]
    items: Signal<Vec<ReorderItem>>,
) -> impl IntoView {
    let len = Memo::new(move |_| items.try_with(|items| count_of(items)).unwrap_or_default());
    let count = Signal::derive(move || own(count).or_else(|| len.try_get()).unwrap_or_default());
    let empty = move || {
        let empty = empty.clone();
        let none = len.try_get().unwrap_or_default() == 0;
        none.then(|| view! { <div class=class::LANE_EMPTY>{empty.map(live)}</div> })
    };
    view! {
        <section class=move || classes!(class::LANE, own(class)) aria-label=move || get(name)
            aria-current=move || get(current).then_some("true")
            {..custom_attribute(ATTR, text(testid))}>
            {lane_head(name, count, end.map(live))}
            <div class=class::LANE_BODY>
                <ReorderList id name=MaybeProp::derive(move || Some(get(name)))
                    class=class::LANE_ROWS items />
                {empty}
            </div>
            {lane_foot(foot.map(live))}
        </section>
    }
}

fn lane_head(name: Signal<String>, count: Signal<u32>, end: impl IntoView) -> impl IntoView {
    view! {
        <header class=class::LANE_HEAD>
            <span class=class::LANE_TITLE>{move || get(name)}</span>
            <Count class=class::LANE_COUNT value=count />
            <span class=class::LANE_END>{end}</span>
        </header>
    }
}

fn lane_foot(foot: impl IntoView) -> impl IntoView {
    view! { <div class=class::LANE_FOOT>{foot}</div> }
}

/// A lane of [`GroupedLanes`]: its head and foot, shown once for all the
/// groups. Its slots are run once while they are there: read signals in them
/// for what changes.
#[derive(Clone)]
#[non_exhaustive]
pub struct LaneHead {
    /// The lane in the moves (`list`) and in each [`LaneCell`], unique among
    /// the lanes.
    pub id: String,
    /// What the lane is called, in the announcements too.
    pub name: String,
    /// The count in the head; its cells' together when `None`.
    pub count: Option<u32>,
    /// What ends the head: a menu, an add button, of the control height at
    /// most.
    pub end: Option<ViewFn>,
    /// What follows the lane's last group, in none of them: an add button, a
    /// "more" link.
    pub foot: Option<ViewFn>,
    /// The lane's own content is current (`aria-current`).
    pub current: bool,
    pub class: String,
    pub testid: Option<String>,
}

impl LaneHead {
    #[must_use]
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            count: None,
            end: None,
            foot: None,
            current: false,
            class: String::new(),
            testid: None,
        }
    }

    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn end(mut self, end: impl Into<ViewFn>) -> Self {
        self.end = Some(end.into());
        self
    }

    #[must_use]
    pub fn foot(mut self, foot: impl Into<ViewFn>) -> Self {
        self.foot = Some(foot.into());
        self
    }

    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<String>) -> Self {
        self.testid = Some(testid.into());
        self
    }
}

/// One group of [`GroupedLanes`]. Its slots are run once while they are
/// there: read signals in them for what changes.
#[derive(Clone)]
#[non_exhaustive]
pub struct LaneGroup {
    /// The group in the moves, unique among the groups.
    pub id: String,
    /// What the group is called: its head, and with the lane's name in the
    /// announcements.
    pub name: String,
    /// The count in the head across the lanes; its cells' together when
    /// `None`. On a narrow screen a lane's heading counts its own cell.
    pub count: Option<u32>,
    /// A colour on the head's edge and name.
    pub accent: Option<String>,
    /// The items of a menu on the head, opened by a button at its end, and
    /// by a right-click or a long press on the head.
    pub menu: Option<ViewFn>,
    /// What ends the head, before the menu's button. The head is there once
    /// across the lanes and once in each lane, only one kind of them shown,
    /// so this holds no `id` and no state of its own.
    pub end: Option<ViewFn>,
    /// The head's classes across the lanes.
    pub class: String,
    /// The head's across the lanes; a lane's heading has it suffixed `-` and
    /// the lane's id, and the menu of either that suffixed `-menu`.
    pub testid: Option<String>,
    /// Its rows by lane; a lane without a cell has none.
    pub cells: Vec<LaneCell>,
}

impl LaneGroup {
    #[must_use]
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            count: None,
            accent: None,
            menu: None,
            end: None,
            class: String::new(),
            testid: None,
            cells: Vec::new(),
        }
    }

    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn accent(mut self, accent: impl Into<String>) -> Self {
        self.accent = Some(accent.into());
        self
    }

    #[must_use]
    pub fn menu(mut self, menu: impl Into<ViewFn>) -> Self {
        self.menu = Some(menu.into());
        self
    }

    #[must_use]
    pub fn end(mut self, end: impl Into<ViewFn>) -> Self {
        self.end = Some(end.into());
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<String>) -> Self {
        self.testid = Some(testid.into());
        self
    }

    /// Adds the rows of a lane.
    #[must_use]
    pub fn cell(mut self, cell: LaneCell) -> Self {
        self.cells.push(cell);
        self
    }
}

/// The rows of a [`LaneGroup`] in one lane.
#[derive(Clone)]
#[non_exhaustive]
pub struct LaneCell {
    /// The lane's `id`, once in each group.
    pub lane: String,
    /// How many rows count; those given when `None`.
    pub count: Option<u32>,
    /// The classes of the rows' list.
    pub class: String,
    pub testid: Option<String>,
    pub items: Vec<ReorderItem>,
}

impl LaneCell {
    #[must_use]
    pub fn new(lane: impl Into<String>) -> Self {
        Self {
            lane: lane.into(),
            count: None,
            class: String::new(),
            testid: None,
            items: Vec::new(),
        }
    }

    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<String>) -> Self {
        self.testid = Some(testid.into());
        self
    }

    /// The rows.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = ReorderItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    fn len(&self) -> u32 {
        self.count.unwrap_or_else(|| count_of(&self.items))
    }
}

/// The lanes and groups as last given.
#[derive(Default)]
struct Board {
    lanes: Vec<LaneHead>,
    groups: Vec<LaneGroup>,
    cells: Cells,
}

fn lane_at(board: &Board, id: &str) -> Option<usize> {
    board.lanes.iter().position(|lane| lane.id == id)
}

fn group_at(board: &Board, id: &str) -> Option<usize> {
    board.groups.iter().position(|group| group.id == id)
}

/// What a lane or a group of the board has, followed; its default once it is
/// gone.
fn of<T: Default>(
    board: Memo<Arc<Board>>,
    id: StoredValue<String>,
    read: impl Fn(&Board, &str) -> Option<T>,
) -> T {
    let board = board.try_get().unwrap_or_default();
    let read = id.try_with_value(|id| read(&board, id));
    read.flatten().unwrap_or_default()
}

/// A slot that comes and goes, run once while it is there.
fn slot(read: impl Fn() -> Option<ViewFn> + Clone + Send + Sync + 'static) -> impl IntoView {
    let has = {
        let read = read.clone();
        Memo::new(move |_| read().is_some())
    };
    move || {
        let has = has.try_get().unwrap_or_default();
        has.then(|| untrack(&read).map(live))
    }
}

/// [`Lanes`] whose rows are in groups: each [`LaneGroup`] is a band across
/// all the lanes, as tall as its tallest, under a head of its own. The
/// lanes' heads show once and stay at the top, and their feet in a row under
/// the last group.
///
/// On a narrow screen, where the lanes show one at a time, each lane has the
/// groups it has rows of, one under the other, each under a heading that
/// stays below the lane's head while its rows scroll.
///
/// A row moves to any group of any lane in one drag, an empty one too. From
/// the keyboard, as in [`Lanes`], Left and Right go to the same group in the
/// next lane. Up and Down go on past the ends of a group's rows to the same
/// lane of the group before or after; Home and End stay within the group.
///
/// A [`ReorderList`] in a row's content takes rows too. Left and Right go
/// through the lists nested in a group's rows on the way to the next lane;
/// Up, Down, Home and End stay within a nested list.
///
/// On a narrow screen a group without rows in a lane shows only while a row
/// is lifted, as a place to move it to.
#[component]
pub fn GroupedLanes(
    /// The lanes, in order.
    #[prop(into)]
    lanes: Signal<Vec<LaneHead>>,
    /// The groups, in order.
    #[prop(into)]
    groups: Signal<Vec<LaneGroup>>,
    /// A row moved: at both ends `list` is the lane, `group` the group and
    /// `index` the place in that cell (`to.index` counted without the row).
    /// An end in a [`ReorderList`] nested in a row has that list's `id` as
    /// `list`, and no `group`.
    #[prop(into)]
    on_move: Callback<ReorderTreeMove>,
    /// Where a lifted row aims, named as in `on_move`, each time that
    /// changes; `None` once it is set down. As
    /// [`ReorderTree`](crate::ReorderTree)'s `on_aim`.
    #[prop(into, optional)]
    on_aim: Option<Callback<Option<ReorderTreeMove>>>,
    /// Whether a row may go to a place, named as in `on_move`; every place
    /// when not given.
    #[prop(into, optional)]
    accepts: Option<Callback<ReorderTreeMove, bool>>,
    /// The texts, overriding the catalog's (which name the group and the
    /// lane).
    #[prop(into, optional)]
    text: Option<Callback<ReorderText, String>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// A mouse or pen drags a row from anywhere on it off its controls, a
    /// finger only by its handle (on by default).
    #[prop(into, default = true.into())]
    body_drag: Signal<bool>,
    /// Each handle's name is its `data-tip` tooltip too.
    #[prop(into, optional)]
    tips: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let trunk = StoredValue::new(None::<Trunk>);
    let next = move |_: Option<&Arc<Board>>| {
        let (lanes, groups) = (get(lanes), get(groups));
        if let Some(trunk) = trunk.try_get_value().flatten() {
            trunk.before();
        }
        let cells = Cells::of(
            lanes.iter().map(|lane| lane.id.clone()).collect(),
            groups.iter().map(|group| group.id.clone()).collect(),
        );
        Arc::new(Board {
            lanes,
            groups,
            cells,
        })
    };
    // Rows may change in what cannot be compared.
    let board = Memo::new_with_compare(next, |_, _| true);
    let named = move |m: &ReorderTreeMove| {
        let board = board.try_get_untracked().unwrap_or_default();
        board.cells.named(m)
    };
    let tree = Trunk::new(Options {
        on_move: Callback::new(move |m| {
            on_move.try_run(named(&m));
        }),
        on_aim: on_aim.map(|on_aim| {
            Callback::new(move |m: Option<ReorderTreeMove>| {
                on_aim.try_run(m.map(|m| named(&m)));
            })
        }),
        accepts: accepts
            .map(|accepts| Callback::new(move |m| accepts.try_run(named(&m)).unwrap_or_default())),
        text,
        disabled,
        titles: false.into(),
        tips,
        side_by_side: true.into(),
        body_drag,
        grid: Some(Signal::derive(move || {
            let board = board.try_get().unwrap_or_default();
            board.cells.grid.clone()
        })),
    });
    trunk.set_value(Some(tree));

    let bands = move || {
        let board = board.try_get().unwrap_or_default();
        let ids = board.groups.iter().map(|group| group.id.clone());
        ids.collect::<Vec<_>>()
    };
    let columns = move || {
        let board = board.try_get().unwrap_or_default();
        let ids = board.lanes.iter().map(|lane| lane.id.clone());
        ids.collect::<Vec<_>>()
    };
    let style = move || {
        let board = board.try_get().unwrap_or_default();
        format!(
            "--lanes-count: {}; --lanes-groups: {}",
            board.lanes.len().max(1),
            board.groups.len().max(1)
        )
    };
    // `LIFTING` while a row is lifted.
    let track = move || {
        let lifting = tree.lifting().then_some(class::LIFTING);
        classes!(
            class::LANES_TRACK,
            class::GROUPED,
            class::SCROLL_AREA,
            lifting
        )
    };
    let content = move || {
        view! {
            <div class={track} style={style}>
                <For each={bands} key=String::clone children=move |id| band(board, id) />
                <For each={columns} key=String::clone children=move |id| column(board, id, bands) />
            </div>
        }
        .into_any()
    };
    tree.around(
        move || classes!(class::REORDER, self::lanes(), own(class)),
        testid,
        content,
    )
}

fn total(counts: impl Iterator<Item = u32>) -> u32 {
    counts.fold(0, u32::saturating_add)
}

/// Something of a group.
fn of_group<T: Default>(
    board: Memo<Arc<Board>>,
    id: StoredValue<String>,
    read: impl Fn(&LaneGroup) -> T,
) -> T {
    of(board, id, |board, id| {
        board.groups.get(group_at(board, id)?).map(&read)
    })
}

/// Something of a lane.
fn of_lane<T: Default>(
    board: Memo<Arc<Board>>,
    id: StoredValue<String>,
    read: impl Fn(&LaneHead) -> T,
) -> T {
    of(board, id, |board, id| {
        board.lanes.get(lane_at(board, id)?).map(&read)
    })
}

/// A group's head across the lanes.
fn band(board: Memo<Arc<Board>>, id: String) -> impl IntoView {
    let id = StoredValue::new(id);
    let at = move || {
        let at = of(board, id, group_at);
        format!("--lane-group-at: {}", at.saturating_add(1))
    };
    let count = Signal::derive(move || {
        of_group(board, id, |group| {
            let cells = group.cells.iter().map(LaneCell::len);
            group.count.unwrap_or_else(|| total(cells))
        })
    });
    let classes = move || {
        classes!(
            class::LANES_BAND,
            of_group(board, id, |group| group.class.clone())
        )
    };
    let testid = MaybeProp::derive(move || of_group(board, id, |group| group.testid.clone()));
    view! {
        <div class={classes} style={at}>{group_head(board, id, count, testid)}</div>
    }
}

/// A lane: its head, its cell of each group and its foot.
fn column(
    board: Memo<Arc<Board>>,
    id: String,
    groups: impl Fn() -> Vec<String> + Send + 'static,
) -> impl IntoView {
    let id = StoredValue::new(id);
    let at = move || {
        let at = of(board, id, lane_at);
        format!("--lane-at: {}", at.saturating_add(1))
    };
    let name = Signal::derive(move || of_lane(board, id, |lane| lane.name.clone()));
    let count = Signal::derive(move || {
        of(board, id, |board, id| {
            let lane = board.lanes.get(lane_at(board, id)?)?;
            let own =
                |group: &LaneGroup| group.cells.iter().find(|c| c.lane == id).map(LaneCell::len);
            let cells = board.groups.iter().filter_map(own);
            Some(lane.count.unwrap_or_else(|| total(cells)))
        })
    });
    let classes = move || {
        let own = of_lane(board, id, |lane| lane.class.clone());
        classes!(class::LANE, class::GROUPED, own)
    };
    let current = move || of_lane(board, id, |lane| lane.current.then_some("true"));
    let testid = move || of_lane(board, id, |lane| lane.testid.clone());
    view! {
        <section class={classes} style={at} aria-label=move || get(name) aria-current={current}
            {..custom_attribute(ATTR, testid)}>
            {lane_head(name, count, slot(move || of_lane(board, id, |lane| lane.end.clone())))}
            <For each={groups} key=String::clone children=move |group| cell(board, group, id) />
            {lane_foot(slot(move || of_lane(board, id, |lane| lane.foot.clone())))}
        </section>
    }
}

/// The rows of a group in a lane, under the heading a narrow screen shows.
fn cell(board: Memo<Arc<Board>>, group: String, lane: StoredValue<String>) -> impl IntoView {
    let phrases = use_phrases();
    let list = lane
        .try_with_value(|lane| cell_id(&group, lane))
        .unwrap_or_default();
    let group = StoredValue::new(group);
    let own = Memo::new_with_compare(
        move |_| {
            of_group(board, group, |group| {
                let own = |cell: &&LaneCell| lane.try_with_value(|l| cell.lane == *l) == Some(true);
                group.cells.iter().find(own).cloned()
            })
        },
        |_, _| true,
    );
    let own = move || own.try_get().flatten();
    let count = Signal::derive(move || own().map_or(0, |cell| cell.len()));
    let name = MaybeProp::derive(move || {
        let group = of_group(board, group, |group| group.name.clone());
        let lane = of_lane(board, lane, |lane| lane.name.clone());
        let args = args([("group", group.as_str()), ("lane", lane.as_str())]);
        Some(phrases.say_with(id!("sockel-lanes-cell"), &args))
    });
    let shown = move || {
        let absent = own().is_none_or(|cell| cell.items.is_empty());
        classes!(class::LANE_GROUP, absent.then_some(class::EMPTY))
    };
    let testid = MaybeProp::derive(move || {
        let testid = of_group(board, group, |group| group.testid.clone())?;
        lane.try_with_value(|lane| format!("{testid}-{lane}"))
    });
    let classes = move || {
        let own = own().map(|cell| cell.class);
        Some(classes!(class::LANE_ROWS, class::LANE_CELL, own))
    };
    view! {
        <div class={shown}>
            <div class=class::LANE_GROUP_TOP>{group_head(board, group, count, testid)}</div>
            <ReorderList id=list name class=MaybeProp::derive(classes)
                testid=MaybeProp::derive(move || own()?.testid)
                items=Signal::derive(move || own().map(|cell| cell.items).unwrap_or_default()) />
        </div>
    }
}

fn group_head(
    board: Memo<Arc<Board>>,
    id: StoredValue<String>,
    count: Signal<u32>,
    testid: MaybeProp<String>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let name = Signal::derive(move || of_group(board, id, |group| group.name.clone()));
    let menu = move || of_group(board, id, |group| group.menu.clone());
    let has_menu = Memo::new(move |_| menu().is_some());
    let context = move |e: MouseEvent| {
        let has_menu = has_menu.try_get_untracked().unwrap_or_default();
        if has_menu && open.try_get_untracked() == Some(false) {
            e.prevent_default();
            open.try_set(true);
        }
    };
    let button = move || {
        has_menu.try_get().unwrap_or_default().then(|| {
            view! {
                <Menu label=MaybeProp::derive(move || Some(get(name))) variant=ButtonVariant::Ghost
                    size=ButtonSize::Small open=MaybeProp::derive(move || open.try_get())
                    on_toggle=move |next| { open.try_set(next); }
                    testid=MaybeProp::derive(move || own(testid).map(|t| format!("{t}-menu")))>
                    {untrack(menu).map(live)}
                </Menu>
            }
        })
    };
    let style = move || {
        let accent = of_group(board, id, |group| group.accent.clone());
        accent.map(|accent| format!("--lane-group-accent: {accent}"))
    };
    view! {
        <header class=class::LANE_GROUP_HEAD style={style} on:contextmenu={context}
            {..custom_attribute(ATTR, text(testid))}>
            <span class=class::LANE_TITLE>{move || get(name)}</span>
            <Count class=class::LANE_COUNT value=count />
            <span class=class::LANE_END>
                {slot(move || of_group(board, id, |group| group.end.clone()))}
                {button}
            </span>
        </header>
    }
}
