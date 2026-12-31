//! ReorderTree and ReorderList: rows moved within and between nested lists
//! (`style/_reorder.scss`).

use crate::testid::with_testid;
use std::cell::RefCell;
use std::rc::Rc;

use crate::l10n::use_translator;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::reorder::{
    AWAY, CONTROLS, HOLD, Press, ReorderItem, ReorderText, SLOP, SURFACE, beside, is_page, phrase,
    phrase_in, place, scroller_of, shown, stale_press, swallow_click, with_data,
};
use crate::slide::{self, Cell, Point};
use crate::timer::Timer;
use crate::tooltip::next_id;
use crate::tree_slide::{ACROSS, LIST, Scan, scroll_to};
use crate::{DragHandle, class};

/// A row.
const ROW: &str = "[data-reorder-key]";
/// A list's `name`, which the announcements placing a row in it say.
const LIST_NAME: &str = "data-reorder-list-name";
/// A row that stays put, which the positions announced do not count.
const FIXED: &str = "data-reorder-fixed";

/// A row's place: the list it is in (a [`ReorderList`]'s `id`) and its
/// index there.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReorderSpot {
    /// The list; the lane in [`GroupedLanes`](crate::GroupedLanes).
    pub list: AttrValue,
    pub index: usize,
    /// The group within the lane, in
    /// [`GroupedLanes`](crate::GroupedLanes) alone.
    pub group: Option<AttrValue>,
}

impl ReorderSpot {
    /// Row `index` of the list `list`.
    pub fn new(list: impl Into<AttrValue>, index: usize) -> Self {
        Self {
            list: list.into(),
            index,
            group: None,
        }
    }

    /// In the group `group` of the lane.
    #[must_use]
    pub fn group(mut self, group: impl Into<AttrValue>) -> Self {
        self.group = Some(group.into());
        self
    }
}

/// A row moved between or within the lists of a [`ReorderTree`]: `to.index`
/// is an index in its list without the row, as [`move_item`](crate::move_item)
/// takes within one list.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReorderTreeMove {
    pub from: ReorderSpot,
    pub to: ReorderSpot,
}

impl ReorderTreeMove {
    /// The row at `from` moved to `to`.
    pub fn new(from: ReorderSpot, to: ReorderSpot) -> Self {
        Self { from, to }
    }
}

/// Where a row lifted from `from` aims: before row `slot` of `list` (the
/// gap, `0..=len`, counted with the row still in place).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Aim {
    list: AttrValue,
    slot: usize,
}

impl Aim {
    /// The aim landing at `to` of `list`, counted without the row.
    fn to(list: AttrValue, to: usize, from: &ReorderSpot) -> Self {
        let slot = if list == from.list && to > from.index {
            to.saturating_add(1)
        } else {
            to
        };
        Self { list, slot }
    }

    fn stays(&self, from: &ReorderSpot) -> bool {
        self.list == from.list
            && (self.slot == from.index || Some(self.slot) == from.index.checked_add(1))
    }

    fn landing(&self, from: &ReorderSpot) -> ReorderSpot {
        let index = if self.list == from.list && self.slot > from.index {
            self.slot.saturating_sub(1)
        } else {
            self.slot
        };
        ReorderSpot::new(self.list.clone(), index)
    }
}

/// Where the lists of a tree stand that are groups within lanes: each one's
/// `id`, and the places of its lane and its group among theirs. [`nested`]
/// adds the lists inside them.
pub(crate) type Grid = Rc<Vec<(AttrValue, usize, usize)>>;

/// One list of a tree in document order: where it sits (the list and row
/// it is inside, by index into the same slice) and how many rows it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TreeList {
    pub(crate) parent: Option<(usize, usize)>,
    pub(crate) len: usize,
}

/// Every drop gap of a tree's lists in reading order, as (list, slot): a
/// list's gap before row `k`, then the lists inside row `k`, then the gap
/// after it, so the arrows step into a nested list and back out of it.
pub(crate) fn tree_slots(lists: &[TreeList]) -> Vec<(usize, usize)> {
    fn walk(lists: &[TreeList], at: usize, out: &mut Vec<(usize, usize)>) {
        let Some(&TreeList { len, .. }) = lists.get(at) else {
            return;
        };
        for row in 0..len {
            out.push((at, row));
            for (inner, list) in lists.iter().enumerate() {
                if list.parent == Some((at, row)) {
                    walk(lists, inner, out);
                }
            }
        }
        out.push((at, len));
    }

    let mut out = Vec::new();
    for (at, list) in lists.iter().enumerate() {
        if list.parent.is_none() {
            walk(lists, at, &mut out);
        }
    }
    out
}

/// `grid` with the lists nested in its cells, in document order (`lists`):
/// each stands where its cell does, which comes first there.
fn nested<'a>(grid: &Grid, lists: impl Iterator<Item = (&'a AttrValue, TreeList)>) -> Grid {
    let mut places: Vec<Option<(usize, usize)>> = Vec::new();
    let mut out = Vec::new();
    for (id, list) in lists {
        let place = match list.parent {
            Some((outer, _)) => places.get(outer).copied().flatten(),
            None => grid
                .iter()
                .find(|(cell, ..)| cell == id)
                .map(|(_, lane, group)| (*lane, *group)),
        };
        places.push(place);
        if let Some((lane, group)) = place {
            out.push((id.clone(), lane, group));
        }
    }
    Rc::new(out)
}

struct Lift {
    from: ReorderSpot,
    key: AttrValue,
    name: AttrValue,
    aim: Aim,
    pointer: bool,
    /// Held off the lists: it lands nowhere.
    away: bool,
    /// Between lists the drop is marked, not slid to ([`Scan::marks`]).
    marks: bool,
}

struct Drag {
    id: i32,
    /// The row's key: a row's events reach the rows around it too.
    key: AttrValue,
    /// A press on the row's body until it moves and takes the pointer; one on
    /// the handle takes it at once.
    deferred: Option<Press<TreeGrip>>,
    /// Where the pointer holds the row, from its corner.
    grip: Point,
    /// The pointer's client position at its last move.
    at: Point,
    /// How far it moves the row from its place.
    by: Point,
    row: HtmlElement,
    /// What has the pointer.
    held: HtmlElement,
    active: bool,
    /// Held by the row itself (`body_drag`, a row without a handle), so the
    /// row hears the pointer, not a handle.
    by_row: bool,
}

impl Drag {
    /// Has the row follow the pointer, `home` its own place.
    fn follow(&mut self, home: Point) {
        self.by = (
            self.at.0 - self.grip.0 - home.0,
            self.at.1 - self.grip.1 - home.1,
        );
        let style = self.row.style();
        let _ = style.set_property("--reorder-shift-x", &format!("{:.2}px", self.by.0));
        let _ = style.set_property("--reorder-shift", &format!("{:.2}px", self.by.1));
    }

    fn corner(&self) -> Point {
        (self.at.0 - self.grip.0, self.at.1 - self.grip.1)
    }

    fn let_go(&self) {
        let style = self.row.style();
        let _ = style.remove_property("--reorder-shift-x");
        let _ = style.remove_property("--reorder-shift");
        if self
            .row
            .get_attribute("style")
            .is_some_and(|s| s.is_empty())
        {
            let _ = self.row.remove_attribute("style");
        }
    }
}

/// A drop told to the app, whose new order is yet to come.
struct Landing {
    key: AttrValue,
    name: AttrValue,
    from: ReorderSpot,
    to: ReorderSpot,
    /// Whether the rows stay slid into it until it comes.
    held: bool,
}

#[derive(Default)]
struct Live {
    lift: Option<Lift>,
    drag: Option<Drag>,
    status: String,
    /// The key of a row just moved, to focus once its new place is
    /// rendered.
    focus: Option<AttrValue>,
    /// The pointer whose drag Escape ended, until it is let go: the click
    /// that ends in is not the row's.
    escaped: Option<i32>,
    /// The aim last told `on_aim`.
    aimed: Option<ReorderTreeMove>,
    /// Counts the changes the lists render.
    version: u32,
    /// The rows' names as last rendered, by list.
    names: Vec<(AttrValue, Vec<AttrValue>)>,
    /// The tree as measured for the press or the lift.
    scan: Option<Scan>,
    /// The tree as it was seen before this render changed it.
    seen: Option<Scan>,
    /// Whether something rendered since the last [`settle`].
    dirty: bool,
    /// Whether the next [`settle`] scrolls to where the row aims.
    reveal: bool,
    landing: Option<Landing>,
    /// The row set down, over the others until it lies still.
    down: Option<AttrValue>,
    /// What wears a slide, and how far each piece was last sent.
    worn: Vec<HtmlElement>,
    sent: Vec<Point>,
    /// Ends a hold or a slide, by `due`.
    timer: Option<Timer>,
    due: bool,
}

impl Live {
    /// Whether a drop waits for the app's new order: until then no row is
    /// where it is seen, so none is lifted.
    fn waits(&self) -> bool {
        self.landing.as_ref().is_some_and(|l| l.held)
    }

    /// Called as the tree or a list renders, before its elements change:
    /// whether it is to [`settle`] before anything is painted. Yew may let
    /// the browser paint between a slow render and its effects, which would
    /// flash the rows out of their places.
    fn render(&mut self, root: &NodeRef) -> bool {
        let moving = self.lift.is_some() || self.landing.is_some() || !self.worn.is_empty();
        if moving {
            self.see(root);
        }
        !std::mem::replace(&mut self.dirty, true) && (moving || self.seen.is_some())
    }

