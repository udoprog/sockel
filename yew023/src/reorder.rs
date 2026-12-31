//! Reorder and DragHandle (`style/_reorder.scss`).

use std::cell::RefCell;
use std::rc::Rc;

use yew::prelude::*;

use crate::ids::next_id;
use crate::l10n::{Say, Translator, use_translator};
use crate::reorder_drag::{Ctx, Host, Live, Tells, carried_of, settle};
use crate::reorder_text::{ReorderText, phrase};
use crate::testid::with_testid;
use crate::{Glyph, Icon, RowListBox, RowListItem, class};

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
    Callback::from(move |t: ReorderText| in_language(&phrases, &t, None))
}

/// `text` in the app's language, naming the `list` that places its row.
pub(crate) fn in_language(
    phrases: &Option<Translator>,
    text: &ReorderText,
    list: Option<&str>,
) -> String {
    phrase(text, list, |id, args| phrases.say_with(id, args))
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
    /// apply it with [`move_item`](crate::move_item).
    pub on_move: Callback<(usize, usize)>,
    /// Picked rows ([`ReorderItemProps::picked`]) moved together, one of
    /// several lifted: their indices in order and `to`, an index in the list
    /// without them; apply it with [`move_items`](crate::move_items). A row lifted alone is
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
    let picked = |item: &ReorderItemProps| item.picked && !item.fixed && !item.disabled;
    let carried = if items {
        carried_of(props.children.iter().map(|c| picked(&c.props)))
    } else {
        vec![false; count].into()
    };
    let host = Rc::new(Host {
        list: {
            let list = list.clone();
            Box::new(move || list.cast())
        },
        redraw: Box::new(move || redraw.force_update()),
        say: match props.text.clone() {
            Some(text) => Box::new(move |t| text.emit(t)),
            None => Box::new(move |t| in_language(&phrases, &t, None)),
        },
        on_aim: tells(&props.on_aim),
        on_move: tells(&props.on_move),
        on_move_picked: tells(&props.on_move_picked),
        on_drop_page: props.on_drop_page.as_ref().map(tells),
        on_drop_page_picked: props.on_drop_page_picked.as_ref().map(tells),
        on_past_end: props.on_past_end.as_ref().map(tells),
        on_past_end_picked: props.on_past_end_picked.as_ref().map(tells),
    });
    live.borrow_mut().track(
        &host,
        &keys,
        &names,
        std::ptr::from_ref(props).addr(),
        props.children.iter().any(|c| c.props.lifted_only),
    );

    {
        let (live, host) = (live.clone(), host.clone());
        let (keys, carried) = (keys.clone(), carried.clone());
        let grid = props.grid;
        let moving = live.borrow().moving();
        use_settle(moving, move || settle(&live, &host, &keys, grid, &carried));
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
            host: host.clone(),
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
            <span id={(*hint_id).clone()} class={class::VISUALLY_HIDDEN}>{ (host.say)(ReorderText::Hint) }</span>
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
                let onpointerdown = grip.on(Ctx::body_down);
                // A row without a handle hears its own drag.
                let onpointermove = grip.on(|c, e| c.by_row(e, Ctx::pointer_move));
                let onpointerup = grip.on(|c, e| c.by_row(e, Ctx::pointer_up));
                let onpointercancel = grip.on(|c, e| c.by_row(e, Ctx::pointer_cancel));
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
            let onpointerdown = grip.on(Ctx::body_down);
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
        // Each render of the list makes its rows' host anew.
        Rc::ptr_eq(&self.ctx.host, &other.ctx.host) && self.ctx.index == other.ctx.index
    }
}

/// An app's callback, as a [`Host`] calls it.
pub(crate) fn tells<In: 'static, Out: 'static>(app: &Callback<In, Out>) -> Tells<In, Out> {
    let app = app.clone();
    Box::new(move |told| app.emit(told))
}

impl Grip {
    fn on<E: 'static>(&self, then: fn(&Ctx, &E)) -> Callback<E> {
        let ctx = self.ctx.clone();
        Callback::from(move |e: E| then(&ctx, &e))
    }

    fn handle(&self, class: Classes, testid: Option<AttrValue>) -> Html {
        let ctx = &self.ctx;
        if ctx.fixed {
            return Html::default();
        }
        let label: AttrValue = (ctx.host.say)(ReorderText::Handle {
            name: ctx.name.clone(),
        })
        .into();
        html! {
            <DragHandle label={label.clone()} title={self.titles.then(|| label.clone())} tip={self.tips.then_some(label)}
                lifted={self.lifted} disabled={self.disabled}
                describedby={self.hint.clone()} {class} {testid}
                onpointerdown={self.on(Ctx::pointer_down)} onpointermove={self.on(Ctx::pointer_move)}
                onpointerup={self.on(Ctx::pointer_up)} onpointercancel={self.on(Ctx::pointer_cancel)}
                onkeydown={self.on(Ctx::key_down)} onblur={self.on(|c, _: &FocusEvent| c.blur())} />
        }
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
            text.contains(&crate::reorder_text(&ReorderText::Cancelled {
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
            in_language(&Some(translator(SV_SE)), &text, None),
            "Alfa tillbaka på plats 2 av 5"
        );
    }
}
