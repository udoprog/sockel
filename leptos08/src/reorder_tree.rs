//! ReorderTree and ReorderList: rows moved within and between nested lists
//! (`style/_reorder.scss`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::ev::{FocusEvent, KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::ids::next_id;
use crate::local::{Local, after_render};
use crate::props::{get, live, own, text};
use crate::reorder::{Items, ReorderItem, Row, Words, each, items_of, publish, spoken, tells};
use crate::reorder_text::ReorderText;
use crate::testid::ATTR;
use crate::tree_drag::{Aim, Host, Live, ReorderSpot, ReorderTreeMove, Tree, TreeGrip, settle};
use crate::{DragHandle, ElementRef, class};

/// The engine of one tree, in a browser.
struct Engine {
    live: Rc<RefCell<Live>>,
    host: Rc<Host>,
}

/// The lift, as the lists show it.
#[derive(Clone, PartialEq)]
struct Lifted {
    key: String,
    from: String,
    aim: Aim,
    marks: bool,
}

/// What a tree is made with.
pub(crate) struct Options {
    pub(crate) on_move: Callback<ReorderTreeMove>,
    pub(crate) on_aim: Option<Callback<Option<ReorderTreeMove>>>,
    pub(crate) accepts: Option<Callback<ReorderTreeMove, bool>>,
    pub(crate) text: Option<Callback<ReorderText, String>>,
    pub(crate) disabled: Signal<bool>,
    pub(crate) titles: Signal<bool>,
    pub(crate) tips: Signal<bool>,
    pub(crate) side_by_side: Signal<bool>,
    pub(crate) body_drag: Signal<bool>,
    /// Where the lists stand when they are groups within lanes: each one's
    /// lane and group.
    pub(crate) grid: Option<Signal<Vec<(String, usize, usize)>>>,
}

/// What a tree's lists and handles share.
#[derive(Clone, Copy)]
pub(crate) struct Trunk {
    engine: Local<Rc<Engine>>,
    root: ElementRef,
    asked: RwSignal<usize>,
    /// The engine's, as last shown.
    lift: RwSignal<Option<Lifted>>,
    down: RwSignal<Option<String>>,
    status: RwSignal<String>,
    words: Words,
    hint: StoredValue<String>,
    disabled: Signal<bool>,
    titles: Signal<bool>,
    tips: Signal<bool>,
    side_by_side: Signal<bool>,
    body_drag: Signal<bool>,
    grid: Option<Signal<Vec<(String, usize, usize)>>>,
}

