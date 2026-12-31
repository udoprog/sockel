//! Reorder and DragHandle (`style/_reorder.scss`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use leptos::attr::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::ev::{self, FocusEvent, KeyboardEvent, MouseEvent, PointerEvent, on};
use leptos::prelude::*;

use crate::ids::next_id;
use crate::l10n::{Phrases, use_phrases};
use crate::local::{Local, after_render};
use crate::props::{get, is, live, own, text};
use crate::reorder_drag::{Ctx, Host, Lift, Live, Tells, carried_of, settle};
use crate::reorder_text::{ReorderText, phrase};
use crate::testid::ATTR;
use crate::{ElementRef, Glyph, Icon, RowListBox, RowListItem, RowListItemProps, class};

/// One row of a [`Reorder`]. Its slots are run once while the row is there, as
/// the children of a `<For>` are: read signals in them for what changes.
#[derive(Clone)]
#[non_exhaustive]
pub struct ReorderRow {
    /// Stable across moves, so the row keeps its element (and focus).
    pub key: String,
    /// The row's name, one line, cut; also what the announcements call it.
    pub name: String,
    pub detail: Option<ViewFn>,
    /// What ends the row.
    pub end: Option<ViewFn>,
}

impl ReorderRow {
    #[must_use]
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            detail: None,
            end: None,
        }
    }

    #[must_use]
    pub fn detail(mut self, detail: impl Into<ViewFn>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    #[must_use]
    pub fn end(mut self, end: impl Into<ViewFn>) -> Self {
        self.end = Some(end.into());
        self
    }
}

/// One row of a [`Reorder`]'s `items` or of a [`ReorderList`](crate::ReorderList):
/// the row's own element, holding whatever the app renders as its `content`,
/// a [`ReorderHandle`] (or a [`ReorderTreeHandle`](crate::ReorderTreeHandle))
/// somewhere in it.
#[derive(Clone)]
#[non_exhaustive]
pub struct ReorderItem {
    /// Stable across moves, so the row keeps its element (and focus).
    pub id: String,
    /// What the announcements and the handle's name call the row.
    pub name: String,
    /// The row stays where it is and has no handle, but the others land
    /// beside it: a heading or a marker among them.
    pub fixed: bool,
    /// Shown only while a row is lifted, as a place to drop it (a marker
    /// at the list's end); best last, so no row moves when it shows.
    pub lifted_only: bool,
    /// The row cannot be lifted (its handle is disabled and it is not
    /// carried), but it is counted and the others land beside it.
    pub disabled: bool,
    /// The list's current row (`aria-current`).
    pub current: bool,
    /// Picked with others: a picked row lifted carries every other picked
    /// row that is not `fixed` (`CARRIED`, dimmed, gathered with it), and
    /// `on_move_picked` reports their move. A [`Reorder`]'s alone.
    pub picked: bool,
    /// The row's `role` (`row` in a table).
    pub role: Option<String>,
    pub class: String,
    pub testid: Option<String>,
    /// More `data-*` attributes (`("data-shape", ..)`) the app's code reads.
    /// Their names stay those the row came with.
    pub data: Vec<(&'static str, String)>,
    /// Never the click a drag of it ends in.
    pub on_click: Option<Callback<MouseEvent>>,
    pub on_dblclick: Option<Callback<MouseEvent>>,
    pub on_contextmenu: Option<Callback<MouseEvent>>,
    pub on_mouseenter: Option<Callback<MouseEvent>>,
    pub on_mouseleave: Option<Callback<MouseEvent>>,
    /// What the row holds. It is run once while the row is there, as the
    /// children of a `<For>` are: read signals in it for what changes.
    pub content: Option<ViewFn>,
    /// A [`ReorderRow`]'s.
    detail: Option<ViewFn>,
}

impl ReorderItem {
    #[must_use]
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            fixed: false,
            lifted_only: false,
            disabled: false,
            current: false,
            picked: false,
            role: None,
            class: String::new(),
            testid: None,
            data: Vec::new(),
            on_click: None,
            on_dblclick: None,
            on_contextmenu: None,
            on_mouseenter: None,
            on_mouseleave: None,
            content: None,
            detail: None,
        }
    }

    #[must_use]
    pub fn fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    #[must_use]
    pub fn lifted_only(mut self, lifted_only: bool) -> Self {
        self.lifted_only = lifted_only;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    #[must_use]
    pub fn picked(mut self, picked: bool) -> Self {
        self.picked = picked;
        self
    }

    #[must_use]
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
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

    /// Adds a `data-*` attribute.
    #[must_use]
    pub fn data(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.data.push((name, value.into()));
        self
    }

    #[must_use]
    pub fn on_click<M>(mut self, on: impl IntoReactiveValue<Callback<MouseEvent>, M>) -> Self {
        self.on_click = Some(on.into_reactive_value());
        self
    }

    #[must_use]
    pub fn on_dblclick<M>(mut self, on: impl IntoReactiveValue<Callback<MouseEvent>, M>) -> Self {
        self.on_dblclick = Some(on.into_reactive_value());
        self
    }

    #[must_use]
    pub fn on_contextmenu<M>(
        mut self,
        on: impl IntoReactiveValue<Callback<MouseEvent>, M>,
    ) -> Self {
        self.on_contextmenu = Some(on.into_reactive_value());
        self
    }

    #[must_use]
    pub fn on_mouseenter<M>(mut self, on: impl IntoReactiveValue<Callback<MouseEvent>, M>) -> Self {
        self.on_mouseenter = Some(on.into_reactive_value());
        self
    }

    #[must_use]
    pub fn on_mouseleave<M>(mut self, on: impl IntoReactiveValue<Callback<MouseEvent>, M>) -> Self {
        self.on_mouseleave = Some(on.into_reactive_value());
        self
    }

    #[must_use]
    pub fn content(mut self, content: impl Into<ViewFn>) -> Self {
        self.content = Some(content.into());
        self
    }
}

