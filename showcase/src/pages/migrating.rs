use yew::prelude::*;

use sockel::{Cluster, Gap, Stack, Table, TableCell, TableRow};

use super::reference::{head, prose};
use crate::class;
use crate::code::CodeCard;
use crate::controls::section_head;

const ID: &str = "migrating";

/// Two typical changes, before and after.
const EXAMPLE: &str = r#"// 0.10
html! { <sockel::Notice onclose={close}>{ text }</sockel::Notice> }
let classes = sockel::pill(tone, !dot, false);

// 0.11
html! { <sockel::Notice on_dismiss={close}>{ text }</sockel::Notice> }
let classes = sockel::PillProps { tone, plain: !dot, ..Default::default() }.classes();"#;

/// A change and what replaces it, in the page's `code` markup; `..` is
/// `..Default::default()`.
type Change = (&'static str, &'static str);

const CALLBACKS: &[Change] = &[
    (
        "`ErrorBox`, `Toast` `ondismiss`; `Notice` `onclose`; `Lightbox` `on_close`",
        "`on_dismiss`",
    ),
    ("`ErrorBox`, `Loadable`, `Manual` `onretry`", "`on_retry`"),
    ("`SaveBar` `onsave`, `ondiscard`", "`on_save`, `on_discard`"),
    ("`SortHeader` `onsort`", "`on_sort`"),
    ("`Toast` `onaction`", "`on_action`"),
    ("`Pill`, `Chip`, `Menu` `on_click`", "`onclick`"),
    (
        "`TextInput`, `Textarea`, `SearchField`, `Composer`, `LibraryToolbar` `on_keydown`",
        "`onkeydown`",
    ),
    (
        "`TextInput` `on_blur`; `SearchField` `on_focus`, `on_blur`",
        "`onblur`; `onfocus`, `onblur`",
    ),
    ("`Textarea` `on_paste`, `on_drop`", "`onpaste`, `ondrop`"),
    (
        "`Popover` `on_pointer_enter`, `on_pointer_leave`",
        "`onpointerenter`, `onpointerleave`",
    ),
];

