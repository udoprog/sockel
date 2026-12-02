use yew::prelude::*;

use super::reference::prose;
use crate::class;
use crate::code::{CodeCard, El, snippet};

use sockel::{Card, Gap, Inset, Stack};

/// What `STYLESHEET` and `Styles` are, and how the showcase itself is styled.
#[function_component]
pub fn StylesPage() -> Html {
    let css = sockel::STYLESHEET;
    let rules = css.matches('}').count();

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Sockel compiles its default Sass into the `STYLESHEET` constant at \
                   build time. Mount `<Styles />` once near the root of your Yew app to insert \
                   it into `<head>` as a single `<style id=\"sockel-styles\">` element \
                   (`STYLE_ID`). If your app builds custom Sass alongside Sockel with \
                   `sockel-build`, pass your combined CSS string to `<Styles css={STYLESHEET} />` \
                   instead—that is how this showcase loads its own `showcase-` styles. Copy the \
                   minimal snippet from the Code panel below.") }
            </p>
            <Card inset={Inset::Compact}>
                <Stack gap={Gap::Snug}>
                    <span class={class::CONTROL_LABEL}>{ format!("Compiled STYLESHEET: {} bytes (about {rules} rule blocks)", css.len()) }</span>
                    <details>
                        <summary>{ "View compiled stylesheet" }</summary>
                        <pre class={class::STYLESHEET}>{ css }</pre>
                    </details>
                </Stack>
            </Card>
            <CodeCard code={snippet(&[], El::new("Styles"))} />
        </Stack>
    }
}
