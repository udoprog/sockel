//! Reorder and DragHandle (`style/_reorder.scss`).

use crate::testid::with_testid;
use std::cell::RefCell;
use std::rc::Rc;

use crate::l10n::use_translator;
use crate::l10n::{Args, Translator};
use crate::l10n::{Id, Say, id};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::Date;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::slide::{self, Cell, Flow, Point};
use crate::timer::{Ticker, Timer};
use crate::tooltip::next_id;
use crate::window_listener::WindowListener;
use crate::{Glyph, Icon, RowListBox, RowListItem, class};

/// How far a pointer travels before a press on a handle becomes a drag.
pub(crate) const SLOP: f64 = 4.0;
/// How near the edge of what scrolls a dragged row scrolls it, and its most
/// per tick.
const EDGE: f64 = 40.0;
const STEP: f64 = 14.0;
/// How far to the side of the list the pointer lets a row go back.
pub(crate) const AWAY: f64 = 96.0;
/// How long the rows stay where a drop put them, in milliseconds, for an app
/// whose new order comes later; without one they slide back.
pub(crate) const HOLD: u32 = 600;
/// How long the focus follows a row moved past the list's end, in
/// milliseconds: the app's page and its new order may both come later.
const FOLLOW: f64 = 5000.0;

/// The attribute of a place outside the list a row may be let go on (a
/// [`Pager`](crate::Pager)'s page numbers, with its `drop_page`), and the
/// one a row held over it sets on it.
const DROP_PAGE: &str = "data-sort-page";
const DROP_OVER: &str = "data-drop-over";

/// What a press on is not a drag of the row: its own controls.
pub(crate) const CONTROLS: &str = "button, input, a, textarea, select, label, [contenteditable], \
    [role=button], [role=checkbox], [role=radio], [role=switch], [role=slider], [role=menuitem]";
/// A control the row drags by all the same (`body_drag`), such as the
/// button that picks it.
pub(crate) const SURFACE: &str = "data-reorder-surface";

/// One row of a [`Reorder`].
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ReorderRow {
    /// Stable across moves, so the row keeps its element (and focus).
    pub key: AttrValue,
    /// The row's name, one line, cut; also what the announcements call it.
    pub name: AttrValue,
    pub detail: Option<Html>,
    /// What ends the row.
    pub end: Html,
}

impl ReorderRow {
    #[must_use]
    pub fn new(key: impl Into<AttrValue>, name: impl Into<AttrValue>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            detail: None,
            end: Html::default(),
        }
    }

    #[must_use]
    pub fn detail(mut self, detail: Html) -> Self {
        self.detail = Some(detail);
        self
    }

    #[must_use]
    pub fn end(mut self, end: Html) -> Self {
        self.end = end;
        self
    }
}

/// What a [`Reorder`] says: a handle's name, its hint and the
/// announcements. Positions count from 1; `carried` counts the other picked
/// rows that go with the lifted one. New kinds may be added: an app's
/// `text` falls back to [`use_reorder_text`] (the app's language) for the ones
/// it does not know.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ReorderText {
    Handle {
        name: AttrValue,
    },
    Hint,
    Lifted {
        name: AttrValue,
        position: usize,
        count: usize,
    },
    /// Lifted with other picked rows.
    LiftedCarrying {
        name: AttrValue,
        carried: usize,
        position: usize,
        count: usize,
    },
    Moving {
        name: AttrValue,
        position: usize,
        count: usize,
    },
    /// Moving to land next to a fixed row, `fixed` its name.
    MovingBeside {
        name: AttrValue,
        fixed: AttrValue,
        position: usize,
        count: usize,
    },
    Dropped {
        name: AttrValue,
        position: usize,
        count: usize,
    },
    /// Dropped next to a fixed row, `fixed` its name.
    DroppedBeside {
        name: AttrValue,
        fixed: AttrValue,
        position: usize,
        count: usize,
    },
    /// Dropped with other picked rows.
    DroppedCarrying {
        name: AttrValue,
        carried: usize,
        position: usize,
        count: usize,
    },
    /// Let go on a place outside the list (`on_drop_page`), `page` its
    /// `data-sort-page` value.
    DroppedOnPage {
        name: AttrValue,
        carried: usize,
        page: AttrValue,
    },
    /// Moved past the list's end by a key (`on_past_end`): to the next page
    /// (`down`) or the previous one.
    DroppedPastEnd {
        name: AttrValue,
        carried: usize,
        down: bool,
    },
    Cancelled {
        name: AttrValue,
        position: usize,
        count: usize,
    },
}

/// The catalog's English text of a [`ReorderText`], whatever language the app
/// is in. In a component use [`use_reorder_text`] for the app's own.
pub fn reorder_text(text: &ReorderText) -> String {
    phrase(&None::<Translator>, text)
}

/// The text of a [`ReorderText`] in the app's language, as [`Reorder`] says it
/// without a `text`. Call it in the component that builds the `text`
/// callback, and end that callback with it for the kinds it does not
/// override:
///
/// ```ignore
/// let fallback = use_reorder_text();
/// let text = Callback::from(move |t: ReorderText| match t {
///     ReorderText::Hint => "Press space to lift".to_string(),
///     _ => fallback.emit(t),
/// });
/// ```
#[hook]
pub fn use_reorder_text() -> Callback<ReorderText, String> {
    let phrases = use_translator();
    Callback::from(move |t: ReorderText| phrase(&phrases, &t))
}

/// [`phrase`] for a row in a named list (a
/// [`ReorderList`](crate::ReorderList)'s `name`): the announcements that
/// place it say the list's name too.
pub(crate) fn phrase_in(phrases: &Option<Translator>, text: &ReorderText, list: &str) -> String {
    let (id, id_in) = phrase_ids(text);
    let mut args = phrase_args(text);
    let Some(id_in) = id_in else {
        return phrases.say_with(id, &args);
    };
    args.set("list", list);
    phrases.say_with(id_in, &args)
}

pub(crate) fn phrase(phrases: &Option<Translator>, text: &ReorderText) -> String {
    phrases.say_with(phrase_ids(text).0, &phrase_args(text))
}

/// A text's message, and its message naming the list a row is placed in,
/// if it has one.
fn phrase_ids(text: &ReorderText) -> (Id, Option<Id>) {
    use ReorderText as T;
    match text {
        T::Handle { .. } => (id!("sockel-reorder-handle"), None),
        T::Hint => (id!("sockel-reorder-hint"), None),
        T::Lifted { .. } => (
            id!("sockel-reorder-lifted"),
            Some(id!("sockel-reorder-lifted-in")),
        ),
        T::LiftedCarrying { .. } => (
            id!("sockel-reorder-lifted-carrying"),
            Some(id!("sockel-reorder-lifted-carrying-in")),
        ),
        T::Moving { .. } => (
            id!("sockel-reorder-moving"),
            Some(id!("sockel-reorder-moving-in")),
        ),
        T::MovingBeside { .. } => (
            id!("sockel-reorder-moving-beside"),
            Some(id!("sockel-reorder-moving-beside-in")),
        ),
        T::Dropped { .. } => (
            id!("sockel-reorder-dropped"),
            Some(id!("sockel-reorder-dropped-in")),
        ),
        T::DroppedBeside { .. } => (
            id!("sockel-reorder-dropped-beside"),
            Some(id!("sockel-reorder-dropped-beside-in")),
        ),
        T::DroppedCarrying { .. } => (
            id!("sockel-reorder-dropped-carrying"),
            Some(id!("sockel-reorder-dropped-carrying-in")),
        ),
        T::DroppedOnPage { carried: 0, .. } => (id!("sockel-reorder-dropped-page"), None),
        T::DroppedOnPage { .. } => (id!("sockel-reorder-dropped-page-carrying"), None),
        T::DroppedPastEnd {
            carried: 0,
            down: true,
            ..
        } => (id!("sockel-reorder-dropped-next"), None),
        T::DroppedPastEnd {
            carried: 0,
            down: false,
            ..
        } => (id!("sockel-reorder-dropped-previous"), None),
        T::DroppedPastEnd { down: true, .. } => (id!("sockel-reorder-dropped-next-carrying"), None),
        T::DroppedPastEnd { down: false, .. } => {
            (id!("sockel-reorder-dropped-previous-carrying"), None)
        }
        T::Cancelled { .. } => (
            id!("sockel-reorder-cancelled"),
            Some(id!("sockel-reorder-cancelled-in")),
        ),
    }
}

fn phrase_args(text: &ReorderText) -> Args<'_> {
    let mut args = Args::new();
    match text {
        ReorderText::Handle { name } => {
            args.set("name", name.as_str());
        }
        ReorderText::Hint => {}
        ReorderText::Lifted {
            name,
            position,
            count,
        }
        | ReorderText::Moving {
            name,
            position,
            count,
        }
        | ReorderText::Dropped {
            name,
            position,
            count,
        }
        | ReorderText::Cancelled {
            name,
            position,
            count,
        } => {
            args.set("name", name.as_str())
                .set("position", *position)
                .set("count", *count);
        }
        ReorderText::LiftedCarrying {
            name,
            carried,
            position,
            count,
        }
        | ReorderText::DroppedCarrying {
            name,
            carried,
            position,
            count,
        } => {
            args.set("name", name.as_str())
                .set("carried", *carried)
                .set("position", *position)
                .set("count", *count);
        }
        ReorderText::MovingBeside {
            name,
            fixed,
            position,
            count,
        }
        | ReorderText::DroppedBeside {
            name,
            fixed,
            position,
            count,
        } => {
            args.set("name", name.as_str())
                .set("fixed", fixed.as_str())
                .set("position", *position)
                .set("count", *count);
        }
        ReorderText::DroppedOnPage {
            name,
            carried,
            page,
        } => {
            args.set("name", name.as_str())
                .set("carried", *carried)
                .set("page", page.as_str());
        }
        ReorderText::DroppedPastEnd { name, carried, .. } => {
            args.set("name", name.as_str()).set("carried", *carried);
        }
    }
    args
}

/// The slot a lifted row's middle at `y` falls in, among the rows' middles
/// measured at the press.
pub(crate) fn slot_at(middles: &[f64], y: f64) -> usize {
    middles.iter().filter(|m| **m < y).count()
}

/// Where a row lifted from `from` lands while its edges are at `top` and
/// `bottom`, among the rows' middles measured at the press: above every row
/// whose middle its top has passed, or below every one its bottom has, so a
/// drag kept within the list reaches either end whatever the rows'
/// heights. An index in the list without the row.
pub fn drag_target(middles: &[f64], from: usize, top: f64, bottom: f64) -> usize {
    let Some((before, rest)) = middles.split_at_checked(from) else {
        return from;
    };
    let Some((_, after)) = rest.split_first() else {
        return from;
    };
    let up = before.iter().filter(|m| **m > top).count();
    let down = after.iter().filter(|m| **m < bottom).count();
    from.saturating_sub(up).saturating_add(down)
}

/// How far to scroll for a pointer at `y` when what scrolls shows `top` to
/// `bottom`: up (negative) or down (positive) by up to a step, more the
/// nearer the edge, none away from them.
pub(crate) fn edge_step(y: f64, top: f64, bottom: f64) -> f64 {
    if y < top + EDGE {
        -STEP * ((top + EDGE - y) / EDGE).min(1.0)
    } else if y > bottom - EDGE {
        STEP * ((y - (bottom - EDGE)) / EDGE).min(1.0)
    } else {
        0.0
    }
}

/// Where a row lifted from `from` lands at `to` among the rows that move,
/// from 1, and how many move: fixed rows (`stays`) are not counted.
pub(crate) fn place(stays: &[bool], from: usize, to: usize) -> (usize, usize) {
    let before = (0..stays.len())
        .filter(|i| *i != from)
        .take(to)
        .filter(|i| stays.get(*i) == Some(&false))
        .count();
    (
        before.saturating_add(1),
        stays.iter().filter(|s| !**s).count(),
    )
}

/// The fixed row (`stays`) a row lifted from `from` lands next to at `to`:
/// the one before it, else the one after.
pub(crate) fn beside(stays: &[bool], from: usize, to: usize) -> Option<usize> {
    let rest: Vec<usize> = (0..stays.len()).filter(|i| *i != from).collect();
    let before = to.checked_sub(1).and_then(|i| rest.get(i));
    before
        .into_iter()
        .chain(rest.get(to))
        .copied()
        .find(|i| stays.get(*i) == Some(&true))
}

/// Moves `list[from]` to `to`, as [`Reorder`]'s `on_move` reports it.
pub fn move_item<T>(list: &mut Vec<T>, from: usize, to: usize) {
    if from < list.len() {
        let item = list.remove(from);
        list.insert(to.min(list.len()), item);
    }
}

