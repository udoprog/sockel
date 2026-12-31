use sockel_yew023::l10n::{Args, Message, Translator};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, KeyboardEvent, KeyboardEventInit};
use yew::prelude::*;

use sockel_yew023::{
    Button, ButtonSize, ButtonVariant, DragHandle, EmptyState, Gap, Pager, Reorder, ReorderHandle,
    ReorderItem, ReorderRow, ReorderText, Stack, Textarea, drag_handle, drag_target, move_item,
    move_items, reorder_row, use_reorder_text,
};

use super::leptos::reorder as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, each, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind, section_head};
use crate::framework::{Framework, Island, use_framework};

const NAMES: &[&str] = &[
    "Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel",
];

/// What `use_reorder_text` says, in the provided language: the text callback
/// overrides sockel's own words, so the page looks up the same messages.
fn say(
    translator: Option<&Translator>,
    fallback: &Callback<ReorderText, String>,
    text: &ReorderText,
) -> String {
    let (id, name, place) = match text {
        ReorderText::Handle { name } => ("sockel-reorder-handle", Some(name), None),
        ReorderText::Hint => ("sockel-reorder-hint", None, None),
        ReorderText::Lifted {
            name,
            position,
            count,
        } => (
            "sockel-reorder-lifted",
            Some(name),
            Some((*position, *count)),
        ),
        ReorderText::Moving {
            name,
            position,
            count,
        } => (
            "sockel-reorder-moving",
            Some(name),
            Some((*position, *count)),
        ),
        ReorderText::Dropped {
            name,
            position,
            count,
        } => (
            "sockel-reorder-dropped",
            Some(name),
            Some((*position, *count)),
        ),
        ReorderText::Cancelled {
            name,
            position,
            count,
        } => (
            "sockel-reorder-cancelled",
            Some(name),
            Some((*position, *count)),
        ),
        // Kinds this page does not translate: sockel's own words.
        _ => return fallback.emit(text.clone()),
    };
    let mut args = Args::new();
    if let Some(name) = name {
        args.set("name", name.as_str());
    }
    if let Some((position, count)) = place {
        args.set("position", position).set("count", count);
    }
    translator
        .and_then(|t| {
            t.translate(&Message::new(id).with_args(&args))
                .map(String::from)
        })
        .unwrap_or_else(|| fallback.emit(text.clone()))
}

/// The fixed heading's place in the order, among the names' indices.
pub const HEADING: usize = usize::MAX;

const COUNTS: &[(&str, usize)] = &[
    ("5", 5),
    ("0 (empty)", 0),
    ("1", 1),
    ("2", 2),
    ("8", 8),
    ("100", MOST),
];

const MOST: usize = 100;

/// A row's name, the first eight by `NAMES`.
pub fn name_of(i: usize) -> String {
    NAMES
        .get(i)
        .map_or_else(|| format!("Row {}", i + 1), |name| (*name).to_owned())
}

/// When the page takes a move: at once, after a while (a server's answer), or
/// never.
const TAKES: &[(&str, Option<u32>)] = &[
    ("At once", Some(0)),
    ("After 300 ms", Some(300)),
    ("After 4 s", Some(4000)),
    ("Never", None),
];

#[derive(Clone, PartialEq)]
pub struct Shown {
    /// The entries, `HEADING` among them.
    pub entries: Vec<usize>,
    pub as_items: bool,
    pub text: Text,
    pub detail: bool,
    pub end: bool,
    pub mixed: bool,
    pub divided: bool,
    pub boxed: bool,
    pub disabled: bool,
    pub quick_keys: bool,
    pub titles: bool,
    pub body_drag: bool,
    pub auto_scroll: bool,
    pub grid: bool,
    pub picked: bool,
    pub fixed: bool,
}

/// What a Leptos list tells its page.
pub enum Told {
    Move((usize, usize)),
    MovePicked((Vec<usize>, usize)),
    PastEnd((Vec<usize>, bool)),
    Said(String),
}