impl From<ReorderRow> for ReorderItem {
    fn from(row: ReorderRow) -> Self {
        Self {
            detail: row.detail,
            content: row.end,
            ..Self::new(row.key, row.name)
        }
    }
}

/// A list's rows as last given.
pub(crate) type Items = Memo<Arc<Vec<ReorderItem>>>;

/// The rows `read` gives. `before` hears each change of them before any
/// element follows it.
pub(crate) fn items_of(
    read: impl Fn() -> Vec<ReorderItem> + Send + Sync + 'static,
    before: impl Fn(&[ReorderItem]) + Send + Sync + 'static,
) -> Items {
    let next = move |_: Option<&Arc<Vec<ReorderItem>>>| {
        let items = Arc::new(read());
        before(&items);
        items
    };
    // Rows may change in what cannot be compared.
    Memo::new_with_compare(next, |_, _| true)
}

/// The keys to render and what each row holds, for a `<For>`.
pub(crate) fn each(items: Items) -> Vec<(String, Option<ViewFn>)> {
    let items = items.try_get().unwrap_or_default();
    let own = |item: &ReorderItem| (item.id.clone(), item.content.clone());
    items.iter().map(own).collect()
}

/// One row among a list's, wherever it is now.
#[derive(Clone)]
pub(crate) struct Row {
    pub(crate) items: Items,
    pub(crate) key: Arc<str>,
}

impl Row {
    pub(crate) fn find(&self, items: &[ReorderItem]) -> Option<usize> {
        items.iter().position(|item| *item.id == *self.key)
    }

    /// Something of the row, followed.
    pub(crate) fn read<T>(
        &self,
        of: fn(&ReorderItem) -> T,
    ) -> impl Fn() -> Option<T> + Clone + Send + Sync + 'static + use<T>
    where
        T: 'static,
    {
        let row = self.clone();
        move || {
            let items = row.items.try_get()?;
            items.get(row.find(&items)?).map(of)
        }
    }