/// Moves the rows at `rows` (indices in `list`, in order) together to `to`, an
/// index in the list without them, as [`Reorder`]'s `on_move_picked` reports
/// it.
pub fn move_items<T>(list: &mut Vec<T>, rows: &[usize], to: usize) {
    let mut moved = Vec::new();
    let mut rest = Vec::new();
    for (at, item) in std::mem::take(list).into_iter().enumerate() {
        if rows.contains(&at) {
            moved.push(item);
        } else {
            rest.push(item);
        }
    }
    let to = to.min(rest.len());
    list.extend(rest.drain(..to));
    list.append(&mut moved);
    list.append(&mut rest);
}

/// Where the rows `carried` with the row lifted from `from` land when it
/// aims at `to` (an index in the list without it): an index in the list
/// without any of them.
pub(crate) fn carried_landing(carried: &[bool], from: usize, to: usize) -> usize {
    (0..carried.len())
        .filter(|i| *i != from)
        .take(to)
        .filter(|i| carried.get(*i) == Some(&false))
        .count()
}

/// Whether the rows `carried` landing at `to` (an index in the list without
/// them) change the order: not when they already lie together there.
fn carried_moves(carried: &[bool], to: usize) -> bool {
    let rows: Vec<usize> = carried_rows(carried).collect();
    let together = rows
        .windows(2)
        .all(|w| matches!(w, [a, b] if a.checked_add(1) == Some(*b)));
    !(together && rows.first() == Some(&to))
}

/// The indices of the rows `carried`.
pub(crate) fn carried_rows(carried: &[bool]) -> impl Iterator<Item = usize> + '_ {
    carried
        .iter()
        .enumerate()
        .filter(|(_, c)| **c)
        .map(|(i, _)| i)
}

/// Where `key` aims a row lifted from `from` that carries the rows `carried`
/// (none: it moves alone), aiming at `to` among `count` rows: past every gap
/// where the carried rows would land as they do from `to`.
fn carried_target(
    carried: &[bool],
    from: usize,
    key: &str,
    to: usize,
    count: usize,
) -> Option<usize> {
    let mut at = key_target(key, to, count)?;
    if !carried.get(from).copied().unwrap_or_default() {
        return Some(at);
    }
    let was = carried_landing(carried, from, to);
    while carried_landing(carried, from, at) == was {
        let next = key_target(key, at, count)?;
        if next == at {
            break;
        }
        at = next;
    }
    Some(at)
}

/// Whether `key` takes a row past the list's end, and then whether down: an
/// arrow that changes nothing for the row at `from`, aiming at `to`, and the
/// rows `carried` with it. A `lifted` row's arrow only aims; another moves at
/// once, which also gathers carried rows that lie apart.
fn past_end(
    carried: &[bool],
    from: usize,
    key: &str,
    to: usize,
    count: usize,
    lifted: bool,
) -> Option<bool> {
    let down = match key {
        "ArrowUp" => false,
        "ArrowDown" => true,
        _ => return None,
    };
    let next = carried_target(carried, from, key, to, count)?;
    let stuck = if carried.get(from) != Some(&true) {
        next == to
    } else {
        let at = carried_landing(carried, from, next);
        if lifted {
            at == carried_landing(carried, from, to)
        } else {
            !carried_moves(carried, at)
        }
    };
    stuck.then_some(down)
}

/// Whether a press not yet a drag has ended unheard: the primary button
/// is no longer held (`buttons`) as the pointer moves.
pub(crate) fn stale_press(active: bool, buttons: u16) -> bool {
    !active && buttons & 1 == 0
}

/// A press on a row's body that is not a drag yet.
pub(crate) struct Press<G> {
    /// What takes the pointer once the press moves past [`SLOP`], so one that
    /// never does keeps its click.
    takes: HtmlElement,
    /// The row's as last rendered.
    pub(crate) grip: G,
    _listeners: Vec<WindowListener>,
}

impl<G> Press<G> {
    /// `hear` gets the pointer's moves and its end from the window: the first
    /// move may be off the row already.
    pub(crate) fn new(takes: HtmlElement, grip: G, hear: impl Fn(&PointerEvent) + 'static) -> Self {
        let hear = Rc::new(hear);
        let listeners = ["pointermove", "pointerup", "pointercancel"]
            .into_iter()
            .filter_map(|kind| {
                let hear = hear.clone();
                WindowListener::new(kind, move |e| {
                    if let Some(e) = e.dyn_ref::<PointerEvent>() {
                        hear(e);
                    }
                })
            });
        Self {
            takes,
            grip,
            _listeners: listeners.collect(),
        }
    }

    pub(crate) fn capture(self, pointer: i32) {
        let _ = self.takes.set_pointer_capture(pointer);
    }
}

