use yew::prelude::*;

use super::leptos::structures as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Gap, Panel, PanelGround, Seam, SeamAxis, Stack, Toolbar, ToolbarPart, ToolbarSpacer, use_width,
};

use crate::code::{El, each_in, snippet, snippet_in, text_node};
use crate::controls::{COUNTS, Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const GROUNDS: &[(&str, PanelGround)] = &[
    ("Sunk", PanelGround::Sunk),
    ("Tint", PanelGround::Tint),
    ("Bare", PanelGround::Bare),
];

const AXES: &[(&str, SeamAxis)] = &[("Columns", SeamAxis::Columns), ("Rows", SeamAxis::Rows)];

const SHARES: &[(&str, f64)] = &[
    ("0.35", 0.35),
    ("0.5", 0.5),
    ("0 (minimum)", 0.0),
    ("1 (maximum)", 1.0),
];

/// A button of the showcase's own, of one width whatever its state.
fn tool(label: String, disabled: bool, small: bool) -> Html {
    html! {
        <button type="button" {disabled}
            class={classes!(class::BUTTON, small.then_some(class::SMALL))}>
            <span class={class::LABEL_TEXT}>{ label }</span>
        </button>
    }
}

/// What the Toolbar band page's controls set.
#[derive(Clone, PartialEq)]
pub struct BandShown {
    pub band: bool,
    pub chrome: bool,
    pub search: bool,
    pub ruled: bool,
    pub disabled: bool,
    pub small: bool,
    pub count: usize,
    pub text: Text,
}

#[function_component]
pub fn ToolBandPage() -> Html {
    let framework = use_framework();
    let band = use_state(|| true);
    let chrome = use_state(|| true);
    let search = use_state(|| false);
    let ruled = use_state(|| true);
    let disabled = use_state(|| false);
    let small = use_state(|| false);
    let count = use_state(|| 3);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Toggle label="band" value={*band} on_change={bind(&band)} />
            <Toggle label="chrome" value={*chrome} on_change={bind(&chrome)} />
            <Toggle label="search" value={*search} on_change={bind(&search)} />
            <Toggle label="ruled" value={*ruled} on_change={bind(&ruled)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="Small buttons" value={*small} on_change={bind(&small)} />
            <Select<usize> label="Buttons per part" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Labels" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let part = |name: &str, ruled: bool| -> Html {
        html! {
            <ToolbarPart {ruled}>
                { for (1..=*count).map(|n| tool(text.of(&format!("{name} {n}")), *disabled, *small)) }
            </ToolbarPart>
        }
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("Toolbar")
            .text("label", "Showcase band")
            .flag("band", *band)
            .flag("chrome", *chrome)
            .flag("search", *search)
            .child(El::new("ToolbarPart").line_if(
                *count > 0,
                each_in(framework, "view", "button", *count, "button"),
            ))
            .child(El::new("ToolbarPart").flag("ruled", *ruled).line_if(
                *count > 0,
                each_in(framework, "edit", "button", *count, "button"),
            ))
            .line("<ToolbarSpacer />")
            .child(El::new("ToolbarPart").line_if(
                *count > 0,
                each_in(framework, "end", "button", *count, "button"),
            )),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Set `band=true` on `Toolbar` to allow controls to wrap cleanly across \
                   multiple lines, and group related controls inside `ToolbarPart` so wrapping \
                   happens between groups first. Pass `ruled=true` on a `ToolbarPart` to draw a \
                   divider before it on screens wider than a phone, and insert `ToolbarSpacer` to \
                   push trailing parts to the far end. Set `chrome=true` for a surface background \
                   with a bottom rule (`--band-chrome-ground`), `search=true` for smaller filter \
                   typography (`--band-search-text`), or call `classes()` on `ToolbarProps` and \
                   `ToolbarPartProps` for custom markup. Try the controls below \
                   and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Toolbar label="Showcase band" band={*band} chrome={*chrome} search={*search}>
                            { part("View", false) }
                            { part("Edit", *ruled) }
                            <ToolbarSpacer />
                            { part("End", *ruled) }
                        </Toolbar>
                    },
                    Framework::Leptos08 => {
                        let state = BandShown {
                            band: *band,
                            chrome: *chrome,
                            search: *search,
                            ruled: *ruled,
                            disabled: *disabled,
                            small: *small,
                            count: *count,
                            text: *text,
                        };
                        html! {
                            <Island<BandShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::tool_band as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

/// What the Panel page's controls set.
#[derive(Clone, PartialEq)]
pub struct PanelShown {
    pub ground: PanelGround,
    pub line: bool,
    pub centered: bool,
    pub small: bool,
    pub disabled: bool,
    pub count: usize,
    pub text: Text,
}

#[function_component]
pub fn PanelPage() -> Html {
    let framework = use_framework();
    let ground = use_state(|| PanelGround::Sunk);
    let line = use_state(|| false);
    let centered = use_state(|| false);
    let small = use_state(|| false);
    let disabled = use_state(|| false);
    let count = use_state(|| 3);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<PanelGround> label="ground" options={GROUNDS} value={*ground} on_change={bind(&ground)} />
            <Toggle label="line" value={*line} on_change={bind(&line)} />
            <Toggle label="centered" value={*centered} on_change={bind(&centered)} />
            <Toggle label="small" value={*small} on_change={bind(&small)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Select<usize> label="Fields" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Labels" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("Panel")
            .text("label", "Filters")
            .variant("ground", *ground)
            .flag("line", *line)
            .flag("centered", *centered)
            .flag("small", *small)
            .line_if(
                *count > 0,
                each_in(framework, "filters", "filter", *count, "field"),
            ),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Panel` to group filter controls or a compact form in a container \
                   that hugs its contents without exceeding the column width. Choose a `ground` \
                   (`PanelGround::Sunk` for a recessed surface, `Tint` for an accent-tinted \
                   pill, or `Bare` for spacing without background or border), set `line=true` to \
                   arrange items in a wrapping row instead of a column, `centered=true` to centre \
                   the panel horizontally, and `small=true` for `--text-sm` typography. Pass \
                   `label` to expose an accessible `group` name, or call `classes()` on `PanelProps` for \
                   custom markup. Use the controls below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Panel label="Filters" ground={*ground} line={*line} centered={*centered} small={*small}>
                            { for (1..=*count).map(|n| html! {
                                <label class={class::CONTROL_LABEL}>
                                    <input type="checkbox" disabled={*disabled} />
                                    { " " }{ text.of(&format!("Filter {n}")) }
                                </label>
                            }) }
                        </Panel>
                    },
                    Framework::Leptos08 => {
                        let state = PanelShown {
                            ground: *ground,
                            line: *line,
                            centered: *centered,
                            small: *small,
                            disabled: *disabled,
                            count: *count,
                            text: *text,
                        };
                        html! {
                            <Island<PanelShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::panel as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

/// What the seam page's controls set.
#[derive(Clone, PartialEq)]
pub struct SeamShown {
    pub axis: SeamAxis,
    pub at: f64,
    pub min: f64,
    pub max: f64,
    pub text: Text,
}

/// What the seam told.
pub enum SeamTold {
    Changed(f64),
    Settled(f64),
}

#[function_component]
pub fn SeamPage() -> Html {
    let framework = use_framework();
    let axis = use_state(|| SeamAxis::Columns);
    let at = use_state(|| 0.35);
    let settled = use_state(|| 0.35);
    let narrowed = use_state(|| false);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<SeamAxis> label="axis" options={AXES} value={*axis} on_change={bind(&axis)} />
            <Select<f64> label="at" options={SHARES} value={*at} on_change={bind(&at)} />
            <Toggle label="min 0.25, max 0.75" value={*narrowed} on_change={bind(&narrowed)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <span class={classes!(class::CONTROL_LABEL, sockel_yew023::class::NUMERIC)}>
                { format!("Settled at {:.2}", *settled) }
            </span>
        </>
    };

    let (min, max) = if *narrowed { (0.25, 0.75) } else { (0.0, 1.0) };
    let (state, value, on_change) = match framework {
        Framework::Yew023 => ("let at = use_state(|| 0.35);", "*at", "bind(&at)"),
        Framework::Leptos08 => (
            "let at = RwSignal::new(0.35);",
            "at",
            "move |share| at.set(share)",
        ),
    };
    let pane = |name: &str| {
        let text = text.of(name);
        match framework {
            Framework::Yew023 => format!("html! {{ {} }}", text_node(&text)),
            Framework::Leptos08 => format!("|| {text:?}"),
        }
    };
    let code = snippet_in(
        framework,
        &[state.to_owned()],
        El::new("Seam")
            .expr("at", value)
            .expr("on_change", on_change)
            .variant("axis", *axis)
            .expr_if(*narrowed, "min", "0.25")
            .expr_if(*narrowed, "max", "0.75")
            .expr("start", pane("Start pane"))
            .expr("end", pane("End pane")),
    );
    let sample = match framework {
        Framework::Yew023 => html! {
            <Seam class={class::SEAM_BOX} at={*at} on_change={bind(&at)}
                on_settle={bind(&settled)} axis={*axis} {min} {max}
                start={html! { <div class={class::SAMPLE}>{ text.of("Start pane") }</div> }}
                end={html! { <div class={class::SAMPLE}>{ text.of("End pane") }</div> }} />
        },
        Framework::Leptos08 => {
            let state = SeamShown {
                axis: *axis,
                at: *at,
                min,
                max,
                text: *text,
            };
            let (at, settled) = (at.clone(), settled.clone());
            let on_event = Callback::from(move |told: SeamTold| match told {
                SeamTold::Changed(share) => at.set(share),
                SeamTold::Settled(share) => settled.set(share),
            });
            html! {
                <Island<SeamShown, SeamTold> {state} {on_event}
                    view={leptos::seam as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Seam` to let users resize two neighbouring panes passed via `start` \
                   and `end`. Control the split with `at` (the first pane's share from `0.0` to \
                   `1.0`) and `on_change` (throttled to at most once per animation frame during \
                   drags), and use `on_settle` to persist the ratio once a drag or key press \
                   finishes. Choose `axis` (`SeamAxis::Columns` or `SeamAxis::Rows`), clamp the \
                   range with `min` and `max` (each pane also honours `--seam-min` so neither \
                   collapses), set `reset` for the double-click target (default `0.5`), and pass \
                   `label` for the divider's accessible name. Try dragging or using the controls \
                   below, then copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}

#[derive(Properties, PartialEq)]
struct MeasuredProps {
    text: Text,
}

/// Its own node, as the demo shows it in both frames.
#[function_component]
fn Measured(props: &MeasuredProps) -> Html {
    let node = use_node_ref();
    let width = use_width(&node);

    html! {
        <Stack gap={Gap::Snug}>
            <div ref={node} class={class::SAMPLE}>{ props.text.of("Measured") }</div>
            <span class={classes!(class::READOUT, sockel_yew023::class::NUMERIC)}>
                { format!("{width:.0}px wide") }
            </span>
        </Stack>
    }
}

#[function_component]
pub fn WidthPage() -> Html {
    let text = use_state(|| Text::Short);

    let controls = html! {
        <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
    };

    let code = snippet(
        &[
            "let node = use_node_ref();".to_owned(),
            "let width = use_width(&node);".to_owned(),
        ],
        El::new("div")
            .expr("ref", "node")
            .line("{ format!(\"{width:.0}px wide\") }"),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Call `use_width(&node)` with a `NodeRef` attached to any element to \
                   read its current border-box width in CSS pixels. It returns `0.0` until the \
                   first measurement, then emits a new value at most once per animation frame \
                   and only when the width actually changes, avoiding redundant re-renders during \
                   drags or window resizes. If the element mounts later (such as inside a portal) \
                   or is replaced, the observer automatically reattaches. Drag the resize corner \
                   of the narrow frame below to watch the width update, and copy the snippet from \
                   the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <Measured text={*text} />
            </Demo>
        </Stack>
    }
}
