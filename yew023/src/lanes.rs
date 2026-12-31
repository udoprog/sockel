//! Lanes and Lane: lists side by side whose rows move within and between
//! them, by drag or keyboard, on [`ReorderTree`]; GroupedLanes: the same
//! lanes, their rows in groups across them (`style/_lanes.scss`).

use std::rc::Rc;

use crate::l10n::{Say, args, id, use_translator};
use crate::reorder_tree::{Grid, ReorderTreeProps, use_lifting, use_tree};
use crate::testid::with_testid;
use web_sys::Node;
use yew::prelude::*;

use crate::{
    ButtonSize, ButtonVariant, Count, Menu, ReorderItem, ReorderList, ReorderSpot, ReorderText,
    ReorderTree, ReorderTreeMove, class,
};

#[derive(Properties, PartialEq)]
pub struct LanesProps {
    /// A row moved: from which lane and place to which, as
    /// [`ReorderTree`]'s `on_move` (`to.index` counted without the row).
    pub on_move: Callback<ReorderTreeMove>,
    /// Where a lifted row aims, each time that changes; `None` once it is set
    /// down. As [`ReorderTree`]'s `on_aim`.
    #[prop_or_default]
    pub on_aim: Callback<Option<ReorderTreeMove>>,
    /// Whether a row may go to a place; every place when `None`.
    #[prop_or_default]
    pub accepts: Option<Callback<ReorderTreeMove, bool>>,
    /// The texts, overriding the catalog's (which name the lane).
    #[prop_or_default]
    pub text: Option<Callback<ReorderText, String>>,
    #[prop_or_default]
    pub disabled: bool,
    /// A mouse or pen drags a row from anywhere on it off its controls, a
    /// finger only by its handle (on by default).
    #[prop_or(true)]
    pub body_drag: bool,
    /// Each handle's name is its `data-tip` tooltip too.
    #[prop_or_default]
    pub tips: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    pub children: ChildrenWithProps<Lane>,
}