/// Adds the `data` attributes to `html`'s element.
pub(crate) fn with_data(mut html: Html, data: &[(&'static str, AttrValue)]) -> Html {
    if let Html::VTag(tag) = &mut html {
        for (name, value) in data {
            Rc::make_mut(tag).add_attribute(name, value.clone());
        }
    }
    html
}

/// Where a lifted row aims after `key`, from `to` among `count` rows.
pub(crate) fn key_target(key: &str, to: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match key {
        "ArrowUp" => Some(to.saturating_sub(1)),
        "ArrowDown" => Some(to.saturating_add(1).min(last)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

/// A row's classes in a list of the app's own that marks the drop with a
/// line, with `lift` the lifted row and where it aims: the lifted row is
/// `LIFTED`, the row it lands beside `DROP_BEFORE` or `DROP_AFTER`. A
/// [`Reorder`]'s rows slide instead and wear no mark.
pub fn reorder_row(index: usize, lift: Option<(usize, usize)>) -> Classes {
    let (lifted, before, after) = match lift {
        Some((from, to)) => (
            index == from,
            index == to && to < from,
            index == to && to > from,
        ),
        None => (false, false, false),
    };
    classes!(
        class::REORDER_ROW,
        lifted.then_some(class::LIFTED),
        before.then_some(class::DROP_BEFORE),
        after.then_some(class::DROP_AFTER)
    )
}

/// A drag handle's classes.
pub fn drag_handle(lifted: bool) -> Classes {
    classes!(class::DRAG_HANDLE, lifted.then_some(class::LIFTED))
}

#[derive(Properties, Default, PartialEq)]
pub struct DragHandleProps {
    /// The handle's accessible name ("Move Alpha").
    pub label: AttrValue,
    #[prop_or_default]
    pub lifted: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    /// A tooltip, for apps whose buttons all carry one.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// The app's own tooltip (`data-tip`), for apps that style it in place
    /// of the native `title`.
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    #[prop_or_default]
    pub onpointerdown: Callback<PointerEvent>,
    #[prop_or_default]
    pub onpointermove: Callback<PointerEvent>,
    #[prop_or_default]
    pub onpointerup: Callback<PointerEvent>,
    #[prop_or_default]
    pub onpointercancel: Callback<PointerEvent>,
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    #[prop_or_default]
    pub onblur: Callback<FocusEvent>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// The grip a row is dragged by: a small square button, its glyph from the
/// [`IconSet`](crate::IconSet). It takes no touch scrolling, so a drag
/// starts at once on a phone.
#[function_component]
pub fn DragHandle(props: &DragHandleProps) -> Html {
    with_testid(
        html! {
            <button type="button" class={classes!(drag_handle(props.lifted), props.class.clone())}
                aria-label={props.label.clone()} aria-describedby={props.describedby.clone()}
                title={props.title.clone()} data-tip={props.tip.clone()} disabled={props.disabled}
                onpointerdown={props.onpointerdown.clone()} onpointermove={props.onpointermove.clone()}
                onpointerup={props.onpointerup.clone()} onpointercancel={props.onpointercancel.clone()}
                onkeydown={props.onkeydown.clone()} onblur={props.onblur.clone()}>
                <Icon glyph={Glyph::Grip} />
            </button>
        },
        props.testid.clone(),
    )
}

/// One row of a [`Reorder`] in its children mode: the row's own element,
/// holding whatever the app renders, a [`ReorderHandle`] somewhere in it.
#[derive(Clone, Default, Properties, PartialEq)]
pub struct ReorderItemProps {
    /// Stable across moves, so the row keeps its element (and focus).
    pub id: AttrValue,
    /// What the announcements and the handle's name call the row.
    pub name: AttrValue,
    /// The row stays where it is and has no handle, but the others land
    /// beside it: a heading or a marker among them.
    #[prop_or_default]
    pub fixed: bool,
    /// Shown only while a row is lifted, as a place to drop it (a marker
    /// at the list's end); best last, so no row moves when it shows.
    #[prop_or_default]
    pub lifted_only: bool,
    /// The row cannot be lifted (its handle is disabled and it is not
    /// carried), but it is counted and the others land beside it.
    #[prop_or_default]
    pub disabled: bool,
    /// The list's current row (`aria-current`).
    #[prop_or_default]
    pub current: bool,
    /// Picked with others: a picked row lifted carries every other picked
    /// row that is not `fixed` (`CARRIED`, dimmed, gathered with it), and
    /// `on_move_picked` reports their move. A [`Reorder`]'s alone.
    #[prop_or_default]
    pub picked: bool,
    /// The row's `role` (`row` in a table).
    #[prop_or_default]
    pub role: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// More `data-*` attributes (`("data-shape", ..)`) the app's code reads.
    #[prop_or_default]
    pub data: Vec<(&'static str, AttrValue)>,
    /// Never the click a drag of it ends in.
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub ondblclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub oncontextmenu: Callback<MouseEvent>,
    #[prop_or_default]
    pub onmouseenter: Callback<MouseEvent>,
    #[prop_or_default]
    pub onmouseleave: Callback<MouseEvent>,
    #[prop_or_default]
    pub children: Html,
}

/// A row of a [`Reorder`]'s children. Outside a `Reorder` it is a plain
/// `<div>` of its children.
#[function_component]
pub fn ReorderItem(props: &ReorderItemProps) -> Html {
    let row = with_testid(
        html! {
            <div class={props.class.clone()} role={props.role.clone()}
                aria-current={props.current.then_some("true")}
                onclick={props.onclick.clone()} ondblclick={props.ondblclick.clone()}
                oncontextmenu={props.oncontextmenu.clone()}
                onmouseenter={props.onmouseenter.clone()} onmouseleave={props.onmouseleave.clone()}>
                { props.children.clone() }
            </div>
        },
        props.testid.clone(),
    );
    with_data(row, &props.data)
}

#[derive(Properties, Default, PartialEq)]
pub struct ReorderHandleProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// The [`DragHandle`] of the [`ReorderItem`] it is in, wired to its
/// [`Reorder`]; nothing outside one.
#[function_component]
pub fn ReorderHandle(props: &ReorderHandleProps) -> Html {
    match use_context::<Grip>() {
        Some(grip) => grip.handle(props.class.clone(), props.testid.clone()),
        None => Html::default(),
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct ReorderProps {
    /// The rows, each a [`RowListItem`] with its handle at the start.
    #[prop_or_default]
    pub rows: Vec<ReorderRow>,
    /// The children mode, in place of `rows`: the rows are the app's own,
    /// each a [`ReorderItem`] with a [`ReorderHandle`] in it, laid out
    /// by `class`.
    #[prop_or_default]
    pub children: ChildrenWithProps<ReorderItem>,
    /// A row moved from `from` to `to`, an index in the list without it:
    /// apply it with [`move_item`].
    pub on_move: Callback<(usize, usize)>,
    /// Picked rows ([`ReorderItemProps::picked`]) moved together, one of
    /// several lifted: their indices in order and `to`, an index in the list
    /// without them; apply it with [`move_items`]. A row lifted alone is
    /// `on_move`'s.
    #[prop_or_default]
    pub on_move_picked: Callback<(Vec<usize>, usize)>,
    /// The texts, overriding the catalog's.
    #[prop_or_default]
    pub text: Option<Callback<ReorderText, String>>,
    #[prop_or_default]
    pub divided: bool,
    #[prop_or_default]
    pub boxed: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// The arrows move a focused handle's row at once, as Alt and an arrow
    /// do; Space and Enter still lift it.
    #[prop_or_default]
    pub quick_keys: bool,
    /// Each handle's name is its tooltip too.
    #[prop_or_default]
    pub titles: bool,
    /// Each handle's name is its `data-tip` tooltip too, the attribute an
    /// app's own tooltips read.
    #[prop_or_default]
    pub tips: bool,
    /// A mouse or pen drags a row from anywhere on it that is off its
    /// controls, not only by the handle; a finger still only by the handle.
    /// A control marked `data-reorder-surface` (the button that picks the
    /// row) drags it too, and is clicked when not dragged.
    #[prop_or_default]
    pub body_drag: bool,
    /// A dragged row near the top or bottom edge of what scrolls the list
    /// (the nearest scrolling ancestor, else the page) scrolls it.
    #[prop_or_default]
    pub auto_scroll: bool,
    /// The rows wrap in a strip or grid (children mode, laid out by
    /// `class`): a dragged row moves in both directions and lands in the
    /// nearest place, and the others slide across the lines.
    #[prop_or_default]
    pub grid: bool,
    /// Where a lifted row aims, `(from, to)` as `on_move` would report it,
    /// each time that changes; `None` once it is set down.
    #[prop_or_default]
    pub on_aim: Callback<Option<(usize, usize)>>,
    /// A row dragged by the pointer may be let go on a place outside the
    /// list wearing `data-sort-page` (another page's number in a
    /// [`Pager`](crate::Pager) with `drop_page`): `(from, value)`, the row's
    /// index and that attribute's value, in place of `on_move`. While the
    /// pointer holds a row over one, the place wears `data-drop-over` and
    /// the other rows are back in their places.
    #[prop_or_default]
    pub on_drop_page: Option<Callback<(usize, AttrValue)>>,
    /// Picked rows lifted together and let go on such a place: their
    /// indices in order and the attribute's value. Without it, a picked row
    /// that carries others is not let go on a page.
    #[prop_or_default]
    pub on_drop_page_picked: Option<Callback<(Vec<usize>, AttrValue)>>,
    /// An arrow pressed on a row that is already at that end of the list:
    /// its index, and whether it goes on down. Return whether the app takes
    /// the move, to the next or previous page: it is then the drop, in place
    /// of `on_move`, and the row's handle is focused once the app shows it
    /// there. That needs this same `Reorder` to stay mounted across the
    /// pages, and keys that are the rows' own. `false` (no such page) leaves
    /// the row where it is.
    #[prop_or_default]
    pub on_past_end: Option<Callback<(usize, bool), bool>>,
    /// The same for picked rows that move together: their indices in order.
    /// Without it, a picked row that carries others stops at the end.
    #[prop_or_default]
    pub on_past_end_picked: Option<Callback<(Vec<usize>, bool), bool>>,
    /// The children mode's list element wears this `role` (`rowgroup` for a
    /// table's body, whose rows wear `role="row"`).
    #[prop_or_default]
    pub role: Option<AttrValue>,
    /// The children mode's list ends with this, after the rows: the tile
    /// that adds one in a strip, which is not a row and never moves.
    #[prop_or_default]
    pub tail: Html,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Lift {
    from: usize,
    to: usize,
    pointer: bool,
    /// Held off the list, or over a place outside it: it lands nowhere in
    /// it.
    away: bool,
}

/// The rows as measured for a lift, within the page and what scrolls the
/// list, without their slides. No drag passes a row with no box (one shown
/// only while a row is lifted).
struct Layout {
    cells: Vec<Option<Cell>>,
    flow: Flow,
    /// How far the lifted row moves to each place it may land at.
    spots: Vec<Point>,
    /// The least and the most it is moved, across and down.
    least: Point,
    most: Point,
}

impl Layout {
    fn measure(
        list: &Element,
        from: usize,
        offset: Point,
        grid: bool,
        carried: &[bool],
    ) -> Option<Self> {
        let (cells, flow) = cells_of(list, carried.len(), offset, grid);
        let own = cells.get(from).copied().flatten()?;
        let spots = slide::spots(&cells, carried, from, flow);
        let (mut least, mut most) = ((0.0_f64, 0.0_f64), (0.0_f64, 0.0_f64));
        if grid {
            for cell in cells.iter().flatten() {
                least.0 = least.0.min(cell.left - own.left);
                least.1 = least.1.min(cell.top - own.top);
                most.0 = most.0.max(cell.right() - own.right());
                most.1 = most.1.max(cell.bottom() - own.bottom());
            }
        }
        for spot in &spots {
            least = (least.0.min(spot.0), least.1.min(spot.1));
            most = (most.0.max(spot.0), most.1.max(spot.1));
        }
        Some(Self {
            cells,
            flow,
            spots,
            least,
            most,
        })
    }

    /// How far each row slides while `lift` is.
    fn shifts(&self, lift: Lift, carried: &[bool]) -> Vec<Point> {
        let count = self.cells.len();
        if lift.away {
            return vec![(0.0, 0.0); count];
        }
        let order = slide::landed(count, carried, lift.from, lift.to);
        slide::shifts(&self.cells, &order, self.flow)
    }
}

/// The boxes of the list's `count` rows, and how they follow each other.
fn cells_of(list: &Element, count: usize, offset: Point, grid: bool) -> (Vec<Option<Cell>>, Flow) {
    let cells = rows_of(list, count)
        .iter()
        .map(|row| slide::cell(row, offset))
        .collect();
    if !grid {
        return (cells, Flow::Down);
    }
    let rect = list.get_bounding_client_rect();
    let edge = |side: &str| {
        slide::pixels(list, &format!("padding-{side}"))
            + slide::pixels(list, &format!("border-{side}-width"))
    };
    let flow = Flow::Wrap {
        left: rect.left() + edge("left") + offset.0,
        right: rect.right() - edge("right") + offset.0,
    };
    (cells, flow)
}

/// The list's first `count` children: its rows.
fn rows_of(list: &Element, count: usize) -> Vec<HtmlElement> {
    let rows = list.children();
    (0..count)
        .filter_map(|i| rows.item(u32::try_from(i).ok()?)?.dyn_into().ok())
        .collect()
}

/// Where the rows are seen now, slides and all, within the list.
fn seen_at(list: &Element, count: usize) -> Vec<Option<Point>> {
    let own = list.get_bounding_client_rect();
    let (x, y) = (
        own.left() - f64::from(list.scroll_left()),
        own.top() - f64::from(list.scroll_top()),
    );
    rows_of(list, count)
        .iter()
        .map(|row| {
            let rect = row.get_bounding_client_rect();
            (rect.width() > 0.0 || rect.height() > 0.0).then(|| (rect.left() - x, rect.top() - y))
        })
        .collect()
}

struct Drag {
    id: i32,
    /// A press on the row's body until it moves and takes the pointer; one on
    /// the handle takes it at once.
    deferred: Option<Press<Ctx>>,
    from: usize,
    /// Held by the row itself, which has no handle (`body_drag`): the row
    /// hears the pointer.
    by_row: bool,
    /// The place outside the list it is held over (`on_drop_page`).
    over: Option<Element>,
    /// Where it was pressed, within the page and what scrolls the list.
    start: (f64, f64),
    /// The lifted row's own place, as `start` is measured.
    home: Point,
    active: bool,
    row: Element,
    /// What has the pointer.
    held: HtmlElement,
    /// The pointer's client position at its last move.
    at: (f64, f64),
    scroller: Option<Element>,
    _ticker: Option<Ticker>,
}

impl Drag {
    /// How far the pointer moves the row, kept within `layout`.
    fn by(&self, layout: &Layout, grid: bool) -> Point {
        let (dx, dy) = self.moved(grid);
        let keep = |v: f64, least: f64, most: f64| v.max(least).min(most);
        (
            keep(dx, layout.least.0, layout.most.0),
            keep(dy, layout.least.1, layout.most.1),
        )
    }

    /// How far the pointer is from the press.
    fn moved(&self, grid: bool) -> Point {
        let (ox, oy) = scrolled(self.scroller.as_ref());
        let dx = if grid {
            self.at.0 + ox - self.start.0
        } else {
            0.0
        };
        (dx, self.at.1 + oy - self.start.1)
    }
}

/// A drop told to the app, whose new order is yet to come.
struct Landing {
    /// The order the drop asks for: each place's row by its index now.
    order: Vec<usize>,
    /// Whether the rows stay slid into it until it comes.
    held: bool,
    /// The names, and where the props were, at the drop.
    names: Rc<[AttrValue]>,
    props: usize,
}

/// A row just moved, whose handle is focused wherever the app's new order
/// puts it.
#[derive(Clone)]
struct Moved {
    key: AttrValue,
    /// The keys before the move.
    before: Vec<AttrValue>,
    to: usize,
    /// Moved by the pointer, which has the row in view.
    pointer: bool,
}

/// A row moved past the list's end, whose handle is focused where the app
/// shows it next.
struct Follow {
    key: AttrValue,
    /// The keys at the move.
    before: Vec<AttrValue>,
    /// Whether the row has been away since.
    left: bool,
    /// When to give up, as `Date::now` tells it.
    until: f64,
}

impl Follow {
    /// Notes the keys of a render.
    fn note(&mut self, keys: &[AttrValue]) {
        self.left |= !keys.contains(&self.key);
    }

    /// Where the row has arrived among `keys`: back after it left, or with
    /// other rows around it (the page and the order came in one render).
    fn arrived(&self, keys: &[AttrValue]) -> Option<usize> {
        let at = keys.iter().position(|k| *k == self.key)?;
        (self.left || self.before != keys).then_some(at)
    }

    /// Whether a key still `repeat`ing from the move is ignored at `now`: the
    /// row at `key` is yet to go.
    fn ignores(&self, key: &AttrValue, repeat: bool, now: f64) -> bool {
        repeat && !self.left && self.key == *key && now < self.until
    }
}

/// Whether something other than the body and the handle `own` is focused.
fn focus_elsewhere(own: Option<&HtmlElement>) -> bool {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(active) = document.active_element() else {
        return false;
    };
    let is = |el: &HtmlElement| *AsRef::<Element>::as_ref(el) == active;
    !own.is_some_and(is) && !document.body().as_ref().is_some_and(is)
}

/// Whether the texts are one prefix and a running number: an app's rows
/// keyed by their places.
fn numbered(texts: &[AttrValue]) -> bool {
    [0_usize, 1].into_iter().any(|first| {
        let mut prefixes = texts
            .iter()
            .enumerate()
            .map(|(i, text)| text.strip_suffix(&i.saturating_add(first).to_string()));
        let prefix = prefixes.next().flatten();
        prefix.is_some() && prefixes.all(|p| p == prefix)
    })
}

/// Whether rows whose keys did not change show the `order` a drop asked for:
/// an app that keys them by their places. `fresh`: the app has rendered since.
fn reordered_in_place(
    order: &[usize],
    before: &[AttrValue],
    names: &[AttrValue],
    keys: &[AttrValue],
    fresh: bool,
) -> bool {
    let asked = order.len() == names.len()
        && order
            .iter()
            .zip(names)
            .all(|(from, name)| before.get(*from) == Some(name));
    fresh && ((asked && before != names) || (numbered(keys) && (asked || numbered(names))))
}

/// What scrolls `list`: itself or the nearest element around it that
/// scrolls up and down, else the page.
pub(crate) fn scroller_of(list: &Element) -> Option<Element> {
    let window = web_sys::window()?;
    let mut at = Some(list.clone());
    while let Some(el) = at {
        if let Ok(Some(style)) = window.get_computed_style(&el)
            && let Ok(overflow) = style.get_property_value("overflow-y")
            && matches!(overflow.as_str(), "auto" | "scroll")
        {
            return Some(el);
        }
        at = el.parent_element();
    }
    window.document()?.scrolling_element()
}

pub(crate) fn is_page(el: &Element) -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.scrolling_element())
        .is_some_and(|page| page == *el)
}

/// How far the page and `scroller` (when not the page) are scrolled: what a
/// client position adds to be one measured at the press.
pub(crate) fn scrolled(scroller: Option<&Element>) -> (f64, f64) {
    let Some(window) = web_sys::window() else {
        return (0.0, 0.0);
    };
    let (x, y) = (
        window.scroll_x().unwrap_or_default(),
        window.scroll_y().unwrap_or_default(),
    );
    let inner = scroller
        .filter(|s| !is_page(s))
        .map_or(0.0, |s| f64::from(s.scroll_top()));
    (x, y + inner)
}

/// The top and bottom of what `scroller` shows, in client heights.
pub(crate) fn shown(scroller: &Element) -> (f64, f64) {
    if is_page(scroller) {
        let height = web_sys::window()
            .and_then(|w| w.inner_height().ok())
            .and_then(|h| h.as_f64())
            .unwrap_or_default();
        (0.0, height)
    } else {
        let rect = scroller.get_bounding_client_rect();
        (rect.top(), rect.bottom())
    }
}

#[derive(Default)]
struct Live {
    lift: Option<Lift>,
    drag: Option<Drag>,
    status: String,
    focus: Option<Moved>,
    follow: Option<Follow>,
    /// The keys as last rendered.
    keys: Vec<AttrValue>,
    names: Rc<[AttrValue]>,
    /// Where the props last rendered are, telling new ones from a redraw.
    props: usize,
    /// The aim last told `on_aim`.
    aimed: Option<(usize, usize)>,
    /// The rows as last measured, for the press or the lift.
    layout: Option<Layout>,
    landing: Option<Landing>,
    /// Where the rows were seen before the order changed under a lift or a
    /// drop, or a `lifted_only` row came or went, by key: they slide from
    /// there.
    seen: Option<Vec<(AttrValue, Point)>>,
    /// Whether the new order came to rows whose keys stayed.
    in_place: bool,
    /// Whether `lifted_only` rows were shown as last rendered.
    shows: bool,
    /// The row set down, over the others until it lies still.
    down: Option<AttrValue>,
    /// Whether the rows wear slides.
    slid: bool,
    /// Ends a hold or a slide, by `due`.
    timer: Option<Timer>,
    due: bool,
    /// The pointer whose drag Escape ended, until it is let go: the click
    /// that ends in is not the row's.
    escaped: Option<i32>,
}

impl Live {
    /// Whether a drop waits for the app's new order: until then the rows are
    /// not where their indices say, so none is lifted.
    fn waits(&self) -> bool {
        self.landing.as_ref().is_some_and(|l| l.held)
    }

    /// Notes the rows about to be rendered: before their elements change,
    /// where they are seen, if they are to slide from there. `lifted_only`:
    /// whether some rows are.
    fn track(
        &mut self,
        list: &NodeRef,
        keys: &[AttrValue],
        names: &Rc<[AttrValue]>,
        props: usize,
        lifted_only: bool,
    ) {
        if let Some(follow) = &mut self.follow {
            follow.note(keys);
        }
        let changed = self.keys != keys;
        // A row moved past the end comes with other keys.
        let in_place = !changed
            && self.follow.is_none()
            && self.landing.as_ref().filter(|l| l.held).is_some_and(|l| {
                reordered_in_place(&l.order, &l.names, names, keys, l.props != props)
            });
        if (changed && (self.lift.is_some() || self.landing.is_some())) || in_place {
            let landing = self.landing.take();
            if in_place && let Some(landing) = &landing {
                // The row set down is another element now.
                let was = keys.iter().position(|k| Some(k) == self.down.as_ref());
                let at = landing.order.iter().position(|i| Some(*i) == was);
                self.down = at.and_then(|at| keys.get(at).cloned());
                self.in_place = true;
            }
            self.see(list, landing.filter(|_| in_place).map(|l| l.order));
        }
        if changed && let Some(lift) = self.lift {
            // The lift follows its row, and ends with it.
            let key = self.keys.get(lift.from);
            match keys.iter().position(|k| Some(k) == key) {
                Some(from) => {
                    let to = lift.to.saturating_add(from).saturating_sub(lift.from);
                    let to = to.min(keys.len().saturating_sub(1));
                    self.lift = Some(Lift { from, to, ..lift });
                    if let Some(drag) = &mut self.drag {
                        drag.from = from;
                    }
                }
                None => {
                    self.lift = None;
                    if let Some(mut drag) = self.drag.take() {
                        mark_over(&mut drag, None);
                    }
                }
            }
        } else if changed && let Some(drag) = &mut self.drag {
            // So does a press that is not a drag yet.
            let key = self.keys.get(drag.from);
            match keys.iter().position(|k| Some(k) == key) {
                Some(from) => drag.from = from,
                None => self.drag = None,
            }
        }
        let shows = lifted_only && self.lift.is_some();
        if std::mem::replace(&mut self.shows, shows) != shows {
            self.see(list, None);
        }
        self.keys = keys.to_vec();
        self.names = names.clone();
        self.props = props;
    }

    /// Notes where the rows are seen, unless it is noted already: each key's
    /// row, or with `order` the row that order gives its place.
    fn see(&mut self, list: &NodeRef, order: Option<Vec<usize>>) {
        if self.seen.is_some() {
            return;
        }
        let Some(list) = list.cast::<Element>() else {
            return;
        };
        let at = seen_at(&list, self.keys.len());
        let seen = self.keys.iter().enumerate().filter_map(|(i, key)| {
            let was = match &order {
                Some(order) => *order.get(i)?,
                None => i,
            };
            Some((key.clone(), at.get(was).copied().flatten()?))
        });
        self.seen = Some(seen.collect());
    }

    /// Measures the rows of a lift again, as they may have changed, keeping
    /// the pointer's place on the lifted row.
    fn remeasure(&mut self, list: &Element, grid: bool, carried: &[bool]) {
        let Some(lift) = &mut self.lift else {
            return;
        };
        let scroller = self.drag.as_ref().and_then(|d| d.scroller.as_ref());
        let Some(layout) = Layout::measure(list, lift.from, scrolled(scroller), grid, carried)
        else {
            return;
        };
        if let Some(drag) = &mut self.drag {
            if let Some(now) = layout.cells.get(drag.from).copied().flatten() {
                drag.start.0 += now.left - drag.home.0;
                drag.start.1 += now.top - drag.home.1;
                drag.home = (now.left, now.top);
            }
            if !lift.away {
                lift.to = slide::nearest(&layout.spots, lift.from, drag.by(&layout, grid));
            }
        }
        self.layout = Some(layout);
    }

    /// Slides the rows to where the lift or the drop has them, or home: from
    /// where they were `seen` if the order changed.
    fn slide(
        &mut self,
        list: &Element,
        keys: &[AttrValue],
        grid: bool,
        carried: &[bool],
        seen: Option<Vec<(AttrValue, Point)>>,
    ) {
        if self.lift.is_none() && !self.waits() && !self.slid && seen.is_none() {
            return;
        }
        self.remeasure(list, grid, carried);
        let rows = rows_of(list, keys.len());
        if let Some(seen) = &seen {
            let home = seen_at(list, keys.len());
            for ((row, key), home) in rows.iter().zip(keys).zip(home) {
                if let Some((_, was)) = seen.iter().find(|(k, _)| k == key)
                    && let Some(home) = home
                {
                    let by = (was.0 - home.0, was.1 - home.1);
                    if by.0.hypot(by.1) > 0.5 {
                        slide::put(row, by, false);
                    }
                }
            }
            // Has the browser take these places as where the slides start.
            let _ = list.get_bounding_client_rect();
            for row in &rows {
                let _ = slide::pixels(row, "translate");
            }
        }
        let shifts = match (self.lift, &self.layout, &self.landing) {
            (Some(lift), Some(layout), _) => layout.shifts(lift, carried),
            (None, _, Some(landing)) if landing.held => {
                let (cells, flow) = cells_of(list, keys.len(), (0.0, 0.0), grid);
                slide::shifts(&cells, &landing.order, flow)
            }
            _ => Vec::new(),
        };
        let dragged = self
            .drag
            .as_ref()
            .filter(|d| d.active)
            .zip(self.layout.as_ref())
            .map(|(drag, layout)| (drag.from, drag.by(layout, grid)));
        for (index, row) in rows.iter().enumerate() {
            match dragged {
                Some((from, by)) if from == index => slide::put(row, by, false),
                _ => slide::put(row, shifts.get(index).copied().unwrap_or_default(), true),
            }
        }
        self.slid = true;
    }
}

/// What runs once, whoever comes first.
type Once = RefCell<Option<Box<dyn FnOnce()>>>;

/// Runs `f` after each render as an effect does, and while `moving` before
/// anything is painted: Yew may let the browser paint between a slow render
/// and its effects, which would flash the rows out of their places.
#[hook]
fn use_settle(moving: bool, f: impl FnOnce() + 'static) {
    let f: Rc<Once> = Rc::new(RefCell::new(Some(Box::new(f))));
    let run = move |f: &Once| {
        let f = f.borrow_mut().take();
        if let Some(f) = f {
            f();
        }
    };
    if moving {
        let f = f.clone();
        yew::platform::spawn_local(async move { run(&f) });
    }
    use_effect(move || run(&f));
}

/// After each render: slides the rows, and times the end of it.
fn settle(
    live: &Rc<RefCell<Live>>,
    redraw: &UseForceUpdateHandle,
    list: &Element,
    keys: &[AttrValue],
    grid: bool,
    carried: &[bool],
    seen: Option<Vec<(AttrValue, Point)>>,
) {
    let mut this = live.borrow_mut();
    let moved = seen.is_some();
    if std::mem::take(&mut this.due) {
        this.timer = None;
        if this.waits() {
            if let Some(landing) = &mut this.landing {
                landing.held = false;
            }
            // An order that comes after all takes no focus from elsewhere.
            this.focus = None;
        } else if this.lift.is_none() && !moved {
            for row in rows_of(list, keys.len()) {
                slide::clear(&row);
            }
            this.slid = false;
            if this.down.take().is_some() {
                redraw.force_update();
            }
            return;
        }
    }
    this.slide(list, keys, grid, carried, seen);
    if moved && let Some(drag) = this.drag.as_ref().filter(|d| d.deferred.is_none()) {
        // An element that changed its place has lost the pointer.
        let _ = drag.held.set_pointer_capture(drag.id);
    }
    if let Some(lift) = this.lift {
        this.timer = None;
        if !lift.pointer
            && this.aimed.is_some_and(|a| a != (lift.from, lift.to))
            && let Some(layout) = &this.layout
            && let Some(cell) = layout.cells.get(lift.from).copied().flatten()
        {
            let by = layout.spots.get(lift.to).copied().unwrap_or_default();
            reveal(list, cell, by);
        }
        return;
    }
    if moved {
        this.timer = None;
    }
    // Lifted and set down between two renders: nothing slides.
    if !this.slid && this.down.take().is_some() {
        redraw.force_update();
    }
    if this.slid && this.timer.is_none() {
        let ms = if this.waits() {
            HOLD
        } else {
            rows_of(list, 1)
                .first()
                .map_or(0, |row| slide::duration(row))
                .saturating_add(30)
        };
        let due = live.clone();
        let redraw = redraw.clone();
        this.timer = Timer::start(ms, move || {
            due.borrow_mut().due = true;
            redraw.force_update();
        });
    }
}

/// After each render: focuses the handle of a row moved past the end once it
/// has arrived, unless the focus or the time has gone.
fn follow(live: &RefCell<Live>, list: &NodeRef, keys: &[AttrValue]) {
    let (own, arrived, late) = {
        let live = live.borrow();
        let Some(follow) = &live.follow else {
            return;
        };
        let own = keys.iter().position(|k| *k == follow.key);
        (
            own.and_then(|at| handle_at(list, at)),
            follow.arrived(keys).is_some(),
            Date::now() >= follow.until,
        )
    };
    if late || focus_elsewhere(own.as_ref()) {
        live.borrow_mut().follow = None;
    } else if arrived && let Some(handle) = own.filter(|h| !h.has_attribute("disabled")) {
        live.borrow_mut().follow = None;
        focus_shown(list, &handle);
    }
}

/// Focuses the `handle` of a row that is home, and scrolls the row into view
/// at once: Firefox scrolls to a focus a frame later, when the row is back
/// where it slides from.
fn focus_shown(list: &NodeRef, handle: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = handle.focus_with_options(&options);
    let Some(list) = list.cast::<Element>() else {
        return;
    };
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Instant);
    options.set_block(web_sys::ScrollLogicalPosition::Nearest);
    options.set_inline(web_sys::ScrollLogicalPosition::Nearest);
    let rows = list.children();
    let row = (0..rows.length())
        .filter_map(|i| rows.item(i))
        .find(|row| row.contains(Some(handle)));
    // The handle last: a row may be higher than what scrolls it.
    for el in row.iter().chain([AsRef::<Element>::as_ref(handle)]) {
        el.scroll_into_view_with_scroll_into_view_options(&options);
    }
}

/// Scrolls a row moved by keyboard into view where it slides to.
fn reveal(list: &Element, cell: Cell, by: Point) {
    let Some(scroller) = scroller_of(list) else {
        return;
    };
    let top = cell.top + by.1 - scrolled(None).1;
    let (least, most) = shown(&scroller);
    let bottom = top + cell.height;
    let step = if top < least {
        top - least
    } else if bottom > most {
        (bottom - most).min(top - least)
    } else {
        return;
    };
    scroller.set_scroll_top(scroller.scroll_top().saturating_add(step.round() as i32));
}

/// Keeps the click a drag ends in from reaching anything: once, at the
/// window before anyone else hears it, or not at all once this task ends.
pub(crate) fn swallow_click() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let swallow = Closure::<dyn Fn(web_sys::Event)>::new(|e: web_sys::Event| {
        e.stop_propagation();
        e.prevent_default();
    });
    let f: web_sys::js_sys::Function = swallow.as_ref().clone().unchecked_into();
    let options = web_sys::AddEventListenerOptions::new();
    options.set_capture(true);
    options.set_once(true);
    if window
        .add_event_listener_with_callback_and_add_event_listener_options("click", &f, &options)
        .is_err()
    {
        return;
    }
    let end = Closure::once_into_js(move || {
        if let Some(window) = web_sys::window() {
            let _ = window.remove_event_listener_with_callback_and_bool("click", &f, true);
        }
        drop(swallow);
    });
    let _ = window.set_timeout_with_callback(end.unchecked_ref());
}

/// The place outside the list under the client position `(x, y)` that a
/// row may be let go on.
fn drop_page_at((x, y): (f64, f64)) -> Option<Element> {
    web_sys::window()?
        .document()?
        .element_from_point(x as f32, y as f32)?
        .closest(&format!("[{DROP_PAGE}]"))
        .ok()?
}

/// Marks `over` as the place a held row is over, unmarking the one before.
fn mark_over(drag: &mut Drag, over: Option<Element>) {
    if drag.over == over {
        return;
    }
    if let Some(old) = &drag.over {
        let _ = old.remove_attribute(DROP_OVER);
    }
    if let Some(new) = &over {
        let _ = new.set_attribute(DROP_OVER, "");
    }
    drag.over = over;
}

fn handle_at(list: &NodeRef, index: usize) -> Option<HtmlElement> {
    list.cast::<Element>()?
        .children()
        .item(index as u32)?
        .query_selector(&format!(".{}", class::DRAG_HANDLE))
        .ok()??
        .dyn_into()
        .ok()
}

/// A list whose rows move by a drag on their [`DragHandle`] or by keyboard
/// (Space lifts, the arrows, Home and End aim, Space drops, Escape
/// cancels; Alt and an arrow moves at once). The lifted row follows the
/// pointer and the others slide out of its way, so the gap is where it
/// lands; let go well to the side of the list, it slides back. Nothing
/// reflows meanwhile: the rows move by `translate`, and the order changes
/// once, on the drop. They stay where the drop put them a moment for an app
/// whose new order comes later, and slide back if it does not come. A screen
/// reader hears each step. Rows of a table need `border-collapse: separate`:
/// collapsed borders are the table's and may not move with a row.
#[function_component]
pub fn Reorder(props: &ReorderProps) -> Html {
    let live = use_mut_ref(Live::default);
    let redraw = use_force_update();
    let list = use_node_ref();
    let hint_id = use_state(|| next_id("reorder-hint"));
    let items = !props.children.is_empty();
    let count = if items {
        props.children.len()
    } else {
        props.rows.len()
    };
    let phrases = use_translator();
    let say: Rc<dyn Fn(ReorderText) -> String> = match &props.text {
        Some(text) => {
            let text = text.clone();
            Rc::new(move |t| text.emit(t))
        }
        None => Rc::new(move |t| phrase(&phrases, &t)),
    };
    let keys: Vec<AttrValue> = if items {
        props.children.iter().map(|c| c.props.id.clone()).collect()
    } else {
        props.rows.iter().map(|r| r.key.clone()).collect()
    };
    let names: Rc<[AttrValue]> = if items {
        props
            .children
            .iter()
            .map(|c| c.props.name.clone())
            .collect()
    } else {
        props.rows.iter().map(|r| r.name.clone()).collect()
    };
    let stays: Rc<[bool]> = if items {
        props.children.iter().map(|c| c.props.fixed).collect()
    } else {
        vec![false; count].into()
    };
    // The rows a picked row lifted carries: none unless several are picked.
    let mut carried: Vec<bool> = if items {
        props
            .children
            .iter()
            .map(|c| c.props.picked && !c.props.fixed && !c.props.disabled)
            .collect()
    } else {
        vec![false; count]
    };
    if carried.iter().filter(|c| **c).count() < 2 {
        carried.fill(false);
    }
    let carried: Rc<[bool]> = carried.into();
    live.borrow_mut().track(
        &list,
        &keys,
        &names,
        std::ptr::from_ref(props).addr(),
        props.children.iter().any(|c| c.props.lifted_only),
    );

    {
        let live = live.clone();
        let list = list.clone();
        let keys = keys.clone();
        let on_aim = props.on_aim.clone();
        let grid = props.grid;
        let carried = carried.clone();
        let redraw = redraw.clone();
        let moving = {
            let live = live.borrow();
            live.lift.is_some() || live.landing.is_some() || live.slid || live.seen.is_some()
        };
        use_settle(moving, move || {
            let seen = live.borrow_mut().seen.take();
            let in_place = std::mem::take(&mut live.borrow_mut().in_place);
            if seen.is_some()
                && let Some(list) = list.cast::<Element>()
            {
                // Home at once, so the focus below scrolls to where the row
                // lands.
                for row in rows_of(&list, keys.len()) {
                    slide::put(&row, (0.0, 0.0), false);
                }
            }
            let pending = live.borrow().focus.clone();
            if let Some(Moved {
                key,
                before,
                to,
                pointer,
            }) = pending
            {
                if keys != before {
                    let handle = keys
                        .iter()
                        .position(|k| *k == key)
                        .and_then(|at| handle_at(&list, at));
                    // A disabled handle (the app busy with the move) takes no
                    // focus: keep it pending for the render that enables it.
                    if handle.as_ref().is_none_or(|h| !h.has_attribute("disabled")) {
                        live.borrow_mut().focus = None;
                        match handle {
                            Some(handle) if pointer => {
                                let _ = handle.focus();
                            }
                            Some(handle) => focus_shown(&list, &handle),
                            None => {}
                        }
                    }
                } else if in_place && let Some(window) = web_sys::window() {
                    // Keys that never change (an app keying rows by index)
                    // move no element: focus the handle where the row went.
                    let live = live.clone();
                    let list = list.clone();
                    let end = Closure::once_into_js(move || {
                        if let Some(handle) = handle_at(&list, to)
                            && live.borrow().focus.is_some()
                            && !handle.has_attribute("disabled")
                        {
                            live.borrow_mut().focus = None;
                            let _ = handle.focus();
                        }
                    });
                    let _ = window.set_timeout_with_callback(end.unchecked_ref());
                }
            }
            follow(&live, &list, &keys);
            if let Some(list) = list.cast::<Element>() {
                settle(&live, &redraw, &list, &keys, grid, &carried, seen);
            }
            let aim = live.borrow().lift.map(|l| (l.from, l.to));
            if live.borrow().aimed != aim {
                live.borrow_mut().aimed = aim;
                on_aim.emit(aim);
            }
        });
    }

    if live
        .borrow()
        .lift
        .is_some_and(|l| l.from >= count || l.to >= count)
    {
        live.borrow_mut().lift = None;
    }
    let lift = live.borrow().lift;
    let down = live.borrow().down.clone();
    let grip = |index: usize, name: AttrValue, fixed: bool, disabled: bool| {
        let ctx = Ctx {
            live: live.clone(),
            redraw: redraw.clone(),
            list: list.clone(),
            on_move: props.on_move.clone(),
            on_drop_page: props.on_drop_page.clone(),
            on_drop_page_picked: props.on_drop_page_picked.clone(),
            on_past_end: props.on_past_end.clone(),
            on_past_end_picked: props.on_past_end_picked.clone(),
            on_move_picked: props.on_move_picked.clone(),
            say: say.clone(),
            index,
            count,
            stays: stays.clone(),
            names: names.clone(),
            carried: carried.clone(),
            name,
            key: keys.get(index).cloned().unwrap_or_default(),
            quick: props.quick_keys,
            body: props.body_drag,
            auto: props.auto_scroll,
            grid: props.grid,
            disabled: props.disabled || disabled,
            fixed,
        };
        ctx.renew_press();
        Grip {
            ctx,
            lifted: lift.is_some_and(|l| l.from == index),
            disabled: props.disabled || disabled,
            hint: (*hint_id).clone(),
            titles: props.titles,
            tips: props.tips,
        }
    };
    let marks = |index: usize, still: bool| {
        let picked = |i: usize| carried.get(i) == Some(&true);
        let carries = lift.is_some_and(|l| l.from != index && picked(l.from));
        classes!(
            class::REORDER_ROW,
            lift.is_some_and(|l| l.from == index)
                .then_some(class::LIFTED),
            (down.is_some() && keys.get(index) == down.as_ref()).then_some(class::LANDING),
            (carries && picked(index)).then_some(class::CARRIED),
            (props.body_drag && !still && !props.disabled).then_some(class::REORDER_GRAB),
            props.grid.then_some(class::REORDER_TILED)
        )
    };
    let status = html! {
        <>
            <span id={(*hint_id).clone()} class={class::VISUALLY_HIDDEN}>{ say(ReorderText::Hint) }</span>
            <span class={class::VISUALLY_HIDDEN} role="status" aria-live="assertive">
                { live.borrow().status.clone() }
            </span>
        </>
    };

    if items {
        let rows: Html = props
            .children
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let item = &item.props;
                let grip = grip(index, item.name.clone(), item.fixed, item.disabled);
                let onpointerdown = grip.ctx.clone().body_down();
                // A row without a handle hears its own drag.
                let onpointermove = grip.ctx.clone().row_only(grip.ctx.clone().pointer_move());
                let onpointerup = grip.ctx.clone().row_only(grip.ctx.clone().pointer_up());
                let onpointercancel = grip.ctx.clone().row_only(grip.ctx.clone().pointer_cancel());
                let onclick = item.onclick.clone();
                let row = with_testid(html! {
                    <div class={classes!(marks(index, item.fixed || item.disabled), item.class.clone())}
                        role={item.role.clone()}
                        hidden={item.lifted_only && lift.is_none()} aria-current={item.current.then_some("true")}
                        {onpointerdown} {onpointermove} {onpointerup} {onpointercancel}
                        {onclick} ondblclick={item.ondblclick.clone()}
                        oncontextmenu={item.oncontextmenu.clone()}
                        onmouseenter={item.onmouseenter.clone()} onmouseleave={item.onmouseleave.clone()}>
                        { item.children.clone() }
                    </div>
                }, item.testid.clone());
                html! {
                    <ContextProvider<Grip> key={item.id.to_string()} context={grip}>
                        { with_data(row, &item.data) }
                    </ContextProvider<Grip>>
                }
            })
            .collect();

        // The rows are the list's first children, the hint and the status
        // after them.
        return with_testid(
            html! {
                <div ref={list.clone()} class={classes!(class::REORDER, props.class.clone())}
                    role={props.role.clone()}>
                    { rows }
                    { props.tail.clone() }
                    { status }
                </div>
            },
            props.testid.clone(),
        );
    }

    let rows: Html = props
        .rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let grip = grip(index, row.name.clone(), false, false);
            let onpointerdown = grip.ctx.clone().body_down();
            let handle = grip.handle(Classes::new(), None);
            html! {
                <RowListItem key={row.key.to_string()} name={html! { { row.name.clone() } }}
                    detail={row.detail.clone()} start={handle}
                    class={marks(index, false)} {onpointerdown}>
                    { row.end.clone() }
                </RowListItem>
            }
        })
        .collect();

    with_testid(
        html! {
            <div class={classes!(class::REORDER, props.class.clone())}>
                <ul ref={list.clone()} class={RowListBox::default().divided(props.divided).boxed(props.boxed).classes()}>{ rows }</ul>
                { status }
            </div>
        },
        props.testid.clone(),
    )
}

/// A row's handle, as its [`Reorder`] renders it: also the context a
/// [`ReorderHandle`] in a [`ReorderItem`] reads.
#[derive(Clone)]
struct Grip {
    ctx: Ctx,
    lifted: bool,
    disabled: bool,
    hint: AttrValue,
    titles: bool,
    tips: bool,
}

impl PartialEq for Grip {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.ctx, &other.ctx);
        Rc::ptr_eq(&a.live, &b.live)
            && Rc::ptr_eq(&a.say, &b.say)
            && a.on_move == b.on_move
            && a.on_drop_page == b.on_drop_page
            && a.on_drop_page_picked == b.on_drop_page_picked
            && a.on_past_end == b.on_past_end
            && a.on_past_end_picked == b.on_past_end_picked
            && a.on_move_picked == b.on_move_picked
            && (a.index, a.count, a.quick) == (b.index, b.count, b.quick)
            && a.stays == b.stays
            && a.names == b.names
            && a.carried == b.carried
            && (a.body, a.auto, a.grid, a.disabled, a.fixed)
                == (b.body, b.auto, b.grid, b.disabled, b.fixed)
            && (&a.name, &a.key) == (&b.name, &b.key)
            && (self.lifted, self.disabled, self.titles, self.tips)
                == (other.lifted, other.disabled, other.titles, other.tips)
            && self.hint == other.hint
    }
}