    pub(crate) fn is(
        &self,
        of: fn(&ReorderItem) -> bool,
    ) -> impl Fn() -> bool + Clone + Send + Sync + 'static + use<> {
        let read = self.read(of);
        move || read().unwrap_or_default()
    }

    /// Has one of the row's callbacks hear an event.
    pub(crate) fn hears(
        &self,
        by: fn(&ReorderItem) -> Option<Callback<MouseEvent>>,
    ) -> impl Fn(MouseEvent) + Clone + Send + Sync + 'static + use<> {
        let row = self.clone();
        move |e| {
            let items = row.items.try_get_untracked().unwrap_or_default();
            let item = row.find(&items).and_then(|at| items.get(at));
            if let Some(on) = item.and_then(by) {
                on.try_run(e);
            }
        }
    }

    /// The row's `data` attributes and its test id.
    pub(crate) fn data(&self) -> Vec<AnyAttribute> {
        let names: Vec<&'static str> = untrack(self.read(|item| {
            let names = item.data.iter().map(|(name, _)| *name);
            names.collect()
        }))
        .unwrap_or_default();
        let one = |name: &'static str| {
            let all = self.read(|item| item.data.clone());
            let value = move || {
                let mut all = all()?.into_iter();
                all.find_map(|(n, value)| (n == name).then_some(value))
            };
            custom_attribute(name, value).into_any_attr()
        };
        let mut out: Vec<AnyAttribute> = names.into_iter().map(one).collect();
        let testid = self.read(|item| item.testid.clone());
        out.push(custom_attribute(ATTR, move || testid().flatten()).into_any_attr());
        out
    }
}

/// What a list says: the app's words, else the catalog's.
#[derive(Clone, Copy)]
pub(crate) struct Words {
    text: Option<Callback<ReorderText, String>>,
    phrases: Phrases,
}

impl Words {
    pub(crate) fn of(text: Option<Callback<ReorderText, String>>) -> Self {
        let phrases = use_phrases();
        Self { text, phrases }
    }

    /// `text`, naming the `list` that places its row.
    pub(crate) fn say(self, text: ReorderText, list: Option<&str>) -> String {
        match self.text {
            Some(own) => own.try_run(text).unwrap_or_default(),
            None => phrase(&text, list, |id, args| self.phrases.say_with(id, args)),
        }
    }
}

/// The text of a [`ReorderText`] in the app's language, as [`Reorder`] says it
/// without a `text`. Call it in the component that builds the `text`
/// callback, and end that callback with it for the kinds it does not
/// override:
///
/// ```ignore
/// let fallback = use_reorder_text();
/// let text = move |t: ReorderText| match t {
///     ReorderText::Hint => "Press space to lift".to_string(),
///     _ => fallback.run(t),
/// };
/// ```
pub fn use_reorder_text() -> Callback<ReorderText, String> {
    let words = Words::of(None);
    Callback::new(move |t: ReorderText| words.say(t, None))
}

/// A row's classes in a list of the app's own that marks the drop with a
/// line, with `lift` the lifted row and where it aims: the lifted row is
/// `LIFTED`, the row it lands beside `DROP_BEFORE` or `DROP_AFTER`. A
/// [`Reorder`]'s rows slide instead and wear no mark.
pub fn reorder_row(index: usize, lift: Option<(usize, usize)>) -> String {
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
pub fn drag_handle(lifted: bool) -> String {
    classes!(class::DRAG_HANDLE, lifted.then_some(class::LIFTED))
}

/// The grip a row is dragged by: a small square button, its glyph from the
/// [`IconSet`](crate::IconSet). It takes no touch scrolling, so a drag
/// starts at once on a phone. Events, such as `on:pointerdown`, reach it as
/// `on:`.
#[component]
pub fn DragHandle(
    /// The handle's accessible name ("Move Alpha").
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] describedby: MaybeProp<String>,
    /// A tooltip, for apps whose buttons all carry one.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// The app's own tooltip (`data-tip`), for apps that style it in place
    /// of the native `title`.
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <button type="button" class=move || classes!(drag_handle(get(lifted)), own(class))
            aria-label=move || get(label) aria-describedby=text(describedby)
            title=text(title) data-tip=text(tip) disabled={is(disabled)}
            {..custom_attribute(ATTR, text(testid))}>
            <Icon glyph=Glyph::Grip />
        </button>
    }
}