    /// Notes where everything is seen, unless it is noted already.
    fn see(&mut self, root: &NodeRef) {
        if self.seen.is_none()
            && let Some(root) = root.cast::<HtmlElement>()
        {
            self.seen = Some(Scan::of(&root, None, (0.0, 0.0)));
        }
    }

    /// The aim to tell `on_aim` if it is not the one last told, noted as told.
    fn newly_aimed(&mut self) -> Option<Option<ReorderTreeMove>> {
        let aim = self
            .lift
            .as_ref()
            .map(|l| ReorderTreeMove::new(l.from.clone(), l.aim.landing(&l.from)));
        if self.aimed == aim {
            return None;
        }
        self.aimed.clone_from(&aim);
        Some(aim)
    }

    fn name_at(&self, spot: &ReorderSpot) -> Option<&AttrValue> {
        let (_, names) = self.names.iter().find(|(list, _)| *list == spot.list)?;
        names.get(spot.index)
    }

    /// Ends a lift or a wait, the rows seen where they are.
    fn set_down(&mut self, root: &NodeRef) -> Option<Lift> {
        self.see(root);
        if let Some(drag) = self.drag.take() {
            drag.let_go();
        }
        self.landing = None;
        self.timer = None;
        self.due = false;
        self.sent.clear();
        let lift = self.lift.take();
        self.down = lift.as_ref().map(|l| l.key.clone());
        lift
    }

    /// Follows the lifted row to where the app has put it meanwhile; `false`
    /// once it is gone.
    fn follow(&mut self, scan: &Scan, seen: &Scan) -> bool {
        let Some(lift) = &mut self.lift else {
            return true;
        };
        let lost = self.drag.as_ref().is_some_and(|d| !d.row.is_connected());
        let Some((list, index)) = scan.home().filter(|_| !lost) else {
            return false;
        };
        let stays = lift.aim.stays(&lift.from);
        let from = ReorderSpot::new(list, index);
        if stays {
            lift.aim = Aim::to(from.list.clone(), from.index, &from);
        } else {
            // Still before the same row, else as far down the same list.
            let was = seen.arrangement();
            let before = was
                .iter()
                .find(|(id, _)| *id == lift.aim.list)
                .and_then(|(_, keys)| keys.get(lift.aim.slot));
            let now = scan.arrangement();
            let same = before.and_then(|key| {
                now.iter().find_map(|(id, keys)| {
                    let slot = keys.iter().position(|k| k == key)?;
                    Some(Aim {
                        list: id.clone(),
                        slot,
                    })
                })
            });
            let end = now.iter().find(|(id, _)| *id == lift.aim.list);
            lift.aim = match (same, end) {
                (Some(aim), _) => aim,
                (None, Some((id, keys))) => Aim {
                    list: id.clone(),
                    slot: lift.aim.slot.min(keys.len()),
                },
                (None, None) => Aim::to(from.list.clone(), from.index, &from),
            };
        }
        lift.from = from;
        true
    }
}

/// The catalog's text of a row placed in a named list.
type SayIn = Rc<dyn Fn(ReorderText, &str) -> String>;

/// What a [`ReorderTree`]'s lists and handles share.
#[derive(Clone)]
struct Tree {
    live: Rc<RefCell<Live>>,
    version: u32,
    /// Renders the lists again.
    bump: Callback<()>,
    root: NodeRef,
    on_move: Callback<ReorderTreeMove>,
    on_aim: Callback<Option<ReorderTreeMove>>,
    accepts: Option<Callback<ReorderTreeMove, bool>>,
    say: Rc<dyn Fn(ReorderText) -> String>,
    /// The catalog's text for a row placed in a named list; `None` when
    /// the app gives `text`.
    say_in: Option<SayIn>,
    hint: AttrValue,
    disabled: bool,
    titles: bool,
    tips: bool,
    side_by_side: bool,
    grid: Option<Grid>,
    body_drag: bool,
}

impl PartialEq for Tree {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.live, &other.live)
            && Rc::ptr_eq(&self.say, &other.say)
            && self.version == other.version
            && self.on_move == other.on_move
            && self.on_aim == other.on_aim
            && self.accepts == other.accepts
            && (self.disabled, self.titles, self.tips) == (other.disabled, other.titles, other.tips)
            && self.grid == other.grid
            && (self.side_by_side, self.body_drag) == (other.side_by_side, other.body_drag)
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct ReorderTreeProps {
    /// A row moved: from where to where.
    pub on_move: Callback<ReorderTreeMove>,
    /// Where a lifted row aims, by pointer or keyboard, as `on_move` would
    /// report it, each time that changes: at its own place too (`to` is
    /// `from`), and `None` once it is set down.
    #[prop_or_default]
    pub on_aim: Callback<Option<ReorderTreeMove>>,
    /// Whether a row may go to a place; every place when `None`. A row
    /// never goes into a list inside itself.
    #[prop_or_default]
    pub accepts: Option<Callback<ReorderTreeMove, bool>>,
    /// The texts, overriding the catalog's.
    #[prop_or_default]
    pub text: Option<Callback<ReorderText, String>>,
    #[prop_or_default]
    pub disabled: bool,
    /// Each handle's name is its tooltip too.
    #[prop_or_default]
    pub titles: bool,
    /// Each handle's name is its `data-tip` tooltip too, the attribute an
    /// app's own tooltips read.
    #[prop_or_default]
    pub tips: bool,
    /// The outermost lists sit side by side (lanes, columns): Left and
    /// Right move a lifted row to the list beside, at the same position or
    /// its end, and Up, Down, Home and End stay within its list.
    #[prop_or_default]
    pub side_by_side: bool,
    /// A mouse or pen also drags a row from anywhere on it off its
    /// controls (as [`Reorder`](crate::Reorder)'s `body_drag`), a finger
    /// only by the handle; a row without a handle is dragged by itself.
    #[prop_or_default]
    pub body_drag: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The app's markup, holding the [`ReorderList`]s at any depth.
    #[prop_or_default]
    pub children: Html,
}

/// Nested lists whose rows can be dragged within and between lists by their
/// [`ReorderTreeHandle`].
///
/// From the keyboard, Space lifts a row, the arrows step through every place
/// it may go (in and out of nested lists), Space drops it and Escape
/// cancels.
///
/// The rows slide as a [`Reorder`](crate::Reorder)'s do: the list the row
/// leaves closes up, the one it aims at opens up, and what follows them moves
/// along, by `translate`. A box around a list keeps its size until the drop,
/// so one that clips (`overflow: hidden`) cuts what slides out of it. In a
/// tree with an `across` list, whose rows may change size with their number,
/// a move between lists is marked with a line instead, `DROP_BEFORE` or
/// `DROP_AFTER`.
#[function_component]
pub fn ReorderTree(props: &ReorderTreeProps) -> Html {
    use_tree(props, None)
}

/// A [`ReorderTree`], its lists standing in `grid` when they are groups
/// within lanes.
#[hook]
pub(crate) fn use_tree(props: &ReorderTreeProps, grid: Option<Grid>) -> Html {
    let live = use_mut_ref(Live::default);
    let redraw = use_force_update();
    let root = use_node_ref();
    let hint = use_state(|| next_id("reorder-hint"));
    let phrases = use_translator();
    let say_in: Option<SayIn> = match &props.text {
        Some(_) => None,
        None => {
            let phrases = phrases.clone();
            Some(Rc::new(move |t, list| phrase_in(&phrases, &t, list)))
        }
    };
    let say: Rc<dyn Fn(ReorderText) -> String> = match &props.text {
        Some(text) => {
            let text = text.clone();
            Rc::new(move |t| text.emit(t))
        }
        None => Rc::new(move |t| phrase(&phrases, &t)),
    };
    let bump = use_callback((), {
        let live = live.clone();
        move |(), ()| {
            {
                let mut live = live.borrow_mut();
                live.version = live.version.wrapping_add(1);
            }
            redraw.force_update();
        }
    });
    let early = live.borrow_mut().render(&root);
    let version = live.borrow().version;

    let tree = Tree {
        live: live.clone(),
        version,
        bump,
        root: root.clone(),
        on_move: props.on_move.clone(),
        on_aim: props.on_aim.clone(),
        accepts: props.accepts.clone(),
        say: say.clone(),
        say_in,
        hint: (*hint).clone(),
        disabled: props.disabled,
        titles: props.titles,
        tips: props.tips,
        side_by_side: props.side_by_side,
        grid,
        body_drag: props.body_drag,
    };
    if early {
        settle_early(&tree);
    }
    {
        let tree = tree.clone();
        use_effect(move || settle(&tree));
    }

    with_testid(
        html! {
            <div ref={root} class={classes!(class::REORDER, props.class.clone())}>
                <ContextProvider<Tree> context={tree}>
                    { props.children.clone() }
                </ContextProvider<Tree>>
                <span id={(*hint).clone()} class={class::VISUALLY_HIDDEN}>{ say(ReorderText::Hint) }</span>
                <span class={class::VISUALLY_HIDDEN} role="status" aria-live="assertive">
                    { live.borrow().status.clone() }
                </span>
            </div>
        },
        props.testid.clone(),
    )
}

/// Whether a row of the enclosing tree is lifted.
#[hook]
pub(crate) fn use_lifting() -> bool {
    use_context::<Tree>().is_some_and(|tree| tree.live.borrow().lift.is_some())
}

