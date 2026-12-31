use yew::prelude::*;

use sockel_yew023::{
    BrandLogo, Button, ButtonVariant, Card, CardGrid, Choice, ChoiceOption, Cluster, ColorOption,
    ColorSelect, Count, Field, Gap, Inset, Pill, Stack, Switch, TextInput, Tone,
};

use super::brand_logo::{INVERTOCAT_BLACK, INVERTOCAT_WHITE};
use super::fields::use_control_id;
use super::mask_icon::data_url;
use super::reference::prose;
use crate::class;
use crate::code::CodeCard;
use crate::controls::{Toggle, section_head};

const DOCS: &str = "https://docs.rs/sockel-yew023";
const REPOSITORY: &str = "https://github.com/udoprog/sockel";

/// Key reasons to use Sockel, shown as summary cards on the intro page.
const STRENGTHS: &[(&str, &str)] = &[
    (
        "No layout jitter",
        "Every component reserves room for its active and busy states, so showing a \
         spinner, growing a counter, or revealing a validation error does not shift \
         the rest of the page.",
    ),
    (
        "Your colours",
        "Sockel does not impose a colour palette. It reads your app's CSS custom \
         properties for background, surface, text, border, and accent colours, while \
         providing consistent spacing, type, and size scales.",
    ),
    (
        "Pay for what you use",
        "Each component lives behind a Cargo feature that gates both its Rust code \
         and its Sass. trug compiles only the enabled components alongside your own \
         stylesheets into a single CSS bundle.",
    ),
];

/// Starter setup for a small Yew app using Sockel.
const GETTING_STARTED: &str = r#"# Cargo.toml
[dependencies]
sockel-yew023 = { version = "0.27", default-features = false, features = ["button", "layout"] }
yew = { version = "0.23", features = ["csr"] }

<!-- index.html -->
<link data-trug rel="rust" href="Cargo.toml" />
<link data-trug rel="scss" href="style/_index.scss" />

// style/_sockel.scss
@forward "pkg:sockel-yew023";

// style/_index.scss
@use "sockel" as p;

// src/main.rs
use yew::prelude::*;

#[function_component]
fn App() -> Html {
    let busy = use_state(|| false);
    let onclick = { let busy = busy.clone(); Callback::from(move |_| busy.set(true)) };

    html! {
        <sockel_yew023::Stack>
            <sockel_yew023::Button busy={*busy} {onclick}>{ "Save" }</sockel_yew023::Button>
        </sockel_yew023::Stack>
    }
}"#;

/// The landing page: what sockel is, two demos to play with, and how to
/// start.
#[function_component]
pub fn IntroPage() -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { "Sockel is a library of components for Yew and Leptos, designed to stay visually steady as \
                   content and state change. When a button starts loading, a badge count \
                   grows, or a form field shows an error, neighbouring elements stay in place \
                   instead of jumping around under the user's pointer." }
            </p>
            <Cluster>
                <Button variant={ButtonVariant::Primary} href={DOCS}>{ "Read the docs" }</Button>
                <Button href={REPOSITORY} icon={html! {
                    <BrandLogo src={data_url(INVERTOCAT_BLACK)} dark={data_url(INVERTOCAT_WHITE)} alt="" />
                }}>{ "Source on GitHub" }</Button>
            </Cluster>
            <CardGrid>
                { for STRENGTHS.iter().map(|(title, text)| html! {
                    <Card tag="li" inset={Inset::Compact}>
                        <Stack gap={Gap::Snug}>
                            <strong>{ *title }</strong>
                            <span class={class::MUTED}>{ *text }</span>
                        </Stack>
                    </Card>
                }) }
            </CardGrid>
            <Compare />
            <Playground />
            { section_head("intro", "Getting started") }
            <p class={class::PROSE}>
                { prose("Add `sockel-yew023` with the component features you need (`sockel-leptos08` for Leptos), link `style/_index.scss` \
                   from `index.html` for trug to compile with sockel's Sass, and build with \
                   `trug build`. Copy the starter template from the Code panel below, \
                   then browse the sidebar for each component's props or visit docs.rs for \
                   full API and theming guides.") }
            </p>
            <CodeCard code={GETTING_STARTED} />
        </Stack>
    }
}

/// Toggles one state of the compare demo.
fn flip(state: &UseStateHandle<bool>) -> Callback<bool> {
    let state = state.clone();
    Callback::from(move |on| state.set(on))
}