const BUILDERS: &[Change] = &[
    (
        "`stack_with(gap, flush)`",
        "`StackProps { gap, flush, .. }.classes()`",
    ),
    (
        "`cluster(gap, justify, align, wrap, inline)`",
        "`ClusterProps { gap, justify, align, nowrap: !wrap, inline, .. }.classes()`: `wrap` is now `nowrap`, inverted",
    ),
    (
        "`cluster_with(gap, justify, align, wrap, inline, lines, flush)`",
        "the same, with `lines` and `flush`",
    ),
    ("`toolbar(boxed)`", "`ToolbarProps { boxed, .. }.classes()`"),
    (
        "`tool_band(chrome, search)`",
        "`ToolbarProps { band: true, chrome, search, .. }.classes()`",
    ),
    (
        "`toolbar_part(ruled)`",
        "`ToolbarPartProps { ruled, .. }.classes()`",
    ),
    (
        "`card(inset, link)`",
        "`CardProps { inset, link, .. }.classes()`",
    ),
    (
        "`panel(ground, line, centered)`",
        "`PanelProps { ground, line, centered, .. }.classes()`",
    ),
    (
        "`input(size, invalid, busy)`",
        "`TextInputProps { size, invalid, busy, .. }.classes()`",
    ),
    (
        "`input_box(size, invalid, disabled, busy)`",
        "`InputBox { size, invalid, disabled, busy }.classes()`",
    ),
    (
        "`textarea(size, invalid, busy)`",
        "`TextareaProps { size, invalid, busy, .. }.classes()`",
    ),
    (
        "`native_select(size, invalid, fill)`",
        "`NativeSelect { size, invalid, fill }.classes()`",
    ),
    (
        "`stepper(size, invalid, disabled, busy)`",
        "`StepperProps { size, invalid, disabled, busy, .. }.classes()`",
    ),
    (
        "`picker(variant, fill, invalid, disabled)`",
        "`PickerField { variant, fill, invalid, disabled }.classes()`",
    ),
    (
        "`choice(fit, small, invalid, disabled)`",
        "`ChoiceProps { fit, small, invalid, disabled, .. }.classes()`",
    ),
    (
        "`option_card(checked, disabled, invalid)`",
        "`OptionCardProps { checked, disabled, invalid, .. }.classes()`",
    ),
    (
        "`switch(on, invalid)`",
        "`SwitchProps { on, invalid, .. }.classes()`",
    ),
    (
        "`field(disabled, busy)`",
        "`FieldProps { disabled, busy, .. }.classes()`",
    ),
    (
        "`form_row(disabled, busy)`",
        "`FieldProps { disabled, busy, .. }.row_classes()`",
    ),
    (
        "`pill(tone, plain, button)`",
        "`PillProps { tone, plain, button, .. }.classes()`",
    ),
    (
        "`badge(tone, solid, corner)`",
        "`BadgeProps { tone, solid, corner, .. }.classes()`",
    ),
    (
        "`chip(still, media, icon)`",
        "`ChipProps { href, onclick, media, icon, .. }.classes()`: a chip with no `href` and no `onclick` is static, so `still: false` becomes an `href`; with no content to hand, `media: Some(Html::default())`",
    ),
    (
        "`menu(width, tight, placed)`",
        "`MenuSurface { width, tight, placed, .. }.classes()`",
    ),
    (
        "`popover(sheet, placed)`",
        "`PopoverSurface { sheet, placed, .. }.classes()`",
    ),
    (
        "`select(size, width, invalid, disabled, busy)`",
        "`SelectFace { size, width, invalid, disabled, busy }.classes()`",
    ),
    (
        "`search_select(size, fill, invalid, disabled, busy)`",
        "`SearchSelectField { size, fill, invalid, disabled, busy }.classes()`",
    ),
    (
        "`search_select_row(active, more)`",
        "`SearchSelectRow { active, more }.classes()`",
    ),
    (
        "`color_select(size, width, invalid, disabled, busy)`",
        "`ColorSelectProps { size, width, invalid, disabled, busy, .. }.classes()`",
    ),
    (
        "`table(fixed)` with `table_mode(cards, foot, top)`",
        "`TableProps { fixed, cards, foot, top, .. }.table_classes()`, the whole `<table>` class list",
    ),
    (
        "`table_cell(head, numeric, cut)`, `table_cell_part(wrap, title, actions, full, hidden)`",
        "`TableCellProps { head, numeric, cut, wrap, title, actions, full, hidden, .. }.classes()`",
    ),
    (
        "`row_list(divided, boxed)`",
        "`RowListProps { divided, boxed, .. }.classes()`",
    ),
    (
        "`inline_edit(empty, multiline)`",
        "`InlineEditProps { value, multiline, .. }.classes()`: empty when `value` is",
    ),
    (
        "`selection_bar(idle, inset, sticky)`",
        "`SelectionBarProps { idle: Some(idle), inset, sticky, .. }.classes()`",
    ),
    (
        "`action_row(overlay, nowrap)`",
        "`ActionRowProps { overlay, nowrap, .. }.classes()`",
    ),
    (
        "`save_bar(idle, sticky)`",
        "`SaveBarProps { dirty: !idle, sticky, .. }.classes()`",
    ),
    (
        "`pager(disabled, busy)`",
        "`PagerProps { disabled, busy, .. }.classes()`",
    ),
    (
        "`button(variant, size, icon_only, fold)`",
        "`ButtonProps { variant, size, .. }.classes()`: icon-only from an `icon` with no label, `fold` with an `icon` and a label",
    ),
    (
        "`action_group(end, quiet, wrap)`",
        "`ActionGroupProps { end, quiet, nowrap: !wrap, .. }.classes()`",
    ),
];

const OTHER: &[Change] = &[
    (
        "`sockel::phrasebookcatalog01::L10N`",
        "`sockel::l10n::CATALOG`",
    ),
    (
        "`sockel::phrasebookcatalog01::label`",
        "private now: match on the language yourself",
    ),
    (
        "`Styles`, `STYLESHEET`, `STYLE_ID`",
        "gone: trug links the stylesheet (see trug below)",
    ),
];