fn handle_of(root: &NodeRef, key: &str) -> Option<HtmlElement> {
    let root = root.cast::<Element>()?;
    let row = root
        .query_selector(&format!(
            "[data-reorder-key=\"{}\"]",
            key.replace('"', "\\\"")
        ))
        .ok()??;
    handle_in(&row)
}

fn handle_in(row: &Element) -> Option<HtmlElement> {
    own_handle(row, &format!(".{}", class::DRAG_HANDLE))?
        .dyn_into()
        .ok()
}

#[derive(Properties, Default, PartialEq)]
pub struct ReorderListProps {
    /// The list's name in the tree's moves, unique within it.
    pub id: AttrValue,
    /// What the list is called (its `aria-label`): the announcements that
    /// place a row in it say it ("Moved Alpha to Done, 2 of 5"), unless the
    /// tree's `text` is given.
    #[prop_or_default]
    pub name: Option<AttrValue>,
    /// The rows sit side by side: a drag aims across, and a drop from
    /// another list is marked at a row's side.
    #[prop_or_default]
    pub across: bool,
    /// Each row takes focus on a tap (`tabindex="-1"`), so what shows on
    /// focus within it shows on a touch screen too.
    #[prop_or_default]
    pub focusable: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The rows, each with a [`ReorderTreeHandle`] in it, as in
    /// [`Reorder`](crate::Reorder): a `fixed` row has no handle and stays,
    /// a `lifted_only` one shows only while a row is lifted, a `disabled`
    /// one cannot be lifted; `picked` is `Reorder`'s alone.
    #[prop_or_default]
    pub children: ChildrenWithProps<ReorderItem>,
}

/// One list of a [`ReorderTree`], at any depth inside it, laid out by
/// `class`. An empty list aimed at wears `DROP_INSIDE`.
#[function_component]
pub fn ReorderList(props: &ReorderListProps) -> Html {
    let tree = use_context::<Tree>();
    {
        let tree = tree.clone();
        use_effect(move || {
            if let Some(tree) = tree {
                settle(&tree);
            }
        });
    }
    let Some(tree) = tree else {
        return html! { <div class={props.class.clone()}>{ for props.children.iter() }</div> };
    };
    let len = props.children.len();
    if tree.live.borrow_mut().render(&tree.root) {
        settle_early(&tree);
    }
    let (lifted, down, aim, lifting) = {
        let mut live = tree.live.borrow_mut();
        let names = props
            .children
            .iter()
            .map(|c| c.props.name.clone())
            .collect();
        live.names.retain(|(list, _)| *list != props.id);
        live.names.push((props.id.clone(), names));
        let lift = live.lift.as_ref();
        let aim = lift
            .filter(|l| l.aim.list == props.id && l.from.list != props.id)
            .filter(|l| l.marks || len == 0)
            .map(|l| l.aim.slot);
        let lifted = lift.map(|l| l.key.clone());
        (lifted, live.down.clone(), aim, lift.is_some())
    };
    let rows: Html = props
        .children
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let item = &item.props;
            let mut classes = classes!(class::REORDER_ROW, item.class.clone());
            if props.across {
                classes.push(class::REORDER_TILED);
            }
            let still = item.fixed || item.disabled || tree.disabled;
            if tree.body_drag && !still {
                classes.push(class::REORDER_GRAB);
            }
            let is_lifted = lifted.as_ref() == Some(&item.id);
            if is_lifted {
                classes.push(class::LIFTED);
            }
            if down.as_ref() == Some(&item.id) {
                classes.push(class::LANDING);
            }
            if aim == Some(index) {
                classes.push(class::DROP_BEFORE);
            } else if aim == Some(len) && index.checked_add(1) == Some(len) {
                classes.push(class::DROP_AFTER);
            }
            let grip = TreeGrip {
                tree: tree.clone(),
                spot: ReorderSpot::new(props.id.clone(), index),
                key: item.id.clone(),
                name: item.name.clone(),
                lifted: is_lifted,
                fixed: item.fixed,
                disabled: item.disabled,
            };
            grip.renew_press();
            let body = tree.body_drag.then(|| {
                let (down, moved, up, cancel) = (grip.clone(), grip.clone(), grip.clone(), grip.clone());
                (
                    Callback::from(move |e: PointerEvent| down.body_down(e)),
                    Callback::from(move |e: PointerEvent| if moved.by_row() { moved.pointer_move(&e) }),
                    Callback::from(move |e: PointerEvent| if up.by_row() { up.pointer_up(&e) }),
                    Callback::from(move |e: PointerEvent| if cancel.by_row() { cancel.pointer_cancel(&e) }),
                )
            });
            let (onpointerdown, onpointermove, onpointerup, onpointercancel) = match body {
                Some((down, moved, up, cancel)) => (Some(down), Some(moved), Some(up), Some(cancel)),
                None => (None, None, None, None),
            };
            let row = with_testid(html! {
                <div class={classes} data-reorder-key={item.id.clone()}
                    data-reorder-fixed={item.fixed.then(|| item.name.clone())} hidden={item.lifted_only && !lifting}
                    tabindex={props.focusable.then_some("-1")} aria-current={item.current.then_some("true")}
                    onclick={item.onclick.clone()} ondblclick={item.ondblclick.clone()} oncontextmenu={item.oncontextmenu.clone()}
                    {onpointerdown} {onpointermove} {onpointerup} {onpointercancel}
                    onmouseenter={item.onmouseenter.clone()} onmouseleave={item.onmouseleave.clone()}>
                    { item.children.clone() }
                </div>
            }, item.testid.clone());
            html! {
                <ContextProvider<TreeGrip> key={item.id.to_string()} context={grip}>
                    { with_data(row, &item.data) }
                </ContextProvider<TreeGrip>>
            }
        })
        .collect();
    let inside = (len == 0 && aim == Some(0)).then_some(class::DROP_INSIDE);
    with_testid(
        html! {
            <div class={classes!(props.class.clone(), inside)}
                data-reorder-list={props.id.clone()} data-reorder-across={props.across.then_some("")}
                data-reorder-list-name={props.name.clone()} aria-label={props.name.clone()}>
                { rows }
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Clone, PartialEq)]
struct TreeGrip {
    tree: Tree,
    spot: ReorderSpot,
    key: AttrValue,
    name: AttrValue,
    lifted: bool,
    /// The row stays put and has no handle ([`ReorderItemProps::fixed`](crate::ReorderItemProps::fixed)).
    fixed: bool,
    disabled: bool,
}

#[derive(Properties, Default, PartialEq)]
pub struct ReorderTreeHandleProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// The [`DragHandle`] of the [`ReorderItem`] of a [`ReorderList`] it is in;
/// nothing outside one.
#[function_component]
pub fn ReorderTreeHandle(props: &ReorderTreeHandleProps) -> Html {
    let Some(grip) = use_context::<TreeGrip>().filter(|g| !g.fixed) else {
        return Html::default();
    };
    let tree = &grip.tree;
    let label: AttrValue = (tree.say)(ReorderText::Handle {
        name: grip.name.clone(),
    })
    .into();
    let down = grip.clone();
    let moved = grip.clone();
    let up = grip.clone();
    let cancel = grip.clone();
    let key = grip.clone();
    let blur = grip.clone();
    html! {
        <DragHandle label={label.clone()} title={tree.titles.then(|| label.clone())} tip={tree.tips.then_some(label)}
            lifted={grip.lifted} disabled={tree.disabled || grip.disabled}
            describedby={tree.hint.clone()} class={props.class.clone()} testid={props.testid.clone()}
            onpointerdown={Callback::from(move |e| down.pointer_down(e))}
            onpointermove={Callback::from(move |e: PointerEvent| moved.pointer_move(&e))}
            onpointerup={Callback::from(move |e: PointerEvent| up.pointer_up(&e))}
            onpointercancel={Callback::from(move |e: PointerEvent| cancel.pointer_cancel(&e))}
            onkeydown={Callback::from(move |e| key.key_down(e))}
            onblur={Callback::from(move |_| blur.blur())} />
    }
}

/// The lists inside `root` in document order, as [`tree_slots`] takes
/// them, with their elements and ids.
fn lists_of(root: &Element) -> Vec<(Element, AttrValue, TreeList)> {
    let Ok(found) = root.query_selector_all(&format!("[{LIST}]")) else {
        return Vec::new();
    };
    let elements: Vec<Element> = (0..found.length())
        .filter_map(|i| found.item(i))
        .filter_map(|n| n.dyn_into::<Element>().ok())
        .collect();
    let mut out = Vec::new();
    for el in &elements {
        let id: AttrValue = el.get_attribute(LIST).unwrap_or_default().into();
        let parent = el
            .parent_element()
            .and_then(|p| p.closest(&format!("[{LIST}]")).ok().flatten())
            .and_then(|outer| {
                let at = elements.iter().position(|e| *e == outer)?;
                let row = (0..outer.children().length()).position(|i| {
                    outer
                        .children()
                        .item(i)
                        .is_some_and(|r| r.contains(Some(el)))
                })?;
                Some((at, row))
            });
        let len = el.children().length() as usize;
        out.push((el.clone(), id, TreeList { parent, len }));
    }
    out
}

impl Tree {
    /// Whether `accepts` has the row from `from` at `aim`.
    fn takes(&self, aim: &Aim, from: &ReorderSpot) -> bool {
        match &self.accepts {
            Some(accepts) if !aim.stays(from) => accepts.emit(ReorderTreeMove {
                from: from.clone(),
                to: aim.landing(from),
            }),
            _ => true,
        }
    }

