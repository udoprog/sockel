use yew::prelude::*;

use sockel_yew023::{Gap, Stack, Table, TableCell, TableRow};

use super::reference::{MIXINS, MixinSection, head, prose};
use crate::class;
use crate::code::CodeCard;
use crate::controls::section_head;

const ID: &str = "mixins";

const USE: &str = r#"@use "sockel" as p;

.app-sign-in {
    @include p.card;
}

.app-total {
    @include p.numeric;
}"#;

fn section(section: &MixinSection) -> Html {
    let rows: Html = section
        .mixins
        .iter()
        .map(|mixin| {
            let call = if mixin.args.is_empty() {
                mixin.name.to_owned()
            } else {
                format!("{}({})", mixin.name, mixin.args)
            };
            let block = mixin.content.then(|| {
                html! { <span class={class::CONTROL_LABEL}>{ "Accepts @content block" }</span> }
            });
            html! {
                <TableRow>
                    <TableCell title=true>
                        <Stack gap={Gap::Hair}>
                            <code>{ call }</code>
                            { block }
                        </Stack>
                    </TableCell>
                    <TableCell wrap=true>{ prose(mixin.doc) }</TableCell>
                </TableRow>
            }
        })
        .collect();

    html! {
        <Stack gap={Gap::Snug}>
            { section_head(ID, section.title) }
            <Table head={head(&["Mixin", "Description"])}
                columns={2} top=true cards=true framed=true label={section.title}>
                { rows }
            </Table>
        </Stack>
    }
}

/// Every public mixin of sockel's Sass, from `style/_tokens.scss`.
#[function_component]
pub fn MixinsPage() -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Import Sockel's Sass module with `@use \"sockel\" as p;` in your own \
                   partials to reuse the mixins that power Sockel's components. The stability \
                   mixins keep custom elements from shifting size across state changes, while \
                   the recipe mixins apply Sockel's exact component styles to your own HTML \
                   markup. Copy the starter snippet from the Code panel below, and browse the \
                   full list of mixins extracted from `style/_tokens.scss`.") }
            </p>
            <CodeCard code={USE} />
            { for MIXINS.iter().map(section) }
        </Stack>
    }
}