impl Grip {
    fn handle(&self, class: Classes, testid: Option<AttrValue>) -> Html {
        let ctx = &self.ctx;
        if ctx.fixed {
            return Html::default();
        }
        let label: AttrValue = (ctx.say)(ReorderText::Handle {
            name: ctx.name.clone(),
        })
        .into();
        html! {
            <DragHandle label={label.clone()} title={self.titles.then(|| label.clone())} tip={self.tips.then_some(label)}
                lifted={self.lifted} disabled={self.disabled}
                describedby={self.hint.clone()} {class} {testid}
                onpointerdown={ctx.clone().pointer_down()} onpointermove={ctx.clone().pointer_move()}
                onpointerup={ctx.clone().pointer_up()} onpointercancel={ctx.clone().pointer_cancel()}
                onkeydown={ctx.clone().key_down()} onblur={ctx.clone().blur()} />
        }
    }
}

/// What one row's handle acts on.
#[derive(Clone)]
struct Ctx {
    live: Rc<RefCell<Live>>,
    redraw: UseForceUpdateHandle,
    list: NodeRef,
    on_move: Callback<(usize, usize)>,
    on_drop_page: Option<Callback<(usize, AttrValue)>>,
    on_drop_page_picked: Option<Callback<(Vec<usize>, AttrValue)>>,
    on_past_end: Option<Callback<(usize, bool), bool>>,
    on_past_end_picked: Option<Callback<(Vec<usize>, bool), bool>>,
    on_move_picked: Callback<(Vec<usize>, usize)>,
    say: Rc<dyn Fn(ReorderText) -> String>,
    index: usize,
    count: usize,
    /// Which rows are fixed, by index.
    stays: Rc<[bool]>,
    /// Every row's name, by index.
    names: Rc<[AttrValue]>,
    /// Which rows a picked row lifted carries, by index; none unless several
    /// are picked.
    carried: Rc<[bool]>,
    name: AttrValue,
    key: AttrValue,
    /// The arrows move at once (`quick_keys`).
    quick: bool,
    body: bool,
    auto: bool,
    grid: bool,
    disabled: bool,
    /// The row stays put ([`ReorderItemProps::fixed`]).
    fixed: bool,
}

