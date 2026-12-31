use yew::prelude::*;

use super::leptos::rows as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    ActionRow, ActionRowBox, Button, ButtonSize, ButtonVariant, Card, CardGrid, Checkbox,
    EmptyState, ErrorBox, Gap, Glyph, GridSize, Icon, PickRow, RowList, RowListBox, RowListItem,
    SelectionBar, SelectionBarBox, Stack, card_grid, pick_row, row_list_item,
};

use crate::code::{El, each, snippet_in, text_node};
use crate::controls::{COUNTS, Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

/// What a list shows: its rows, or the empty or the failed state in their place.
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

#[derive(Clone, PartialEq)]
pub struct RowsShown {
    pub count: usize,
    pub shown: Shown,
    pub name: Text,
    pub detail: Text,
    pub divided: bool,
    pub boxed: bool,
    pub top: bool,
    pub actions: bool,
    pub overlay: bool,
}

#[derive(Clone, PartialEq)]
pub struct PickShown {
    pub name: Text,
    pub detail: Text,
    pub mark: bool,
    pub disabled: bool,
    pub trailing: bool,
    pub current: Option<usize>,
}

#[derive(Clone, PartialEq)]
pub struct BarShown {
    pub picked: usize,
    pub label: String,
    pub inset: bool,
    pub sticky: bool,
    pub shown_idle: bool,
    pub busy: bool,
    pub disabled: bool,
}

#[derive(Clone, PartialEq)]
pub struct ActionsShown {
    pub overlay: bool,
    pub nowrap: bool,
    pub count: usize,
    pub text: Text,
}

#[derive(Clone, PartialEq)]
pub struct GridShown {
    pub count: usize,
    pub size: GridSize,
    pub text: Text,
    pub mixed: bool,
}

fn small(label: &str, variant: ButtonVariant) -> Html {
    html! { <Button size={ButtonSize::Small} {variant}>{ label.to_owned() }</Button> }
}

#[function_component]
pub fn RowListPage() -> Html {
    let framework = use_framework();
    let count = use_state(|| 3);
    let shown_state = use_state(|| Shown::Rows);
    let name = use_state(|| Text::Short);
    let detail = use_state(|| Text::Short);
    let divided = use_state(|| true);
    let boxed = use_state(|| true);
    let top = use_state(|| false);
    let actions = use_state(|| true);
    let overlay = use_state(|| false);

    let controls = html! {
        <>
            <Select<usize> label="Rows" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Shown> label="State" options={SHOWN} value={*shown_state} on_change={bind(&shown_state)} />
            <Select<Text> label="Name" options={Text::OPTIONS} value={*name} on_change={bind(&name)} />
            <Select<Text> label="Detail" options={Text::OPTIONS} value={*detail} on_change={bind(&detail)} />
            <Toggle label="divided" value={*divided} on_change={bind(&divided)} />
            <Toggle label="boxed" value={*boxed} on_change={bind(&boxed)} />
            <Toggle label="top" value={*top} on_change={bind(&top)} />
            <Toggle label="Actions" value={*actions} on_change={bind(&actions)} />
            <Toggle label="overlay" value={*overlay} on_change={bind(&overlay)} />
        </>
    };

    let rows: Html = (1..=*count)
        .map(|n| {
            html! {
                <RowListItem top={*top} name={html! { { name.of(&format!("Row {n}")) } }}
                    detail={(*detail != Text::Empty).then(|| html! { { detail.of("Updated today") } })}>
                    if *actions {
                        <ActionRow overlay={*overlay} nowrap=true>
                            { small("Edit", ButtonVariant::Secondary) }
                            { small("Delete", ButtonVariant::Danger) }
                        </ActionRow>
                    }
                </RowListItem>
            }
        })
        .collect();

    let body = match *shown_state {
        Shown::Rows if *count > 0 => rows,
        Shown::Error => html! {
            <ErrorBox title="Could not load the rows" cause="TypeError: failed to fetch">
                { "The list is not available right now" }
            </ErrorBox>
        },
        _ => html! {
            <li>
                <EmptyState compact=true title="No rows yet" icon={html! { <Icon glyph={Glyph::Search} /> }} />
            </li>
        },
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("RowList")
            .flag("divided", *divided)
            .flag("boxed", *boxed)
            .child(
                El::new("RowListItem")
                    .flag("top", *top)
                    .expr("name", format!("html! {{ {:?} }}", name.of("Row 1")))
                    .expr_if(
                        *detail != Text::Empty,
                        "detail",
                        format!("Some(html! {{ {:?} }})", detail.of("Updated today")),
                    )
                    .line_if(
                        *actions,
                        format!(
                            "<ActionRow{}>{{ edit_and_delete }}</ActionRow>",
                            if *overlay {
                                " overlay=true nowrap=true"
                            } else {
                                " nowrap=true"
                            }
                        ),
                    ),
            )
            .line(each("rows", "row", *count, "row")),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                <RowList divided={*divided} boxed={*boxed}>{ body }</RowList>
            </>
        },
        Framework::Leptos08 => {
            let state = RowsShown {
                shown: *shown_state,
                count: *count,
                name: *name,
                detail: *detail,
                divided: *divided,
                boxed: *boxed,
                top: *top,
                actions: *actions,
                overlay: *overlay,
            };
            html! {
                <Island<RowsShown, ()> {state} on_event={Callback::noop()} view={leptos::row_list as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `RowList` (`ul` by default, or change `tag`) with `RowListItem` \
                   children to display entities with a name, secondary metadata, and actions. Set \
                   `divided=true` for dividers between rows and `boxed=true` for a bordered card \
                   surface. On each `RowListItem`, pass `name`, optional `detail`, optional \
                   `start` (for a leading icon or drag handle), `top=true` for taller wrapped \
                   rows, and trailing controls such as `ActionRow` or a `Checkbox` as children. \
                   Use `RowListBox::default().divided(divided).boxed(boxed).classes()` and `row_list_item(top)` when applying classes \
                   to your own elements. Try the controls below and copy the generated Yew markup \
                   from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("RowListBox::default().divided(divided).boxed(boxed).classes()", &RowListBox::default().divided(*divided).boxed(*boxed).classes()) }
                { shown("row_list_item(top)", &row_list_item(*top)) }
                { sample }
                <span class={class::CONTROL_LABEL}>{ "Hover or tab to a row to reveal its overlay actions." }</span>
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn PickRowPage() -> Html {
    let framework = use_framework();
    let name = use_state(|| Text::Short);
    let detail = use_state(|| Text::Short);
    let mark = use_state(|| true);
    let disabled = use_state(|| false);
    let trailing = use_state(|| false);
    let current = use_state(|| Some(1usize));

    let controls = html! {
        <>
            <Select<Text> label="Name" options={Text::OPTIONS} value={*name} on_change={bind(&name)} />
            <Select<Text> label="Detail" options={Text::OPTIONS} value={*detail} on_change={bind(&detail)} />
            <Toggle label="mark" value={*mark} on_change={bind(&mark)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="Trailing" value={*trailing} on_change={bind(&trailing)} />
        </>
    };

    let rows: Html = (0..3)
        .map(|n| {
            let onclick = {
                let current = current.clone();
                Callback::from(move |_: MouseEvent| current.set(Some(n)))
            };
            html! {
                <PickRow name={html! { { name.of(&format!("Choice {}", n + 1)) } }}
                    detail={(*detail != Text::Empty).then(|| html! { { detail.of("Details") } })}
                    mark={mark.then(|| html! { <Icon glyph={Glyph::Plus} /> })}
                    current={*current == Some(n)} disabled={*disabled} {onclick}>
                    if *trailing { <Icon glyph={Glyph::ChevronRight} /> }
                </PickRow>
            }
        })
        .collect();

    let code = snippet_in(
        framework,
        &[],
        El::new("PickRow")
            .expr("name", format!("html! {{ {:?} }}", name.of("Choice 1")))
            .expr_if(
                *detail != Text::Empty,
                "detail",
                format!("Some(html! {{ {:?} }})", detail.of("Details")),
            )
            .expr_if(
                *mark,
                "mark",
                "Some(html! { <Icon glyph={Glyph::Plus} /> })",
            )
            .flag("current", *current == Some(0))
            .flag("disabled", *disabled)
            .expr("onclick", "choose")
            .line_if(*trailing, "<Icon glyph={Glyph::ChevronRight} />"),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                <Card inset={sockel_yew023::Inset::Flush}>{ rows }</Card>
            </>
        },
        Framework::Leptos08 => {
            let state = PickShown {
                name: *name,
                detail: *detail,
                mark: *mark,
                disabled: *disabled,
                trailing: *trailing,
                current: *current,
            };
            html! {
                <Island<PickShown, usize> {state} on_event={{
                    let current = current.clone();
                    Callback::from(move |n| current.set(Some(n)))
                }} view={leptos::pick_rows as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `PickRow` when clicking anywhere on a row should select or open an \
                   item. Pass `name`, optional `detail`, an optional leading `mark` (such as an \
                   `Icon` or `Avatar`), `current=true` to mark the active item with \
                   `aria-current=\"true\"`, `disabled=true` when it cannot be chosen, and \
                   `onclick` (plus optional `ondblclick` and `onkeydown`). Trailing content such \
                   as a chevron or badge goes in `children`, and `pick_row()` returns the base \
                   class if you style your own button. Click a row below or adjust the controls, \
                   then copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("pick_row()", &pick_row()) }
                { sample }
                <span class={class::CONTROL_LABEL}>{ "Click a row to select it. The active row is highlighted by its background without shifting layout." }</span>
            </Demo>
        </Stack>
    }
}

const PICKED: &[(&str, usize)] = &[("0", 0), ("1", 1), ("3", 3), ("All", 5)];

#[function_component]
pub fn SelectionBarPage() -> Html {
    let framework = use_framework();
    let picked = use_state(|| 0usize);
    let label = use_state(|| Text::Short);
    let inset = use_state(|| true);
    let sticky = use_state(|| false);
    let shown_idle = use_state(|| false);
    let busy = use_state(|| false);
    let disabled = use_state(|| false);

    let controls = html! {
        <>
            <Select<usize> label="picked" options={PICKED} value={*picked} on_change={bind(&picked)} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={*label} on_change={bind(&label)} />
            <Toggle label="inset" value={*inset} on_change={bind(&inset)} />
            <Toggle label="sticky" value={*sticky} on_change={bind(&sticky)} />
            <Toggle label="idle: Some(false)" value={*shown_idle} on_change={bind(&shown_idle)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };

    let rows: Html = (0..5)
        .map(|n| {
            let on_change = {
                let picked = picked.clone();
                Callback::from(move |on: bool| {
                    picked.set(if on { *picked + 1 } else { picked.saturating_sub(1) });
                })
            };
            html! {
                <RowListItem name={html! { { format!("Row {}", n + 1) } }}>
                    <Checkbox checked={n < *picked} {on_change} label={format!("Pick row {}", n + 1)} />
                </RowListItem>
            }
        })
        .collect();

    let text = format!("{} selected", *picked);

    let code = snippet_in(
        framework,
        &[],
        El::new("")
            .line("<RowList divided=true boxed=true>{ rows_with_checkboxes }</RowList>")
            .child(
                El::new("SelectionBar")
                    .expr("count", picked.to_string())
                    .text("label", &label.of(&text))
                    .flag("inset", *inset)
                    .flag("sticky", *sticky)
                    .expr_if(*shown_idle, "idle", "Some(false)")
                    .line(format!(
                        "<Button size={{ButtonSize::Small}}{}>{}</Button>",
                        if *busy { " busy=true" } else { "" },
                        text_node("Move")
                    )),
            ),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                <RowList divided=true boxed=true>{ rows }</RowList>
                <SelectionBar count={*picked} label={label.of(&text)} inset={*inset} sticky={*sticky}
                    idle={shown_idle.then_some(false)}>
                    <Button size={ButtonSize::Small} busy={*busy} disabled={*disabled}>{ "Move" }</Button>
                    <Button size={ButtonSize::Small} variant={ButtonVariant::Danger} disabled={*disabled}>{ "Delete" }</Button>
                </SelectionBar>
            </>
        },
        Framework::Leptos08 => {
            let state = BarShown {
                label: label.of(&text),
                picked: *picked,
                inset: *inset,
                sticky: *sticky,
                shown_idle: *shown_idle,
                busy: *busy,
                disabled: *disabled,
            };
            html! {
                <Island<BarShown, usize> {state} on_event={bind(&picked)} view={leptos::selection_bar as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SelectionBar` beneath a `RowList` or collection to surface bulk \
                   actions when one or more rows are selected. Pass `count` (the bar \
                   automatically hides itself while `count == 0`, unless you override visibility \
                   with `idle`), a formatted `label` such as `\"3 selected\"` announced via \
                   `role=\"status\"`, `inset=true` to align with list row padding, and \
                   `sticky=true` to pin it to the bottom of a scroll container. Place bulk action \
                   buttons in `children`, or use `SelectionBarBox::default().idle(idle).inset(inset).sticky(sticky).classes()` directly. \
                   Toggle row checkboxes or controls below and copy the generated Yew markup from \
                   the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                { shown("SelectionBarBox::default().idle(idle).inset(inset).sticky(sticky).classes()", &SelectionBarBox::default().idle(*picked == 0 && !*shown_idle).inset(*inset).sticky(*sticky).classes()) }
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn ActionRowPage() -> Html {
    let framework = use_framework();
    let overlay = use_state(|| true);
    let nowrap = use_state(|| false);
    let count = use_state(|| 2);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Toggle label="overlay" value={*overlay} on_change={bind(&overlay)} />
            <Toggle label="nowrap" value={*nowrap} on_change={bind(&nowrap)} />
            <Select<usize> label="Buttons" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Labels" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let buttons: Html = (1..=*count)
        .map(|n| small(&text.of(&format!("Action {n}")), ButtonVariant::Secondary))
        .collect();

    let code = snippet_in(
        framework,
        &[],
        El::new("RowListItem")
            .expr("name", "html! { \"A row with actions\" }")
            .child(
                El::new("ActionRow")
                    .flag("overlay", *overlay)
                    .flag("nowrap", *nowrap)
                    .line(each("buttons", "button", *count, "button")),
            ),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                <RowList divided=true boxed=true>
                    <RowListItem name={html! { { "A row with actions" } }}>
                        <ActionRow overlay={*overlay} nowrap={*nowrap}>{ buttons }</ActionRow>
                    </RowListItem>
                    <RowListItem name={html! { { "Another row" } }} />
                </RowList>
            </>
        },
        Framework::Leptos08 => {
            let state = ActionsShown {
                overlay: *overlay,
                nowrap: *nowrap,
                count: *count,
                text: *text,
            };
            html! {
                <Island<ActionsShown, ()> {state} on_event={Callback::noop()} view={leptos::action_row as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `ActionRow` to group buttons that act on a single list item or card. \
                   Set `overlay=true` inside a `RowListItem` to float the actions over the row's \
                   trailing edge—hidden and non-interactive until the row is hovered or focused—\
                   without shifting row dimensions. Pass `nowrap=true` to keep actions on one \
                   line, or use `ActionRowBox::default().overlay(overlay).nowrap(nowrap).classes()` directly. This page also \
                   demonstrates the companion `REVEAL_HOST`/`REVEAL` hover-reveal classes and \
                   `MENU_ROW` button style. Try hovering or tabbing into the rows below, then \
                   copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("ActionRowBox::default().overlay(overlay).nowrap(nowrap).classes()", &ActionRowBox::default().overlay(*overlay).nowrap(*nowrap).classes()) }
                { sample }
                <span class={class::CONTROL_LABEL}>{ "When overlay is enabled, the action row stays hidden and non-interactive until you hover or focus its row. Try hovering or tabbing into the row above." }</span>
                <div class={classes!(sockel_yew023::class::REVEAL_HOST)} data-testid="reveal-host">
                    <span>{ "Hover this row to reveal the button without shifting the layout" }</span>
                    <Button class={classes!(sockel_yew023::class::REVEAL)} size={ButtonSize::Small}>{ "Revealed" }</Button>
                </div>
                <div data-testid="menu-rows">
                    <Button class={classes!(sockel_yew023::class::MENU_ROW)} variant={ButtonVariant::Ghost}>{ "Rename" }</Button>
                    <Button class={classes!(sockel_yew023::class::MENU_ROW)} variant={ButtonVariant::Ghost}>{ "Delete" }</Button>
                </div>
            </Demo>
        </Stack>
    }
}

const SIZES: &[(&str, GridSize)] = &[
    ("Normal", GridSize::Normal),
    ("Wide", GridSize::Wide),
    ("Narrow", GridSize::Narrow),
];

#[function_component]
pub fn CardGridPage() -> Html {
    let framework = use_framework();
    let count = use_state(|| 3);
    let size = use_state(|| GridSize::Normal);
    let text = use_state(|| Text::Short);
    let mixed = use_state(|| true);

    let controls = html! {
        <>
            <Select<usize> label="Cards" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<GridSize> label="size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="Mixed heights" value={*mixed} on_change={bind(&mixed)} />
        </>
    };

    let cards: Html = (1..=*count)
        .map(|n| {
            let body = if *mixed && n % 2 == 0 {
                format!(
                    "{} and a second line of text",
                    text.of(&format!("Card {n}"))
                )
            } else {
                text.of(&format!("Card {n}"))
            };
            html! { <Card tag="li" inset={sockel_yew023::Inset::Compact}>{ body }</Card> }
        })
        .collect();

    let code = snippet_in(
        framework,
        &[],
        El::new("CardGrid")
            .variant("size", *size)
            .line(each("cards", "card", *count, "card")),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                <CardGrid size={*size}>{ cards }</CardGrid>
                if *count == 0 {
                    <EmptyState title="No cards yet" />
                }
            </>
        },
        Framework::Leptos08 => {
            let state = GridShown {
                count: *count,
                size: *size,
                text: *text,
                mixed: *mixed,
            };
            html! {
                <Island<GridShown, ()> {state} on_event={Callback::noop()} view={leptos::card_grid as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `CardGrid` to lay out a collection of cards without manually \
                   defining column counts per breakpoint. Pick a `size` (`GridSize::Normal` for \
                   `--card-grid-min`, `Wide` for text-heavy cards, or `Narrow` for compact cards \
                   that fit two abreast on phones) and optionally change the wrapper element with \
                   `tag` (`ul` by default, so children should be `li` elements such as `<Card \
                   tag=\"li\">`). Use the `card_grid(size)` class helper when styling an existing \
                   container directly. Adjust the controls below and copy the generated Yew \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("card_grid(size)", &card_grid(*size)) }
                { sample }
            </Demo>
        </Stack>
    }
}
