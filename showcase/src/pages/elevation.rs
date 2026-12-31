use yew::prelude::*;

use super::reference::prose;
use crate::class;
use crate::code::CodeCard;

use sockel_yew023::{Align, Cluster, Gap, Stack};

/// The app's shadows, and the settings that use them.
const SETUP: &str = r#"// The app's colours: --shadow-2 and --shadow-3 are optional
:root {
    --shadow-1: 0 1px 2px rgb(20 20 30 / 0.08), 0 1px 3px rgb(20 20 30 / 0.06);
    --shadow-2: 0 4px 12px rgb(20 20 30 / 0.1), 0 1px 3px rgb(20 20 30 / 0.06);
    --shadow-3: 0 16px 40px rgb(20 20 30 / 0.18), 0 2px 6px rgb(20 20 30 / 0.08);
}

// style/_sockel.scss: a hairline secondary button, a primary with a top
// highlight, and a blurred scrim
@forward "pkg:sockel-yew023" with (
    $button-colours: (
        secondary: (shadow: (0 0 0 1px var(--border), var(--shadow-1))),
        primary: (shadow: inset 0 1px 0 rgb(255 255 255 / 0.2)),
    ),
    $scrim-blur: 2px,
);

// An app's own raised surface
.app-flyout {
    box-shadow: p.$shadow-raised;
}"#;

const STEPS: &[(&str, Option<&str>, &str, &str)] = &[
    (
        "Card",
        None,
        "--shadow-1",
        "Cards, framed tables, a lifted row.",
    ),
    (
        "Raised",
        Some(class::RAISED),
        "--shadow-2",
        "Menus, popovers, lists, tooltips, toasts, a sticky save bar.",
    ),
    (
        "Overlay",
        Some(class::OVERLAY),
        "--shadow-3",
        "Dialogs and sheets.",
    ),
];

/// The three shadows, one step each.
#[function_component]
pub fn ElevationPage() -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Three steps of shadow tell how high a thing floats. sockel reads the \
                   app's `--shadow-1`, and the optional `--shadow-2` (`$shadow-raised`) and \
                   `--shadow-3` (`$shadow-overlay`). An app that sets neither has \
                   `--shadow-1` at every step; one that sets only `--shadow-2` has it for \
                   overlays too.") }
            </p>
            <Cluster gap={Gap::Loose} align={Align::Stretch}>
                { for STEPS.iter().map(|(title, step, token, uses)| html! {
                    <div class={classes!(class::ELEVATION, *step)}>
                        <strong>{ *title }</strong>
                        <code>{ *token }</code>
                        <span>{ *uses }</span>
                    </div>
                }) }
            </Cluster>
            <p class={class::PROSE}>
                { prose("`$popover-shadow`, `$menu-shadow`, `$listbox-shadow` and the toast take \
                   `$shadow-raised`; `$dialog-shadow` and `$popover-sheet-shadow` (a popover, \
                   menu, select or picker shown as a sheet) take `$shadow-overlay`. A button \
                   variant's `shadow` and `hover-shadow` in `$button-colours` give buttons \
                   one, and `$scrim-blur` blurs what lies behind a dialog's or a sheet's \
                   scrim.") }
            </p>
            <CodeCard code={SETUP} />
        </Stack>
    }
}