impl Default for LanesProps {
    fn default() -> Self {
        Self {
            on_move: Default::default(),
            on_aim: Default::default(),
            accepts: Default::default(),
            text: Default::default(),
            disabled: Default::default(),
            body_drag: ::yew::html::IntoPropValue::into_prop_value(true),
            tips: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
}

/// The lanes' classes.
pub fn lanes() -> Classes {
    classes!(class::LANES)
}

/// Lists side by side, like a board's columns, whose rows can be dragged
/// within and between them. Each is a [`Lane`] of [`ReorderItem`]s, each
/// with a [`ReorderTreeHandle`](crate::ReorderTreeHandle).
///
/// From the keyboard, Space on a handle lifts the row, the arrows move it
/// (Left and Right to the next lane), Space drops it and Escape cancels.
/// On a narrow screen each lane takes nearly the full width and snaps into
/// view. Nothing reflows until the drop.
#[function_component]
pub fn Lanes(props: &LanesProps) -> Html {
    html! {
        <ReorderTree class={classes!(lanes(), props.class.clone())} testid={props.testid.clone()}
            on_move={props.on_move.clone()} on_aim={props.on_aim.clone()} accepts={props.accepts.clone()}
            text={props.text.clone()} disabled={props.disabled} tips={props.tips} body_drag={props.body_drag} side_by_side=true>
            <div class={classes!(class::LANES_TRACK, class::SCROLL_AREA)}>
                { for props.children.iter() }
            </div>
        </ReorderTree>
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct LaneProps {
    /// The lane in the moves, unique among the lanes.
    pub id: AttrValue,
    /// What the lane is called: its head, its name for assistive
    /// technology and in the announcements.
    pub name: AttrValue,
    /// The count in the head; the rows' when `None`.
    #[prop_or_default]
    pub count: Option<u32>,
    /// What ends the head: a menu, an add button.
    #[prop_or_default]
    pub end: Html,
    /// What shows while the lane has no rows (over its drop area, so a
    /// row can still be dropped there).
    #[prop_or_default]
    pub empty: Html,
    /// What follows the rows: an add button, a "more" link.
    #[prop_or_default]
    pub foot: Html,
    /// The lane's own content is current (`aria-current`), as a board's
    /// column a filter picked.
    #[prop_or_default]
    pub current: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: ChildrenWithProps<ReorderItem>,
}

/// One lane of [`Lanes`]: a head of its name, count and `end`, held at the
/// top while the lanes scroll, over its rows (the drop area, as tall as the
/// tallest lane) and its `foot`.
#[function_component]
pub fn Lane(props: &LaneProps) -> Html {
    let len = props.children.len();
    let count = props
        .count
        .unwrap_or_else(|| u32::try_from(len).unwrap_or(u32::MAX));
    with_testid(
        html! {
            <section class={classes!(class::LANE, props.class.clone())} aria-label={props.name.clone()}
                aria-current={props.current.then_some("true")}>
                { lane_head(&props.name, count, &props.end) }
                <div class={class::LANE_BODY}>
                    <ReorderList id={props.id.clone()} name={props.name.clone()} class={class::LANE_ROWS}>
                        { for props.children.iter() }
                    </ReorderList>
                    if len == 0 {
                        <div class={class::LANE_EMPTY}>{ props.empty.clone() }</div>
                    }
                </div>
                { lane_foot(&props.foot) }
            </section>
        },
        props.testid.clone(),
    )
}

fn lane_head(name: &AttrValue, count: u32, end: &Html) -> Html {
    html! {
        <header class={class::LANE_HEAD}>
            <span class={class::LANE_TITLE}>{ name.clone() }</span>
            <Count class={class::LANE_COUNT} value={count} />
            <span class={class::LANE_END}>{ end.clone() }</span>
        </header>
    }
}

fn lane_foot(foot: &Html) -> Html {
    html! { <div class={class::LANE_FOOT}>{ foot.clone() }</div> }
}

/// A lane of [`GroupedLanes`]: its head and foot, shown once for all the
/// groups.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LaneHead {
    /// The lane in the moves (`list`) and in each [`LaneCell`], unique among
    /// the lanes.
    pub id: AttrValue,
    /// What the lane is called, in the announcements too.
    pub name: AttrValue,
    /// The count in the head; its cells' together when `None`.
    pub count: Option<u32>,
    /// What ends the head: a menu, an add button, of the control height at
    /// most.
    pub end: Html,
    /// What follows the lane's last group, in none of them: an add button, a
    /// "more" link.
    pub foot: Html,
    /// The lane's own content is current (`aria-current`).
    pub current: bool,
    pub class: Classes,
    pub testid: Option<AttrValue>,
}

impl LaneHead {
    pub fn new(id: impl Into<AttrValue>, name: impl Into<AttrValue>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            count: None,
            end: Html::default(),
            foot: Html::default(),
            current: false,
            class: Classes::new(),
            testid: None,
        }
    }

    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn end(mut self, end: Html) -> Self {
        self.end = end;
        self
    }

    #[must_use]
    pub fn foot(mut self, foot: Html) -> Self {
        self.foot = foot;
        self
    }

    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<Classes>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<AttrValue>) -> Self {
        self.testid = Some(testid.into());
        self
    }
}

#[derive(Properties, PartialEq)]
pub struct GroupedLanesProps {
    /// The lanes, in order.
    pub lanes: Vec<LaneHead>,
    /// A row moved: at both ends `list` is the lane, `group` the group and
    /// `index` the place in that cell (`to.index` counted without the row).
    /// An end in a [`ReorderList`] nested in a row has that list's `id` as
    /// `list`, and no `group`.
    pub on_move: Callback<ReorderTreeMove>,
    /// Where a lifted row aims, named as in `on_move`, each time that
    /// changes; `None` once it is set down. As [`ReorderTree`]'s `on_aim`.
    #[prop_or_default]
    pub on_aim: Callback<Option<ReorderTreeMove>>,
    /// Whether a row may go to a place, named as in `on_move`; every place
    /// when `None`.
    #[prop_or_default]
    pub accepts: Option<Callback<ReorderTreeMove, bool>>,
    /// The texts, overriding the catalog's (which name the group and the
    /// lane).
    #[prop_or_default]
    pub text: Option<Callback<ReorderText, String>>,
    #[prop_or_default]
    pub disabled: bool,
    /// A mouse or pen drags a row from anywhere on it off its controls, a
    /// finger only by its handle (on by default).
    #[prop_or(true)]
    pub body_drag: bool,
    /// Each handle's name is its `data-tip` tooltip too.
    #[prop_or_default]
    pub tips: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The groups, in order.
    pub children: ChildrenWithProps<LaneGroup>,
}

impl Default for GroupedLanesProps {
    fn default() -> Self {
        Self {
            lanes: Default::default(),
            on_move: Default::default(),
            on_aim: Default::default(),
            accepts: Default::default(),
            text: Default::default(),
            disabled: Default::default(),
            body_drag: ::yew::html::IntoPropValue::into_prop_value(true),
            tips: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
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
/// A [`ReorderList`] in a row's children takes rows too. Left and Right go
/// through the lists nested in a group's rows on the way to the next lane;
/// Up, Down, Home and End stay within a nested list.
///
/// On a narrow screen a group without rows in a lane shows only while a row
/// is lifted, as a place to move it to.
#[function_component]
pub fn GroupedLanes(props: &GroupedLanesProps) -> Html {
    let phrases = use_translator();
    let groups: Vec<Rc<LaneGroupProps>> = props.children.iter().map(|g| g.props).collect();
    let cells = Rc::new(Cells::of(&props.lanes, &groups));
    let on_move = cells.naming(&props.on_move);
    let on_aim = cells.naming_aim(&props.on_aim);
    let accepts = props.accepts.as_ref().map(|a| cells.naming(a));

    let bands = groups.iter().zip(1_usize..).map(|(group, at)| {
        let count = group
            .count
            .unwrap_or_else(|| total(group.children.iter().map(|cell| cell.props.len())));
        html! {
            <div key={format!("band {}", group.id)} class={classes!(class::LANES_BAND, group.class.clone())}
                style={format!("--lane-group-at: {at}")}>
                <GroupHead name={group.name.clone()} {count} accent={group.accent.clone()} end={group.end.clone()}
                    menu={group.menu.clone()} testid={group.testid.clone()} />
            </div>
        }
    });
    let columns = props.lanes.iter().zip(1_usize..).map(|(lane, at)| {
        let own = |group: &LaneGroupProps| {
            let mut cells = group.children.iter().map(|cell| cell.props);
            cells.find(|cell| cell.lane == lane.id)
        };
        let count = lane.count.unwrap_or_else(|| {
            total(groups.iter().filter_map(|g| own(g)).map(|cell| cell.len()))
        });
        let shown = groups.iter().map(|group| {
            let cell = own(group).unwrap_or_default();
            let absent = cell.children.is_empty().then_some(class::EMPTY);
            let name = phrases.say_with(
                id!("sockel-lanes-cell"),
                &args([("group", group.name.as_str()), ("lane", lane.name.as_str())]),
            );
            let testid = group.testid.as_ref().map(|t| AttrValue::from(format!("{t}-{}", lane.id)));
            html! {
                <div key={group.id.to_string()} class={classes!(class::LANE_GROUP, absent)}>
                    <div class={class::LANE_GROUP_TOP}>
                        <GroupHead name={group.name.clone()} count={cell.len()} accent={group.accent.clone()}
                            end={group.end.clone()} menu={group.menu.clone()} {testid} />
                    </div>
                    <ReorderList id={cell_id(&group.id, &lane.id)} name={AttrValue::from(name)}
                        class={classes!(class::LANE_ROWS, class::LANE_CELL, cell.class.clone())}
                        testid={cell.testid.clone()}>
                        { for cell.children.iter() }
                    </ReorderList>
                </div>
            }
        });
        let section = with_testid(
            html! {
                <section class={classes!(class::LANE, class::GROUPED, lane.class.clone())}
                    style={format!("--lane-at: {at}")} aria-label={lane.name.clone()}
                    aria-current={lane.current.then_some("true")}>
                    { lane_head(&lane.name, count, &lane.end) }
                    { for shown }
                    { lane_foot(&lane.foot) }
                </section>
            },
            lane.testid.clone(),
        );
        html! { <key={format!("lane {}", lane.id)}>{ section }</> }
    });
    let style = format!(
        "--lanes-count: {}; --lanes-groups: {}",
        props.lanes.len().max(1),
        groups.len().max(1)
    );
    let tree = yew::props!(ReorderTreeProps {
        class: classes!(lanes(), props.class.clone()),
        testid: props.testid.clone(),
        on_move,
        on_aim,
        accepts,
        text: props.text.clone(),
        disabled: props.disabled,
        tips: props.tips,
        body_drag: props.body_drag,
        side_by_side: true,
        children: html! {
            <GroupedTrack {style}>
                { for bands }
                { for columns }
            </GroupedTrack>
        },
    });
    html! { <GridTree {tree} grid={cells.grid()} /> }
}

#[derive(Properties, PartialEq)]
struct GroupedTrackProps {
    style: AttrValue,
    children: Html,
}

/// The track of [`GroupedLanes`], `LIFTING` while a row is lifted.
#[function_component]
fn GroupedTrack(props: &GroupedTrackProps) -> Html {
    let lifting = use_lifting().then_some(class::LIFTING);
    html! {
        <div class={classes!(class::LANES_TRACK, class::GROUPED, class::SCROLL_AREA, lifting)}
            style={props.style.clone()}>
            { props.children.clone() }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct GridTreeProps {
    tree: ReorderTreeProps,
    grid: Grid,
}

#[function_component]
fn GridTree(props: &GridTreeProps) -> Html {
    use_tree(&props.tree, Some(props.grid.clone()))
}

fn total(counts: impl Iterator<Item = u32>) -> u32 {
    counts.fold(0, u32::saturating_add)
}

/// The list of a group's rows in a lane, which no other pair of ids shares.
fn cell_id(group: &str, lane: &str) -> AttrValue {
    format!("{}:{group}:{lane}", group.len()).into()
}

/// The lists of [`GroupedLanes`], by the ids the app gave their lanes and
/// groups.
struct Cells {
    lanes: Vec<AttrValue>,
    groups: Vec<AttrValue>,
    grid: Grid,
}

impl Cells {
    fn of(lanes: &[LaneHead], groups: &[Rc<LaneGroupProps>]) -> Self {
        let grid = lanes.iter().enumerate().flat_map(|(l, lane)| {
            let list = move |(g, group): (usize, &Rc<LaneGroupProps>)| {
                (cell_id(&group.id, &lane.id), l, g)
            };
            groups.iter().enumerate().map(list)
        });
        Self {
            grid: Rc::new(grid.collect()),
            lanes: lanes.iter().map(|lane| lane.id.clone()).collect(),
            groups: groups.iter().map(|group| group.id.clone()).collect(),
        }
    }

    fn grid(&self) -> Grid {
        self.grid.clone()
    }

    /// `spot` by lane and group; as it is in a list nested in a row.
    fn spot(&self, spot: &ReorderSpot) -> ReorderSpot {
        let cell = self.grid.iter().find(|(id, ..)| *id == spot.list);
        let cell = cell.and_then(|(_, l, g)| self.lanes.get(*l).zip(self.groups.get(*g)));
        match cell {
            Some((lane, group)) => ReorderSpot::new(lane.clone(), spot.index).group(group.clone()),
            None => spot.clone(),
        }
    }

    fn named(&self, m: &ReorderTreeMove) -> ReorderTreeMove {
        ReorderTreeMove::new(self.spot(&m.from), self.spot(&m.to))
    }

    /// The app's callback, for the tree's moves.
    fn naming<T: 'static>(
        self: &Rc<Self>,
        app: &Callback<ReorderTreeMove, T>,
    ) -> Callback<ReorderTreeMove, T> {
        let (cells, app) = (self.clone(), app.clone());
        Callback::from(move |m: ReorderTreeMove| app.emit(cells.named(&m)))
    }

    fn naming_aim(
        self: &Rc<Self>,
        app: &Callback<Option<ReorderTreeMove>>,
    ) -> Callback<Option<ReorderTreeMove>> {
        let (cells, app) = (self.clone(), app.clone());
        Callback::from(move |m: Option<ReorderTreeMove>| app.emit(m.map(|m| cells.named(&m))))
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct LaneGroupProps {
    /// The group in the moves, unique among the groups.
    pub id: AttrValue,
    /// What the group is called: its head, and with the lane's name in the
    /// announcements.
    pub name: AttrValue,
    /// The count in the head across the lanes; its cells' together when
    /// `None`. On a narrow screen a lane's heading counts its own cell.
    #[prop_or_default]
    pub count: Option<u32>,
    /// A colour on the head's edge and name.
    #[prop_or_default]
    pub accent: Option<AttrValue>,
    /// The items of a menu on the head, opened by a button at its end, and
    /// by a right-click or a long press on the head as a
    /// [`MenuProps::pressed`](crate::MenuProps::pressed) opener's is.
    #[prop_or_default]
    pub menu: Html,
    /// What ends the head, before the menu's button. The head is there once
    /// across the lanes and once in each lane, only one kind of them shown,
    /// so this holds no `id` and no state of its own.
    #[prop_or_default]
    pub end: Html,
    /// The head's classes across the lanes.
    #[prop_or_default]
    pub class: Classes,
    /// The head's across the lanes; a lane's heading has it suffixed `-` and
    /// the lane's id, and the menu of either that suffixed `-menu`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// Its rows by lane; a lane without a cell has none.
    #[prop_or_default]
    pub children: ChildrenWithProps<LaneCell>,
}

/// One group of [`GroupedLanes`], which draws it; nothing by itself.
#[function_component]
pub fn LaneGroup(_: &LaneGroupProps) -> Html {
    Html::default()
}

#[derive(Clone, Properties, Default, PartialEq)]
pub struct LaneCellProps {
    /// The lane's `id`, once in each group.
    pub lane: AttrValue,
    /// How many rows count; those given when `None`.
    #[prop_or_default]
    pub count: Option<u32>,
    /// The classes of the rows' list.
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: ChildrenWithProps<ReorderItem>,
}

impl LaneCellProps {
    fn len(&self) -> u32 {
        self.count
            .unwrap_or_else(|| u32::try_from(self.children.len()).unwrap_or(u32::MAX))
    }
}

/// The rows of a [`LaneGroup`] in one lane, drawn by [`GroupedLanes`];
/// nothing by itself.
#[function_component]
pub fn LaneCell(_: &LaneCellProps) -> Html {
    Html::default()
}

#[derive(Properties, PartialEq)]
struct GroupHeadProps {
    name: AttrValue,
    count: u32,
    accent: Option<AttrValue>,
    end: Html,
    menu: Html,
    testid: Option<AttrValue>,
}

#[function_component]
fn GroupHead(props: &GroupHeadProps) -> Html {
    let head = use_node_ref();
    let open = use_state_eq(|| false);
    let on_toggle = {
        let open = open.clone();
        Callback::from(move |next| open.set(next))
    };
    let has_menu = !crate::button::is_empty(&props.menu);
    let oncontextmenu = has_menu.then(|| {
        let (head, show) = (
            head.clone(),
            crate::menu::right_click(*open, false, on_toggle.clone()),
        );
        Callback::from(move |e: MouseEvent| {
            // One in a menu opened from the head comes through it in Yew only.
            let on = e.target_dyn_into::<Node>();
            if head
                .cast::<Node>()
                .is_some_and(|head| head.contains(on.as_ref()))
            {
                show.emit(e);
            }
        })
    });
    let style = props
        .accent
        .as_ref()
        .map(|accent| format!("--lane-group-accent: {accent}"));
    with_testid(
        html! {
            <header ref={head} class={class::LANE_GROUP_HEAD} {style} {oncontextmenu}>
                <span class={class::LANE_TITLE}>{ props.name.clone() }</span>
                <Count class={class::LANE_COUNT} value={props.count} />
                <span class={class::LANE_END}>
                    { props.end.clone() }
                    if has_menu {
                        <Menu label={props.name.clone()} variant={ButtonVariant::Ghost} size={ButtonSize::Small}
                            open={Some(*open)} {on_toggle}
                            testid={props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-menu")))}>
                            { props.menu.clone() }
                        </Menu>
                    }
                </span>
            </header>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Properties, PartialEq)]
    struct BoardProps {
        rows: usize,
    }

    #[function_component]
    fn Board(props: &BoardProps) -> Html {
        html! {
            <Lanes on_move={Callback::noop()}>
                <Lane id="a" name="Todo">
                    { for (0..props.rows).map(|n| html_nested! {
                        <ReorderItem id={format!("r{n}")} name={format!("Row {n}")}>{ "row" }</ReorderItem>
                    }) }
                </Lane>
                <Lane id="b" name="Done" count={Some(7)} empty={html! { "none" }} />
            </Lanes>
        }
    }

    fn render(rows: usize) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Board>::with_props(BoardProps { rows }).render(),
        )
    }

    #[test]
    fn each_lane_is_a_named_list_with_its_count() {
        let html = render(2);
        assert!(html.contains(r#"data-reorder-list="a""#), "{html}");
        assert!(html.contains(r#"data-reorder-list-name="Done""#), "{html}");
        assert!(html.contains(">2<") && html.contains(">7<"), "{html}");
    }

    #[test]
    fn only_an_empty_lane_shows_its_empty_state() {
        let html = render(1);
        assert_eq!(html.matches(class::LANE_EMPTY).count(), 1, "{html}");
        assert!(html.contains("none"), "{html}");
    }

    #[test]
    fn a_body_drag_marks_every_row_as_grabbable() {
        let html = render(2);
        assert_eq!(html.matches(class::REORDER_GRAB).count(), 2, "{html}");
    }

    fn row(id: &'static str) -> yew::virtual_dom::VChild<ReorderItem> {
        html_nested! { <ReorderItem {id} name={id}>{ id }</ReorderItem> }
    }

    /// `One` has rows in both lanes, `Two` in the second alone.
    #[function_component]
    fn Grouped() -> Html {
        let lanes = vec![
            LaneHead::new("todo", "Todo"),
            LaneHead::new("done", "Done")
                .foot(html! { "Show more" })
                .count(40)
                .current(true),
        ];
        html! {
            <GroupedLanes {lanes} on_move={Callback::noop()}>
                <LaneGroup id="one" name="One" accent="teal" menu={html! { "items" }}>
                    <LaneCell lane="todo">{ row("a") }{ row("b") }</LaneCell>
                    <LaneCell lane="done">{ row("c") }</LaneCell>
                </LaneGroup>
                <LaneGroup id="two" name="Two" testid="two">
                    <LaneCell lane="done" count={Some(9)}>{ row("d") }</LaneCell>
                </LaneGroup>
            </GroupedLanes>
        }
    }

    fn grouped() -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Grouped>::new()
                .hydratable(false)
                .render(),
        )
    }

    /// The names and counts of the heads in `html`, in order.
    fn heads(html: &str, class: &str) -> Vec<(String, String)> {
        let text = |html: &str| {
            let (_, rest) = html.split_once('>').unwrap();
            let mut out = String::new();
            let mut tag = false;
            for c in rest.split("</span>").next().unwrap().chars() {
                match c {
                    '<' => tag = true,
                    '>' => tag = false,
                    c if !tag => out.push(c),
                    _ => {}
                }
            }
            out
        };
        html.split(&format!("class=\"{class}\""))
            .skip(1)
            .map(|head| {
                let name = head.split_once(class::LANE_TITLE).unwrap().1;
                let count = head.split_once(class::LANE_COUNT).unwrap().1;
                (text(name), text(count))
            })
            .collect()
    }

    fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
        let own = |(a, b): &(&str, &str)| ((*a).to_owned(), (*b).to_owned());
        of.iter().map(own).collect()
    }

    #[test]
    fn a_groups_head_counts_every_lane_and_a_lanes_heading_its_own() {
        let html = grouped();
        assert_eq!(
            heads(&html, class::LANE_HEAD),
            pairs(&[("Todo", "2"), ("Done", "40")]),
            "{html}"
        );
        assert_eq!(
            heads(&html, class::LANE_GROUP_HEAD),
            pairs(&[
                ("One", "3"),
                ("Two", "9"),
                ("One", "2"),
                ("Two", "0"),
                ("One", "1"),
                ("Two", "9"),
            ]),
            "{html}"
        );
    }

    #[test]
    fn only_a_group_without_rows_in_a_lane_is_marked_to_be_left_out() {
        let html = grouped();
        let empty = format!("{} {}", class::LANE_GROUP, class::EMPTY);
        assert_eq!(html.matches(&empty).count(), 1, "{html}");
        let (_, rest) = html.split_once(&empty).unwrap();
        let (_, list) = rest.split_once("data-reorder-list-name=").unwrap();
        assert!(list.starts_with("\"Two, Todo\""), "{html}");
    }

    #[test]
    fn a_track_with_nothing_lifted_is_not_lifting() {
        let html = grouped();
        assert!(html.contains(class::LANES_TRACK), "{html}");
        assert!(!html.contains(class::LIFTING), "{html}");
    }

    #[test]
    fn a_lanes_foot_follows_its_last_group_outside_every_list() {
        let html = grouped();
        let empty = format!("<div class=\"{}\"></div></section>", class::LANE_FOOT);
        let full = format!(
            "</div></div><div class=\"{}\">Show more</div></section>",
            class::LANE_FOOT
        );
        // `Todo` has none, so its element is empty and takes no room.
        assert_eq!(html.matches(&empty).count(), 1, "{html}");
        assert_eq!(html.matches(&full).count(), 1, "{html}");
        assert_eq!(html.matches(class::LANE_FOOT).count(), 2, "{html}");
    }

    #[test]
    fn a_group_head_has_its_accent_and_its_menu() {
        let html = grouped();
        assert_eq!(html.matches("--lane-group-accent: teal").count(), 3);
        // One button across the lanes and one in each, none for `Two`.
        assert_eq!(html.matches("aria-haspopup=\"menu\"").count(), 3);
        assert!(html.contains("data-testid=\"two-todo\""), "{html}");
    }

    fn todo_and_done() -> Cells {
        let lanes = [LaneHead::new("todo", "Todo"), LaneHead::new("done", "Done")];
        let group = |id: &'static str| Rc::new(yew::props!(LaneGroupProps { id, name: id }));
        Cells::of(&lanes, &[group("one"), group("two")])
    }

    #[test]
    fn a_move_names_the_lane_and_the_group_at_both_ends() {
        let spot = |group, lane, at| ReorderSpot::new(cell_id(group, lane), at);
        let m = ReorderTreeMove::new(spot("one", "todo", 2), spot("two", "done", 0));
        assert_eq!(
            todo_and_done().named(&m),
            ReorderTreeMove::new(
                ReorderSpot::new("todo", 2).group("one"),
                ReorderSpot::new("done", 0).group("two"),
            )
        );
    }

    #[test]
    fn a_nested_list_keeps_its_id_in_a_move_and_has_no_group() {
        let cells = todo_and_done();
        let cell = ReorderSpot::new(cell_id("one", "todo"), 2);
        let named = ReorderSpot::new("todo", 2).group("one");
        // Its id may be a lane's too.
        for id in ["box", "todo"] {
            let inner = |at| ReorderSpot::new(id, at);
            let is = |from: &ReorderSpot, to: &ReorderSpot| {
                cells.named(&ReorderTreeMove::new(from.clone(), to.clone()))
            };
            assert_eq!(
                is(&cell, &inner(1)),
                ReorderTreeMove::new(named.clone(), inner(1))
            );
            assert_eq!(
                is(&inner(0), &inner(1)),
                ReorderTreeMove::new(inner(0), inner(1))
            );
            assert_eq!(
                is(&inner(0), &cell),
                ReorderTreeMove::new(inner(0), named.clone())
            );
        }
    }

    #[test]
    fn accepts_is_asked_of_a_nested_list_and_may_refuse_it() {
        let accepts = Callback::from(|m: ReorderTreeMove| m.to.list != "box");
        let asked = Rc::new(todo_and_done()).naming(&accepts);
        let cell = ReorderSpot::new(cell_id("one", "todo"), 0);
        let (shut, open) = (ReorderSpot::new("box", 0), ReorderSpot::new("bag", 0));
        let ask = |from: &ReorderSpot, to: &ReorderSpot| {
            asked.emit(ReorderTreeMove::new(from.clone(), to.clone()))
        };
        assert!(!ask(&cell, &shut));
        assert!(ask(&cell, &open));
        assert!(ask(&shut, &cell));
    }

    #[test]
    fn an_aim_names_the_lane_and_the_group_as_a_move_does() {
        let told = Rc::new(std::cell::RefCell::new(Vec::new()));
        let app = {
            let told = told.clone();
            Callback::from(move |m| told.borrow_mut().push(m))
        };
        let on_aim = Rc::new(todo_and_done()).naming_aim(&app);
        let from = ReorderSpot::new(cell_id("one", "todo"), 2);
        let cell = ReorderSpot::new(cell_id("two", "done"), 0);
        let inner = ReorderSpot::new("box", 1);
        on_aim.emit(Some(ReorderTreeMove::new(from.clone(), cell)));
        on_aim.emit(Some(ReorderTreeMove::new(from, inner.clone())));
        on_aim.emit(None);

        let from = ReorderSpot::new("todo", 2).group("one");
        let cell = ReorderSpot::new("done", 0).group("two");
        assert_eq!(
            *told.borrow(),
            [
                Some(ReorderTreeMove::new(from.clone(), cell)),
                Some(ReorderTreeMove::new(from, inner)),
                None,
            ]
        );
    }

    #[test]
    fn no_two_cells_share_a_list() {
        assert_ne!(cell_id("a:b", "c"), cell_id("a", "b:c"));
    }

    #[test]
    fn plain_lanes_have_nothing_of_the_groups() {
        let html = render(2);
        for class in [class::GROUPED, class::LANE_GROUP, class::LANES_BAND] {
            assert!(!html.contains(class), "{html}");
        }
    }
}