impl Ctx {
    fn announce(&self, text: ReorderText) {
        self.live.borrow_mut().status = (self.say)(text);
    }

    /// The rows carried with this one, lifted: none unless it is picked
    /// with others.
    fn carrying(&self) -> usize {
        if self.picked() {
            self.carried
                .iter()
                .filter(|c| **c)
                .count()
                .saturating_sub(1)
        } else {
            0
        }
    }

    /// Whether this row is picked.
    fn picked(&self) -> bool {
        self.carried.get(self.index) == Some(&true)
    }

    fn fixed_beside(&self, at: usize) -> Option<AttrValue> {
        beside(&self.stays, self.index, at).and_then(|i| self.names.get(i).cloned())
    }

    fn lifted(&self, at: usize) -> ReorderText {
        let (position, count) = place(&self.stays, self.index, at);
        let name = self.name.clone();
        match self.carrying() {
            0 => ReorderText::Lifted {
                name,
                position,
                count,
            },
            carried => ReorderText::LiftedCarrying {
                name,
                carried,
                position,
                count,
            },
        }
    }

    fn moving(&self, at: usize) -> ReorderText {
        let (position, count) = place(&self.stays, self.index, at);
        let name = self.name.clone();
        match self.fixed_beside(at) {
            Some(fixed) => ReorderText::MovingBeside {
                name,
                fixed,
                position,
                count,
            },
            None => ReorderText::Moving {
                name,
                position,
                count,
            },
        }
    }