    /// Where the dragged row from `from` aims, and whether it is held off
    /// the lists and so goes back.
    fn aim(&self, scan: &Scan, drag: &Drag, from: &ReorderSpot) -> (Aim, bool) {
        let away = self.root.cast::<Element>().is_some_and(|root| {
            let rect = root.get_bounding_client_rect();
            drag.at.0 < rect.left() - AWAY || drag.at.0 > rect.right() + AWAY
        });
        let to = |list: &AttrValue, to: usize| Aim::to(list.clone(), to, from);
        let found = (!away)
            .then(|| {
                scan.aim(drag.corner(), drag.at, |list, at| {
                    self.takes(&to(list, at), from)
                })
            })
            .flatten();
        match found {
            Some((list, at)) => (to(&list, at), false),
            None => (to(&from.list, from.index), away),
        }
    }
}

/// After the renders of a change: slides everything to where the lift or the
/// drop has it, or home, from where it was seen, times the end of it and
/// tells the app where the row aims.
fn settle(tree: &Tree) {
    if settled(tree) {
        tree.bump.emit(());
    }
    let aim = tree.live.borrow_mut().newly_aimed();
    if let Some(aim) = aim {
        tree.on_aim.emit(aim);
    }
}

/// [`settle`] once this render's elements are in place, before a paint.
fn settle_early(tree: &Tree) {
    let tree = tree.clone();
    yew::platform::spawn_local(async move { settle(&tree) });
}

/// [`settle`], returning whether the lists are to render again.
fn settled(tree: &Tree) -> bool {
    let mut this = tree.live.borrow_mut();
    let live = &mut *this;
    if !std::mem::take(&mut live.dirty) {
        return false;
    }
    let seen = live.seen.take();
    let due = std::mem::take(&mut live.due);
    let Some(root) = tree.root.cast::<HtmlElement>() else {
        return false;
    };
    let mut again = false;
    let idle = live.lift.is_none() && live.landing.is_none() && live.worn.is_empty();
    if idle && live.down.is_none() && live.focus.is_none() && live.drag.is_none() {
        return false;
    }

    let key = live
        .lift
        .as_ref()
        .map(|l| &l.key)
        .or(live.drag.as_ref().map(|d| &d.key))
        .or(live.landing.as_ref().map(|l| &l.key))
        .or(live.down.as_ref())
        .cloned();
    let by = live.drag.as_ref().map_or((0.0, 0.0), |d| d.by);
    let mut scan = Scan::of(&root, key.as_ref(), by);
    let mut changed = seen
        .as_ref()
        .is_some_and(|s| s.arrangement() != scan.arrangement());

    // Before anything below scrolls: a scroll is not slid.
    let since = seen.as_ref().map(|seen| scan.since(seen));

    // An app that keys its rows by their places changes no key: its new order
    // is told by the names.
    let mut in_place = None;
    if let Some(l) = live.landing.as_ref().filter(|l| l.held) {
        let still = scan
            .home()
            .is_none_or(|(list, index)| (list, index) == (l.from.list.clone(), l.from.index));
        if still && live.name_at(&l.to) == Some(&l.name) && live.name_at(&l.from) != Some(&l.name) {
            in_place = Some(l.to.clone());
            changed = true;
        }
    }

    if changed {
        live.landing = None;
        live.timer = None;
        live.sent.clear();
        if let Some(seen) = &seen
            && !live.follow(&scan, seen)
        {
            live.lift = None;
            if let Some(drag) = live.drag.take() {
                drag.let_go();
            }
            again = true;
        }
    } else if due {
        live.timer = None;
        if live.waits() {
            if let Some(landing) = &mut live.landing {
                landing.held = false;
            }
            // An order that comes after all takes no focus from elsewhere.
            live.focus = None;
        } else if live.lift.is_none() {
            for el in live.worn.drain(..) {
                slide::clear(&el);
            }
            live.sent.clear();
            return live.down.take().is_some();
        }
    }

    if !live.waits()
        && let Some(key) = live.focus.clone()
    {
        let handle = match &in_place {
            Some(spot) => scan.row_in(&spot.list, spot.index).and_then(handle_in),
            None => handle_of(&tree.root, &key),
        };
        // A disabled handle (the app busy with the move) takes no focus: keep
        // it pending for the render that enables it.
        if handle.as_ref().is_none_or(|h| !h.has_attribute("disabled")) {
            live.focus = None;
        }
        if let Some(handle) = handle.filter(|h| !h.has_attribute("disabled")) {
            // Home at once, so the focus scrolls to where the row lands.
            for el in &live.worn {
                slide::put(el, (0.0, 0.0), false);
            }
            drop(this);
            let _ = handle.focus();
            this = tree.live.borrow_mut();
        }
    }
    let live = &mut *this;

    if let (Some(drag), Some(lift)) = (&mut live.drag, &mut live.lift) {
        scan.find_places();
        if let Some(home) = scan.row_at() {
            drag.follow(home);
        }
        let (aim, away) = tree.aim(&scan, drag, &lift.from);
        again |= lift.aim != aim;
        (lift.aim, lift.away) = (aim, away);
        if changed {
            // An element that changed its place has lost the pointer.
            let _ = drag.held.set_pointer_capture(drag.id);
        }
    } else if live.drag.is_some() {
        // A press goes on through a render before it moves.
        scan.find_places();
    }

    let still = || vec![(0.0, 0.0); scan.pieces.len()];
    let target = if let Some(lift) = &live.lift {
        let between = lift.aim.list != lift.from.list;
        if lift.away || lift.aim.stays(&lift.from) || (between && lift.marks) {
            still()
        } else {
            let to = lift.aim.landing(&lift.from);
            scan.shifts(&to.list, to.index, false).unwrap_or_else(still)
        }
    } else if let Some(landing) = live.landing.as_ref().filter(|l| l.held) {
        let alone = landing.to.list != landing.from.list && scan.marks();
        scan.shifts(&landing.to.list, landing.to.index, alone)
            .unwrap_or_else(still)
    } else {
        still()
    };

    let reveals = std::mem::take(&mut live.reveal).then(|| target.clone());
    if live.sent != target || changed {
        let mut start = match since {
            Some(since) if in_place.is_none() => since,
            _ => still(),
        };
        let mut target_now = target.clone();
        // The pointer has the row: its slide only undoes those around it. All
        // start together, so they cancel out all the way.
        let mut around = Vec::new();
        if let Some(row) = scan.row {
            around = scan.around(row);
            if live.drag.as_ref().is_some_and(|d| d.active) && live.lift.is_some() {
                for by in [&mut start, &mut target_now] {
                    let sum = around
                        .iter()
                        .filter_map(|i| by.get(*i))
                        .fold((0.0, 0.0), |sum: Point, by| (sum.0 - by.0, sum.1 - by.1));
                    if let Some(own) = by.get_mut(row) {
                        *own = sum;
                    }
                }
            }
        }
        // Rows that stayed elements show the new order where they lay; only
        // the row let go slides to its place.
        if let Some(spot) = &in_place
            && let Some(seen) = &seen
            && let Some(at) = scan.index_in(&spot.list, spot.index)
            && let Some(key) = &key
            && let Some(was) = seen.pieces.iter().find(|p| p.key.as_ref() == Some(key))
            && let Some(own) = start.get_mut(at)
            && let Some(now) = scan.pieces.get(at)
        {
            let home = now.el.get_bounding_client_rect();
            let origin = root.get_bounding_client_rect();
            let slid = slide::parse_translate(&slide::computed(&now.el, "translate"));
            *own = (
                was.seen.left - (home.left() - origin.left() - slid.0),
                was.seen.top - (home.top() - origin.top() - slid.1),
            );
            live.down = now.key.clone();
            again = true;
        }

        let none = (0.0, 0.0);
        let mut moving = Vec::new();
        for (i, piece) in scan.pieces.iter().enumerate().skip(1) {
            let from = start.get(i).copied().unwrap_or_default();
            let to = target_now.get(i).copied().unwrap_or_default();
            let dragged = live
                .drag
                .as_ref()
                .is_some_and(|d| d.active && d.row == piece.el);
            let worn = live.worn.contains(&piece.el);
            if !worn && from == none && to == none && !dragged {
                continue;
            }
            if !worn {
                live.worn.push(piece.el.clone());
            }
            slide::put(&piece.el, from, false);
            if around.contains(&i) {
                slide::raise(&piece.el);
            }
            moving.push((piece.el.clone(), to));
        }
        // Has the browser take these places as where the slides start.
        for (el, _) in &moving {
            let _ = slide::pixels(el, "translate");
        }
        for (el, to) in &moving {
            slide::put(el, *to, true);
        }
        live.sent = target;
        if live.lift.is_none() && !live.waits() {
            live.timer = None;
        }
    }
    if let Some(by) = reveals
        && let Some(row) = scan.row
        && let Some(root) = scan.pieces.first()
    {
        reveal(&scan, row, &by, live.lift.as_ref(), &root.el);
    }
    live.scan = Some(scan);

    if live.lift.is_some() {
        live.timer = None;
        return again;
    }
    // Set down where it lay: nothing slides.
    if live.worn.is_empty() && !live.waits() && live.down.take().is_some() {
        again = true;
    }
    if (!live.worn.is_empty() || live.waits()) && live.timer.is_none() {
        let ms = if live.waits() {
            HOLD
        } else {
            let slides = live.worn.iter().map(|el| slide::duration(el)).max();
            slides.unwrap_or_default().saturating_add(30)
        };
        let (due, bump) = (tree.live.clone(), tree.bump.clone());
        live.timer = Timer::start(ms, move || {
            due.borrow_mut().due = true;
            bump.emit(());
        });
    }
    again
}