impl Trunk {
    pub(crate) fn new(options: Options) -> Self {
        let root = ElementRef::new();
        let words = Words::of(options.text);
        let asked = RwSignal::new(0_usize);
        let (on_move, on_aim, accepts) = (options.on_move, options.on_aim, options.accepts);
        let engine = Local::new(|| {
            let host = Host {
                root: Box::new(move || root.get_untracked()?.dyn_into().ok()),
                redraw: Box::new(move || {
                    asked.try_update(|n| *n = n.wrapping_add(1));
                }),
                say: Box::new(move |t, list| untrack(|| words.say(t, list))),
                on_move: tells(on_move),
                on_aim: on_aim.map_or_else(|| Box::new(|_| {}) as _, tells),
                accepts: accepts.map(tells),
            };
            Rc::new(Engine {
                live: Rc::default(),
                host: Rc::new(host),
            })
        });
        let trunk = Self {
            engine,
            root,
            asked,
            lift: RwSignal::new(None),
            down: RwSignal::new(None),
            status: RwSignal::new(String::new()),
            words,
            hint: StoredValue::new(next_id("reorder-hint")),
            disabled: options.disabled,
            titles: options.titles,
            tips: options.tips,
            side_by_side: options.side_by_side,
            body_drag: options.body_drag,
            grid: options.grid,
        };
        Effect::new(move |_| {
            asked.track();
            // The focus of a row moved waits for its handle to be enabled.
            get(trunk.disabled);
            trunk.show();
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
        trunk
    }

    /// Notes where the rows are seen, before the tree's elements change.
    pub(crate) fn before(self) {
        if let Some(engine) = self.engine.get() {
            engine.live.borrow_mut().render(&engine.host);
        }
    }

    /// Whether a row is lifted.
    #[cfg(feature = "lanes")]
    pub(crate) fn lifting(self) -> bool {
        self.lift.try_get().flatten().is_some()
    }

    fn redraw(self) {
        self.asked.try_update(|n| *n = n.wrapping_add(1));
    }

    /// Shows what the engine did, then has it slide the rows.
    fn show(self) {
        let Some(engine) = self.engine.get() else {
            return;
        };
        self.before();
        let (lift, down, status) = {
            let live = engine.live.borrow();
            let lift = live.lift.as_ref().map(|l| Lifted {
                key: l.key.clone(),
                from: l.from.list.clone(),
                aim: l.aim.clone(),
                marks: l.marks,
            });
            (lift, live.down.clone(), live.status.clone())
        };
        publish(self.lift, lift);
        publish(self.down, down);
        publish(self.status, status);
        after_render(move || {
            if let Some(tree) = self.tree() {
                settle(&tree);
            }
        });
    }

    fn tree(self) -> Option<Tree> {
        let engine = self.engine.get()?;
        let on = |signal: Signal<bool>| signal.try_get_untracked().unwrap_or_default();
        Some(Tree {
            live: engine.live.clone(),
            host: engine.host.clone(),
            hint: String::new(),
            disabled: on(self.disabled),
            titles: on(self.titles),
            tips: on(self.tips),
            side_by_side: on(self.side_by_side),
            grid: self
                .grid
                .map(|grid| Rc::new(grid.try_get_untracked().unwrap_or_default())),
            body_drag: on(self.body_drag),
        })
    }

    /// The tree around `children`, which find it by context.
    pub(crate) fn around(
        self,
        class: impl Fn() -> String + Send + Sync + 'static,
        testid: MaybeProp<String>,
        children: impl FnOnce() -> AnyView + Send + 'static,
    ) -> impl IntoView {
        view! {
            <div node_ref=self.root class={class} {..custom_attribute(ATTR, text(testid))}>
                <Provider value=self>{children()}</Provider>
                {spoken(self.words, self.hint, self.status)}
            </div>
        }
    }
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
#[component]
pub fn ReorderTree(
    /// A row moved: from where to where.
    #[prop(into)]
    on_move: Callback<ReorderTreeMove>,
    /// Where a lifted row aims, by pointer or keyboard, as `on_move` would
    /// report it, each time that changes: at its own place too (`to` is
    /// `from`), and `None` once it is set down.
    #[prop(into, optional)]
    on_aim: Option<Callback<Option<ReorderTreeMove>>>,
    /// Whether a row may go to a place; every place when not given. A row
    /// never goes into a list inside itself.
    #[prop(into, optional)]
    accepts: Option<Callback<ReorderTreeMove, bool>>,
    /// The texts, overriding the catalog's.
    #[prop(into, optional)]
    text: Option<Callback<ReorderText, String>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Each handle's name is its tooltip too.
    #[prop(into, optional)]
    titles: Signal<bool>,
    /// Each handle's name is its `data-tip` tooltip too, the attribute an
    /// app's own tooltips read.
    #[prop(into, optional)]
    tips: Signal<bool>,
    /// The outermost lists sit side by side (lanes, columns): Left and
    /// Right move a lifted row to the list beside, at the same position or
    /// its end, and Up, Down, Home and End stay within its list.
    #[prop(into, optional)]
    side_by_side: Signal<bool>,
    /// A mouse or pen also drags a row from anywhere on it off its
    /// controls (as [`Reorder`](crate::Reorder)'s `body_drag`), a finger
    /// only by the handle; a row without a handle is dragged by itself.
    #[prop(into, optional)]
    body_drag: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The app's markup, holding the [`ReorderList`]s at any depth.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let trunk = Trunk::new(Options {
        on_move,
        on_aim,
        accepts,
        text,
        disabled,
        titles,
        tips,
        side_by_side,
        body_drag,
        grid: None,
    });
    trunk.around(
        move || classes!(class::REORDER, own(class)),
        testid,
        move || children.map(|children| children()).into_any(),
    )
}

/// One list of a [`ReorderTree`], at any depth inside it, laid out by
/// `class`. An empty list aimed at wears `DROP_INSIDE`.
#[component]
pub fn ReorderList(
    /// The list's name in the tree's moves, unique within it.
    #[prop(into)]
    id: String,
    /// What the list is called (its `aria-label`): the announcements that
    /// place a row in it say it ("Moved Alpha to Done, 2 of 5"), unless the
    /// tree's `text` is given.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// The rows sit side by side: a drag aims across, and a drop from
    /// another list is marked at a row's side.
    #[prop(into, optional)]
    across: Signal<bool>,
    /// Each row takes focus on a tap (`tabindex="-1"`), so what shows on
    /// focus within it shows on a touch screen too.
    #[prop(into, optional)]
    focusable: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The rows, each with a [`ReorderTreeHandle`] in its content, as in
    /// [`Reorder`](crate::Reorder): a `fixed` row has no handle and stays,
    /// a `lifted_only` one shows only while a row is lifted, a `disabled`
    /// one cannot be lifted; `picked` is `Reorder`'s alone.
    #[prop(into)]
    items: Signal<Vec<ReorderItem>>,
) -> impl IntoView {
    let key = |(key, _): &(String, Option<ViewFn>)| key.clone();
    let Some(trunk) = use_context::<Trunk>() else {
        let items = items_of(move || get(items), |_| {});
        let row = move |(key, content): (String, Option<ViewFn>)| {
            let key = key.into();
            plain(&Row { items, key }, content)
        };
        return view! {
            <div class=move || own(class).unwrap_or_default()>
                <For each=move || each(items) key={key} children={row} />
            </div>
        }
        .into_any();
    };
    let id: Arc<str> = id.into();
    let items = {
        let id = id.clone();
        items_of(
            move || get(items),
            move |items| {
                trunk.before();
                if let Some(engine) = trunk.engine.get() {
                    let names = items.iter().map(|item| item.name.clone()).collect();
                    let mut live = engine.live.borrow_mut();
                    live.names.retain(|(list, _)| **list != *id);
                    live.names.push((id.to_string(), names));
                }
            },
        )
    };
    on_cleanup({
        let id = id.clone();
        move || {
            trunk.before();
            if let Some(engine) = trunk.engine.get() {
                let mut live = engine.live.borrow_mut();
                live.names.retain(|(list, _)| **list != *id);
            }
            trunk.redraw();
        }
    });
    let list = List {
        trunk,
        id: id.clone(),
        items,
        across,
        focusable,
    };
    {
        let list = list.clone();
        Effect::new(move |_| {
            for (key, _) in each(items) {
                if let Some(grip) = list.branch(key).grip() {
                    grip.renew_press();
                }
            }
            trunk.redraw();
        });
    }
    let classes = {
        let list = list.clone();
        move || {
            let len = items.try_get().unwrap_or_default().len();
            let inside = len == 0 && list.aim(len) == Some(0);
            classes!(own(class), inside.then_some(class::DROP_INSIDE))
        }
    };
    let across = move || get(across).then_some("");
    view! {
        <div class={classes} data-reorder-list=id.to_string() data-reorder-across={across}
            data-reorder-list-name=text(name) aria-label=text(name)
            {..custom_attribute(ATTR, text(testid))}>
            <For each=move || each(items) key={key}
                children=move |(key, content)| list.branch(key).view(content) />
        </div>
    }
    .into_any()
}

/// A row in no tree.
fn plain(row: &Row, content: Option<ViewFn>) -> impl IntoView + use<> {
    let (class, role) = (row.read(|i| i.class.clone()), row.read(|i| i.role.clone()));
    let current = row.is(|i| i.current);
    let view = view! {
        <div class=move || class().unwrap_or_default() role=move || role().flatten()
            aria-current=move || current().then_some("true")
            on:click=row.hears(|i| i.on_click) on:dblclick=row.hears(|i| i.on_dblclick)
            on:contextmenu=row.hears(|i| i.on_contextmenu)
            on:mouseenter=row.hears(|i| i.on_mouseenter)
            on:mouseleave=row.hears(|i| i.on_mouseleave)>
            {content.map(live)}
        </div>
    };
    let data = row.data();
    view.add_any_attr(data)
}

/// What the rows of a [`ReorderList`] share.
#[derive(Clone)]
struct List {
    trunk: Trunk,
    id: Arc<str>,
    items: Items,
    across: Signal<bool>,
    focusable: Signal<bool>,
}

impl List {
    /// The place marked among the list's `len` rows for a row from another.
    fn aim(&self, len: usize) -> Option<usize> {
        let lift = self.trunk.lift.try_get().flatten()?;
        let here = *lift.aim.list == *self.id && *lift.from != *self.id;
        (here && (lift.marks || len == 0)).then_some(lift.aim.slot)
    }