const BUILD: &[Change] = &[
    (
        "`sockel-build` in `[build-dependencies]` and `[dev-dependencies]`",
        "gone: trug builds the stylesheet",
    ),
    (
        "`sockel_build::Config::new().local(\"style/\").compile()` in `build.rs`",
        "`<link data-trug rel=\"scss\" href=\"style/_index.scss\">` in `index.html`; `build.rs` goes when nothing else is in it",
    ),
    (
        "`.with(\"text-md\", \"1rem\")`, `.tokens(..)`",
        "`@forward \"pkg:sockel\" with ($text-md: 1rem)` in `style/_sockel.scss`, which `_index.scss` loads first with `@use \"sockel\" as p;`",
    ),
    (
        "`.with_module(\"style/_vars.scss\", \"v\")`",
        "`@use \"vars\" as v;` at the top of `_sockel.scss`",
    ),
    ("`.omit([..])`", "`$omit: (..)` in the same `with`"),
    (
        "`.app_defines([\"danger\"])`",
        "`$danger: false` in the same `with`",
    ),
    (
        "`.features([..])`",
        "the features Cargo enables for the app; `$omit` for the rest",
    ),
    (
        "`.layer(\"sockel\")`, `.layer_order(..)`",
        "`$layer: sockel`, and `@layer ..;` in a file loaded before `_sockel.scss`",
    ),
    (
        "`mod class { include!(concat!(env!(\"OUT_DIR\"), \"/classes.rs\")); }`",
        "`#[path = \"style.rs\"] mod class;`, with `[style] classes = \"src/style.rs\"` in `Trug.toml`",
    ),
    (
        "`.prefix(..)`, `.foreign(..)`, `Usage::dynamic(..)`",
        "`[style] prefix`, `foreign`, `dynamic` in `Trug.toml`",
    ),
    (
        "`.prune(Usage::new()..)`, `.css_budget(n)`",
        "`[style] prune = true`, `[style] budget = n`",
    ),
    (
        "`tests/style_classes.rs` (`assert_clean!()`)",
        "`trug check`, in CI",
    ),
    (
        "`include_str!(\"…/style.css\")` and `<sockel::Styles css={..} />`",
        "nothing: trug links the CSS in `<head>`",
    ),
    (
        "a library's `build.rs` reading `DEP_SOCKEL_STYLE`",
        "`pkg:sockel` in its Sass; sockel has no `links` key",
    ),
];

/// Styles a component's prop turns on, which are no longer parts.
const PROP_PARTS: &[&str] = &[
    "buttons.bare",
    "buttons.busy",
    "buttons.fold",
    "buttons.fold-wide",
    "buttons.ghost",
    "buttons.touch",
    "disclosure.detail",
    "disclosure.heading",
    "drop.tall",
    "fields.busy",
    "fields.disabled",
    "fields.error",
    "fields.help",
    "fields.inputs",
    "fields.required",
    "heads.crumbs",
    "heads.trail",
    "inputs.busy",
    "inputs.disabled",
    "inputs.invalid",
    "inputs.mark",
    "inputs.small",
    "inputs.touch",
    "layout.card-compact",
    "layout.card-dense",
    "layout.card-link",
    "layout.flush",
    "layout.gap-hair",
    "layout.gap-loose",
    "layout.gap-medium",
    "layout.gap-none",
    "layout.gap-snug",
    "layout.gap-tight",
    "layout.gap-wide",
    "layout.lines",
    "layout.plain-list",
    "menu.current",
    "menu.danger",
    "menu.detail",
    "menu.disabled",
    "menu.marks",
    "menu.tight",
    "menu.widths",
    "notices.causes",
    "notices.flanked",
    "pager.compact",
    "pager.drop",
    "pager.edges",
    "pager.ranged",
    "pager.states",
    "pager.summary",
    "popover.match-anchor",
    "property-list.inline-edit",
    "select.filter",
    "select.sheet",
    "skeleton.row",
    "skeleton.short",
    "tabs.fill",
    "tabs.segmented",
    "tabs.stacked",
];

