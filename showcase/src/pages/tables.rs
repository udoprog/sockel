use yew::prelude::*;

use super::leptos::tables as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Align, Button, ButtonSize, ButtonVariant, Checkbox, Cluster, Col, Columns, EmptyState,
    ErrorBox, Gap, Glyph, Icon, SortDirection, SortHeader, Stack, Table, TableBox, TableCell,
    TableCellBox, TableRow, Tone, next_sort, sort_header, sort_mark, table, table_bulk,
    table_frame, table_wrap,
};

use crate::code::{CodeCard, El, each, snippet_in, text_node};
use crate::controls::{COUNTS, Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

/// A column of the demo's data.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Name,
    Size,
}

pub type Sort = Option<(Column, SortDirection)>;

const SORTS: &[(&str, Sort)] = &[
    ("None", None),
    (
        "Name, ascending",
        Some((Column::Name, SortDirection::Ascending)),
    ),
    (
        "Name, descending",
        Some((Column::Name, SortDirection::Descending)),
    ),
    (
        "Size, ascending",
        Some((Column::Size, SortDirection::Ascending)),
    ),
    (
        "Size, descending",
        Some((Column::Size, SortDirection::Descending)),
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Rows,
    Empty,
    Error,
}

const SHOWN: &[(&str, Shown)] = &[
    ("Rows", Shown::Rows),
    ("Empty", Shown::Empty),
    ("Error", Shown::Error),
];

/// A flagged row's tones.
const TONES: &[(&str, Tone)] = &[
    ("Danger", Tone::Neutral),
    ("Warning", Tone::Warning),
    ("Success", Tone::Success),
    ("Accent", Tone::Accent),
];

const KINDS: [&str; 3] = ["Track", "Mix", "Project"];

/// Rows of (name, kind, size), unsorted.
pub fn data(count: usize, name: Text) -> Vec<(String, &'static str, u32)> {
    (1..=count)
        .map(|n| {
            let size = ((n * 7919) % 997) as u32 * 13;
            (
                name.of(&format!("Item {}", (n * 5) % 9 + n)),
                KINDS[n % 3],
                size,
            )
        })
        .collect()
}

pub fn sorted(
    mut rows: Vec<(String, &'static str, u32)>,
    sort: Sort,
) -> Vec<(String, &'static str, u32)> {
    if let Some((column, direction)) = sort {
        rows.sort_by(|a, b| match column {
            Column::Name => a.0.cmp(&b.0),
            Column::Size => a.2.cmp(&b.2),
        });
        if direction == SortDirection::Descending {
            rows.reverse();
        }
    }
    rows
}

/// The parts of a row's size, in sixths.
pub const PARTS: [(&str, u32); 3] = [("Audio", 3), ("Video", 2), ("Text", 1)];

#[derive(Clone, PartialEq)]
pub struct TableShown {
    pub count: usize,
    pub shown: Shown,
    pub name: Text,
    pub fixed: bool,
    pub sticky: bool,
    pub bulk: bool,
    pub picked: bool,
    pub disabled: bool,
    pub cards: bool,
    pub foot: bool,
    pub stacked: bool,
    pub framed: bool,
    pub top: bool,
    pub flagged: bool,
    pub wrap: bool,
    pub checks: bool,
    pub charted: bool,
    pub sized: bool,
    pub tone: Tone,
    pub sort: Sort,
}

#[derive(Clone, PartialEq)]
pub struct HeaderShown {
    pub label: String,
    pub sort: Sort,
    pub first: SortDirection,
    pub disabled: bool,
    pub numeric: bool,
}

/// What the Leptos table asks its page for.
pub enum Asked {
    Sort(Sort),
    Pick(bool),
}

/// A chart of a row's size by part: name, bar and value lines on a grid
/// whose bar track takes what is left, so it needs a width (`full`).
fn chart(size: u32) -> Html {
    html! {
        <div class={class::BARS}>
            { for PARTS.iter().map(|(part, share)| {
                let value = size * share / 6;
                let fill = format!("width: {}%", share * 100 / 3);
                html! {
                    <>
                        <span>{ *part }</span>
                        <span class={class::BAR}><span class={class::BAR_FILL} style={fill} /></span>
                        <span>{ value }</span>
                    </>
                }
            }) }
        </div>
    }
}

pub fn direction_of(sort: Sort, column: Column) -> Option<SortDirection> {
    sort.filter(|(c, _)| *c == column).map(|(_, d)| d)
}

/// A press on `column`'s heading sets the sort to the direction it asks for.
fn press(sort: &UseStateHandle<Sort>, column: Column) -> Callback<Option<SortDirection>> {
    let sort = sort.clone();
    Callback::from(move |next: Option<SortDirection>| sort.set(next.map(|d| (column, d))))
}

/// A quieter list: a clear head, roomy rows, soft badges.
const QUIET: &str = r#"// style/_sockel.scss
@forward "pkg:sockel-yew023" with (
    $table-head-fill: transparent,
    $table-head-text: var(--text-xs),
    $table-head-height: 2.25rem,
    $table-row-height: 3rem,
    $badge-tint: 12%,
    $badge-neutral-tint: 12%,
    $badge-edge: none,
);"#;

#[function_component]
pub fn TablePage() -> Html {
    let framework = use_framework();
    let count = use_state(|| 3);
    let shown_state = use_state(|| Shown::Rows);
    let name = use_state(|| Text::Short);
    let fixed = use_state(|| true);
    let sticky = use_state(|| false);
    let bulk = use_state(|| true);
    let picked = use_state(|| false);
    let disabled = use_state(|| false);
    let cards = use_state(|| true);
    let foot = use_state(|| false);
    let stacked = use_state(|| false);
    let framed = use_state(|| false);
    let top = use_state(|| false);
    let flagged = use_state(|| true);
    let tone = use_state(Tone::default);
    let wrap = use_state(|| false);
    let checks = use_state(|| false);
    let charted = use_state(|| false);
    let sized = use_state(|| true);
    let sort = use_state(|| None::<(Column, SortDirection)>);

    let controls = html! {
        <>
            <Select<usize> label="Rows" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Shown> label="State" options={SHOWN} value={*shown_state} on_change={bind(&shown_state)} />
            <Select<Text> label="Name" options={Text::OPTIONS} value={*name} on_change={bind(&name)} />
            <Select<Sort> label="Sort" options={SORTS} value={*sort} on_change={bind(&sort)} />
            <Toggle label="fixed" value={*fixed} on_change={bind(&fixed)} />
            <Toggle label="sticky" value={*sticky} on_change={bind(&sticky)} />
            <Toggle label="bulk" value={*bulk} on_change={bind(&bulk)} />
            <Toggle label="Picked" value={*picked} on_change={bind(&picked)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="cards" value={*cards} on_change={bind(&cards)} />
            <Toggle label="foot" value={*foot} on_change={bind(&foot)} />
            <Toggle label="stacked" value={*stacked} on_change={bind(&stacked)} />
            <Toggle label="top" value={*top} on_change={bind(&top)} />
            <Toggle label="framed" value={*framed} on_change={bind(&framed)} />
            <Toggle label="flagged" value={*flagged} on_change={bind(&flagged)} />
            <Select<Tone> label="tone" options={TONES} value={*tone} on_change={bind(&tone)} />
            <Toggle label="wrap" value={*wrap} on_change={bind(&wrap)} />
            <Toggle label="Checkboxes" value={*checks} on_change={bind(&checks)} />
            <Toggle label="Chart (full)" value={*charted} on_change={bind(&charted)} />
            <Toggle label="Sized columns" value={*sized} on_change={bind(&sized)} />
        </>
    };

    let head = html! {
        <>
            <SortHeader label="Name" direction={direction_of(*sort, Column::Name)}
                disabled={*disabled} on_sort={press(&sort, Column::Name)} />
            <TableCell head=true>{ "Kind" }</TableCell>
            <SortHeader label="Size" numeric=true first={SortDirection::Descending}
                direction={direction_of(*sort, Column::Size)} disabled={*disabled}
                on_sort={press(&sort, Column::Size)} />
            if *charted {
                <TableCell head=true width={(!*sized).then_some("12rem")}>{ "Parts" }</TableCell>
            }
            <TableCell head=true hidden=true>{ "Actions" }</TableCell>
        </>
    };

    let rows: Html = sorted(data(*count, *name), *sort)
        .into_iter()
        .enumerate()
        .map(|(n, (name, kind, size))| {
            html! {
                <TableRow flagged={*flagged && n == 1} tone={*tone}>
                    <TableCell cut={!*wrap} wrap={*wrap} title=true>
                        if *checks {
                            <Cluster nowrap=true align={Align::Top}>
                                <Checkbox checked={*picked} label={format!("Pick {name}")} on_change={bind(&picked)} />
                                <span>{ name }</span>
                            </Cluster>
                        } else {
                            { name }
                        }
                    </TableCell>
                    <TableCell cut=true>{ kind }</TableCell>
                    <TableCell numeric=true>{ size }</TableCell>
                    if *charted {
                        <TableCell full=true>{ chart(size) }</TableCell>
                    }
                    <TableCell actions=true width={(!*sized).then_some("6rem")}>
                        <Button size={ButtonSize::Small}>{ "Open" }</Button>
                    </TableCell>
                </TableRow>
            }
        })
        .collect();

    let empty = match *shown_state {
        Shown::Rows if *count > 0 => None,
        Shown::Error => Some(html! {
            <ErrorBox title="Could not load the rows" cause="TypeError: failed to fetch">
                { "The table is not available right now" }
            </ErrorBox>
        }),
        _ => Some(html! {
            <EmptyState compact=true title="No rows yet" icon={html! { <Icon glyph={Glyph::Search} /> }} />
        }),
    };

    let bulk_bar = bulk.then(|| {
        html! {
            <>
                <span class={class::CONTROL_LABEL}>{ if *picked { "2 selected" } else { "" } }</span>
                <Button size={ButtonSize::Small} variant={ButtonVariant::Danger}>{ "Delete" }</Button>
            </>
        }
    });

    let columns: Columns = match (*sized, *charted) {
        (true, true) => [
            Col::fill(),
            Col::auto(),
            Col::fit(),
            Col::fixed("12rem"),
            Col::fit(),
        ]
        .into(),
        (true, false) => [Col::fill(), Col::auto(), Col::fit(), Col::fit()].into(),
        (false, true) => 5.into(),
        (false, false) => 4.into(),
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("Table")
            .expr("head", "html! { <>{ headings }</> }")
            .expr_if(
                *sized,
                "columns",
                if *charted {
                    "[Col::fill(), Col::auto(), Col::fit(), Col::fixed(\"12rem\"), Col::fit()]"
                } else {
                    "[Col::fill(), Col::auto(), Col::fit(), Col::fit()]"
                },
            )
            .expr_if(
                !*sized && (*count == 0 || *shown_state != Shown::Rows),
                "columns",
                if *charted { "5" } else { "4" },
            )
            .expr_if(
                *count == 0 || *shown_state != Shown::Rows,
                "empty",
                "Some(html! { <EmptyState compact=true title=\"No rows yet\" /> })",
            )
            .flag("fixed", *fixed)
            .flag("sticky", *sticky)
            .flag("cards", *cards)
            .flag("foot", *foot)
            .flag("stacked", *stacked)
            .flag("top", *top)
            .flag("framed", *framed)
            .expr_if(*bulk, "bulk", "Some(html! { { bulk_actions } })")
            .flag("bulk_active", *bulk && *picked)
            .child(
                El::new("TableRow")
                    .flag("flagged", *flagged)
                    .variant("tone", if *flagged { *tone } else { Tone::default() })
                    .line(format!(
                        "<TableCell {}=true title=true>{}</TableCell>",
                        if *wrap { "wrap" } else { "cut" },
                        text_node(&name.of("Item 1"))
                    ))
                    .line("<TableCell numeric=true>{ size }</TableCell>")
                    .line_if(*charted, "<TableCell full=true>{ chart }</TableCell>")
                    .line("<TableCell actions=true>{ actions }</TableCell>"),
            )
            .line(each("rows", "row", *count, "row")),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                <Table head={head} {columns} fixed={*fixed} sticky={*sticky}
                    cards={*cards} foot={*foot} stacked={*stacked} top={*top} framed={*framed}
                    bulk={bulk_bar} bulk_active={*bulk && *picked} {empty} label="Items">
                    { rows }
                </Table>
            </>
        },
        Framework::Leptos08 => {
            let state = TableShown {
                shown: *shown_state,
                count: *count,
                name: *name,
                fixed: *fixed,
                sticky: *sticky,
                bulk: *bulk,
                picked: *picked,
                disabled: *disabled,
                cards: *cards,
                foot: *foot,
                stacked: *stacked,
                framed: *framed,
                top: *top,
                flagged: *flagged,
                wrap: *wrap,
                checks: *checks,
                charted: *charted,
                sized: *sized,
                tone: *tone,
                sort: *sort,
            };
            html! {
                <Island<TableShown, Asked> {state} on_event={{
                    let (sort, picked) = (sort.clone(), picked.clone());
                    Callback::from(move |asked| match asked {
                        Asked::Sort(next) => sort.set(next),
                        Asked::Pick(on) => picked.set(on),
                    })
                }} view={leptos::table as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Table` with `TableRow`, `TableCell`, and `SortHeader` for \
                   structured tabular data. Pass header cells in `head` and declare `columns`: \
                   either a count (`columns=4`), so `empty` or error placeholders span the full \
                   width, or each column's size, which lays the table out as a grid of them from \
                   the phone breakpoint up: `Col::fill()` takes the free space, `Col::auto()` is \
                   sized by its content, `Col::fit()` hugs it (actions, figures, dates) and \
                   `Col::fixed(\"8rem\")` is exactly that wide. Enable `fixed=true` to lock \
                   column widths from the first row so `cut=true` cells truncate cleanly instead \
                   of resizing columns on sort. Enable `sticky=true` for scrollable tables with \
                   pinned headers, `framed=true` for a card border, `bulk` and `bulk_active` for \
                   a reserved bulk-actions bar above the table, and `cards=true` (with optional \
                   `foot` and `stacked`) to turn rows into mobile cards below the phone \
                   breakpoint. Enable `top=true` where rows run to several lines, so their \
                   cells, checkboxes and actions share the first one. `flagged` marks a row's \
                   edge, in its `tone`. Mark cells with `numeric`, `title`, `actions`, `full`, `wrap`, or \
                   `hidden` as needed. Try the controls below and copy the generated markup \
                   from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                <span class={class::CONTROL_LABEL}>{ "Click a sortable column heading to cycle through ascending, descending, and unsorted." }</span>
                { shown("table(fixed)", &table(*fixed)) }
                { shown("table_frame(framed)", &table_frame(*framed)) }
                { shown("table_wrap(sticky)", &table_wrap(*sticky)) }
                { shown("table_bulk(idle)", &table_bulk(!*picked)) }
                { shown("TableBox::default().fixed(fixed).cards(cards).foot(foot).stacked(stacked).top(top).classes()", &TableBox::default().fixed(*fixed).cards(*cards).foot(*foot).stacked(*stacked).top(*top).classes()) }
                { shown("TableCellBox::default().numeric(numeric).cut(cut).title(title).full(full).classes()", &TableCellBox::default().numeric(true).cut(true).title(true).full(*charted).classes()) }
            </Demo>
            <p class={class::PROSE}>
                { prose("A table's head (its fill, type, weight, ink, case and height), its rows' \
                   height and hover fill are settings, and a `RowList` takes the rows' by \
                   default. These make a quieter list: no head band, roomy rows, and toned \
                   badges that are a tint without an outline.") }
            </p>
            <CodeCard code={QUIET.replace("sockel-yew023", framework.package())} />
        </Stack>
    }
}

#[function_component]
pub fn SortHeaderPage() -> Html {
    let framework = use_framework();
    let label = use_state(|| Text::Short);
    let sort = use_state(|| None::<(Column, SortDirection)>);
    let disabled = use_state(|| false);
    let numeric = use_state(|| true);
    let descending_first = use_state(|| false);

    let controls = html! {
        <>
            <Select<Text> label="Label" options={Text::OPTIONS} value={*label} on_change={bind(&label)} />
            <Select<Sort> label="Sort" options={SORTS} value={*sort} on_change={bind(&sort)} />
            <Toggle label="numeric" value={*numeric} on_change={bind(&numeric)} />
            <Toggle label="Descending first" value={*descending_first} on_change={bind(&descending_first)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };

    let first = if *descending_first {
        SortDirection::Descending
    } else {
        SortDirection::Ascending
    };
    let text = label.of("Name");
    let label_or = |fallback: &str| {
        if text.is_empty() {
            fallback.to_owned()
        } else {
            text.clone()
        }
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("SortHeader")
            .text("label", &label_or("Name"))
            .variant("direction", direction_of(*sort, Column::Name))
            .variant("first", first)
            .flag("numeric", *numeric)
            .flag("disabled", *disabled)
            .expr("on_sort", "on_sort"),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                <Table head={html! {
                    <>
                        <SortHeader label={label_or("Name")} numeric={*numeric} {first} disabled={*disabled}
                            direction={direction_of(*sort, Column::Name)}
                            on_sort={press(&sort, Column::Name)} />
                        <SortHeader label="Size" numeric=true disabled={*disabled}
                            direction={direction_of(*sort, Column::Size)}
                            on_sort={press(&sort, Column::Size)} />
                    </>
                }} columns={2} fixed=true label="Sort headings">
                    <TableRow>
                        <TableCell cut=true>{ "Item 1" }</TableCell>
                        <TableCell numeric=true>{ "1024" }</TableCell>
                    </TableRow>
                </Table>
            </>
        },
        Framework::Leptos08 => {
            let state = HeaderShown {
                label: label_or("Name"),
                first,
                sort: *sort,
                disabled: *disabled,
                numeric: *numeric,
            };
            html! {
                <Island<HeaderShown, Sort> {state} on_event={bind(&sort)} view={leptos::sort_header as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SortHeader` inside a `Table`'s `head` prop for columns the user \
                   can sort. Pass the column `label`, the current `direction` \
                   (`Option<SortDirection>`), `first` (`SortDirection::Ascending` by default, or \
                   `Descending` for metrics like size and date), `numeric=true` to right-align \
                   numeric headings, and `on_sort` to receive the next `Option<SortDirection>` \
                   computed by `next_sort`. Clicking a header cycles from unsorted to `first`, \
                   then to the reverse direction, and back to unsorted while updating \
                   `aria-sort`. Use the controls below and copy the generated markup from the \
                   Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                <span class={class::CONTROL_LABEL}>{ format!("Next click on Name: {}", match next_sort(direction_of(*sort, Column::Name), first) {
                    Some(d) => d.aria(),
                    None => "none",
                }) }</span>
                { shown("sort_header(numeric)", &sort_header(*numeric)) }
                { shown("sort_mark(idle)", &sort_mark(direction_of(*sort, Column::Name).is_none())) }
            </Demo>
        </Stack>
    }
}