/// The [`DragHandle`] of the [`ReorderItem`] it is in, wired to its
/// [`Reorder`]; nothing outside one.
#[component]
pub fn ReorderHandle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    use_context::<Grip>().map(|grip| grip.handle(class, testid))
}

/// The engine of one list, in a browser.
struct Engine {
    live: Rc<RefCell<Live>>,
    host: Rc<Host>,
    /// How often the rows were given anew.
    given: Cell<usize>,
}

impl Engine {
    /// Notes the rows about to be shown, before their elements change.
    fn track(&self, items: &[ReorderItem]) {
        let keys: Vec<String> = items.iter().map(|item| item.id.clone()).collect();
        let mut live = self.live.borrow_mut();
        live.track(
            &self.host,
            &keys,
            &names(items),
            self.given.get(),
            items.iter().any(|item| item.lifted_only),
        );
        let count = items.len();
        if live.lift.is_some_and(|l| l.from >= count || l.to >= count) {
            live.lift = None;
        }
    }
}

fn names(items: &[ReorderItem]) -> Rc<[String]> {
    items.iter().map(|item| item.name.clone()).collect()
}

fn carried(items: &[ReorderItem]) -> Rc<[bool]> {
    carried_of(
        items
            .iter()
            .map(|item| item.picked && !item.fixed && !item.disabled),
    )
}

/// An app's callback, as a [`Host`] calls it.
pub(crate) fn tells<In: 'static, Out: Default + 'static>(app: Callback<In, Out>) -> Tells<In, Out> {
    Box::new(move |told| app.try_run(told).unwrap_or_default())
}

/// What a [`Reorder`]'s rows and handles share.
#[derive(Clone, Copy)]
struct List {
    engine: Local<Rc<Engine>>,
    items: Items,
    /// The engine's, as last shown.
    lift: RwSignal<Option<Lift>>,
    down: RwSignal<Option<String>>,
    status: RwSignal<String>,
    words: Words,
    hint: StoredValue<String>,
    disabled: Signal<bool>,
    quick: Signal<bool>,
    titles: Signal<bool>,
    tips: Signal<bool>,
    body: Signal<bool>,
    auto: Signal<bool>,
    grid: Signal<bool>,
}

impl List {
    /// What each row's events act on, made as they come.
    fn all(self, engine: &Engine, items: &[ReorderItem]) -> impl Fn(usize) -> Option<Ctx> {
        let (live, host) = (engine.live.clone(), engine.host.clone());
        let (names, carried) = (names(items), carried(items));
        let stays: Rc<[bool]> = items.iter().map(|item| item.fixed).collect();
        let own: Vec<_> = items
            .iter()
            .map(|item| (item.id.clone(), item.fixed, item.disabled))
            .collect();
        let on = |signal: Signal<bool>| signal.try_get_untracked().unwrap_or_default();
        let (disabled, quick) = (on(self.disabled), on(self.quick));
        let (body, auto, grid) = (on(self.body), on(self.auto), on(self.grid));
        move |index| {
            let (key, fixed, off) = own.get(index)?;
            Some(Ctx {
                live: live.clone(),
                host: host.clone(),
                index,
                count: own.len(),
                stays: stays.clone(),
                names: names.clone(),
                carried: carried.clone(),
                name: names.get(index).cloned().unwrap_or_default(),
                key: key.clone(),
                quick,
                body,
                auto,
                grid,
                disabled: disabled || *off,
                fixed: *fixed,
            })
        }
    }