    fn branch(&self, key: String) -> Branch {
        Branch {
            list: self.clone(),
            row: Row {
                items: self.items,
                key: key.into(),
            },
        }
    }
}

/// A row as its [`ReorderList`] renders it: also the context a
/// [`ReorderTreeHandle`] in it reads.
#[derive(Clone)]
struct Branch {
    list: List,
    row: Row,
}

impl Branch {
    /// What the row's events act on, made as they come.
    fn grip(&self) -> Option<TreeGrip> {
        let tree = self.list.trunk.tree()?;
        let items = self.row.items.try_get_untracked()?;
        let index = self.row.find(&items)?;
        let item = items.get(index)?;
        let lifted = {
            let live = tree.live.borrow();
            live.lift.as_ref().is_some_and(|l| l.key == item.id)
        };
        Some(TreeGrip {
            tree,
            spot: ReorderSpot::new(self.list.id.to_string(), index),
            key: item.id.clone(),
            name: item.name.clone(),
            lifted,
            fixed: item.fixed,
            disabled: item.disabled,
        })
    }

    fn on<E: 'static>(
        &self,
        then: fn(&TreeGrip, &E),
    ) -> impl Fn(E) + Clone + Send + Sync + 'static + use<E> {
        let branch = self.clone();
        move |e| {
            if let Some(grip) = branch.grip() {
                then(&grip, &e);
            }
        }
    }

    /// As [`on`](Self::on), for the row itself, which a pointer drags by its
    /// body.
    fn body(
        &self,
        then: fn(&TreeGrip, &PointerEvent),
    ) -> impl Fn(PointerEvent) + Clone + Send + Sync + 'static + use<> {
        let body_drag = self.list.trunk.body_drag;
        let on = self.on(then);
        move |e| {
            if body_drag.try_get_untracked().unwrap_or_default() {
                on(e);
            }
        }
    }

    fn classes(&self) -> String {
        let trunk = self.list.trunk;
        let items = self.row.items.try_get().unwrap_or_default();
        let len = items.len();
        let index = self.row.find(&items);
        let item = index.and_then(|at| items.get(at));
        let still = get(trunk.disabled) || item.is_none_or(|i| i.fixed || i.disabled);
        let lifted = trunk.lift.try_get().flatten();
        let lifted = lifted.is_some_and(|l| *l.key == *self.row.key);
        let down = trunk.down.try_get().flatten();
        let down = down.is_some_and(|down| *down == *self.row.key);
        let aim = self.list.aim(len);
        let before = aim.is_some() && aim == index;
        let after = aim == Some(len) && index.and_then(|at| at.checked_add(1)) == Some(len);
        classes!(
            class::REORDER_ROW,
            item.map(|item| item.class.clone()),
            get(self.list.across).then_some(class::REORDER_TILED),
            (get(trunk.body_drag) && !still).then_some(class::REORDER_GRAB),
            lifted.then_some(class::LIFTED),
            down.then_some(class::LANDING),
            before.then_some(class::DROP_BEFORE),
            (after && !before).then_some(class::DROP_AFTER)
        )
    }

    fn view(self, content: Option<ViewFn>) -> impl IntoView {
        let row = &self.row;
        let lift = self.list.trunk.lift;
        let focusable = self.list.focusable;
        let current = row.is(|i| i.current);
        let lifted_only = row.is(|i| i.lifted_only);
        let hidden = move || lifted_only() && lift.try_get().flatten().is_none();
        let fixed = row.read(|i| i.fixed.then(|| i.name.clone()));
        let classes = {
            let branch = self.clone();
            move || branch.classes()
        };
        let view = view! {
            <div class={classes} data-reorder-key=row.key.to_string()
                data-reorder-fixed=move || fixed().flatten() hidden={hidden}
                tabindex=move || get(focusable).then_some("-1")
                aria-current=move || current().then_some("true")
                on:click=row.hears(|i| i.on_click) on:dblclick=row.hears(|i| i.on_dblclick)
                on:contextmenu=row.hears(|i| i.on_contextmenu)
                on:pointerdown=self.body(TreeGrip::body_down)
                on:pointermove=self.body(|g, e| if g.by_row() { g.pointer_move(e) })
                on:pointerup=self.body(|g, e| if g.by_row() { g.pointer_up(e) })
                on:pointercancel=self.body(|g, e| if g.by_row() { g.pointer_cancel(e) })
                on:mouseenter=row.hears(|i| i.on_mouseenter)
                on:mouseleave=row.hears(|i| i.on_mouseleave)>
                <Provider value=self.clone()>{content.map(live)}</Provider>
            </div>
        };
        view.add_any_attr(row.data())
    }
}