/// The same three states shown with plain markup and with sockel's
/// components, side by side.
#[function_component]
fn Compare() -> Html {
    let busy = use_state(|| false);
    let many = use_state(|| false);
    let error = use_state(|| false);

    let all = {
        let (busy, many, error) = (busy.clone(), many.clone(), error.clone());
        let next = !(*busy && *many && *error);
        Callback::from(move |_: MouseEvent| {
            busy.set(next);
            many.set(next);
            error.set(next);
        })
    };

    let state = State {
        busy: *busy,
        count: if *many { 1024 } else { 7 },
        error: *error,
    };

    html! {
        <Stack gap={Gap::Loose}>
            { section_head("intro", "Without and with Sockel") }
            <p class={class::PROSE}>
                { "Toggle the states below and watch the outlined neighbouring labels. On the \
                   left, plain HTML shifts whenever the button text grows, the unread count \
                   gets wider, or the error message appears. On the right, the Sockel \
                   components keep their dimensions so nothing else moves." }
            </p>
            <Card inset={Inset::Compact}>
                <Cluster gap={Gap::Loose}>
                    <Toggle label="Saving" value={*busy} on_change={flip(&busy)} />
                    <Toggle label="1,024 unread" value={*many} on_change={flip(&many)} />
                    <Toggle label="Email error" value={*error} on_change={flip(&error)} />
                    <Button variant={ButtonVariant::Primary} onclick={all}>{ "Toggle all" }</Button>
                </Cluster>
            </Card>
            <div class={class::FRAMES}>
                <section class={classes!(class::FRAME, class::WIDE)} aria-label="Without Sockel">
                    <span class={class::FRAME_LABEL}>{ "Without Sockel" }</span>
                    <Naive {state} />
                </section>
                <section class={classes!(class::FRAME, class::WIDE)} aria-label="With Sockel">
                    <span class={class::FRAME_LABEL}>{ "With Sockel" }</span>
                    <Held {state} />
                </section>
            </div>
        </Stack>
    }
}

#[derive(Clone, Copy, PartialEq)]
struct State {
    busy: bool,
    count: u32,
    error: bool,
}

#[derive(Properties, PartialEq)]
struct StateProps {
    state: State,
}

/// A neighbour whose place shows whether anything moved.
fn neighbour(text: &str) -> Html {
    html! { <span class={classes!(class::SAMPLE, class::OUTLINED)}>{ text.to_owned() }</span> }
}

/// The states with plain markup: each changes its box.
#[function_component]
fn Naive(props: &StateProps) -> Html {
    let s = props.state;
    let id = use_control_id();
    let email = use_state(|| AttrValue::Static("ada@"));
    let on_input = {
        let email = email.clone();
        Callback::from(move |v: String| email.set(v.into()))
    };

    html! {
        <Stack>
            <Cluster>
                <button type="button" class={classes!(class::BUTTON, class::PRIMARY)}>
                    { if s.busy { "Saving the draft…" } else { "Save" } }
                </button>
                { neighbour("Cancel") }
            </Cluster>
            <Cluster>
                <span>{ "Inbox" }</span>
                <span class={class::CHIP}>{ format_count(s.count) }</span>
                { neighbour("Archive") }
            </Cluster>
            <Stack gap={Gap::Snug}>
                <label for={id.clone()} class={class::CONTROL_LABEL}>{ "Email" }</label>
                <TextInput id={id} value={(*email).clone()} {on_input} />
                if s.error {
                    <span class={class::CONTROL_LABEL}>{ "Please enter a valid email address." }</span>
                }
            </Stack>
            { neighbour("Next field") }
        </Stack>
    }
}

/// The states with sockel's components: each keeps its box.
#[function_component]
fn Held(props: &StateProps) -> Html {
    let s = props.state;
    let id = use_control_id();
    let email = use_state(|| AttrValue::Static("ada@"));
    let on_input = {
        let email = email.clone();
        Callback::from(move |v: String| email.set(v.into()))
    };
    let error = s
        .error
        .then(|| html! { "Please enter a valid email address." });

    html! {
        <Stack>
            <Cluster>
                <Button variant={ButtonVariant::Primary} busy={s.busy}>{ "Save" }</Button>
                { neighbour("Cancel") }
            </Cluster>
            <Cluster>
                <span>{ "Inbox" }</span>
                <Count value={s.count} />
                { neighbour("Archive") }
            </Cluster>
            <Field id={id.clone()} label={html! { "Email" }} {error} reserve_error=true>
                <TextInput id={id} value={(*email).clone()} {on_input} />
            </Field>
            { neighbour("Next field") }
        </Stack>
    }
}

/// A count as plain markup writes it, every digit shown.
fn format_count(count: u32) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The colours a theme sets, as sockel reads them.
#[derive(Clone, Copy, PartialEq)]
struct Palette {
    bg: &'static str,
    surface: &'static str,
    text: &'static str,
    muted: &'static str,
    border: &'static str,
    accent: &'static str,
    on_accent: &'static str,
    scheme: &'static str,
}

const PRESETS: &[(&str, Palette)] = &[
    (
        "Paper",
        Palette {
            bg: "#f6f6f8",
            surface: "#ffffff",
            text: "#1b1b22",
            muted: "#62626e",
            border: "#d9d9e0",
            accent: "#6d3fc0",
            on_accent: "#ffffff",
            scheme: "light",
        },
    ),
    (
        "Forest",
        Palette {
            bg: "#e8f4f1",
            surface: "#fbfffe",
            text: "#10302a",
            muted: "#4d6b64",
            border: "#a8cfc6",
            accent: "#0f7a66",
            on_accent: "#ffffff",
            scheme: "light",
        },
    ),
    (
        "Ember",
        Palette {
            bg: "#2a1a12",
            surface: "#38241a",
            text: "#f6e7dd",
            muted: "#c9a994",
            border: "#5c3d2e",
            accent: "#f0955c",
            on_accent: "#2a1a12",
            scheme: "dark",
        },
    ),
    (
        "Night",
        Palette {
            bg: "#0f1420",
            surface: "#182033",
            text: "#e6ecf7",
            muted: "#94a1bb",
            border: "#2b3650",
            accent: "#5aa9ff",
            on_accent: "#0f1420",
            scheme: "dark",
        },
    ),
];

