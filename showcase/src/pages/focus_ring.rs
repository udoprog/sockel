use yew::prelude::*;

use super::reference::prose;
use crate::class;
use crate::code::CodeCard;

use sockel_yew023::{
    Button, ButtonVariant, Checkbox, ChipToggle, Cluster, Gap, Stack, TabItem, Tabs,
};

/// How an app opts into the halo.
const SETUP: &str = r#"// style/_sockel.scss
@forward "pkg:sockel-yew023" with (
    $focus-ring-style: halo,     // outline (the default) or halo
    $focus-halo-width: 3px,
    $focus-halo-strength: 75%,   // of --focus-ring-color
    $input-halo-strength: 30%,   // the same on a text field
);

// style/_index.scss: the app's own controls follow the same setting
@use "sockel" as p;

.app-toggle {
    @include p.focus-ring;
}

.app-search:focus-within {
    @include p.focus-ring-mark($strength: p.$input-halo);
}"#;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Outline,
    Halo,
}

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Light,
    Dark,
}

#[derive(Properties, PartialEq)]
struct FrameProps {
    style: Style,
    theme: Theme,
}

/// The controls twice in one style and theme: pinned as if focused, then
/// live for the keyboard.
#[function_component]
fn Frame(props: &FrameProps) -> Html {
    let on = use_state(|| false);
    let tab = use_state(|| AttrValue::from("one"));
    let name = match props.style {
        Style::Outline => "Outline",
        Style::Halo => "Halo",
    };
    let theme = match props.theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
    };
    let frame = classes!(
        class::SCOPE,
        match props.theme {
            Theme::Light => class::THEME_LIGHT,
            Theme::Dark => class::THEME_DARK,
        },
        (props.style == Style::Halo).then_some(class::FOCUS_HALO),
    );
    let row = |pinned: bool| {
        let on_toggle = {
            let on = on.clone();
            Callback::from(move |next: bool| on.set(next))
        };
        let on_change = {
            let on = on.clone();
            Callback::from(move |next: bool| on.set(next))
        };
        let on_tab = {
            let tab = tab.clone();
            Callback::from(move |next: AttrValue| tab.set(next))
        };
        let tabs = vec![TabItem::new("one", "One"), TabItem::new("two", "Two")];
        let label = if pinned { "Pinned" } else { "Live" };
        html! {
            <Cluster gap={Gap::Medium} class={classes!(pinned.then_some(class::FOCUS_PINNED))}>
                <input class={sockel_yew023::class::INPUT} style="width: 10rem"
                    aria-label={format!("{name} {theme} {label} name")} placeholder="Display name" />
                <Button variant={ButtonVariant::Secondary}>{ "Save" }</Button>
                <ChipToggle on={*on} {on_toggle}>{ "Filter" }</ChipToggle>
                <Checkbox checked={*on} {on_change}>{ "Notify" }</Checkbox>
                <Tabs label={format!("{name} {theme} {label} tabs")} {tabs}
                    value={(*tab).clone()} on_change={on_tab} />
            </Cluster>
        }
    };
    html! {
        <div class={frame}>
            <Stack gap={Gap::Snug}>
                <span class={class::FRAME_LABEL}>{ format!("{name}, {theme}") }</span>
                { row(true) }
                { row(false) }
            </Stack>
        </div>
    }
}

/// The two focus styles side by side, in light and dark.
#[function_component]
pub fn FocusRingPage() -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Keyboard focus is drawn by one mixin, `focus-ring`, which every control \
                   wears: fields, picker faces, buttons, chips, tabs, Choice options, switches \
                   and checkboxes. `$focus-ring-style: outline` (the default) draws a ring of \
                   `$focus-ring-width` at `$focus-ring-offset`. `halo` draws a band of \
                   `$focus-halo-width` at the control's edge, `--focus-ring-color` at \
                   `$focus-halo-strength`. A text field's edge turns that colour while it is \
                   focused (`$input-focus-edge` names another), so its band is softer \
                   (`$input-halo-strength`) and the field reads as one edge rather than its \
                   edge, a gap and a ring. An invalid field keeps its `--danger` edge and \
                   takes the full band.") }
            </p>
            <p class={class::PROSE}>
                { prose("Both draw only on `:focus-visible` and both are outlines, so they follow \
                   the corners and leave a control's own shadow alone. Under forced colours \
                   the halo becomes a solid ring in `Highlight`. Each frame below pins the \
                   focused look on its first row; press Tab through the second.") }
            </p>
            <Stack gap={Gap::Medium}>
                <Frame style={Style::Outline} theme={Theme::Light} />
                <Frame style={Style::Halo} theme={Theme::Light} />
                <Frame style={Style::Outline} theme={Theme::Dark} />
                <Frame style={Style::Halo} theme={Theme::Dark} />
            </Stack>
            <CodeCard code={SETUP} />
        </Stack>
    }
}