    /// Shows what the engine did, then has it slide the rows.
    fn show(self, items: &[ReorderItem]) {
        let Some(engine) = self.engine.get() else {
            return;
        };
        engine.track(items);
        let ctx = self.all(&engine, items);
        for ctx in (0..items.len()).filter_map(ctx) {
            ctx.renew_press();
        }
        let (lift, down, status) = {
            let live = engine.live.borrow();
            (live.lift, live.down.clone(), live.status.clone())
        };
        publish(self.lift, lift);
        publish(self.down, down);
        publish(self.status, status);

        let keys: Vec<String> = items.iter().map(|item| item.id.clone()).collect();
        let carried = carried(items);
        let grid = self.grid.try_get_untracked().unwrap_or_default();
        after_render(move || {
            if self.engine.get().is_some() {
                settle(&engine.live, &engine.host, &keys, grid, &carried);
            }
        });
    }

    fn marks(self, items: &[ReorderItem], index: usize) -> String {
        let carried = carried(items);
        let picked = |i: usize| carried.get(i) == Some(&true);
        let lift = self.lift.try_get().flatten();
        let down = self.down.try_get().flatten();
        let carries = lift.is_some_and(|l| l.from != index && picked(l.from));
        let item = items.get(index);
        let still = item.is_none_or(|item| item.fixed || item.disabled);
        classes!(
            class::REORDER_ROW,
            lift.is_some_and(|l| l.from == index)
                .then_some(class::LIFTED),
            (down.is_some() && item.map(|item| &item.id) == down.as_ref())
                .then_some(class::LANDING),
            (carries && picked(index)).then_some(class::CARRIED),
            (get(self.body) && !still && !get(self.disabled)).then_some(class::REORDER_GRAB),
            get(self.grid).then_some(class::REORDER_TILED)
        )
    }
}

/// Sets `signal` if it is to change.
pub(crate) fn publish<T>(signal: RwSignal<T>, value: T)
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    if signal.try_get_untracked().is_some_and(|was| was != value) {
        signal.try_set(value);
    }
}

