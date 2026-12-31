//! ReorderTree and ReorderList: rows moved within and between nested lists
//! (`style/_reorder.scss`).

use std::rc::Rc;

use yew::prelude::*;

use crate::ids::next_id;
use crate::l10n::use_translator;
use crate::reorder::{ReorderItem, in_language, tells, with_data};
use crate::reorder_text::ReorderText;
use crate::testid::with_testid;
use crate::tree_drag::{Host, Live, ReorderSpot, ReorderTreeMove, Tree, TreeGrip, settle};
use crate::{DragHandle, class};

pub(crate) use crate::tree_drag::Grid;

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
    let host = Rc::new(Host {
        root: {
            let root = root.clone();
            Box::new(move || root.cast())
        },
        redraw: Box::new(move || redraw.force_update()),
        say: match props.text.clone() {
            Some(text) => Box::new(move |t, _| text.emit(t)),
            None => Box::new(move |t, list| in_language(&phrases, &t, list)),
        },
        on_move: tells(&props.on_move),
        on_aim: tells(&props.on_aim),
        accepts: props.accepts.as_ref().map(tells),
    });
    let early = live.borrow_mut().render(&host);
    let tree = Tree {
        live: live.clone(),
        host: host.clone(),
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
                <span id={(*hint).clone()} class={class::VISUALLY_HIDDEN}>{ (host.say)(ReorderText::Hint, None) }</span>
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
    if tree.live.borrow_mut().render(&tree.host) {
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
                (
                    on(&grip, TreeGrip::body_down),
                    on(&grip, |g, e| if g.by_row() { g.pointer_move(e) }),
                    on(&grip, |g, e| if g.by_row() { g.pointer_up(e) }),
                    on(&grip, |g, e| if g.by_row() { g.pointer_cancel(e) }),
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
    let label: AttrValue = (tree.host.say)(
        ReorderText::Handle {
            name: grip.name.clone(),
        },
        None,
    )
    .into();
    html! {
        <DragHandle label={label.clone()} title={tree.titles.then(|| label.clone())} tip={tree.tips.then_some(label)}
            lifted={grip.lifted} disabled={tree.disabled || grip.disabled}
            describedby={tree.hint.clone()} class={props.class.clone()} testid={props.testid.clone()}
            onpointerdown={on(&grip, TreeGrip::pointer_down)} onpointermove={on(&grip, TreeGrip::pointer_move)}
            onpointerup={on(&grip, TreeGrip::pointer_up)} onpointercancel={on(&grip, TreeGrip::pointer_cancel)}
            onkeydown={on(&grip, TreeGrip::key_down)} onblur={on(&grip, |g, _: &FocusEvent| g.blur())} />
    }
}

fn on<E: 'static>(grip: &TreeGrip, then: fn(&TreeGrip, &E)) -> Callback<E> {
    let grip = grip.clone();
    Callback::from(move |e: E| then(&grip, &e))
}

/// [`settle`] once this render's elements are in place, before a paint.
fn settle_early(tree: &Tree) {
    let tree = tree.clone();
    yew::platform::spawn_local(async move { settle(&tree) });
}