/// Keys pressed on the second row's handle in each frame: the probe cannot
/// drag, so it lifts and aims by keyboard.
const KEYS: &[&[&str]] = &[
    &[],
    &[" "],
    &[" ", "ArrowDown"],
    &[" ", "ArrowUp"],
    &[" ", "End"],
    &[" ", "Escape"],
];

const KEY_NAMES: &[(&str, usize)] = &[
    ("None", 0),
    ("Space", 1),
    ("Space, Down", 2),
    ("Space, Up", 3),
    ("Space, End", 4),
    ("Space, Escape", 5),
];

fn press(keys: &[&str]) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let lists = doc.get_elements_by_class_name(sockel_yew023::class::REORDER);
    for l in 0..lists.length() {
        let Some(handle) = lists.item(l).and_then(|list| {
            list.get_elements_by_class_name(sockel_yew023::class::DRAG_HANDLE)
                .item(1)
        }) else {
            continue;
        };
        for key in std::iter::once(&"Escape").chain(keys) {
            let init = KeyboardEventInit::new();
            init.set_key(key);
            init.set_bubbles(true);
            init.set_cancelable(true);
            if let Ok(event) = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init) {
                let _ = handle.unchecked_ref::<Element>().dispatch_event(&event);
            }
        }
    }
}

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