    fn dropped(&self, at: usize) -> ReorderText {
        let (position, count) = place(&self.stays, self.index, at);
        let name = self.name.clone();
        match (self.carrying(), self.fixed_beside(at)) {
            (0, Some(fixed)) => ReorderText::DroppedBeside {
                name,
                fixed,
                position,
                count,
            },
            (0, None) => ReorderText::Dropped {
                name,
                position,
                count,
            },
            (carried, _) => ReorderText::DroppedCarrying {
                name,
                carried,
                position,
                count,
            },
        }
    }

    /// Whether the lifted row may be let go on a page: a picked row
    /// carrying others only with `on_drop_page_picked`.
    fn drops_on_page(&self) -> bool {
        if self.carrying() > 0 {
            self.on_drop_page_picked.is_some()
        } else {
            self.on_drop_page.is_some()
        }
    }

    /// Lets the lifted row (and the rows it carries) go on page `value`.
    fn drop_on_page(&self, value: AttrValue) {
        self.set_down();
        // The rows left slide together once the app takes these away.
        self.land((0..self.count).collect(), false);
        let carried = self.carrying();
        if carried > 0 {
            if let Some(on) = &self.on_drop_page_picked {
                let rows = carried_rows(&self.carried)
                    .filter(|&i| i < self.count)
                    .collect();
                on.emit((rows, value.clone()));
            }
        } else if let Some(on) = &self.on_drop_page {
            on.emit((self.index, value.clone()));
        }
        self.announce(ReorderText::DroppedOnPage {
            name: self.name.clone(),
            carried,
            page: value,
        });
        self.redraw.force_update();
    }

    /// Offers the app the move past the end that `key` asks for, the row
    /// aiming at `to`; whether it took it.
    fn goes_past_end(&self, key: &str, to: usize, lifted: bool) -> bool {
        if self.disabled || self.fixed {
            return false;
        }
        let Some(down) = past_end(&self.carried, self.index, key, to, self.count, lifted) else {
            return false;
        };
        let before = self.live.borrow().keys.clone();
        let carried = self.carrying();
        let taken = if carried > 0 {
            self.on_past_end_picked.as_ref().is_some_and(|on| {
                let rows = carried_rows(&self.carried)
                    .filter(|&i| i < self.count)
                    .collect();
                on.emit((rows, down))
            })
        } else {
            self.on_past_end
                .as_ref()
                .is_some_and(|on| on.emit((self.index, down)))
        };
        if !taken {
            return false;
        }
        self.set_down();
        // Held at the end until the app answers, which no key or press
        // moves anything before.
        self.land_at(to);
        {
            let mut live = self.live.borrow_mut();
            live.focus = None;
            live.follow = Some(Follow {
                key: self.key.clone(),
                before,
                left: false,
                until: Date::now() + FOLLOW,
            });
        }
        self.announce(ReorderText::DroppedPastEnd {
            name: self.name.clone(),
            carried,
            down,
        });
        self.redraw.force_update();
        true
    }

    fn cancelled(&self) -> ReorderText {
        let (position, count) = place(&self.stays, self.index, self.index);
        ReorderText::Cancelled {
            name: self.name.clone(),
            position,
            count,
        }
    }

    /// Ends the lift, its row over the others until it lies still.
    fn set_down(&self) {
        let mut live = self.live.borrow_mut();
        live.lift = None;
        live.landing = None;
        live.timer = None;
        live.due = false;
        live.follow = None;
        live.down = Some(self.key.clone());
    }

    /// Awaits the app's `order`, the rows `held` in it meanwhile.
    fn land(&self, order: Vec<usize>, held: bool) {
        let mut live = self.live.borrow_mut();
        live.landing = Some(Landing {
            order,
            held,
            names: live.names.clone(),
            props: live.props,
        });
    }

    /// Awaits the order a drop at `to` asks for, the rows held in it.
    fn land_at(&self, to: usize) {
        let order = slide::landed(self.count, &self.carried, self.index, to);
        self.land(order, true);
    }

    /// Ends a lift at `to`: the one place the order changes.
    fn drop_at(&self, to: usize) {
        let (before, pointer) = {
            let live = self.live.borrow();
            (live.keys.clone(), live.lift.is_some_and(|l| l.pointer))
        };
        let moved = |to| Moved {
            key: self.key.clone(),
            before,
            to,
            pointer,
        };
        self.set_down();
        if self.picked() {
            let at = carried_landing(&self.carried, self.index, to);
            if carried_moves(&self.carried, at) {
                let rows = carried_rows(&self.carried)
                    .filter(|&i| i < self.count)
                    .collect();
                self.land_at(to);
                self.on_move_picked.emit((rows, at));
                self.live.borrow_mut().focus = Some(moved(at));
            }
        } else if to != self.index {
            self.land_at(to);
            self.on_move.emit((self.index, to));
            self.live.borrow_mut().focus = Some(moved(to));
        }
        self.announce(self.dropped(to));
        self.redraw.force_update();
    }

    fn cancel(&self) {
        let drag = self.live.borrow_mut().drag.take();
        if let Some(mut drag) = drag {
            mark_over(&mut drag, None);
        }
        self.set_down();
        self.announce(self.cancelled());
        self.redraw.force_update();
    }

    fn pointer_down(self) -> Callback<PointerEvent> {
        Callback::from(move |e: PointerEvent| {
            if e.button() != 0 || self.live.borrow().lift.is_some() || self.live.borrow().waits() {
                return;
            }
            // The handle the press is on: yew delegates events, so the
            // current target is the root, and capturing the pointer there
            // would keep every later move from the handle's listeners.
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
        })
    }

    /// A press on the row off its handle and controls (`body_drag`), by a
    /// mouse or pen.
    fn body_down(self) -> Callback<PointerEvent> {
        Callback::from(move |e: PointerEvent| {
            if !self.body
                || self.disabled
                || self.fixed
                || e.button() != 0
                || e.pointer_type() == "touch"
                || self.live.borrow().lift.is_some()
                || self.live.borrow().waits()
            {
                return;
            }
            let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                return;
            };
            let handle_class = format!(".{}", class::DRAG_HANDLE);
            if target.closest(&handle_class).ok().flatten().is_some() {
                return;
            }
            let Some(row) = self
                .list
                .cast::<Element>()
                .and_then(|l| l.children().item(self.index as u32))
            else {
                return;
            };
            // Yew bubbles a press in a portal (a menu the row opened) through
            // the row, whose element does not hold it.
            if !row.contains(Some(&target)) {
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
            // A row without a handle is held by itself.
            let handle = row.query_selector(&handle_class).ok().flatten();
            let by_row = handle.is_none();
            let Ok(handle) = handle.unwrap_or(row).dyn_into::<HtmlElement>() else {
                return;
            };
            self.begin(&e, &handle, by_row, true);
        })
    }

    /// `then` for a pointer event the row itself hears while it is held
    /// by itself, not by its handle.
    fn row_only(self, then: Callback<PointerEvent>) -> Callback<PointerEvent> {
        Callback::from(move |e: PointerEvent| {
            // The window hears a body press until it takes the pointer.
            let hears = {
                let live = self.live.borrow();
                live.escaped.is_some()
                    || live
                        .drag
                        .as_ref()
                        .is_some_and(|d| d.by_row && d.deferred.is_none())
            };
            if hears {
                then.emit(e);
            }
        })
    }

    /// Has a press on this row go on with what was just rendered.
    fn renew_press(&self) {
        let mut live = self.live.borrow_mut();
        if let Some(drag) = live.drag.as_mut().filter(|d| d.from == self.index)
            && let Some(press) = &mut drag.deferred
        {
            press.grip = self.clone();
        }
    }

    /// The press `handle` takes the pointer of, once it moves.
    fn press(&self, handle: &HtmlElement) -> Press<Self> {
        let live = Rc::downgrade(&self.live);
        Press::new(handle.clone(), self.clone(), move |e| {
            let Some(live) = live.upgrade() else {
                return;
            };
            let ctx = {
                let mut live = live.borrow_mut();
                // The row is gone, and its press with it.
                live.drag
                    .take_if(|d| d.deferred.is_some() && !d.row.is_connected());
                let press = live.drag.as_ref().and_then(|d| d.deferred.as_ref());
                press.map(|p| p.grip.clone())
            };
            let Some(ctx) = ctx else {
                return;
            };
            match e.type_().as_str() {
                "pointermove" => ctx.pointer_move().emit(e.clone()),
                "pointerup" => ctx.pointer_up().emit(e.clone()),
                _ => ctx.pointer_cancel().emit(e.clone()),
            }
        })
    }

    fn begin(&self, e: &PointerEvent, handle: &HtmlElement, by_row: bool, defer: bool) {
        let Some(list) = self.list.cast::<Element>() else {
            return;
        };
        let Some(row) = list.children().item(self.index as u32) else {
            return;
        };
        let scroller = self.auto.then(|| scroller_of(&list)).flatten();
        let (ox, oy) = scrolled(scroller.as_ref());
        let Some(layout) = Layout::measure(&list, self.index, (ox, oy), self.grid, &self.carried)
        else {
            return;
        };
        let Some(home) = layout.cells.get(self.index).copied().flatten() else {
            return;
        };
        e.prevent_default();
        let _ = handle.focus();
        if !defer {
            let _ = handle.set_pointer_capture(e.pointer_id());
        }
        let ticker = scroller.is_some().then(|| {
            let ctx = self.clone();
            Ticker::start(30, move || ctx.tick())
        });
        let drag = Drag {
            id: e.pointer_id(),
            deferred: defer.then(|| self.press(handle)),
            from: self.index,
            by_row,
            over: None,
            start: (f64::from(e.client_x()) + ox, f64::from(e.client_y()) + oy),
            home: (home.left, home.top),
            active: false,
            row,
            held: handle.clone(),
            at: (f64::from(e.client_x()), f64::from(e.client_y())),
            scroller,
            _ticker: ticker.flatten(),
        };
        let mut live = self.live.borrow_mut();
        live.escaped = None;
        live.drag = Some(drag);
        live.layout = Some(layout);
    }