/// The hint and the status of a list, which only assistive technology reads.
pub(crate) fn spoken(
    words: Words,
    hint: StoredValue<String>,
    status: RwSignal<String>,
) -> impl IntoView {
    view! {
        <span id=hint.try_get_value() class=class::VISUALLY_HIDDEN>
            {move || words.say(ReorderText::Hint, None)}
        </span>
        <span class=class::VISUALLY_HIDDEN role="status" aria-live="assertive">
            {move || status.try_get().filter(|status| !status.is_empty())}
        </span>
    }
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
#[component]
pub fn Reorder(
    /// The rows, each a [`RowListItem`] with its handle at the start.
    #[prop(into, optional)]
    rows: Option<Signal<Vec<ReorderRow>>>,
    /// In place of `rows`: the rows are the app's own, each a
    /// [`ReorderItem`] with a [`ReorderHandle`] in it, laid out by `class`.
    #[prop(into, optional)]
    items: Option<Signal<Vec<ReorderItem>>>,
    /// A row moved from `from` to `to`, an index in the list without it:
    /// apply it with [`move_item`](crate::move_item).
    #[prop(into)]
    on_move: Callback<(usize, usize)>,
    /// Picked rows ([`ReorderItem::picked`]) moved together, one of several
    /// lifted: their indices in order and `to`, an index in the list without
    /// them; apply it with [`move_items`](crate::move_items). A row lifted
    /// alone is `on_move`'s.
    #[prop(into, optional)]
    on_move_picked: Option<Callback<(Vec<usize>, usize)>>,
    /// The texts, overriding the catalog's.
    #[prop(into, optional)]
    text: Option<Callback<ReorderText, String>>,
    #[prop(into, optional)] divided: Signal<bool>,
    #[prop(into, optional)] boxed: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// The arrows move a focused handle's row at once, as Alt and an arrow
    /// do; Space and Enter still lift it.
    #[prop(into, optional)]
    quick_keys: Signal<bool>,
    /// Each handle's name is its tooltip too.
    #[prop(into, optional)]
    titles: Signal<bool>,
    /// Each handle's name is its `data-tip` tooltip too, the attribute an
    /// app's own tooltips read.
    #[prop(into, optional)]
    tips: Signal<bool>,
    /// A mouse or pen drags a row from anywhere on it that is off its
    /// controls, not only by the handle; a finger still only by the handle.
    /// A control marked `data-reorder-surface` (the button that picks the
    /// row) drags it too, and is clicked when not dragged.
    #[prop(into, optional)]
    body_drag: Signal<bool>,
    /// A dragged row near the top or bottom edge of what scrolls the list
    /// (the nearest scrolling ancestor, else the page) scrolls it.
    #[prop(into, optional)]
    auto_scroll: Signal<bool>,
    /// The rows wrap in a strip or grid (`items`, laid out by `class`): a
    /// dragged row moves in both directions and lands in the nearest place,
    /// and the others slide across the lines.
    #[prop(into, optional)]
    grid: Signal<bool>,
    /// Where a lifted row aims, `(from, to)` as `on_move` would report it,
    /// each time that changes; `None` once it is set down.
    #[prop(into, optional)]
    on_aim: Option<Callback<Option<(usize, usize)>>>,
    /// A row dragged by the pointer may be let go on a place outside the
    /// list wearing `data-sort-page` (another page's number in a
    /// [`Pager`](crate::Pager) with `drop_page`): `(from, value)`, the row's
    /// index and that attribute's value, in place of `on_move`. While the
    /// pointer holds a row over one, the place wears `data-drop-over` and
    /// the other rows are back in their places.
    #[prop(into, optional)]
    on_drop_page: Option<Callback<(usize, String)>>,
    /// Picked rows lifted together and let go on such a place: their
    /// indices in order and the attribute's value. Without it, a picked row
    /// that carries others is not let go on a page.
    #[prop(into, optional)]
    on_drop_page_picked: Option<Callback<(Vec<usize>, String)>>,
    /// An arrow pressed on a row that is already at that end of the list:
    /// its index, and whether it goes on down. Return whether the app takes
    /// the move, to the next or previous page: it is then the drop, in place
    /// of `on_move`, and the row's handle is focused once the app shows it
    /// there. That needs this same `Reorder` to stay mounted across the
    /// pages, and keys that are the rows' own. `false` (no such page) leaves
    /// the row where it is.
    #[prop(into, optional)]
    on_past_end: Option<Callback<(usize, bool), bool>>,
    /// The same for picked rows that move together: their indices in order.
    /// Without it, a picked row that carries others stops at the end.
    #[prop(into, optional)]
    on_past_end_picked: Option<Callback<(Vec<usize>, bool), bool>>,
    /// The list element of `items` wears this `role` (`rowgroup` for a
    /// table's body, whose rows wear `role="row"`).
    #[prop(into, optional)]
    role: MaybeProp<String>,
    /// The list of `items` ends with this, after the rows: the tile that
    /// adds one in a strip, which is not a row and never moves.
    #[prop(into, optional)]
    tail: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let root = ElementRef::new();
    let words = Words::of(text);
    let asked = RwSignal::new(0_usize);
    let engine = Local::new(|| {
        let host = Host {
            list: Box::new(move || root.get_untracked()),
            redraw: Box::new(move || {
                asked.try_update(|n| *n = n.wrapping_add(1));
            }),
            say: Box::new(move |t| untrack(|| words.say(t, None))),
            on_aim: on_aim.map_or_else(|| Box::new(|_| {}) as _, tells),
            on_move: tells(on_move),
            on_move_picked: on_move_picked.map_or_else(|| Box::new(|_| {}) as _, tells),
            on_drop_page: on_drop_page.map(tells),
            on_drop_page_picked: on_drop_page_picked.map(tells),
            on_past_end: on_past_end.map(tells),
            on_past_end_picked: on_past_end_picked.map(tells),
        };
        Rc::new(Engine {
            live: Rc::default(),
            host: Rc::new(host),
            given: Cell::default(),
        })
    });
    let read = move || match (items, rows) {
        (Some(items), _) => get(items),
        (None, Some(rows)) => get(rows).into_iter().map(ReorderItem::from).collect(),
        (None, None) => Vec::new(),
    };
    let own_rows = items.is_some();
    let list = List {
        engine,
        items: items_of(read, move |items| {
            if let Some(engine) = engine.get() {
                engine.given.set(engine.given.get().wrapping_add(1));
                engine.track(items);
            }
        }),
        lift: RwSignal::new(None),
        down: RwSignal::new(None),
        status: RwSignal::new(String::new()),
        words,
        hint: StoredValue::new(next_id("reorder-hint")),
        disabled,
        quick: quick_keys,
        titles,
        tips,
        body: body_drag,
        auto: auto_scroll,
        grid,
    };
    Effect::new(move |_| {
        // The focus of a row moved waits for its handle to be enabled.
        get(disabled);
        let items = list.items.try_get().unwrap_or_default();
        asked.track();
        list.show(&items);
    });
    on_cleanup(move || {
        // Its timers and listeners go with it.
        if let Some(engine) = engine.take()
            && let Ok(mut live) = engine.live.try_borrow_mut()
        {
            let ended = std::mem::take(&mut *live);
            drop(live);
            drop(ended);
        }
    });

    let grip = move |key: String| Grip {
        list,
        row: Row {
            items: list.items,
            key: key.into(),
        },
    };
    let rows = move || each(list.items);
    let key = |(key, _): &(String, Option<ViewFn>)| key.clone();
    let status = spoken(words, list.hint, list.status);
    let testid = custom_attribute(ATTR, self::text(testid));
    let classes = move || classes!(class::REORDER, own(class));
    if own_rows {
        // The rows are the list's first children, the hint and the status
        // after them.
        view! {
            <div node_ref=root class={classes} role=self::text(role) {..testid}>
                <For each={rows} key={key} children=move |(key, content)| grip(key).item(content) />
                {tail.map(live)}
                {status}
            </div>
        }
        .into_any()
    } else {
        let boxes = move || {
            RowListBox::default()
                .divided(get(divided))
                .boxed(get(boxed))
                .classes()
        };
        view! {
            <div class={classes} {..testid}>
                <ul node_ref=root class={boxes}>
                    <For each={rows} key={key} children=move |(key, _)| grip(key).line() />
                </ul>
                {status}
            </div>
        }
        .into_any()
    }
}

/// A row as its [`Reorder`] renders it: also the context a [`ReorderHandle`]
/// in a [`ReorderItem`] reads.
#[derive(Clone)]
struct Grip {
    list: List,
    row: Row,
}

impl Grip {
    fn on<E: 'static>(
        &self,
        then: fn(&Ctx, &E),
    ) -> impl Fn(E) + Clone + Send + Sync + 'static + use<E> {
        let grip = self.clone();
        move |e| {
            let Some(engine) = grip.list.engine.get() else {
                return;
            };
            let items = grip.row.items.try_get_untracked().unwrap_or_default();
            let at = grip.row.find(&items);
            if let Some(ctx) = at.and_then(grip.list.all(&engine, &items)) {
                then(&ctx, &e);
            }
        }
    }

    fn classes(&self) -> impl Fn() -> String + Clone + Send + Sync + 'static + use<> {
        let grip = self.clone();
        move || {
            let items = grip.row.items.try_get().unwrap_or_default();
            let at = grip.row.find(&items).unwrap_or(usize::MAX);
            let own = items.get(at).map(|item| item.class.clone());
            classes!(grip.list.marks(&items, at), own)
        }
    }

    /// A row of the app's own.
    fn item(self, content: Option<ViewFn>) -> impl IntoView {
        let row = &self.row;
        let lift = self.list.lift;
        let (role, current) = (row.read(|i| i.role.clone()), row.is(|i| i.current));
        let lifted_only = row.is(|i| i.lifted_only);
        let hidden = move || lifted_only() && lift.try_get().flatten().is_none();
        // A row without a handle hears its own drag.
        let view = view! {
            <div class=self.classes() role=move || role().flatten() hidden={hidden}
                aria-current=move || current().then_some("true")
                on:pointerdown={self.on(Ctx::body_down)}
                on:pointermove={self.on(|c, e| c.by_row(e, Ctx::pointer_move))}
                on:pointerup={self.on(|c, e| c.by_row(e, Ctx::pointer_up))}
                on:pointercancel={self.on(|c, e| c.by_row(e, Ctx::pointer_cancel))}
                on:click=row.hears(|i| i.on_click) on:dblclick=row.hears(|i| i.on_dblclick)
                on:contextmenu=row.hears(|i| i.on_contextmenu)
                on:mouseenter=row.hears(|i| i.on_mouseenter)
                on:mouseleave=row.hears(|i| i.on_mouseleave)>
                <Provider value=self.clone()>{content.map(live)}</Provider>
            </div>
        };
        view.add_any_attr(row.data())
    }

    /// A row of a [`RowList`](crate::RowList).
    fn line(self) -> impl IntoView {
        let has = self.row.read(|i| (i.detail.is_some(), i.content.is_some()));
        let has = Memo::new(move |_| has());
        move || {
            // Tracking alone would not have the memo follow the rows.
            has.try_get();
            let slots = self.row.read(|i| (i.detail.clone(), i.content.clone()));
            let (detail, end) = untrack(slots).unwrap_or_default();
            let (name, grip) = (self.row.read(|i| i.name.clone()), self.clone());
            let start = move || {
                grip.clone()
                    .handle(MaybeProp::default(), MaybeProp::default())
            };
            let mut row = RowListItemProps::builder()
                .name(name)
                .start(start)
                .class(MaybeProp::derive({
                    let classes = self.classes();
                    move || Some(classes())
                }))
                .build();
            row.detail = detail;
            row.children = end.map(|end| Box::new(move || live(end).into_any()) as Children);
            let down = on(ev::pointerdown, self.on(Ctx::body_down));
            RowListItem(row).add_any_attr(down)
        }
    }

    fn handle(self, class: MaybeProp<String>, testid: MaybeProp<String>) -> impl IntoView {
        let list = self.list;
        let fixed = self.row.is(|i| i.fixed);
        let shown = Memo::new(move |_| !fixed());
        let name = self.row.read(|i| i.name.clone());
        let label = Memo::new(move |_| {
            let name = name().unwrap_or_default();
            list.words.say(ReorderText::Handle { name }, None)
        });
        let tip = move |on: Signal<bool>| {
            MaybeProp::derive(move || get(on).then(|| label.try_get()).flatten())
        };
        let off = self.row.is(|i| i.disabled);
        let row = self.row.clone();
        let lifted = Signal::derive(move || {
            let items = row.items.try_get().unwrap_or_default();
            let lift = list.lift.try_get().flatten();
            lift.is_some_and(|l| row.find(&items) == Some(l.from))
        });
        let disabled = Signal::derive(move || off() || get(list.disabled));
        move || {
            shown.try_get().unwrap_or_default().then(|| {
                view! {
                    <DragHandle label lifted disabled title=tip(list.titles) tip=tip(list.tips)
                        describedby=list.hint.try_get_value().unwrap_or_default() class testid
                        on:pointerdown={self.on::<PointerEvent>(Ctx::pointer_down)}
                        on:pointermove={self.on::<PointerEvent>(Ctx::pointer_move)}
                        on:pointerup={self.on::<PointerEvent>(Ctx::pointer_up)}
                        on:pointercancel={self.on::<PointerEvent>(Ctx::pointer_cancel)}
                        on:keydown={self.on::<KeyboardEvent>(Ctx::key_down)}
                        on:blur={self.on(|c, _: &FocusEvent| c.blur())} />
                }
            })
        }
    }
}