fn accents() -> Vec<ColorOption> {
    vec![
        ColorOption::new("#6d3fc0", "Violet"),
        ColorOption::new("#d92d20", "Red"),
        ColorOption::new("#dc8a00", "Orange"),
        ColorOption::new("#12a150", "Green"),
        ColorOption::new("#0f7a66", "Teal"),
        ColorOption::new("#175cd3", "Blue"),
        ColorOption::new("#d444a0", "Pink"),
        ColorOption::new("#5aa9ff", "Sky"),
        ColorOption::new("#f0955c", "Peach"),
    ]
}

/// A frame of components under colours the visitor picks.
#[function_component]
fn Playground() -> Html {
    let preset = use_state(|| AttrValue::Static("Paper"));
    let accent = use_state(|| None::<AttrValue>);
    let notify = use_state(|| true);
    let period = use_state(|| AttrValue::Static("week"));
    let name = use_state(|| AttrValue::Static("Release notes"));
    let id = use_control_id();

    let palette = PRESETS
        .iter()
        .find(|(name, _)| *name == preset.as_str())
        .map_or(PRESETS[0].1, |(_, p)| *p);
    let chosen = (*accent)
        .clone()
        .unwrap_or(AttrValue::Static(palette.accent));
    let style = format!(
        "--bg: {}; --surface: {}; --text: {}; --muted: {}; \
         --border: {}; --accent: {chosen}; --on-accent: {}; color-scheme: {}",
        palette.bg,
        palette.surface,
        palette.text,
        palette.muted,
        palette.border,
        palette.on_accent,
        palette.scheme,
    );

    let on_preset = {
        let (preset, accent) = (preset.clone(), accent.clone());
        Callback::from(move |v: AttrValue| {
            preset.set(v);
            accent.set(None);
        })
    };
    let on_accent = {
        let accent = accent.clone();
        Callback::from(move |v: AttrValue| accent.set(Some(v)))
    };
    let presets: Vec<ChoiceOption> = PRESETS
        .iter()
        .map(|(name, _)| ChoiceOption::new(*name, *name))
        .collect();
    let periods = vec![
        ChoiceOption::new("day", "Day"),
        ChoiceOption::new("week", "Week"),
        ChoiceOption::new("month", "Month"),
    ];
    let on_name = {
        let name = name.clone();
        Callback::from(move |v: String| name.set(v.into()))
    };
    let name_error = name
        .trim()
        .is_empty()
        .then(|| html! { "Please enter a name." });

    html! {
        <Stack gap={Gap::Loose}>
            { section_head("intro", "Bring your own colours") }
            <p class={class::PROSE}>
                { "Sockel inherits its colours from your app rather than shipping a fixed \
                   palette. Pick a preset theme or accent colour below to see the components \
                   update immediately through CSS custom properties. You can also switch the \
                   entire documentation site between light and dark mode using the Theme \
                   selector in the sidebar." }
            </p>
            <Card inset={Inset::Compact}>
                <Cluster gap={Gap::Loose}>
                    <Choice label="Theme" options={presets} value={Some((*preset).clone())} on_change={on_preset} />
                    <ColorSelect label="Accent" options={accents()} value={Some(chosen.clone())}
                        on_change={on_accent} custom={Some(AttrValue::Static("Custom"))} columns={3} />
                </Cluster>
            </Card>
            <div class={class::SCOPE} {style}>
                <Stack>
                    <Cluster>
                        <Button variant={ButtonVariant::Primary}>{ "Publish" }</Button>
                        <Button>{ "Preview" }</Button>
                        <Pill tone={Tone::Accent}>{ "Draft" }</Pill>
                        <Pill tone={Tone::Success}>{ "Saved" }</Pill>
                        <Count value={3} />
                    </Cluster>
                    <Cluster gap={Gap::Loose}>
                        <Switch on={*notify} on_change={flip(&notify)}>{ "Notify me" }</Switch>
                        <Choice label="Digest" options={periods} value={Some((*period).clone())}
                            on_change={{
                                let period = period.clone();
                                Callback::from(move |v| period.set(v))
                            }} />
                    </Cluster>
                    <Field id={id.clone()} label={html! { "Name" }} error={name_error} reserve_error=true>
                        <TextInput id={id} value={(*name).clone()} on_input={on_name} />
                    </Field>
                </Stack>
            </div>
        </Stack>
    }
}

#[cfg(test)]
mod tests {
    use super::format_count;

    #[test]
    fn counts_are_grouped_by_thousands() {
        assert_eq!(format_count(7), "7");
        assert_eq!(format_count(1024), "1,024");
        assert_eq!(format_count(1_234_567), "1,234,567");
    }
}