/// Scrolls a row moved by keyboard into view where it slides to.
fn reveal(scan: &Scan, row: usize, by: &[Point], lift: Option<&Lift>, root: &Element) {
    // A marked move leaves the row where it lies: its list is shown.
    let marked = lift.filter(|l| l.marks && l.aim.list != l.from.list);
    let cell = match marked {
        Some(lift) => scan.list_at(&lift.aim.list),
        None => scan.slid(row, by),
    };
    let around = match lift {
        Some(lift) => scan.list_el(&lift.aim.list),
        None => scan.pieces.get(row).map(|p| p.el.clone().into()),
    };
    let (Some(cell), Some(scroller)) = (cell, scroller_of(around.as_ref().unwrap_or(root))) else {
        return;
    };
    let step = |start: f64, end: f64, least: f64, most: f64| {
        if start < least {
            start - least
        } else if end > most {
            (end - most).min(start - least)
        } else {
            0.0
        }
    };
    let Cell { left, top, .. } = cell;
    let (least, most) = shown(&scroller);
    // What sticks at its top covers it.
    let least = least + slide::pixels(&scroller, "scroll-padding-top");
    let y = step(top, cell.bottom(), least, most);
    let x = if is_page(&scroller) {
        0.0
    } else {
        let rect = scroller.get_bounding_client_rect();
        step(left, cell.right(), rect.left(), rect.right())
    };
    if x != 0.0 || y != 0.0 {
        let now = (scroller.scroll_left(), scroller.scroll_top());
        scroll_to(&scroller, (f64::from(now.0) + x, f64::from(now.1) + y));
    }
}

impl TreeGrip {
    /// Whether the row itself hears the pointer that holds it: not its handle,
    /// nor the window, which hears a body press until it moves.
    fn by_row(&self) -> bool {
        let live = self.tree.live.borrow();
        live.escaped.is_some()
            || live
                .drag
                .as_ref()
                .is_some_and(|d| d.key == self.key && d.by_row && d.deferred.is_none())
    }

    /// Has a press on this row go on with what was just rendered.
    fn renew_press(&self) {
        let mut live = self.tree.live.borrow_mut();
        if let Some(drag) = live.drag.as_mut().filter(|d| d.key == self.key)
            && let Some(press) = &mut drag.deferred
        {
            press.grip = self.clone();
        }
    }

    /// The press `handle` takes the pointer of, once it moves.
    fn press(&self, handle: &HtmlElement) -> Press<Self> {
        let live = Rc::downgrade(&self.tree.live);
        Press::new(handle.clone(), self.clone(), move |e| {
            let Some(live) = live.upgrade() else {
                return;
            };
            let grip = {
                let mut live = live.borrow_mut();
                // The row is gone, and its press with it.
                live.drag
                    .take_if(|d| d.deferred.is_some() && !d.row.is_connected());
                let press = live.drag.as_ref().and_then(|d| d.deferred.as_ref());
                press.map(|p| p.grip.clone())
            };
            let Some(grip) = grip else {
                return;
            };
            match e.type_().as_str() {
                "pointermove" => grip.pointer_move(e),
                "pointerup" => grip.pointer_up(e),
                _ => grip.pointer_cancel(e),
            }
        })
    }

    /// Says `text` of the row placed in `list`, naming the list when it
    /// has a name and the catalog speaks.
    fn announce(&self, text: ReorderText, list: &AttrValue) {
        let named = self.tree.say_in.as_ref().zip(self.list_name(list));
        self.tree.live.borrow_mut().status = match named {
            Some((say_in, name)) => say_in(text, &name),
            None => (self.tree.say)(text),
        };
    }

    fn list_name(&self, list: &AttrValue) -> Option<String> {
        let root = self.tree.root.cast::<Element>()?;
        root.query_selector(&format!("[{LIST}=\"{}\"]", list.replace('"', "\\\"")))
            .ok()??
            .get_attribute(LIST_NAME)
    }

    fn row(&self) -> Option<Element> {
        let root = self.tree.root.cast::<Element>()?;
        root.query_selector(&format!(
            "[data-reorder-key=\"{}\"]",
            self.key.replace('"', "\\\"")
        ))
        .ok()?
    }

    /// Whether the lifted row may go to `aim`: not into itself, and as the
    /// tree's `accepts` says.
    fn allows(&self, aim: &Aim, list: &Element) -> bool {
        !self.row().is_some_and(|row| row.contains(Some(list))) && self.tree.takes(aim, &self.spot)
    }

    /// The row's position landing at `aim`, from 1, how many rows move in
    /// that list (fixed rows are not counted) and the fixed row it lands
    /// next to.
    fn place_text(
        &self,
        aim: &Aim,
        lists: &[(Element, AttrValue, TreeList)],
    ) -> (usize, usize, Option<AttrValue>) {
        let fixed = lists
            .iter()
            .find(|(_, id, _)| *id == aim.list)
            .map_or_else(Vec::new, |(el, _, _)| fixed_rows(el));
        let stays: Vec<bool> = fixed.iter().map(Option::is_some).collect();
        let same = aim.list == self.spot.list;
        let (position, count) = tree_place(&stays, same, &self.spot, aim);
        let from = if same { self.spot.index } else { usize::MAX };
        let next = beside(&stays, from, aim.landing(&self.spot).index)
            .and_then(|i| fixed.get(i).cloned().flatten())
            .map(AttrValue::from);
        (position, count, next)
    }

    /// Whether the row may be lifted at all.
    fn still(&self) -> bool {
        self.tree.disabled || self.fixed || self.disabled
    }

    /// Whether a row is lifted or a drop still waits for its order.
    fn busy(&self) -> bool {
        let live = self.tree.live.borrow();
        live.lift.is_some() || live.waits()
    }

    fn set_aim(&self, aim: Aim, pointer: bool, away: bool) {
        let list = aim.list.clone();
        let root = self.tree.root.cast::<Element>();
        let lists = root.as_ref().map(lists_of).unwrap_or_default();
        let at = |aim: &Aim| self.place_text(aim, &lists);
        let (position, count, fixed) = if self.tree.live.borrow().lift.is_none() {
            // Lifted where it lies, wherever a drag first aims it.
            at(&Aim {
                list: self.spot.list.clone(),
                slot: self.spot.index,
            })
        } else {
            at(&aim)
        };
        let first = {
            let mut live = self.tree.live.borrow_mut();
            let first = live.lift.is_none();
            if let Some(lift) = live.lift.as_mut().filter(|l| l.aim == aim) {
                if lift.away != away {
                    lift.away = away;
                    drop(live);
                    self.tree.bump.emit(());
                }
                return;
            }
            live.landing = None;
            live.down = None;
            live.reveal = !pointer;
            live.lift = Some(Lift {
                from: self.spot.clone(),
                key: self.key.clone(),
                name: self.name.clone(),
                aim,
                pointer,
                away,
                marks: root
                    .as_ref()
                    .and_then(|r| r.query_selector(&format!("[{ACROSS}]")).ok().flatten())
                    .is_some(),
            });
            first
        };
        let name = self.name.clone();
        let text = if first {
            ReorderText::Lifted {
                name,
                position,
                count,
            }
        } else if let Some(fixed) = fixed {
            ReorderText::MovingBeside {
                name,
                fixed,
                position,
                count,
            }
        } else {
            ReorderText::Moving {
                name,
                position,
                count,
            }
        };
        // Lifted, it is still where it lies, whatever a drag first aims at.
        let list = if first { self.spot.list.clone() } else { list };
        self.announce(text, &list);
        self.tree.bump.emit(());
    }

    fn drop_lift(&self) {
        let lift = self.tree.live.borrow_mut().set_down(&self.tree.root);
        let Some(lift) = lift else {
            return;
        };
        let lists = self
            .tree
            .root
            .cast::<Element>()
            .map(|r| lists_of(&r))
            .unwrap_or_default();
        let (position, count, fixed) = self.place_text(&lift.aim, &lists);
        if !lift.aim.stays(&lift.from) {
            let (from, to) = (lift.from.clone(), lift.aim.landing(&lift.from));
            {
                let mut live = self.tree.live.borrow_mut();
                live.landing = Some(Landing {
                    key: lift.key.clone(),
                    name: lift.name.clone(),
                    from: from.clone(),
                    to: to.clone(),
                    held: true,
                });
                live.focus = Some(lift.key.clone());
            }
            self.tree.on_move.emit(ReorderTreeMove { from, to });
        }
        let text = match fixed {
            Some(fixed) => ReorderText::DroppedBeside {
                name: lift.name,
                fixed,
                position,
                count,
            },
            None => ReorderText::Dropped {
                name: lift.name,
                position,
                count,
            },
        };
        self.announce(text, &lift.aim.list);
        self.tree.bump.emit(());
    }

