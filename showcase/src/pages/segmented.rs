use yew::prelude::*;

use super::leptos::toggles::segmented;
use super::reference::prose;
use crate::class;
use crate::code::CodeCard;
use crate::framework::{Framework, Island, use_framework};

use sockel_yew023::{Choice, ChoiceOption, Cluster, Gap, Stack, TabItem, Tabs};

/// The segmented settings, after the line that names the crate.
const SETUP: &str = r#"
    $segmented-thumb: accent,     // surface (the default) or accent
    $segmented-track: var(--bg),  // the app's --surface-2 by default
);"#;

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Light,
    Dark,
}

#[derive(Properties, PartialEq)]
struct FrameProps {
    theme: Theme,
}

impl Theme {
    fn name(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// Tabs `segmented` beside a Choice and a Choice of `multiple`, in one theme.
#[function_component]
fn Frame(props: &FrameProps) -> Html {
    let framework = use_framework();
    let theme = props.theme.name();
    let scope = match props.theme {
        Theme::Light => class::THEME_LIGHT,
        Theme::Dark => class::THEME_DARK,
    };
    let row = match framework {
        Framework::Yew023 => html! { <Row {theme} /> },
        Framework::Leptos08 => html! {
            <Island<&'static str, ()> state={theme} on_event={Callback::noop()}
                view={segmented as fn(_, _) -> _} />
        },
    };
    html! {
        <div class={classes!(class::SCOPE, scope)}>
            <Stack gap={Gap::Snug}>
                <span class={class::FRAME_LABEL}>{ theme }</span>
                { row }
            </Stack>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct RowProps {
    theme: &'static str,
}

#[function_component]
fn Row(props: &RowProps) -> Html {
    let theme = props.theme;
    let tab = use_state(|| AttrValue::from("profile"));
    let pick = use_state(|| AttrValue::from("nearest"));
    let mode = use_state(|| AttrValue::from("write"));
    let marks = use_state(|| vec![AttrValue::from("bold")]);
    let set = |state: &UseStateHandle<AttrValue>| {
        let state = state.clone();
        Callback::from(move |next: AttrValue| state.set(next))
    };
    let on_mark = {
        let marks = marks.clone();
        Callback::from(move |value: AttrValue| {
            let mut next = (*marks).clone();
            match next.iter().position(|v| *v == value) {
                Some(at) => {
                    next.remove(at);
                }
                None => next.push(value),
            }
            marks.set(next);
        })
    };
    let tabs = vec![
        TabItem::new("profile", "Profile"),
        TabItem::new("web", "Web"),
        TabItem::new("history", "History"),
    ];
    let steps = vec![
        ChoiceOption::new("nearest", "Nearest"),
        ChoiceOption::new("two", "Two steps"),
    ];
    let modes = vec![
        ChoiceOption::new("write", "Write"),
        ChoiceOption::new("preview", "Preview"),
    ];
    let styles = vec![
        ChoiceOption::new("bold", "Bold"),
        ChoiceOption::new("italic", "Italic"),
        ChoiceOption::new("code", "Code"),
    ];
    html! {
        <Cluster gap={Gap::Medium}>
            <Tabs label={format!("Segmented tabs, {theme}")} {tabs} segmented={true}
                value={(*tab).clone()} on_change={set(&tab)} />
            <Choice label={format!("Neighbours, {theme}")} options={steps}
                value={Some((*pick).clone())} on_change={set(&pick)} />
            <Choice label={format!("Editor, {theme}")} options={modes} small={true}
                value={Some((*mode).clone())} on_change={set(&mode)} />
            <Choice label={format!("Marks, {theme}")} options={styles} multiple={true}
                values={(*marks).clone()} on_change={on_mark} />
        </Cluster>
    }
}

/// Tabs `segmented` and Choice, one look in light and dark.
#[function_component]
pub fn SegmentedPage() -> Html {
    let package = use_framework().package();
    let setup = format!("// style/_sockel.scss\n@forward \"pkg:{package}\" with ({SETUP}");
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Tabs `segmented` and `Choice` are one control to the eye: a sunken track \
                   (`$segmented-track`) without an edge, the options in `--muted`, and the \
                   picked one a thumb. `$segmented-thumb: surface` (the default) raises a \
                   `--surface` thumb by `$shadow-raised` with its label in `--text`; `accent` \
                   makes it a solid `--accent` pill, and `$segmented-thumb-fill` names another \
                   fill. Tabs keep their roles and Choice its \
                   radio group, or its checkboxes with `multiple`, where each picked option is \
                   a thumb of its own.") }
            </p>
            <p class={class::PROSE}>
                { prose("Where the browser scopes anchors (`anchor-scope`), the thumb slides from \
                   one option to the next over `--motion`; elsewhere, under reduced motion or \
                   with `$omit: (\"tokens.motion\",)`, it jumps. A picked label keeps its \
                   weight, so no option grows when picked; `$segmented-weight` sets one, at \
                   the cost of that.") }
            </p>
            <Stack gap={Gap::Medium}>
                <Frame theme={Theme::Light} />
                <Frame theme={Theme::Dark} />
            </Stack>
            <CodeCard code={setup} />
        </Stack>
    }
}
