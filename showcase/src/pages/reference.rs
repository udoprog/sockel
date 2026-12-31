use yew::prelude::*;

use sockel_yew023::{Gap, Stack, Table, TableCell, TableRow};

use crate::class;
use crate::code::CodeCard;
use crate::controls::section_head;

const ID: &str = "reference";

const SETUP: &str = r#"// style/_sockel.scss
@forward "pkg:sockel-yew023" with (
    $text-md: 1.0625rem,
    $radius-lg: 12px,
);"#;

pub struct Section {
    pub title: &'static str,
    pub vars: &'static [Var],
}

pub struct Var {
    pub name: &'static str,
    pub default: &'static str,
    pub doc: &'static str,
    /// The custom property `:root` emits it as, if any.
    pub property: Option<&'static str>,
}

pub struct MixinSection {
    pub title: &'static str,
    pub mixins: &'static [Mixin],
}

pub struct Mixin {
    pub name: &'static str,
    /// Its arguments as declared, empty when it takes none.
    pub args: &'static str,
    /// Whether it wraps the block given to its `@include`.
    pub content: bool,
    pub doc: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/reference.rs"));

/// Text with its `code` spans set as code.
pub(super) fn prose(text: &str) -> Html {
    text.split('`')
        .enumerate()
        .map(|(n, part)| {
            if n % 2 == 1 {
                html! { <code>{ part.to_owned() }</code> }
            } else {
                html! { { part.to_owned() } }
            }
        })
        .collect()
}

pub(super) fn head(names: &[&'static str]) -> Html {
    names
        .iter()
        .map(|name| html! { <TableCell head=true>{ *name }</TableCell> })
        .collect()
}

fn section(section: &Section) -> Html {
    let rows: Html = section
        .vars
        .iter()
        .map(|var| {
            let property = match var.property {
                Some(property) => html! { <code>{ property }</code> },
                None => html! { "Sass only" },
            };
            html! {
                <TableRow>
                    <TableCell title=true>
                        <Stack gap={Gap::Hair}>
                            <code>{ format!("${}", var.name) }</code>
                            <span class={class::CONTROL_LABEL}>{ property }</span>
                        </Stack>
                    </TableCell>
                    <TableCell wrap=true>
                        <Stack gap={Gap::Tight}>
                            <span>{ prose(var.doc) }</span>
                            <span class={class::CONTROL_LABEL}>{ "Default: " }<code>{ var.default }</code></span>
                        </Stack>
                    </TableCell>
                </TableRow>
            }
        })
        .collect();

    html! {
        <Stack gap={Gap::Snug}>
            { section_head(ID, section.title) }
            <Table head={head(&["Variable", "Description"])}
                columns={2} top=true cards=true framed=true label={section.title}>
                { rows }
            </Table>
        </Stack>
    }
}

/// Every variable sockel's Sass can be configured with, from `style/_tokens.scss`.
#[function_component]
pub fn ReferencePage() -> Html {
    let phone = sockel_yew023::use_breakpoint("phone");
    let tablet = sockel_yew023::use_breakpoint("tablet");
    let wide = sockel_yew023::use_breakpoint("wide");
    let breakpoints: Html = sockel_yew023::BREAKPOINTS
        .iter()
        .map(|(name, width)| {
            html! {
                <TableRow>
                    <TableCell title=true><code>{ *name }</code></TableCell>
                    <TableCell><code>{ *width }</code></TableCell>
                </TableRow>
            }
        })
        .collect();

    let parts: Html = PARTS
        .iter()
        .map(|(part, features)| {
            let owner = if features.is_empty() {
                html! { <span class={class::MUTED}>{ "Included with its component" }</span> }
            } else {
                features
                    .iter()
                    .map(|f| html! { <><code>{ *f }</code>{ " " }</> })
                    .collect()
            };
            html! {
                <TableRow>
                    <TableCell title=true><code>{ *part }</code></TableCell>
                    <TableCell wrap=true>{ owner }</TableCell>
                </TableRow>
            }
        })
        .collect();

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Every token in Sockel's stylesheet is defined as a Sass `!default` \
                   variable in `style/_tokens.scss`. Override any of them in the app's \
                   `style/_sockel.scss`, which forwards `pkg:sockel-yew023` with them; the value can be \
                   any Sass expression, including the app's own variables. Variables that also \
                   emit a CSS custom property can be overridden at runtime, while a `null` \
                   default keeps the fallback noted in its description. Copy the starter \
                   configuration from the Code panel below.") }
            </p>
            <CodeCard code={SETUP} />
            { for SECTIONS.iter().map(section) }
            <Stack gap={Gap::Snug}>
                { section_head(ID, "Breakpoint widths") }
                <p class={class::PROSE}>
                    { prose("Your `$breakpoints` map is merged on top of these defaults, so you \
                       can adjust or add a single breakpoint without repeating the rest, for \
                       example `$breakpoints: (\"phone\": 42rem)`. In Rust, `sockel_yew023::BREAKPOINTS` lists \
                       these defaults; `breakpoint(name)` reads the width your stylesheet uses \
                       (its `--breakpoint-<name>` on `:root`), and `use_breakpoint(name)` is true \
                       from that width up, re-rendering when the window crosses it.") }
                </p>
                <Table head={head(&["Name", "Width"])} columns={2} framed=true label="Breakpoint widths">
                    { breakpoints }
                </Table>
                <code class={class::CLASS_CALL} data-testid="breakpoints-now">
                    { format!(
                        "use_breakpoint(\"phone\") → {phone}, (\"tablet\") → {tablet}, (\"wide\") → {wide}; breakpoint(\"tablet\") → {:?}",
                        sockel_yew023::breakpoint("tablet").unwrap_or_default(),
                    ) }
                </code>
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "Parts $omit can name") }
                <p class={class::PROSE}>
                    { prose("Name any part below in `$omit` to exclude its \
                       rules from your compiled stylesheet. Each is a whole component or class \
                       your app names itself; a style one of a component's props turns on (a \
                       Button's `busy`, a Stack's `gap`) is always emitted, and trug's \
                       `[style] prune` leaves out the rules of components your app never uses. \
                       Parts owned by a Cargo feature are already omitted when that feature is \
                       disabled: naming one then warns, as naming a part sockel does not have \
                       does, and is otherwise ignored.") }
                </p>
                <Table head={head(&["Part", "Enabled by feature"])} columns={2} cards=true framed=true label="Parts">
                    { parts }
                </Table>
            </Stack>
        </Stack>
    }
}