    fn cancel(&self) {
        if self.tree.live.borrow().lift.is_none() {
            self.tree.live.borrow_mut().drag = None;
            return;
        }
        let lift = self.tree.live.borrow_mut().set_down(&self.tree.root);
        if let Some(lift) = lift {
            self.tree.live.borrow_mut().reveal = !lift.pointer;
            let lists = self
                .tree
                .root
                .cast::<Element>()
                .map(|r| lists_of(&r))
                .unwrap_or_default();
            let here = Aim {
                list: self.spot.list.clone(),
                slot: self.spot.index,
            };
            let (position, count, _) = self.place_text(&here, &lists);
            self.announce(
                ReorderText::Cancelled {
                    name: self.name.clone(),
                    position,
                    count,
                },
                &self.spot.list,
            );
        }
        self.tree.bump.emit(());
    }

    fn pointer_down(&self, e: PointerEvent) {
        if e.button() != 0 || self.still() || self.busy() {
            return;
        }
        let Some(handle) = e
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|t| {
                t.closest(&format!(".{}", class::DRAG_HANDLE))
                    .ok()
                    .flatten()
            })
            .and_then(|t| t.dyn_into::<HtmlElement>().ok())
        else {
            return;
        };
        self.begin(&e, &handle, false, false);
    }

    /// A press on the row off its handle and controls (`body_drag`), by a
    /// mouse or pen: the row's handle takes the pointer, or the row itself
    /// when it has none.
    fn body_down(&self, e: PointerEvent) {
        if !self.tree.body_drag
            || e.button() != 0
            || e.pointer_type() == "touch"
            || self.still()
            || self.busy()
        {
            return;
        }
        let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let Some(row) = self.row() else {
            return;
        };
        let handle_class = format!(".{}", class::DRAG_HANDLE);
        // The press reaches the rows around the one pressed too.
        if target.closest(ROW).ok().flatten().as_ref() != Some(&row) {
            return;
        }
        // A press in a portal (a menu the row opened) bubbles through the
        // row in Yew without being in its element; one on the handle is the
        // handle's.
        if !row.contains(Some(&target)) || target.closest(&handle_class).ok().flatten().is_some() {
            return;
        }
        if target
            .closest(CONTROLS)
            .ok()
            .flatten()
            .is_some_and(|c| row.contains(Some(&c)) && !c.has_attribute(SURFACE))
        {
            return;
        }
        let handle = own_handle(&row, &handle_class);
        let by_row = handle.is_none();
        let Ok(handle) = handle.unwrap_or(row).dyn_into::<HtmlElement>() else {
            return;
        };
        self.begin(&e, &handle, by_row, true);
    }

    fn begin(&self, e: &PointerEvent, handle: &HtmlElement, by_row: bool, defer: bool) {
        let (Some(row), Some(root)) = (
            self.row().and_then(|r| r.dyn_into::<HtmlElement>().ok()),
            self.tree.root.cast::<HtmlElement>(),
        ) else {
            return;
        };
        e.prevent_default();
        let _ = handle.focus();
        if !defer {
            let _ = handle.set_pointer_capture(e.pointer_id());
        }
        let mut scan = Scan::of(&root, Some(&self.key), (0.0, 0.0));
        scan.find_places();
        let Some(home) = scan.row_at() else {
            return;
        };
        let at = (f64::from(e.client_x()), f64::from(e.client_y()));
        let mut live = self.tree.live.borrow_mut();
        live.escaped = None;
        live.scan = Some(scan);
        live.drag = Some(Drag {
            id: e.pointer_id(),
            key: self.key.clone(),
            deferred: defer.then(|| self.press(handle)),
            grip: (at.0 - home.0, at.1 - home.1),
            at,
            by: (0.0, 0.0),
            row,
            held: handle.clone(),
            active: false,
            by_row,
        });
    }

    fn pointer_move(&self, e: &PointerEvent) {
        let (aim, away) = {
            let mut live = self.tree.live.borrow_mut();
            let live = &mut *live;
            // A body press let go unheard, outside the window.
            live.drag.take_if(|d| {
                d.id == e.pointer_id() && d.deferred.is_some() && stale_press(d.active, e.buttons())
            });
            let Some(drag) = live.drag.as_mut().filter(|d| d.id == e.pointer_id()) else {
                return;
            };
            let Some((scan, home)) = live.scan.as_ref().and_then(|s| Some((s, s.row_at()?))) else {
                return;
            };
            drag.at = (f64::from(e.client_x()), f64::from(e.client_y()));
            let corner = drag.corner();
            if !drag.active && (corner.0 - home.0).hypot(corner.1 - home.1) < SLOP {
                return;
            }
            if let Some(press) = drag.deferred.take() {
                press.capture(drag.id);
            }
            drag.active = true;
            drag.follow(home);
            self.tree.aim(scan, drag, &self.spot)
        };
        self.set_aim(aim, true, away);
    }

    fn pointer_cancel(&self, e: &PointerEvent) {
        let ours = {
            let mut live = self.tree.live.borrow_mut();
            live.escaped.take_if(|id| *id == e.pointer_id());
            live.drag.as_ref().is_some_and(|d| d.id == e.pointer_id())
        };
        if ours {
            self.cancel();
        }
    }

    fn pointer_up(&self, e: &PointerEvent) {
        let (active, away) = {
            let mut live = self.tree.live.borrow_mut();
            if live.escaped.take_if(|id| *id == e.pointer_id()).is_some() {
                swallow_click();
            }
            let Some(active) = live
                .drag
                .as_ref()
                .filter(|d| d.id == e.pointer_id())
                .map(|d| d.active)
            else {
                return;
            };
            if active {
                swallow_click();
            } else {
                live.drag = None;
            }
            (active, live.lift.as_ref().is_some_and(|l| l.away))
        };
        if active && away {
            self.cancel();
        } else if active {
            self.drop_lift();
        }
    }

    /// The places the row may go among `lists`, in reading order, and the
    /// index of `aim` among them.
    fn steps(
        &self,
        aim: &Aim,
        lists: &[(Element, AttrValue, TreeList)],
    ) -> (Vec<Aim>, Option<usize>) {
        let shape: Vec<TreeList> = lists.iter().map(|(_, _, l)| *l).collect();
        let mut out: Vec<Aim> = Vec::new();
        for (list, slot) in tree_slots(&shape) {
            let Some((el, id, _)) = lists.get(list) else {
                continue;
            };
            // A group left out of its lane is no place to go.
            if self.tree.grid.is_some() && !has_box(el) {
                continue;
            }
            let step = Aim {
                list: id.clone(),
                slot,
            };
            // The gaps either side of the row are the one place it stays.
            if step.list == self.spot.list && Some(step.slot) == self.spot.index.checked_add(1) {
                continue;
            }
            if self.allows(&step, el) {
                out.push(step);
            }
        }
        let norm = if aim.stays(&self.spot) {
            Aim {
                list: self.spot.list.clone(),
                slot: self.spot.index,
            }
        } else {
            aim.clone()
        };
        let at = out.iter().position(|a| *a == norm);
        (out, at)
    }

    fn step(&self, aim: &Aim, key: &str) -> Option<Aim> {
        let lists = lists_of(&self.tree.root.cast::<Element>()?);
        let (steps, at) = self.steps(aim, &lists);
        let at = at?;
        if let Some(grid) = &self.tree.grid {
            let grid = nested(grid, lists.iter().map(|(_, id, list)| (id, *list)));
            return grid_step(&steps, at, key, &grid);
        }
        if self.tree.side_by_side {
            return lane_step(&steps, at, key);
        }
        match key {
            "ArrowUp" | "ArrowLeft" => steps.get(at.checked_sub(1)?).cloned(),
            "ArrowDown" | "ArrowRight" => steps.get(at.checked_add(1)?).cloned(),
            "Home" => steps.iter().find(|a| a.list == aim.list).cloned(),
            "End" => steps.iter().rev().find(|a| a.list == aim.list).cloned(),
            _ => None,
        }
    }

    fn key_down(&self, e: KeyboardEvent) {
        let key = e.key();
        // A key held down lifts or drops once.
        if e.repeat() && matches!(key.as_str(), " " | "Enter") {
            e.prevent_default();
            return;
        }
        let lift = self
            .tree
            .live
            .borrow()
            .lift
            .as_ref()
            .map(|l| (l.aim.clone(), l.pointer));
        let here = Aim {
            list: self.spot.list.clone(),
            slot: self.spot.index,
        };
        match lift {
            Some((_, true)) => {
                if key == "Escape" {
                    e.prevent_default();
                    {
                        let mut live = self.tree.live.borrow_mut();
                        live.escaped = live.drag.as_ref().map(|d| d.id);
                    }
                    self.cancel();
                }
            }
            Some((aim, false)) => {
                if key == " " || key == "Enter" {
                    e.prevent_default();
                    self.drop_lift();
                } else if key == "Escape" {
                    e.prevent_default();
                    self.cancel();
                } else if let Some(next) = self.step(&aim, &key) {
                    e.prevent_default();
                    self.set_aim(next, false, false);
                }
            }
            None if self.still() => {}
            // The last drop's order is still to come.
            None if self.busy() => {
                if matches!(
                    key.as_str(),
                    " " | "Enter" | "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight"
                ) {
                    e.prevent_default();
                }
            }
            None if key == " " || key == "Enter" => {
                e.prevent_default();
                self.set_aim(here, false, false);
            }
            None if e.alt_key()
                && matches!(
                    key.as_str(),
                    "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight"
                ) =>
            {
                e.prevent_default();
                if let Some(next) = self.step(&here, &key) {
                    self.set_aim(next, false, false);
                    self.drop_lift();
                }
            }
            None => {}
        }
    }

    fn blur(&self) {
        let lift = self
            .tree
            .live
            .borrow()
            .lift
            .as_ref()
            .is_some_and(|l| !l.pointer && l.key == self.key);
        if lift {
            self.cancel();
        }
    }
}

