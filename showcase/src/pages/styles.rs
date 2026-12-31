use yew::prelude::*;

use super::reference::prose;
use crate::class;
use crate::code::CodeCard;

use sockel_yew023::{Gap, Stack};

/// How an app links sockel's stylesheet with its own, configured.
const SETUP: &str = r#"<!-- index.html: trug compiles it before cargo and links the CSS -->
<link data-trug rel="scss" href="style/_index.scss" />

// style/_sockel.scss: sockel's configuration, loaded first
@forward "pkg:sockel-yew023" with (
    $text-md: 0.9375rem,
    $omit: ("menu.context",),
);

// style/_index.scss
@use "sockel" as p;

.app-sidebar {
    padding: var(--space-4);
    @include p.below("phone") { padding: var(--space-2); }
}

# Trug.toml: the app's class constants, and the prefix `trug check` enforces
[style]
classes = "src/style.rs"
prefix = "app-""#;

/// A cascade layer for sockel's rules.
const LAYER: &str = r#"// style/_layers.scss
@layer reset, sockel, app;

// style/_sockel.scss
@use "layers";
@forward "pkg:sockel-yew023" with ($layer: sockel);"#;

/// How sockel's stylesheet reaches the page.
#[function_component]
pub fn StylesPage() -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("trug compiles an app's Sass, with sockel's, into one stylesheet it links \
                   in `<head>`. The app's `style/_sockel.scss` forwards `pkg:sockel-yew023` with its \
                   settings, and its other files `@use \"sockel\" as p;` for the tokens and \
                   mixins. The stylesheet holds only the partials of the features Cargo \
                   enables. That is how this showcase loads its `showcase-` styles.") }
            </p>
            <CodeCard code={SETUP} />
            <p class={class::PROSE}>
                { prose("`trug build` writes the app's class constants to `src/style.rs`, \
                   used as `#[path = \"style.rs\"] mod class;`. `trug check` fails on a \
                   class no source writes, an unprefixed one, or a sockel class whose rules \
                   the build leaves out; run it in CI.") }
            </p>
            <p class={class::PROSE}>
                { prose("`$layer` puts sockel's rules in a cascade layer. The app names the \
                   layers' order in a file it loads before sockel.") }
            </p>
            <CodeCard code={LAYER} />
        </Stack>
    }
}