    /// Scrolls what holds the list while the dragged row's pointer is near
    /// its edge; `false` once the drag is over.
    fn tick(&self) -> bool {
        let (scroller, at, active) = {
            let live = self.live.borrow();
            let Some(drag) = live.drag.as_ref().filter(|d| d.row.is_connected()) else {
                return false;
            };
            let Some(scroller) = drag.scroller.clone() else {
                return false;
            };
            (scroller, drag.at, drag.active)
        };
        if !active {
            return true;
        }
        let (top, bottom) = shown(&scroller);
        let by = edge_step(at.1, top, bottom);
        if by != 0.0 {
            let before = scroller.scroll_top();
            scroller.set_scroll_top(before.saturating_add(by.round() as i32));
            if scroller.scroll_top() != before {
                self.drag_to(at);
            }
        }
        true
    }

    fn pointer_move(self) -> Callback<PointerEvent> {
        Callback::from(move |e: PointerEvent| {
            let (ours, stale) = self
                .live
                .borrow()
                .drag
                .as_ref()
                .filter(|d| d.id == e.pointer_id())
                .map_or((false, false), |d| {
                    (true, stale_press(d.active, e.buttons()))
                });
            if stale {
                // A body press let go unheard (outside the window) before it
                // became a drag.
                self.live.borrow_mut().drag = None;
            } else if ours {
                self.drag_to((f64::from(e.client_x()), f64::from(e.client_y())));
            }
        })
    }

    /// The dragged row follows the pointer at client `at` (or what scrolled
    /// under it).
    fn drag_to(&self, at: (f64, f64)) {
        let mut live_ref = self.live.borrow_mut();
        let live = &mut *live_ref;
        let (Some(drag), Some(layout)) = (live.drag.as_mut(), live.layout.as_ref()) else {
            return;
        };
        drag.at = at;
        let moved = drag.moved(self.grid);
        if !drag.active && moved.0.hypot(moved.1) < SLOP {
            return;
        }
        let by = drag.by(layout, self.grid);
        if let Some(row) = drag.row.dyn_ref::<HtmlElement>() {
            slide::put(row, by, false);
        }
        let over = self.drops_on_page().then(|| drop_page_at(at)).flatten();
        let away = over.is_some() || self.off_list(at.0);
        let to = if away {
            drag.from
        } else {
            slide::nearest(&layout.spots, drag.from, by)
        };
        mark_over(drag, over);
        let from = drag.from;
        let started = !drag.active;
        if let Some(press) = drag.deferred.take() {
            press.capture(drag.id);
        }
        drag.active = true;
        if !started && live.lift.is_some_and(|l| (l.to, l.away) == (to, away)) {
            return;
        }
        live.landing = None;
        live.follow = None;
        live.down = None;
        live.lift = Some(Lift {
            from,
            to,
            pointer: true,
            away,
        });
        drop(live_ref);
        if started {
            self.announce(self.lifted(from));
        }
        self.redraw.force_update();
    }

    /// Whether a pointer at client `x` is well to the side of the list.
    fn off_list(&self, x: f64) -> bool {
        self.list.cast::<Element>().is_some_and(|list| {
            let rect = list.get_bounding_client_rect();
            x < rect.left() - AWAY || x > rect.right() + AWAY
        })
    }

    fn pointer_up(self) -> Callback<PointerEvent> {
        Callback::from(move |e: PointerEvent| {
            let (escaped, drag) = {
                let mut live = self.live.borrow_mut();
                let ours = e.pointer_id();
                (
                    live.escaped.take_if(|id| *id == ours).is_some(),
                    live.drag.take_if(|d| d.id == ours),
                )
            };
            if escaped {
                swallow_click();
            }
            let Some(mut drag) = drag else {
                return;
            };
            mark_over(&mut drag, None);
            if drag.active {
                swallow_click();
            }
            let page = (drag.active && self.drops_on_page())
                .then(|| drop_page_at((f64::from(e.client_x()), f64::from(e.client_y()))))
                .flatten()
                .and_then(|page| page.get_attribute(DROP_PAGE));
            if let Some(value) = page {
                self.drop_on_page(value.into());
                return;
            }
            let lift = self.live.borrow().lift;
            match lift {
                Some(lift) if drag.active && lift.pointer && lift.away => self.cancel(),
                Some(lift) if drag.active && lift.pointer => self.drop_at(lift.to),
                _ => {}
            }
        })
    }

    fn pointer_cancel(self) -> Callback<PointerEvent> {
        Callback::from(move |e: PointerEvent| {
            let ours = {
                let mut live = self.live.borrow_mut();
                live.escaped.take_if(|id| *id == e.pointer_id());
                // A press that was no drag yet has nothing to give up.
                live.drag.take_if(|d| d.id == e.pointer_id() && !d.active);
                live.drag.as_ref().is_some_and(|d| d.id == e.pointer_id())
            };
            if ours {
                self.cancel();
            }
        })
    }