#[function_component]
pub fn ReorderPage() -> Html {
    let framework = use_framework();
    let count = use_state(|| 5usize);
    let text = use_state(|| Text::Short);
    let detail = use_state(|| true);
    let end = use_state(|| false);
    let divided = use_state(|| true);
    let boxed = use_state(|| true);
    let disabled = use_state(|| false);
    let children = use_state(|| false);
    let quick_keys = use_state(|| false);
    let titles = use_state(|| false);
    let body_drag = use_state(|| false);
    let auto_scroll = use_state(|| false);
    let grid = use_state(|| false);
    let picked = use_state(|| false);
    let fixed = use_state(|| false);
    let mixed = use_state(|| false);
    let takes = use_state(|| Some(0u32));
    let keys = use_state(|| 0usize);
    // The heading sits after the second name until moved round.
    let order = use_state(|| {
        let mut order = (0..MOST).collect::<Vec<_>>();
        order.insert(2, HEADING);
        order
    });
    // The entries shown, by index into the order: names within the count,
    // and the heading when `fixed`; moves are indices among these.
    let shown_at: Vec<usize> = order
        .iter()
        .enumerate()
        .filter(|(_, i)| if **i == HEADING { *fixed } else { **i < *count })
        .map(|(at, _)| at)
        .collect();
    let said = use_state(String::new);

    {
        let pressed = KEYS[*keys];
        use_effect_with(*keys, move |_| press(pressed));
    }

    let on_move = {
        let order = order.clone();
        let takes = takes.clone();
        let shown_at = shown_at.clone();
        Callback::from(move |(from, to): (usize, usize)| {
            let mut shown: Vec<usize> = shown_at.iter().map(|at| order[*at]).collect();
            move_item(&mut shown, from, to);
            take(*takes, &order, reshown(&order, &shown_at, shown));
        })
    };
    // Bravo and Delta picked: lifting either carries the other.
    let on_move_picked = {
        let order = order.clone();
        let takes = takes.clone();
        let shown_at = shown_at.clone();
        Callback::from(move |(rows, to): (Vec<usize>, usize)| {
            let mut shown: Vec<usize> = shown_at.iter().map(|at| order[*at]).collect();
            move_items(&mut shown, &rows, to);
            take(*takes, &order, reshown(&order, &shown_at, shown));
        })
    };
    let translator = use_context::<Translator>();
    let fallback = use_reorder_text();
    let text_cb = {
        let said = said.clone();
        Callback::from(move |t: ReorderText| {
            let words = say(translator.as_ref(), &fallback, &t);
            if !matches!(t, ReorderText::Handle { .. } | ReorderText::Hint) {
                said.set(words.clone());
            }
            words
        })
    };
    // A grid is the children mode's: the rows are tiles the page lays out,
    // as are rows picked together.
    // Fixed rows are too.
    let as_items = *children || *grid || *picked || *fixed;
    let picks = |name: &str| *picked && matches!(name, "Bravo" | "Delta");
    let rows: Vec<ReorderRow> = shown_at
        .iter()
        .map(|at| order[*at])
        .map(|i| {
            if i == HEADING {
                return ReorderRow::new("Later", "Later");
            }
            let name = name_of(i);
            let row = ReorderRow::new(name.clone(), text.of(&name));
            let row = if *mixed && i % 3 == 1 {
                row.detail(html! { <Textarea value="An open editor" on_input={Callback::noop()} rows={4} /> })
            } else if *detail {
                row.detail(html! { { format!("Step {}", i + 1) } })
            } else {
                row
            };
            if *end {
                row.end(html! {
                    <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}>{ "Edit" }</Button>
                })
            } else {
                row
            }
        })
        .collect();

    let controls = html! {
        <>
            <Select<usize> label="Rows" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Name" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Select<usize> label="Keys"
                options={KEY_NAMES}
                value={*keys} on_change={bind(&keys)} />
            <Toggle label="detail" value={*detail} on_change={bind(&detail)} />
            <Toggle label="end" value={*end} on_change={bind(&end)} />
            <Toggle label="divided" value={*divided} on_change={bind(&divided)} />
            <Toggle label="boxed" value={*boxed} on_change={bind(&boxed)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="children" value={*children} on_change={bind(&children)} />
            <Toggle label="quick_keys" value={*quick_keys} on_change={bind(&quick_keys)} />
            <Toggle label="titles" value={*titles} on_change={bind(&titles)} />
            <Toggle label="body_drag" value={*body_drag} on_change={bind(&body_drag)} />
            <Toggle label="auto_scroll" value={*auto_scroll} on_change={bind(&auto_scroll)} />
            <Toggle label="grid" value={*grid} on_change={bind(&grid)} />
            <Toggle label="picked" value={*picked} on_change={bind(&picked)} />
            <Toggle label="Mixed heights" value={*mixed} on_change={bind(&mixed)} />
            <Select<Option<u32>> label="Takes a move" options={TAKES} value={*takes} on_change={bind(&takes)} />
            <Toggle label="fixed" value={*fixed} on_change={bind(&fixed)} />
        </>
    };
    let grid_on = *grid;
    let items_class = if *grid {
        class::REORDER_TILES
    } else {
        class::REORDER_ITEMS
    };
    let reorder = El::new("Reorder")
        .expr_if(!as_items, "rows", "rows.clone()")
        .expr("on_move", "on_move.clone()")
        .expr_if(*picked, "on_move_picked", "on_move_picked.clone()")
        .flag("divided", *divided && !as_items)
        .flag("boxed", *boxed && !as_items)
        .flag("disabled", *disabled)
        .flag("quick_keys", *quick_keys)
        .flag("titles", *titles)
        .flag("body_drag", *body_drag)
        .flag("auto_scroll", *auto_scroll)
        .flag("grid", *grid);
    let reorder = if as_items {
        reorder
            .text("class", items_class)
            .line_if(
                *fixed,
                "<ReorderItem id=\"later\" name=\"Later\" fixed=true><strong>{ \"Later\" }</strong></ReorderItem> // among the steps",
            )
            .line(each(
                "steps",
                "step_item",
                rows.len() - usize::from(*fixed && !rows.is_empty()),
                "ReorderItem",
            ))
        .line_if(*fixed, "<ReorderItem id=\"end\" name=\"End\" fixed=true lifted_only=true>{ \"Drop here\" }</ReorderItem>")
    } else {
        reorder
    };
    let reorder = match framework {
        Framework::Yew023 => reorder,
        Framework::Leptos08 => El::new("Reorder")
            .expr(
                if as_items { "items" } else { "rows" },
                if as_items { "items" } else { "rows" },
            )
            .expr("on_move", "on_move")
            .expr_if(*picked, "on_move_picked", "on_move_picked")
            .flag("divided", *divided && !as_items)
            .flag("boxed", *boxed && !as_items)
            .flag("disabled", *disabled)
            .flag("quick_keys", *quick_keys)
            .flag("titles", *titles)
            .flag("body_drag", *body_drag)
            .flag("auto_scroll", *auto_scroll)
            .flag("grid", *grid),
    };
    let setup: &[String] = match framework {
        Framework::Yew023 => &[],
        Framework::Leptos08 if as_items => &[
            "let items = Signal::derive(move || steps.get().into_iter().map(|step| {".to_owned(),
            "    ReorderItem::new(step.id, step.name.clone())".to_owned(),
            "        .content(move || view! { <ReorderHandle /> {step.name.clone()} })".to_owned(),
            "}).collect::<Vec<_>>());".to_owned(),
        ],
        Framework::Leptos08 => &[
            "let rows = Signal::derive(move || steps.get().into_iter()".to_owned(),
            "    .map(|step| ReorderRow::new(step.id, step.name))".to_owned(),
            "    .collect::<Vec<_>>());".to_owned(),
        ],
    };
    let code = snippet_in(framework, setup, reorder);
    let lifted = (1, 3);
    let scroll_box = classes!(auto_scroll.then_some(class::REORDER_SCROLL));

    let mut items: Vec<_> = rows
        .iter()
        .map(|row| {
            if row.key == "Later" {
                return html_nested! {
                    <ReorderItem id="later" name="Later" fixed=true class={class::REORDER_ITEM}>
                        <strong>{ "Later" }</strong>
                    </ReorderItem>
                };
            }
            html_nested! {
                <ReorderItem id={row.key.clone()} name={row.name.clone()} picked={picks(&row.key)}
                    class={classes!(class::REORDER_ITEM, grid_on.then_some(class::REORDER_TILE))}>
                    <ReorderHandle />
                    <strong>{ row.name.clone() }</strong>
                    if let Some(detail) = &row.detail {
                        <span>{ detail.clone() }</span>
                    }
                    { row.end.clone() }
                </ReorderItem>
            }
        })
        .collect();
    if *fixed {
        items.push(html_nested! {
            <ReorderItem id="end" name="End" fixed=true lifted_only=true class={class::REORDER_ITEM}>
                { "Drop here" }
            </ReorderItem>
        });
    }

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                if rows.iter().all(|row| row.key == "Later") {
                    <EmptyState compact={true} title="Nothing to order" />
                } else if as_items {
                    // The app's own rows, its handle placed in them.
                    <div class={scroll_box}>
                    <Reorder {on_move} {on_move_picked} text={text_cb} disabled={*disabled} quick_keys={*quick_keys}
                        titles={*titles} body_drag={*body_drag} auto_scroll={*auto_scroll} grid={*grid}
                        class={items_class}>
                        { for items }
                    </Reorder>
                    </div>
                } else {
                    <div class={scroll_box}>
                    <Reorder {rows} {on_move} text={text_cb} divided={*divided} boxed={*boxed}
                        disabled={*disabled} quick_keys={*quick_keys} titles={*titles}
                        body_drag={*body_drag} auto_scroll={*auto_scroll} />
                    </div>
                }
            </>
        },
        Framework::Leptos08 => {
            let state = Shown {
                entries: shown_at.iter().map(|at| order[*at]).collect(),
                as_items,
                text: *text,
                detail: *detail,
                end: *end,
                mixed: *mixed,
                divided: *divided,
                boxed: *boxed,
                disabled: *disabled,
                quick_keys: *quick_keys,
                titles: *titles,
                body_drag: *body_drag,
                auto_scroll: *auto_scroll,
                grid: *grid,
                picked: *picked,
                fixed: *fixed,
            };
            let said = said.clone();
            let on_event = Callback::from(move |told| match told {
                Told::Move(m) => on_move.emit(m),
                Told::MovePicked(m) => on_move_picked.emit(m),
                Told::Said(words) => said.set(words),
                Told::PastEnd(_) => {}
            });
            html! {
                <Island<Shown, Told> {state} {on_event} view={leptos::reorder as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Reorder` to let users reorder a single list or wrapping grid. In \
                   rows mode, pass `rows` (`Vec<ReorderRow>`) with `divided` and `boxed` to \
                   render `RowListItem` rows automatically; in children mode, pass `ReorderItem` \
                   children containing a `ReorderHandle` (supporting custom layouts, `grid=true`, \
                   `fixed` markers, `lifted_only` drop targets, and multi-item `picked` drags via \
                   `on_move_picked`). Apply moves in `on_move` with `move_item` (or `move_items` \
                   for picked rows), and customise `body_drag`, `auto_scroll`, `quick_keys`, \
                   `titles`, or `text` (falling back to `use_reorder_text()`). Press Space on a \
                   handle to lift, arrow keys to aim, Space to drop, Escape to cancel, or \
                   Alt+Arrow to move in one step. The other rows slide out of the \
                   lifted one's way, so the gap is where it lands. Experiment with the modes below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                <p class={class::CONTROL_LABEL}>
                    { if said.is_empty() {
                        "Screen-reader announcement: lift or move a row to see it.".to_owned()
                    } else {
                        format!("Screen-reader announcement: {}", *said)
                    } }
                </p>
                { shown("reorder_row(3, Some((1, 3)))", &reorder_row(3, Some(lifted))) }
                { shown("drag_handle(true)", &drag_handle(true)) }
                <code class={class::CLASS_CALL}>
                    { format!(
                        "drag_target(middles, 0, top, bottom) = {}",
                        drag_target(&[10.0, 30.0, 50.0], 0, 34.0, 52.0),
                    ) }
                </code>
                <DragHandle label="Standalone drag handle" />
            </Demo>
            <Paged />
        </Stack>
    }
}

/// The paged list's rows, and how many a page shows.
const LISTED: usize = 9;
const PAGE: usize = 3;

/// When the paged list shows the other page and the new order, in
/// milliseconds after a move.
type Answer = (Option<u32>, Option<u32>);

const ANSWERS: &[(&str, Answer)] = &[
    ("Both at once", (Some(0), Some(0))),
    ("Page, then order", (Some(0), Some(1000))),
    ("Order, then page", (Some(1000), Some(300))),
    ("Never", (None, None)),
];

#[derive(Clone, PartialEq)]
pub struct PageShown {
    pub entries: Vec<usize>,
    pub first: bool,
    pub last: bool,
    pub quick_keys: bool,
    pub picked: bool,
}

/// One page of a longer list: an arrow at its end takes a row on to the next.
#[function_component]
fn Paged() -> Html {
    let framework = use_framework();
    let order = use_state(|| (0..LISTED).collect::<Vec<_>>());
    let page = use_state(|| 0usize);
    let quick_keys = use_state(|| true);
    let picked = use_state(|| false);
    let answer = use_state(|| ANSWERS[0].1);
    let start = *page * PAGE;

    let on_move_picked = {
        let order = order.clone();
        Callback::from(move |(rows, to): (Vec<usize>, usize)| {
            let mut next = (*order).clone();
            let rows: Vec<usize> = rows.iter().map(|row| start + row).collect();
            move_items(&mut next, &rows, start + to);
            order.set(next);
        })
    };
    let on_move = on_move_picked.reform(|(from, to)| (vec![from], to));
    let on_past_end_picked = {
        let order = order.clone();
        let page = page.clone();
        let answer = *answer;
        Callback::from(move |(rows, down): (Vec<usize>, bool)| {
            let to = if down {
                Some(*page + 1).filter(|to| to * PAGE < LISTED)
            } else {
                page.checked_sub(1)
            };
            let Some(to) = to else {
                return false;
            };
            let mut next = (*order).clone();
            let rows: Vec<usize> = rows.iter().map(|row| start + row).collect();
            // First on the next page, or last on the previous one.
            let at = if down {
                to * PAGE
            } else {
                start.saturating_sub(rows.len())
            };
            move_items(&mut next, &rows, at);
            take(answer.0, &page, to);
            take(answer.1, &order, next);
            true
        })
    };
    let on_past_end = on_past_end_picked.reform(|(row, down)| (vec![row], down));

    let controls = html! {
        <>
            <Select<Answer> label="Answers a move" options={ANSWERS} value={*answer} on_change={bind(&answer)} />
            <Toggle label="quick_keys" value={*quick_keys} on_change={bind(&quick_keys)} />
            <Toggle label="picked" value={*picked} on_change={bind(&picked)} />
        </>
    };
    let setup: &[String] = match framework {
        Framework::Yew023 => &[],
        Framework::Leptos08 => {
            &["let items = Signal::derive(move || page_items(steps, page));".to_owned()]
        }
    };
    let element = El::new("Reorder").expr_if(framework == Framework::Leptos08, "items", "items");
    let code = snippet_in(
        framework,
        setup,
        element
            .expr("on_move", "on_move.clone()")
            .expr_if(*picked, "on_move_picked", "on_move_picked.clone()")
            .expr("on_past_end", "on_past_end.clone()")
            .expr_if(*picked, "on_past_end_picked", "on_past_end_picked.clone()")
            .flag("quick_keys", *quick_keys)
            .text("class", class::REORDER_ITEMS)
            .line_if(
                framework == Framework::Yew023,
                each("steps", "step_item", PAGE, "ReorderItem"),
            ),
    );
    let items = order.iter().skip(start).take(PAGE).map(|i| {
        let name = name_of(*i);
        html_nested! {
            <ReorderItem id={name.clone()} name={name.clone()} class={class::REORDER_ITEM}
                picked={*picked && matches!(name.as_str(), "Alpha" | "Charlie")}>
                <ReorderHandle />
                <strong>{ name }</strong>
            </ReorderItem>
        }
    });
    let sample = match framework {
        Framework::Yew023 => html! {
                <Reorder {on_move} {on_move_picked} {on_past_end} {on_past_end_picked}
                    quick_keys={*quick_keys} class={class::REORDER_ITEMS}>
                    { for items }
                </Reorder>
        },
        Framework::Leptos08 => {
            let state = PageShown {
                entries: order.iter().skip(start).take(PAGE).copied().collect(),
                first: *page == 0,
                last: (*page + 1) * PAGE >= LISTED,
                quick_keys: *quick_keys,
                picked: *picked,
            };
            let on_event = Callback::from(move |told| match told {
                Told::Move(m) => on_move.emit(m),
                Told::MovePicked(m) => on_move_picked.emit(m),
                Told::PastEnd(m) => {
                    on_past_end_picked.emit(m);
                }
                Told::Said(_) => {}
            });
            html! {
                <Island<PageShown, Told> {state} {on_event} view={leptos::paged as fn(_, _) -> _} />
            }
        }
    };
    html! {
        <>
            { section_head("reorder", "Pages") }
            <p class={class::PROSE}>
                { prose("A `Reorder` that shows one page of a longer list: with `on_past_end` (and \
                   `on_past_end_picked`) an arrow pressed on a row at the page's end takes it to \
                   the next or previous page, and the focus follows it there. Return `false` when \
                   there is no such page.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                <Pager page={*page} pages={LISTED.div_ceil(PAGE)} on_page={bind(&page)} />
            </Demo>
        </>
    }
}

/// Shows `next` after `takes` milliseconds, or never.
fn take<T: 'static>(takes: Option<u32>, state: &UseStateHandle<T>, next: T) {
    match takes {
        Some(0) => state.set(next),
        Some(ms) => {
            let state = state.clone();
            let show = Closure::once_into_js(move || state.set(next));
            if let Some(window) = web_sys::window() {
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                    show.unchecked_ref(),
                    i32::try_from(ms).unwrap_or_default(),
                );
            }
        }
        None => {}
    }
}

/// The order with the entries shown at `shown_at` replaced by `shown`, in turn.
fn reshown(order: &[usize], shown_at: &[usize], shown: Vec<usize>) -> Vec<usize> {
    let mut next = order.to_vec();
    for (at, i) in shown_at.iter().zip(shown) {
        next[*at] = i;
    }
    next
}