/// The [`DragHandle`] of the [`ReorderItem`] of a [`ReorderList`] it is in;
/// nothing outside one.
#[component]
pub fn ReorderTreeHandle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let branch = use_context::<Branch>()?;
    let trunk = branch.list.trunk;
    let fixed = branch.row.is(|i| i.fixed);
    let shown = Memo::new(move |_| !fixed());
    let name = branch.row.read(|i| i.name.clone());
    let label = Memo::new(move |_| {
        let name = name().unwrap_or_default();
        trunk.words.say(ReorderText::Handle { name }, None)
    });
    let tip = move |on: Signal<bool>| {
        MaybeProp::derive(move || get(on).then(|| label.try_get()).flatten())
    };
    let off = branch.row.is(|i| i.disabled);
    let disabled = Signal::derive(move || off() || get(trunk.disabled));
    let key = branch.row.key.clone();
    let lifted = Signal::derive(move || {
        let lift = trunk.lift.try_get().flatten();
        lift.is_some_and(|l| *l.key == *key)
    });
    Some(move || {
        shown.try_get().unwrap_or_default().then(|| {
            view! {
                <DragHandle label lifted disabled title=tip(trunk.titles) tip=tip(trunk.tips)
                    describedby=trunk.hint.try_get_value().unwrap_or_default() class testid
                    on:pointerdown={branch.on::<PointerEvent>(TreeGrip::pointer_down)}
                    on:pointermove={branch.on::<PointerEvent>(TreeGrip::pointer_move)}
                    on:pointerup={branch.on::<PointerEvent>(TreeGrip::pointer_up)}
                    on:pointercancel={branch.on::<PointerEvent>(TreeGrip::pointer_cancel)}
                    on:keydown={branch.on::<KeyboardEvent>(TreeGrip::key_down)}
                    on:blur={branch.on(|g, _: &FocusEvent| g.blur())} />
            }
        })
    })
}
