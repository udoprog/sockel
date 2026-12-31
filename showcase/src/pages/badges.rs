use yew::prelude::*;

use super::leptos::badges as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Badge, BadgeFace, Cluster, Count, Dot, Gap, Glyph, Icon, Pill, PillFace, Stack, StatusLabel,
    Tone, count, count_text, dot, status_label,
};

use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const TONES: &[(&str, Tone)] = &[
    ("Neutral", Tone::Neutral),
    ("Accent", Tone::Accent),
    ("Success", Tone::Success),
    ("Warning", Tone::Warning),
    ("Danger", Tone::Danger),
    ("Busy", Tone::Busy),
    ("Unset", Tone::Unset),
];

/// What the Pill page's controls set.
#[derive(Clone, PartialEq)]
pub struct PillShown {
    pub tone: Tone,
    pub text: Text,
    pub plain: bool,
    pub icon: bool,
    pub button: bool,
    pub disabled: bool,
}

#[function_component]
pub fn PillPage() -> Html {
    let framework = use_framework();
    let tone = use_state(|| Tone::Success);
    let text = use_state(|| Text::Short);
    let plain = use_state(|| false);
    let icon = use_state(|| false);
    let button = use_state(|| false);
    let disabled = use_state(|| false);
    let clicks = use_state(|| 0u32);

    let controls = html! {
        <>
            <Select<Tone> label="Tone" options={TONES} value={*tone} on_change={bind(&tone)} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="plain" value={*plain} on_change={bind(&plain)} />
            <Toggle label="icon (in place of the dot)" value={*icon} on_change={bind(&icon)} />
            <Toggle label="onclick (a button)" value={*button} on_change={bind(&button)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };
    let onclick = (*button).then(|| {
        let clicks = clicks.clone();
        Callback::from(move |_: MouseEvent| clicks.set(*clicks + 1))
    });

    let label = text.of("Synced");
    let code = snippet_in(
        framework,
        &[],
        El::new("Pill")
            .variant("tone", *tone)
            .flag("plain", *plain)
            .expr_if(
                *icon,
                "icon",
                match framework {
                    Framework::Yew023 => "html! { <Icon glyph={Glyph::Check} /> }",
                    Framework::Leptos08 => "|| view! { <Icon glyph=Glyph::Check /> }",
                },
            )
            .expr_if(
                *button,
                match framework {
                    Framework::Yew023 => "onclick",
                    Framework::Leptos08 => "on_click",
                },
                match framework {
                    Framework::Yew023 => "onclick",
                    Framework::Leptos08 => "on_click",
                },
            )
            .flag("disabled", *button && *disabled)
            .line_if(!label.is_empty(), text_node(&label)),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Pill` for short status tags, categories, or compact metadata labels. \
                   Set `tone` (`Tone::Neutral`, `Accent`, `Success`, `Warning`, `Danger`, `Busy`, \
                   or `Unset`) to colour the tint and leading dot, pass `plain` to omit the dot, \
                   or pass `icon` to replace the dot with an icon. Add `onclick` (and optionally \
                   `disabled`) to render the pill as an interactive button without changing its \
                   size, or call `PillFace::default().tone(tone).plain(plain).button(button).classes()` if you need the classes \
                   on your own element. \
                   Try the controls below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("PillFace::default().tone(tone).plain(plain).button(button).classes() → \"{}\"", PillFace::default().tone(*tone).plain(*plain || *icon).button(*button).classes().to_string()) }
                </code>
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster>
                            <Pill tone={*tone} plain={*plain} {onclick} disabled={*disabled}
                                icon={icon.then(|| html! { <Icon glyph={Glyph::Check} /> })}>
                                { text.of("Synced") }
                            </Pill>
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = PillShown {
                            tone: *tone,
                            text: *text,
                            plain: *plain,
                            icon: *icon,
                            button: *button,
                            disabled: *disabled,
                        };
                        let on_event = {
                            let clicks = clicks.clone();
                            Callback::from(move |()| clicks.set(*clicks + 1))
                        };
                        html! {
                            <Island<PillShown, ()> {state} {on_event}
                                view={leptos::pill as fn(_, _) -> _} />
                        }
                    }
                } }
                <span class={class::CONTROL_LABEL}>{ format!("Clicked {} times", *clicks) }</span>
            </Demo>
        </Stack>
    }
}

/// What the Badge page's controls set.
#[derive(Clone, PartialEq)]
pub struct BadgeShown {
    pub tone: Tone,
    pub text: Text,
    pub solid: bool,
    pub corner: bool,
    pub on: bool,
    pub label: bool,
}

#[function_component]
pub fn BadgePage() -> Html {
    let framework = use_framework();
    let tone = use_state(|| Tone::Neutral);
    let text = use_state(|| Text::Short);
    let solid = use_state(|| false);
    let corner = use_state(|| false);
    let on = use_state(|| true);
    let label = use_state(|| false);

    let controls = html! {
        <>
            <Select<Tone> label="Tone" options={TONES} value={*tone} on_change={bind(&tone)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="solid" value={*solid} on_change={bind(&solid)} />
            <Toggle label="corner" value={*corner} on_change={bind(&corner)} />
            <Toggle label="Dot on" value={*on} on_change={bind(&on)} />
            <Toggle label="Dot label" value={*label} on_change={bind(&label)} />
        </>
    };

    let figure = text.of("3");
    let code = snippet_in(
        framework,
        &[],
        El::new("")
            .child(
                El::new("Badge")
                    .variant("tone", *tone)
                    .flag("solid", *solid)
                    .flag("corner", *corner)
                    .line_if(!figure.is_empty(), text_node(&figure)),
            )
            .child(
                El::new("Dot")
                    .variant("tone", *tone)
                    .expr_if(!*on, "on", "false")
                    .text_if(*label, "label", "Online"),
            ),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Badge` for a compact count or short label, and `Dot` for a minimal \
                   on/off status indicator. On `Badge`, choose a `tone`, set `solid` for a filled \
                   background, or set `corner` to anchor it over the top corner of a positioned \
                   parent such as an icon or tab. On `Dot`, toggle `on` (enabled by default) \
                   between a filled circle and a hollow ring of the exact same size, and pass \
                   `label` whenever screen readers should announce the status instead of treating \
                   it as decorative. Experiment with the controls below and copy the generated \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("BadgeFace::default().tone(tone).solid(solid).corner(corner).classes() → \"{}\"", BadgeFace::default().tone(*tone).solid(*solid).corner(*corner).classes().to_string()) }
                </code>
                <code class={class::CLASS_CALL}>
                    { format!("dot(tone, on) → \"{}\"", dot(*tone, *on).to_string()) }
                </code>
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster>
                            <span class={class::ANCHOR}>
                                { "Inbox" }
                                <Badge tone={*tone} solid={*solid} corner={*corner}>{ text.of("3") }</Badge>
                            </span>
                            <Dot tone={*tone} on={*on} label={(*label).then(|| AttrValue::from("Online"))} />
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = BadgeShown {
                            tone: *tone,
                            text: *text,
                            solid: *solid,
                            corner: *corner,
                            on: *on,
                            label: *label,
                        };
                        html! {
                            <Island<BadgeShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::badge as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

const VALUES: &[(&str, u32)] = &[
    ("0", 0),
    ("7", 7),
    ("42", 42),
    ("99", 99),
    ("100", 100),
    ("1000", 1000),
];

const MAXES: &[(&str, u32)] = &[("9", 9), ("99", 99), ("999", 999)];

/// What the Count page's controls set.
#[derive(Clone, PartialEq)]
pub struct CountShown {
    pub value: u32,
    pub max: u32,
    pub hide_zero: bool,
}

#[function_component]
pub fn CountPage() -> Html {
    let framework = use_framework();
    let value = use_state(|| 7u32);
    let max = use_state(|| 99u32);
    let hide_zero = use_state(|| false);

    let controls = html! {
        <>
            <Select<u32> label="Value" options={VALUES} value={*value} on_change={bind(&value)} />
            <Select<u32> label="Max" options={MAXES} value={*max} on_change={bind(&max)} />
            <Toggle label="hide_zero" value={*hide_zero} on_change={bind(&hide_zero)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("Count")
            .expr("value", value.to_string())
            .expr_if(*max != 99, "max", max.to_string())
            .flag("hide_zero", *hide_zero),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Count` next to labels, tabs, or filter items when a numeric tally \
                   changes live. Pass `value` and set `max` (default `99`, showing `99+` above \
                   that) so the component reserves enough width for all digits and a plus sign, \
                   preventing neighbouring text from shifting as numbers grow. Enable `hide_zero` \
                   to hide the figure at zero while keeping its space, or set `inherit` when \
                   placing a count inside a coloured or selected control so it matches its \
                   parent's text colour. Adjust the controls below and copy the generated \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("count(value, hide_zero) → \"{}\"; count_text → \"{}\"",
                        count(*value, *hide_zero).to_string(), count_text(*value, *max)) }
                </code>
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster>
                            <span>{ "Notices" }</span>
                            <Count value={*value} max={*max} hide_zero={*hide_zero} />
                            <span>{ "beside it (stays put as the count changes)" }</span>
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = CountShown {
                            value: *value,
                            max: *max,
                            hide_zero: *hide_zero,
                        };
                        html! {
                            <Island<CountShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::count as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Save {
    Idle,
    Saving,
    Saved,
    Failed,
}

const SAVES: &[(&str, Save)] = &[
    ("Idle", Save::Idle),
    ("Saving", Save::Saving),
    ("Saved", Save::Saved),
    ("Failed", Save::Failed),
];

/// What the StatusLabel page's controls set.
#[derive(Clone, PartialEq)]
pub struct StatusShown {
    pub current: Option<usize>,
    pub tone: Tone,
    pub spinner: bool,
    pub busy: bool,
    pub pill: bool,
}

#[function_component]
pub fn StatusLabelPage() -> Html {
    let framework = use_framework();
    let state = use_state(|| Save::Saving);
    let spinner = use_state(|| true);
    let pill_on = use_state(|| false);

    let controls = html! {
        <>
            <Select<Save> label="State" options={SAVES} value={*state} on_change={bind(&state)} />
            <Toggle label="spinner (a slot)" value={*spinner} on_change={bind(&spinner)} />
            <Toggle label="pill" value={*pill_on} on_change={bind(&pill_on)} />
        </>
    };

    let (current, tone) = match *state {
        Save::Idle => (None, Tone::Neutral),
        Save::Saving => (Some(0), Tone::Busy),
        Save::Saved => (Some(1), Tone::Success),
        Save::Failed => (Some(2), Tone::Danger),
    };
    let states = vec![
        AttrValue::from("Loading..."),
        AttrValue::from("Saved"),
        AttrValue::from("Not saved, change reverted"),
    ];

    let code = snippet_in(
        framework,
        &[format!(
            "let states = [\"Loading...\", \"Saved\", \"Not saved, change reverted\"].map({}).to_vec();",
            match framework {
                Framework::Yew023 => "AttrValue::from",
                Framework::Leptos08 => "str::to_owned",
            }
        )],
        El::new("StatusLabel")
            .expr("states", "states")
            .expr_if(
                current.is_some() || framework == Framework::Yew023,
                "current",
                match framework {
                    Framework::Yew023 => format!("{current:?}"),
                    Framework::Leptos08 => current.unwrap_or_default().to_string(),
                },
            )
            .variant("tone", tone)
            .flag("spinner", *spinner)
            .flag("busy", *state == Save::Saving)
            .flag("pill", *pill_on),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `StatusLabel` for live status readouts such as \"Loading...\", \
                   \"Saved\", or \"Failed\" that sit inline next to other controls. Pass every \
                   possible message in `states` and select the active one with `current` (or \
                   `None` to hide all text while keeping the width), so the label always stays as \
                   wide as its longest message. Set `tone` for semantic colouring, enable `spinner` \
                   to reserve a leading spinner slot that activates with `busy`, and set `pill` to \
                   render it with pill styling. Use the controls below to switch states and copy \
                   the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("status_label(tone, pill) → \"{}\"", status_label(tone, *pill_on).to_string()) }
                </code>
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster>
                            <StatusLabel {states} {current} {tone} spinner={*spinner}
                                busy={*state == Save::Saving} pill={*pill_on} />
                            <span>{ "beside it (stays put as the state changes)" }</span>
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = StatusShown {
                            current,
                            tone,
                            spinner: *spinner,
                            busy: *state == Save::Saving,
                            pill: *pill_on,
                        };
                        html! {
                            <Island<StatusShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::status_label as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}
