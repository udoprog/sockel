use yew::prelude::*;

use sockel_yew023::{Gap, Stack, Table, TableCell, TableRow};

use super::reference::{head, prose};
use crate::class;
use crate::code::CodeCard;

const MANIFEST: &str = r#"[dependencies]
sockel-yew023 = { version = "0.26", default-features = false, features = ["button", "layout", "overlay"] }"#;

pub struct Feature {
    pub name: &'static str,
    /// The features it turns on with it.
    pub enables: &'static [&'static str],
    pub doc: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/features.rs"));

/// Every Cargo feature of sockel, from its `Cargo.toml`.
#[function_component]
pub fn FeaturesPage() -> Html {
    let rows: Html = FEATURES
        .iter()
        .map(|feature| {
            let enables = (!feature.enables.is_empty() && feature.name != "full").then(|| {
                html! {
                    <span class={class::CONTROL_LABEL}>
                        { "Enables: " }
                        { for feature.enables.iter().map(|f| html! { <><code>{ *f }</code>{ " " }</> }) }
                    </span>
                }
            });
            html! {
                <TableRow>
                    <TableCell title=true><code>{ feature.name }</code></TableCell>
                    <TableCell wrap=true>
                        <Stack gap={Gap::Tight}>
                            <span>{ prose(feature.doc) }</span>
                            { enables }
                        </Stack>
                    </TableCell>
                </TableRow>
            }
        })
        .collect();

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Each component—or closely related group of components—is gated behind \
                   a Cargo feature that controls both its Rust code and its Sass styles. The \
                   `full` feature is enabled by default and includes everything except the \
                   optional manual viewer, `cast-player`, `diff` and `terminal`. To shrink your bundle, \
                   disable default features and list only the components you render; each feature \
                   automatically enables its dependencies. Copy the `Cargo.toml` example from the \
                   Code panel below, or run `scripts/feature-sizes.sh` in the repository to \
                   measure each feature's CSS footprint.") }
            </p>
            <CodeCard code={MANIFEST} />
            <Table head={head(&["Feature", "Description"])}
                columns={2} top=true cards=true framed=true label="Features">
                { rows }
            </Table>
        </Stack>
    }
}