/// The handle of `row` itself, not one of a row in a list inside it.
fn own_handle(row: &Element, handle: &str) -> Option<Element> {
    let found = row.query_selector_all(handle).ok()?;
    (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<Element>().ok())
        .find(|h| h.closest(ROW).ok().flatten().as_ref() == Some(row))
}

fn has_box(el: &Element) -> bool {
    let rect = el.get_bounding_client_rect();
    rect.width() > 0.0 || rect.height() > 0.0
}

/// The names of a list's element's fixed rows, by index.
fn fixed_rows(list: &Element) -> Vec<Option<String>> {
    let rows = list.children();
    (0..rows.length())
        .filter_map(|i| rows.item(i))
        .map(|r| r.get_attribute(FIXED))
        .collect()
}

/// Where a row from `from` lands at `aim` among the rows of that list that
/// move (`stays` its fixed rows), from 1, and how many move there with it:
/// `same` when the list is the row's own.
fn tree_place(stays: &[bool], same: bool, from: &ReorderSpot, aim: &Aim) -> (usize, usize) {
    let to = aim.landing(from).index;
    if same {
        place(stays, from.index, to)
    } else {
        let (position, count) = place(stays, usize::MAX, to);
        (position, count.saturating_add(1))
    }
}

/// `TreeGrip::step` for lists side by side: Up and Down, Home and
/// End within the list aimed at, Left and Right to the list beside it
/// that takes the row, at the same position or that list's end.
fn lane_step(steps: &[Aim], at: usize, key: &str) -> Option<Aim> {
    let aim = steps.get(at)?;
    let within: Vec<&Aim> = steps.iter().filter(|a| a.list == aim.list).collect();
    let here = within.iter().position(|a| *a == aim)?;
    let across = |forward: bool| {
        let mut lists: Vec<&AttrValue> = Vec::new();
        for step in steps {
            if lists.last() != Some(&&step.list) && !lists.contains(&&step.list) {
                lists.push(&step.list);
            }
        }
        let index = lists.iter().position(|l| **l == aim.list)?;
        let next = if forward {
            lists.get(index.checked_add(1)?)?
        } else {
            lists.get(index.checked_sub(1)?)?
        };
        let places: Vec<&Aim> = steps.iter().filter(|a| a.list == **next).collect();
        places
            .get(here.min(places.len().saturating_sub(1)))
            .map(|a| (*a).clone())
    };
    match key {
        "ArrowUp" => within.get(here.checked_sub(1)?).map(|a| (*a).clone()),
        "ArrowDown" => within.get(here.checked_add(1)?).map(|a| (*a).clone()),
        "Home" => within.first().map(|a| (*a).clone()),
        "End" => within.last().map(|a| (*a).clone()),
        "ArrowLeft" => across(false),
        "ArrowRight" => across(true),
        _ => None,
    }
}