    fn key_down(self) -> Callback<KeyboardEvent> {
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            // A key held down lifts or drops once.
            if e.repeat() && matches!(key.as_str(), " " | "Enter") {
                e.prevent_default();
                return;
            }
            let lift = self.live.borrow().lift;
            match lift {
                Some(lift) if lift.pointer => {
                    if key == "Escape" {
                        e.prevent_default();
                        {
                            let mut live = self.live.borrow_mut();
                            live.escaped = live.drag.as_ref().map(|d| d.id);
                        }
                        self.cancel();
                    }
                }
                Some(lift) => {
                    if key == " " || key == "Enter" {
                        e.prevent_default();
                        self.drop_at(lift.to);
                    } else if key == "Escape" {
                        e.prevent_default();
                        self.cancel();
                        if let Some(list) = self.list.cast::<Element>()
                            && let Some(row) = list.children().item(self.index as u32)
                            && let Some(cell) = slide::cell(&row, scrolled(None))
                        {
                            reveal(&list, cell, (0.0, 0.0));
                        }
                    } else if let Some(to) =
                        carried_target(&self.carried, self.index, &key, lift.to, self.count)
                    {
                        e.prevent_default();
                        if self.goes_past_end(&key, lift.to, true) {
                            return;
                        }
                        self.live.borrow_mut().lift = Some(Lift { to, ..lift });
                        self.announce(self.moving(to));
                        self.redraw.force_update();
                    }
                }
                // The last drop's order is still to come.
                None if self.live.borrow().waits() => {
                    if matches!(key.as_str(), " " | "Enter" | "ArrowUp" | "ArrowDown") {
                        e.prevent_default();
                    }
                }
                None if key == " " || key == "Enter" => {
                    e.prevent_default();
                    {
                        let mut live = self.live.borrow_mut();
                        live.landing = None;
                        live.follow = None;
                        live.down = None;
                        live.lift = Some(Lift {
                            from: self.index,
                            to: self.index,
                            pointer: false,
                            away: false,
                        });
                    }
                    self.announce(self.lifted(self.index));
                    self.redraw.force_update();
                }
                None if (e.alt_key() || self.quick) && (key == "ArrowUp" || key == "ArrowDown") => {
                    e.prevent_default();
                    let ignored = self
                        .live
                        .borrow()
                        .follow
                        .as_ref()
                        .is_some_and(|f| f.ignores(&self.key, e.repeat(), Date::now()));
                    if ignored || self.goes_past_end(&key, self.index, false) {
                        return;
                    }
                    if let Some(to) =
                        carried_target(&self.carried, self.index, &key, self.index, self.count)
                    {
                        self.drop_at(to);
                    }
                }
                None => {}
            }
        })
    }

    fn blur(self) -> Callback<FocusEvent> {
        Callback::from(move |_: FocusEvent| {
            let lift = self.live.borrow().lift;
            if lift.is_some_and(|l| !l.pointer && l.from == self.index) {
                self.cancel();
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn lifted_and_the_marks_are_modifiers() {
        assert_eq!(names(reorder_row(1, None)), [class::REORDER_ROW]);
        assert_eq!(
            names(reorder_row(1, Some((1, 1)))),
            [class::REORDER_ROW, class::LIFTED]
        );
        assert_eq!(
            names(reorder_row(0, Some((2, 0)))),
            [class::REORDER_ROW, class::DROP_BEFORE]
        );
        assert_eq!(
            names(reorder_row(3, Some((1, 3)))),
            [class::REORDER_ROW, class::DROP_AFTER]
        );
        assert_eq!(names(reorder_row(2, Some((1, 3)))), [class::REORDER_ROW]);
        assert_eq!(names(drag_handle(false)), [class::DRAG_HANDLE]);
        assert_eq!(
            names(drag_handle(true)),
            [class::DRAG_HANDLE, class::LIFTED]
        );
    }

    #[test]
    fn rows_keyed_by_their_places_are_seen_to_move() {
        let texts = |t: &[&'static str]| t.iter().map(|t| AttrValue::from(*t)).collect::<Vec<_>>();
        assert!(numbered(&texts(&["0", "1", "2"])));
        assert!(numbered(&texts(&["Step 1", "Step 2"])));
        assert!(!numbered(&texts(&["1", "0"])));
        assert!(!numbered(&texts(&["a0", "b1"])));
        assert!(!numbered(&[]));

        let (before, after) = (texts(&["a", "b"]), texts(&["b", "a"]));
        let (ids, places) = (texts(&["x", "y"]), texts(&["0", "1"]));
        assert!(reordered_in_place(&[1, 0], &before, &after, &ids, true));
        // Not moved yet, or not rendered by the app since.
        assert!(!reordered_in_place(&[1, 0], &before, &before, &ids, true));
        assert!(!reordered_in_place(
            &[1, 0],
            &before,
            &before,
            &places,
            true
        ));
        // Names that say nothing.
        for names in [texts(&["a", "a"]), texts(&["Step 1", "Step 2"])] {
            assert!(reordered_in_place(&[1, 0], &names, &names, &places, true));
            assert!(!reordered_in_place(&[1, 0], &names, &names, &places, false));
            assert!(!reordered_in_place(&[1, 0], &names, &names, &ids, true));
        }
    }

    #[test]
    fn a_drop_lands_at_an_index_without_the_row() {
        let middles = [10.0, 30.0, 50.0, 70.0];
        assert_eq!(slot_at(&middles, 5.0), 0);
        assert_eq!(slot_at(&middles, 55.0), 3);
        assert_eq!(slot_at(&middles, 90.0), 4);

        for (from, to, order) in [
            (0, 3, ["b", "c", "d", "a"]),
            (3, 0, ["d", "a", "b", "c"]),
            (1, 2, ["a", "c", "b", "d"]),
            (2, 2, ["a", "b", "c", "d"]),
        ] {
            let mut list = vec!["a", "b", "c", "d"];
            move_item(&mut list, from, to);
            assert_eq!(list, order, "{from} to {to}");
        }
    }

    #[test]
    fn a_drag_kept_within_the_list_reaches_either_end() {
        // Rows 32 high, 48 apart.
        let middles = [16.0, 64.0, 112.0];
        let at = |from: usize, dy: f64| {
            let middle = middles[from] + dy;
            drag_target(&middles, from, middle - 16.0, middle + 16.0)
        };
        assert_eq!(at(0, 0.0), 0);
        assert_eq!(at(0, 31.0), 0);
        assert_eq!(at(0, 33.0), 1);
        // Clamped to the last row's place.
        assert_eq!(at(0, 96.0), 2);
        assert_eq!(at(2, -96.0), 0);
        assert_eq!(at(2, -31.0), 2);
        assert_eq!(at(1, 0.0), 1);
        assert_eq!(at(1, -48.0), 0);
        // A tall row (100 high) under a short one (20 high), clamped to the
        // first row's top, still passes it.
        let middles = [10.0, 74.0];
        assert_eq!(drag_target(&middles, 1, 0.0, 100.0), 0);
        assert_eq!(drag_target(&middles, 0, 104.0, 124.0), 1);
        assert_eq!(drag_target(&middles, 5, 0.0, 1.0), 5);
        // A row without a box is never passed.
        let middles = [16.0, 64.0, f64::NAN];
        assert_eq!(drag_target(&middles, 0, 200.0, 232.0), 1);
    }

    #[test]
    fn picked_rows_move_together() {
        for (rows, to, order) in [
            (&[1, 3][..], 0, ["b", "d", "a", "c", "e"]),
            (&[1, 3][..], 3, ["a", "c", "e", "b", "d"]),
            (&[0, 4][..], 1, ["b", "a", "e", "c", "d"]),
            (&[2, 3][..], 9, ["a", "b", "e", "c", "d"]),
        ] {
            let mut list = vec!["a", "b", "c", "d", "e"];
            move_items(&mut list, rows, to);
            assert_eq!(list, order, "{rows:?} to {to}");
        }
    }

    #[test]
    fn carried_rows_land_among_the_rows_left() {
        // Rows 1 and 3 picked, 3 lifted.
        let carried = [false, true, false, true, false];
        // Aimed before row 0, between 1 and 2, and at the end.
        assert_eq!(carried_landing(&carried, 3, 0), 0);
        assert_eq!(carried_landing(&carried, 3, 2), 1);
        assert_eq!(carried_landing(&carried, 3, 4), 3);
        // Where row 3 lies: they gather under row 2.
        assert_eq!(carried_landing(&carried, 3, 3), 2);
        assert!(carried_moves(&carried, 2));
        // Lying together at 1, landing there moves nothing.
        let together = [false, true, true, false];
        assert!(!carried_moves(&together, 1));
        assert!(carried_moves(&together, 0));
        assert!(carried_moves(&together, 2));
    }

    #[test]
    fn keys_step_carried_rows_past_the_gaps_that_move_nothing() {
        // Rows 2 and 3 picked, 3 focused: up passes 2, which goes with it,
        // and lands over row 1.
        let carried = [false, false, true, true, false];
        assert_eq!(carried_target(&carried, 3, "ArrowUp", 3, 5), Some(1));
        assert_eq!(carried_landing(&carried, 3, 1), 1);
        assert_eq!(carried_target(&carried, 3, "ArrowDown", 3, 5), Some(4));
        // From the top, up stays.
        assert_eq!(carried_target(&carried, 3, "ArrowUp", 0, 5), Some(0));
        // Alone, a row steps one place.
        assert_eq!(carried_target(&[false; 5], 3, "ArrowUp", 3, 5), Some(2));
    }

    #[test]
    fn an_arrow_that_changes_nothing_goes_past_the_end() {
        let alone = [false; 4];
        for lifted in [false, true] {
            let past = |key, at| past_end(&alone, at, key, at, 4, lifted);
            assert_eq!(past("ArrowUp", 0), Some(false));
            assert_eq!(past("ArrowDown", 3), Some(true));
            assert_eq!(past("ArrowDown", 0), None);
            assert_eq!(past("ArrowUp", 3), None);
            assert_eq!(past("Home", 0), None);
            assert_eq!(past("End", 3), None);
            assert_eq!(past_end(&[false], 0, "ArrowUp", 0, 1, lifted), Some(false));
            assert_eq!(past_end(&[false], 0, "ArrowDown", 0, 1, lifted), Some(true));
        }
        // Lifted elsewhere, by where it aims.
        assert_eq!(past_end(&alone, 1, "ArrowDown", 3, 4, true), Some(true));
        assert_eq!(past_end(&alone, 3, "ArrowDown", 2, 4, true), None);
    }

    #[test]
    fn picked_rows_are_gathered_at_the_end_before_they_go_past_it() {
        let apart = [false, true, false, true];
        let together = [false, false, true, true];
        for from in [1, 3] {
            assert_eq!(past_end(&apart, from, "ArrowDown", from, 4, false), None);
        }
        for from in [2, 3] {
            let past = |key| past_end(&together, from, key, from, 4, false);
            assert_eq!(past("ArrowDown"), Some(true));
            assert_eq!(past("ArrowUp"), None);
        }
        let top = [true, true, false, false];
        assert_eq!(past_end(&top, 1, "ArrowUp", 1, 4, false), Some(false));
        // Lifted they are shown gathered already.
        assert_eq!(past_end(&apart, 3, "ArrowDown", 3, 4, true), Some(true));
        assert_eq!(past_end(&apart, 1, "ArrowDown", 1, 4, true), None);
        // A row not picked moves alone.
        assert_eq!(past_end(&top, 3, "ArrowDown", 3, 4, false), Some(true));
    }

    #[test]
    fn the_focus_follows_a_row_past_the_end_to_where_it_is_shown_next() {
        let keys = |t: &[&'static str]| t.iter().map(|t| AttrValue::from(*t)).collect::<Vec<_>>();
        // "c" goes down from a page of "a", "b" and "c": where it arrives
        // after each render.
        let arrivals = |renders: &[&[&'static str]]| {
            let mut follow = Follow {
                key: "c".into(),
                before: keys(&["a", "b", "c"]),
                left: false,
                until: 10.0,
            };
            renders
                .iter()
                .map(|render| {
                    let render = keys(render);
                    follow.note(&render);
                    follow.arrived(&render)
                })
                .collect::<Vec<_>>()
        };
        let (old, new) = (&["a", "b", "c"][..], &["c", "e", "f"][..]);
        // The page first, the order first, and both at once.
        assert_eq!(
            arrivals(&[old, &["d", "e", "f"], new]),
            [None, None, Some(0)]
        );
        assert_eq!(
            arrivals(&[old, &["a", "b", "d"], new]),
            [None, None, Some(0)]
        );
        assert_eq!(arrivals(&[old, new]), [None, Some(0)]);
        // The app went back on it.
        assert_eq!(arrivals(&[&["d", "e", "f"], old]), [None, Some(2)]);
    }

    #[test]
    fn a_held_key_moves_a_row_past_the_end_once() {
        let mut follow = Follow {
            key: "c".into(),
            before: vec!["c".into()],
            left: false,
            until: 10.0,
        };
        let key = AttrValue::from("c");
        assert!(follow.ignores(&key, true, 9.0));
        assert!(!follow.ignores(&key, false, 9.0));
        assert!(!follow.ignores(&"a".into(), true, 9.0));
        assert!(!follow.ignores(&key, true, 10.0));
        follow.note(&["d".into()]);
        assert!(!follow.ignores(&key, true, 9.0));
    }

    #[test]
    fn the_edges_scroll_faster_the_nearer_the_pointer() {
        assert_eq!(edge_step(300.0, 100.0, 500.0), 0.0);
        assert_eq!(edge_step(140.0, 100.0, 500.0), 0.0);
        assert_eq!(edge_step(100.0, 100.0, 500.0), -STEP);
        assert_eq!(edge_step(-20.0, 100.0, 500.0), -STEP);
        assert_eq!(edge_step(120.0, 100.0, 500.0), -STEP / 2.0);
        assert_eq!(edge_step(500.0, 100.0, 500.0), STEP);
        assert_eq!(edge_step(480.0, 100.0, 500.0), STEP / 2.0);
    }

    #[test]
    fn a_press_let_go_unheard_is_dropped_on_the_next_move() {
        assert!(stale_press(false, 0));
        assert!(!stale_press(false, 1));
        // A drag holds the pointer, so it always hears the release.
        assert!(!stale_press(true, 0));
    }

    #[test]
    fn positions_count_only_the_rows_that_move() {
        let stays = [false, false, true, false];
        assert_eq!(place(&stays, 0, 0), (1, 3));
        assert_eq!(place(&stays, 1, 1), (2, 3));
        // Either side of the fixed row: last but one, or after it.
        assert_eq!(place(&stays, 0, 1), (2, 3));
        assert_eq!(place(&stays, 0, 2), (2, 3));
        assert_eq!(place(&stays, 0, 3), (3, 3));
        assert_eq!(place(&stays, 3, 0), (1, 3));
        assert_eq!(place(&[false; 4], 2, 3), (4, 4));
    }

    #[test]
    fn keys_aim_within_the_list() {
        assert_eq!(key_target("ArrowUp", 0, 4), Some(0));
        assert_eq!(key_target("ArrowDown", 2, 4), Some(3));
        assert_eq!(key_target("ArrowDown", 3, 4), Some(3));
        assert_eq!(key_target("Home", 2, 4), Some(0));
        assert_eq!(key_target("End", 0, 4), Some(3));
        assert_eq!(key_target("a", 0, 4), None);
        assert_eq!(key_target("End", 0, 0), None);
    }

    #[test]
    fn the_announcements_name_the_row_and_its_place() {
        let name = AttrValue::from("Alpha");
        assert_eq!(
            reorder_text(&ReorderText::Handle { name: name.clone() }),
            "Move Alpha"
        );
        assert_eq!(
            reorder_text(&ReorderText::Lifted {
                name: name.clone(),
                position: 1,
                count: 4
            }),
            "Alpha lifted, position 1 of 4"
        );
        assert_eq!(
            reorder_text(&ReorderText::Dropped {
                name,
                position: 3,
                count: 4
            }),
            "Moved Alpha to 3 of 4"
        );
    }

    #[test]
    fn the_announcements_name_the_fixed_row_the_carried_rows_and_the_page() {
        let name = AttrValue::from("Alpha");
        assert_eq!(
            reorder_text(&ReorderText::MovingBeside {
                name: name.clone(),
                fixed: "Done".into(),
                position: 2,
                count: 4
            }),
            "Alpha, position 2 of 4, next to Done"
        );
        assert_eq!(
            reorder_text(&ReorderText::LiftedCarrying {
                name: name.clone(),
                carried: 2,
                position: 1,
                count: 4
            }),
            "Alpha and 2 more lifted, position 1 of 4"
        );
        assert_eq!(
            reorder_text(&ReorderText::DroppedOnPage {
                name: name.clone(),
                carried: 0,
                page: "3".into()
            }),
            "Moved Alpha to page 3"
        );
        assert_eq!(
            reorder_text(&ReorderText::DroppedOnPage {
                name: name.clone(),
                carried: 1,
                page: "3".into()
            }),
            "Moved Alpha and 1 more to page 3"
        );
        for (carried, down, text) in [
            (0, true, "Moved Alpha to the next page"),
            (0, false, "Moved Alpha to the previous page"),
            (2, true, "Moved Alpha and 2 more to the next page"),
            (2, false, "Moved Alpha and 2 more to the previous page"),
        ] {
            let name = name.clone();
            let said = ReorderText::DroppedPastEnd {
                name,
                carried,
                down,
            };
            assert_eq!(reorder_text(&said), text);
        }
        let phrases = None::<Translator>;
        let text = ReorderText::DroppedBeside {
            name,
            fixed: "Done".into(),
            position: 3,
            count: 4,
        };
        assert_eq!(
            phrase_in(&phrases, &text, "Later"),
            "Moved Alpha to Later, 3 of 4, next to Done"
        );
    }

    #[test]
    fn a_row_lands_next_to_the_fixed_row_before_it_else_after() {
        // Rows 0 and 3 fixed; row 2 lifted.
        let stays = [true, false, false, true];
        assert_eq!(beside(&stays, 2, 0), Some(0));
        assert_eq!(beside(&stays, 2, 1), Some(0));
        assert_eq!(beside(&stays, 2, 2), Some(3));
        assert_eq!(beside(&stays, 2, 3), Some(3));
        assert_eq!(beside(&[false, false, false], 0, 1), None);
        // From another list: every row stays where it is.
        assert_eq!(beside(&[false, true], usize::MAX, 2), Some(1));
    }

    #[cfg(feature = "l10n")]
    #[derive(Properties, PartialEq)]
    struct Said {
        translator: Option<Translator>,
    }

    #[cfg(feature = "l10n")]
    #[function_component]
    fn Say(_: &Said) -> Html {
        let say = use_reorder_text();
        html! { <p>{ say.emit(ReorderText::Cancelled { name: "Alfa".into(), position: 2, count: 5 }) }</p> }
    }

    #[cfg(feature = "l10n")]
    #[function_component]
    fn Provided(props: &Said) -> Html {
        match &props.translator {
            Some(translator) => html! {
                <ContextProvider<Translator> context={translator.clone()}><Say translator={None} /></ContextProvider<Translator>>
            },
            None => html! { <Say translator={None} /> },
        }
    }

    #[cfg(feature = "l10n")]
    fn said(translator: Option<Translator>) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Provided>::with_props(Said { translator })
                .hydratable(false)
                .render(),
        )
    }

    #[cfg(feature = "l10n")]
    #[test]
    fn the_fallback_hook_reads_the_provided_language_else_english() {
        use crate::l10n::testing::{SV_SE, translator};

        let text = said(Some(translator(SV_SE)));
        assert!(text.contains("Alfa tillbaka på plats 2 av 5"), "{text}");
        let text = said(None);
        assert!(
            text.contains(&reorder_text(&ReorderText::Cancelled {
                name: "Alfa".into(),
                position: 2,
                count: 5
            })),
            "{text}"
        );
    }

    #[cfg(feature = "l10n")]
    #[test]
    fn the_announcements_are_in_the_provided_language() {
        use crate::l10n::testing::{SV_SE, translator};

        let text = ReorderText::Cancelled {
            name: "Alfa".into(),
            position: 2,
            count: 5,
        };
        assert_eq!(
            phrase(&Some(translator(SV_SE)), &text),
            "Alfa tillbaka på plats 2 av 5"
        );
    }
}