const ADDED: &[Change] = &[
    (
        "`Navigate`, `use_navigate`, `plain_click`",
        "A router context the app provides once: `Button`, `Chip`, `MenuItem`, `LinkTabs`, `NavList` and `BottomNav` hand it a plain click on their `href`, so link wrappers can go (see Navigate)",
    ),
    (
        "`use_breakpoint`, `breakpoint`, `above_query`, `BREAKPOINTS`",
        "sockel's breakpoints in Rust, overrides included, in place of hard-coded media queries",
    ),
    (
        "`l10n::missing`, `l10n::IDS`, `l10n::ids()`",
        "The ids a language lacks for the app's features, for a test; and every id by feature",
    ),
    (
        "`title`, `tip` on `Pill`, `Badge`, `Dot`, `Count`; `Pill` `button`",
        "A native or styled tip on a mark; `button` gives `pill-button` without an `onclick`",
    ),
    (
        "`Textarea` `ondragover`; `DropZone` `paste_in_fields`",
        "File drops on a textarea; files pasted into a field inside a drop zone",
    ),
    (
        "`Disclosure` `default_open`",
        "A disclosure that holds its own open state",
    ),
    ("`MenuItem` `lead`", "A swatch or mark before the label"),
    (
        "`Composer` `send_hint`, `send_hint_label`; `send_chord`",
        "The chord that sends, under Send",
    ),
    (
        "`$layer`",
        "sockel's rules in a cascade layer the app orders",
    ),
];

fn table(label: &'static str, columns: &[&'static str], changes: &[Change]) -> Html {
    let rows: Html = changes
        .iter()
        .map(|(from, to)| {
            html! {
                <TableRow>
                    <TableCell wrap=true>{ prose(from) }</TableCell>
                    <TableCell wrap=true>{ prose(to) }</TableCell>
                </TableRow>
            }
        })
        .collect();
    html! {
        <Table head={head(columns)} columns={2} top=true cards=true framed=true {label}>
            { rows }
        </Table>
    }
}

/// What a release that breaks asks of the apps on the one before.
#[function_component]
pub fn MigratingPage() -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("From 0.10 to 0.11. Nearly every change below is a rename or a removed \
                   function, so the compiler names each place to change; work down its \
                   list. A `..` below is `..Default::default()`. Releases before 0.10 have \
                   no list here: move to 0.10 first, then follow this one.") }
            </p>
            <CodeCard code={EXAMPLE} />
            <Stack gap={Gap::Snug}>
                { section_head(ID, "Callback props") }
                <p class={class::PROSE}>
                    { prose("One rule names them now: a DOM event passed through keeps Yew's \
                       name (`onclick`, `onkeydown`), a component's own event is `on_<verb>`, \
                       and closing is always `on_dismiss`. `on_input`, `on_change` and the \
                       existing `on_dismiss` props are unchanged.") }
                </p>
                { table("Callback props", &["0.10", "0.11"], CALLBACKS) }
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "Class builders") }
                <p class={class::PROSE}>
                    { prose("The class functions taking positional flags are gone. A \
                       component's props struct gives its classes with `classes()`, the \
                       same classes the component renders, and a builder with no component \
                       has a small option struct. Builders with one argument or one flag \
                       stay as they were: `stack(gap)`, `notice(tone)`, `toast(tone)`, \
                       `dot`, `count`, `checkbox`, `menu_item`, `dialog` and the like. \
                       Several `classes()` give more than the old function did (a \
                       stepper's `fill`, a card's `gap`), always what the component draws.") }
                </p>
                { table("Class builders", &["0.10", "0.11"], BUILDERS) }
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "Translations and styles") }
                { table("Translations and styles", &["0.10", "0.11"], OTHER) }
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "Leaving parts out") }
                <p class={class::PROSE}>
                    { prose("`$omit` names whole parts \
                       only. A style a component's prop turns on is always emitted now, so \
                       a prop never renders unstyled; naming one is an error. Drop these \
                       from the list:") }
                </p>
                <Cluster gap={Gap::Tight}>
                    { for PROP_PARTS.iter().map(|part| html! { <code>{ *part }</code> }) }
                </Cluster>
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "trug") }
                <p class={class::PROSE}>
                    { prose("sockel-build is retired: trug compiles the app's Sass with \
                       sockel's, and checks its classes. An app on sockel-build moves \
                       over as follows. The published sockel-build 0.10 keeps working \
                       with sockel 0.10.") }
                </p>
                { table("trug", &["0.10", "0.11"], BUILD) }
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "New in 0.11") }
                <p class={class::PROSE}>
                    { "Nothing here needs a change; each replaces something apps built themselves." }
                </p>
                { table("New in 0.11", &["Added", "What it is for"], ADDED) }
            </Stack>
        </Stack>
    }
}