/// `TreeGrip::step` for groups within lanes: as [`lane_step`] within a list,
/// Up and Down past a cell's ends to the same lane of the group before or
/// after, Left and Right through the lists nested in the cell and on to the
/// same group of the lane beside. What takes no row is passed over.
fn grid_step(steps: &[Aim], at: usize, key: &str, grid: &Grid) -> Option<Aim> {
    let across = matches!(key, "ArrowLeft" | "ArrowRight");
    if !across && let Some(next) = lane_step(steps, at, key) {
        return Some(next);
    }
    let aim = steps.get(at)?;
    // A list's lane and its turn in reading order, its group, and whether it
    // is the cell itself.
    let place = |list: &AttrValue| {
        let turn = grid.iter().position(|(id, ..)| id == list)?;
        let (_, lane, group) = grid.get(turn)?;
        let cell = grid.iter().position(|(_, l, g)| (l, g) == (lane, group));
        Some(((*lane, turn), *group, cell == Some(turn)))
    };
    let (here, group, is_cell) = place(&aim.list)?;
    if !across && !is_cell {
        return None;
    }
    let lists = steps
        .iter()
        .filter_map(|step| Some((place(&step.list)?, &step.list)));
    let beside = lists
        .clone()
        .filter(|((_, g, _), _)| *g == group)
        .map(|((turn, ..), list)| (turn, list));
    let along = lists
        .filter(|(((lane, _), _, cell), _)| *cell && *lane == here.0)
        .map(|((_, g, _), list)| (g, list));
    let list = match key {
        "ArrowLeft" => beside.filter(|(t, _)| *t < here).max_by_key(|(t, _)| *t)?.1,
        "ArrowRight" => beside.filter(|(t, _)| *t > here).min_by_key(|(t, _)| *t)?.1,
        "ArrowUp" => along.filter(|(g, _)| *g < group).max_by_key(|(g, _)| *g)?.1,
        "ArrowDown" => along.filter(|(g, _)| *g > group).min_by_key(|(g, _)| *g)?.1,
        _ => return None,
    };
    let mut places = steps.iter().filter(|a| a.list == *list);
    match key {
        "ArrowUp" => places.next_back(),
        "ArrowDown" => places.next(),
        _ => {
            let mut own = steps.iter().filter(|a| a.list == aim.list);
            let here = own.position(|a| a == aim)?;
            places.take(here.saturating_add(1)).last()
        }
    }
    .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    impl TreeList {
        /// A top-level list of `len` rows.
        #[must_use]
        fn new(len: usize) -> Self {
            Self { parent: None, len }
        }

        /// Nested inside row `row` of list `list`.
        #[must_use]
        fn parent(mut self, list: usize, row: usize) -> Self {
            self.parent = Some((list, row));
            self
        }
    }

    #[test]
    fn a_tree_rerenders_its_handles_when_tips_change() {
        let tree = |tips| Tree {
            live: Rc::default(),
            version: 0,
            bump: Callback::noop(),
            root: NodeRef::default(),
            on_move: Callback::noop(),
            on_aim: Callback::noop(),
            accepts: None,
            say: Rc::new(|_| String::new()),
            say_in: None,
            hint: AttrValue::default(),
            disabled: false,
            titles: false,
            tips,
            side_by_side: false,
            grid: None,
            body_drag: false,
        };
        let live = tree(false);
        let same = Tree {
            tips: true,
            ..live.clone()
        };
        assert!(live != same);
    }

    #[test]
    fn lanes_step_within_a_lane_and_across_at_the_same_place() {
        let aim = |list: &'static str, slot| Aim {
            list: list.into(),
            slot,
        };
        // A row lifted from a[1] of a: [x, row, y]; b: [p]; c: [].
        let steps = [
            aim("a", 0),
            aim("a", 1),
            aim("a", 3),
            aim("b", 0),
            aim("b", 1),
            aim("c", 0),
        ];
        assert_eq!(lane_step(&steps, 1, "ArrowDown"), Some(aim("a", 3)));
        assert_eq!(lane_step(&steps, 2, "ArrowDown"), None);
        assert_eq!(lane_step(&steps, 1, "ArrowRight"), Some(aim("b", 1)));
        assert_eq!(lane_step(&steps, 2, "ArrowRight"), Some(aim("b", 1)));
        assert_eq!(lane_step(&steps, 3, "ArrowRight"), Some(aim("c", 0)));
        assert_eq!(lane_step(&steps, 5, "ArrowRight"), None);
        assert_eq!(lane_step(&steps, 4, "ArrowLeft"), Some(aim("a", 1)));
        assert_eq!(lane_step(&steps, 0, "ArrowLeft"), None);
        assert_eq!(lane_step(&steps, 0, "End"), Some(aim("a", 3)));
    }

    #[test]
    fn grouped_lanes_step_from_group_to_group_and_across() {
        let aim = |list: &'static str, slot| Aim {
            list: list.into(),
            slot,
        };
        let grid: Grid = Rc::new(vec![
            ("a1".into(), 0, 0),
            ("a2".into(), 0, 1),
            ("a3".into(), 0, 2),
            ("b1".into(), 1, 0),
            ("b2".into(), 1, 1),
            ("b3".into(), 1, 2),
            ("c1".into(), 2, 0),
            ("c3".into(), 2, 2),
        ]);
        // A row lifted from a1[0] of [row, x]; a2: []; a3: [p]; b1: [];
        // b2 and b3 take no row; c1: [q, r]; c3: [].
        let steps = [
            aim("a1", 0),
            aim("a1", 2),
            aim("a2", 0),
            aim("a3", 0),
            aim("a3", 1),
            aim("b1", 0),
            aim("c1", 0),
            aim("c1", 1),
            aim("c1", 2),
            aim("c3", 0),
        ];
        let step = |from: Aim, key| {
            let at = steps.iter().position(|a| *a == from).unwrap();
            grid_step(&steps, at, key, &grid)
        };
        assert_eq!(step(aim("a1", 0), "ArrowDown"), Some(aim("a1", 2)));
        assert_eq!(step(aim("a1", 2), "ArrowDown"), Some(aim("a2", 0)));
        assert_eq!(step(aim("a2", 0), "ArrowDown"), Some(aim("a3", 0)));
        assert_eq!(step(aim("a3", 1), "ArrowDown"), None);
        assert_eq!(step(aim("a3", 0), "ArrowUp"), Some(aim("a2", 0)));
        assert_eq!(step(aim("a2", 0), "ArrowUp"), Some(aim("a1", 2)));
        assert_eq!(step(aim("a1", 0), "ArrowUp"), None);
        assert_eq!(step(aim("a1", 2), "ArrowRight"), Some(aim("b1", 0)));
        assert_eq!(step(aim("b1", 0), "ArrowRight"), Some(aim("c1", 0)));
        assert_eq!(step(aim("c1", 2), "ArrowLeft"), Some(aim("b1", 0)));
        assert_eq!(step(aim("a2", 0), "ArrowRight"), None);
        // Over the lane whose group takes no row.
        assert_eq!(step(aim("a3", 1), "ArrowRight"), Some(aim("c3", 0)));
        assert_eq!(step(aim("c1", 2), "ArrowDown"), Some(aim("c3", 0)));
        assert_eq!(step(aim("a1", 2), "Home"), Some(aim("a1", 0)));
        assert_eq!(step(aim("a1", 0), "End"), Some(aim("a1", 2)));
    }

    /// Lane `a` with the groups `a1`: [row, x, y] and `a2`: [], lane `b` with
    /// `b1`: [p] and `b2`: []. In `x` are the lists `in`: [q], itself holding
    /// `deep`: [], and `on`: [].
    fn boxed() -> (Vec<(AttrValue, TreeList)>, Grid) {
        let lists = vec![
            ("a1".into(), TreeList::new(3)),
            ("in".into(), TreeList::new(1).parent(0, 1)),
            ("deep".into(), TreeList::new(0).parent(1, 0)),
            ("on".into(), TreeList::new(0).parent(0, 1)),
            ("a2".into(), TreeList::new(0)),
            ("b1".into(), TreeList::new(1)),
            ("b2".into(), TreeList::new(0)),
        ];
        let grid: Grid = Rc::new(vec![
            ("a1".into(), 0, 0),
            ("a2".into(), 0, 1),
            ("b1".into(), 1, 0),
            ("b2".into(), 1, 1),
        ]);
        let grid = nested(&grid, lists.iter().map(|(id, list)| (id, *list)));
        (lists, grid)
    }

    /// The step from `slot` of `list` in [`boxed`], but for the lists that
    /// take no row.
    fn boxed_step(list: &str, slot: usize, key: &str, refused: &[&str]) -> Option<(String, usize)> {
        let (lists, grid) = boxed();
        let shape: Vec<TreeList> = lists.iter().map(|(_, l)| *l).collect();
        let steps: Vec<Aim> = tree_slots(&shape)
            .into_iter()
            .map(|(at, slot)| Aim {
                list: lists[at].0.clone(),
                slot,
            })
            .filter(|a| !refused.contains(&a.list.as_str()))
            .collect();
        let at = steps
            .iter()
            .position(|a| a.list == list && a.slot == slot)
            .unwrap();
        grid_step(&steps, at, key, &grid).map(|a| (a.list.to_string(), a.slot))
    }

    fn to(list: &str, slot: usize) -> Option<(String, usize)> {
        Some((list.to_owned(), slot))
    }

    #[test]
    fn a_nested_list_stands_where_its_cell_does() {
        let (_, grid) = boxed();
        let places: Vec<_> = grid
            .iter()
            .map(|(id, l, g)| (id.as_str(), *l, *g))
            .collect();
        assert_eq!(
            places,
            [
                ("a1", 0, 0),
                ("in", 0, 0),
                ("deep", 0, 0),
                ("on", 0, 0),
                ("a2", 0, 1),
                ("b1", 1, 0),
                ("b2", 1, 1),
            ]
        );
    }

    #[test]
    fn grouped_lanes_step_into_the_nested_lists_and_out_to_the_next_lane() {
        let step = |list, slot, key| boxed_step(list, slot, key, &[]);
        assert_eq!(step("a1", 3, "ArrowRight"), to("in", 1));
        assert_eq!(step("a1", 0, "ArrowRight"), to("in", 0));
        assert_eq!(step("in", 1, "ArrowRight"), to("deep", 0));
        assert_eq!(step("deep", 0, "ArrowRight"), to("on", 0));
        assert_eq!(step("on", 0, "ArrowRight"), to("b1", 0));
        assert_eq!(step("b1", 1, "ArrowRight"), None);
        assert_eq!(step("b1", 1, "ArrowLeft"), to("on", 0));
        assert_eq!(step("on", 0, "ArrowLeft"), to("deep", 0));
        assert_eq!(step("deep", 0, "ArrowLeft"), to("in", 0));
        assert_eq!(step("in", 1, "ArrowLeft"), to("a1", 1));
        assert_eq!(step("a1", 1, "ArrowLeft"), None);
    }

    #[test]
    fn up_and_down_stay_in_a_nested_list_and_pass_it_by_from_a_cell() {
        let step = |list, slot, key| boxed_step(list, slot, key, &[]);
        assert_eq!(step("in", 0, "ArrowDown"), to("in", 1));
        assert_eq!(step("in", 1, "ArrowUp"), to("in", 0));
        assert_eq!(step("in", 0, "End"), to("in", 1));
        assert_eq!(step("in", 1, "Home"), to("in", 0));
        assert_eq!(step("in", 1, "ArrowDown"), None);
        assert_eq!(step("in", 0, "ArrowUp"), None);
        assert_eq!(step("a1", 1, "ArrowDown"), to("a1", 2));
        assert_eq!(step("a1", 3, "ArrowDown"), to("a2", 0));
        assert_eq!(step("a2", 0, "ArrowUp"), to("a1", 3));
    }

    #[test]
    fn a_nested_list_or_a_cell_that_takes_no_row_is_passed_over() {
        let step = |list, key, refused: &[&str]| boxed_step(list, 0, key, refused);
        assert_eq!(step("a1", "ArrowRight", &["in"]), to("deep", 0));
        assert_eq!(step("a1", "ArrowRight", &["in", "deep", "on"]), to("b1", 0));
        assert_eq!(step("b1", "ArrowLeft", &["on"]), to("deep", 0));
        assert_eq!(step("in", "ArrowLeft", &["a1"]), None);
        assert_eq!(step("b1", "ArrowLeft", &["a1", "on", "deep"]), to("in", 0));
        assert_eq!(step("a2", "ArrowUp", &["a1"]), None);
    }

    #[test]
    fn the_slots_step_into_a_nested_list_and_out() {
        // A: [x, C, y], C holding B: [p, q].
        let lists = [TreeList::new(3), TreeList::new(2).parent(0, 1)];
        assert_eq!(
            tree_slots(&lists),
            [(0, 0), (0, 1), (1, 0), (1, 1), (1, 2), (0, 2), (0, 3)]
        );
    }

    #[test]
    fn an_empty_nested_list_has_one_slot() {
        let lists = [TreeList::new(1), TreeList::new(0).parent(0, 0)];
        assert_eq!(tree_slots(&lists), [(0, 0), (1, 0), (0, 1)]);
    }

    #[test]
    fn positions_count_only_the_rows_that_move() {
        let from = ReorderSpot::new("a", 2);
        let aim = |list: &'static str, slot| Aim {
            list: list.into(),
            slot,
        };
        // A heading first: the row lifted from 2 is 2 of 3 in its list.
        let stays = [true, false, false, false];
        assert_eq!(tree_place(&stays, true, &from, &aim("a", 2)), (2, 3));
        assert_eq!(tree_place(&stays, true, &from, &aim("a", 0)), (1, 3));
        assert_eq!(tree_place(&stays, true, &from, &aim("a", 4)), (3, 3));
        // Into another list with a heading: one more row moves there.
        let stays = [true, false];
        assert_eq!(tree_place(&stays, false, &from, &aim("b", 2)), (2, 2));
        assert_eq!(tree_place(&stays, false, &from, &aim("b", 1)), (1, 2));
    }

    #[test]
    fn an_aim_is_told_once_until_the_row_is_set_down() {
        let from = ReorderSpot::new("a", 1);
        let mut live = Live::default();
        assert_eq!(live.newly_aimed(), None);

        let aim = |live: &mut Live, list: &'static str, slot| {
            live.lift = Some(Lift {
                from: ReorderSpot::new("a", 1),
                key: "row".into(),
                name: "Row".into(),
                aim: Aim {
                    list: list.into(),
                    slot,
                },
                pointer: false,
                away: false,
                marks: false,
            });
            live.newly_aimed()
        };
        let to = |list: &'static str, index| {
            let to = ReorderSpot::new(list, index);
            Some(Some(ReorderTreeMove::new(from.clone(), to)))
        };
        assert_eq!(aim(&mut live, "a", 1), to("a", 1));
        // The gap after the row is its own place too.
        assert_eq!(aim(&mut live, "a", 2), None);
        assert_eq!(aim(&mut live, "a", 3), to("a", 2));
        assert_eq!(aim(&mut live, "b", 2), to("b", 2));
        assert_eq!(aim(&mut live, "b", 2), None);

        live.lift = None;
        assert_eq!(live.newly_aimed(), Some(None));
        assert_eq!(live.newly_aimed(), None);
    }

    #[test]
    fn a_landing_counts_without_the_row_in_its_own_list() {
        let from = ReorderSpot::new("a", 1);
        let aim = |list: &'static str, slot| Aim {
            list: list.into(),
            slot,
        };
        assert!(aim("a", 1).stays(&from));
        assert!(aim("a", 2).stays(&from));
        assert_eq!(aim("a", 3).landing(&from).index, 2);
        assert_eq!(aim("a", 0).landing(&from).index, 0);
        assert_eq!(aim("b", 3).landing(&from).index, 3);
    }
}
