use yew::prelude::*;

use sockel::{Cluster, Gap, Stack, Table, TableCell, TableRow};

use super::reference::{PROP_PARTS, head, prose};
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
let classes = sockel::PillFace::default().tone(tone).plain(!dot).classes();"#;

/// A change and what replaces it, in the page's `code` markup.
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
        "`StackBox::default().gap(gap).flush(flush).classes()`",
    ),
    (
        "`cluster(gap, justify, align, wrap, inline)`",
        "`ClusterBox::default().gap(gap).justify(justify).align(align).nowrap(!wrap).inline(inline).classes()`: `wrap` is now `nowrap`, inverted",
    ),
    (
        "`cluster_with(gap, justify, align, wrap, inline, lines, flush)`",
        "the same, with `lines` and `flush`",
    ),
    (
        "`toolbar(boxed)`",
        "`ToolbarBox::default().boxed(boxed).classes()`",
    ),
    (
        "`tool_band(chrome, search)`",
        "`ToolbarBox::default().band(true).chrome(chrome).search(search).classes()`",
    ),
    (
        "`toolbar_part(ruled)`",
        "`ToolbarPartBox::default().ruled(ruled).classes()`",
    ),
    (
        "`card(inset, link)`",
        "`CardBox::default().inset(inset).link(link).classes()`",
    ),
    (
        "`panel(ground, line, centered)`",
        "`PanelBox::default().ground(ground).line(line).centered(centered).classes()`",
    ),
    (
        "`input(size, invalid, busy)`",
        "`TextInputField::default().size(size).invalid(invalid).busy(busy).classes()`",
    ),
    (
        "`input_box(size, invalid, disabled, busy)`",
        "`InputBox::default().size(size).invalid(invalid).disabled(disabled).busy(busy).classes()`",
    ),
    (
        "`textarea(size, invalid, busy)`",
        "`TextareaField::default().size(size).invalid(invalid).busy(busy).classes()`",
    ),
    (
        "`native_select(size, invalid, fill)`",
        "`NativeSelect::default().size(size).invalid(invalid).fill(fill).classes()`",
    ),
    (
        "`stepper(size, invalid, disabled, busy)`",
        "`StepperField::default().size(size).invalid(invalid).disabled(disabled).busy(busy).classes()`",
    ),
    (
        "`picker(variant, fill, invalid, disabled)`",
        "`PickerField::default().variant(variant).fill(fill).invalid(invalid).disabled(disabled).classes()`",
    ),
    (
        "`choice(fit, small, invalid, disabled)`",
        "`ChoiceBox::default().fit(fit).small(small).invalid(invalid).disabled(disabled).classes()`",
    ),
    (
        "`option_card(checked, disabled, invalid)`",
        "`OptionCardBox::default().checked(checked).disabled(disabled).invalid(invalid).classes()`",
    ),
    (
        "`switch(on, invalid)`",
        "`SwitchFace::default().on(on).invalid(invalid).classes()`",
    ),
    (
        "`field(disabled, busy)`",
        "`FieldBox::default().disabled(disabled).busy(busy).classes()`",
    ),
    (
        "`form_row(disabled, busy)`",
        "`FieldBox::default().disabled(disabled).busy(busy).row_classes()`",
    ),
    (
        "`pill(tone, plain, button)`",
        "`PillFace::default().tone(tone).plain(plain).button(button).classes()`",
    ),
    (
        "`badge(tone, solid, corner)`",
        "`BadgeFace::default().tone(tone).solid(solid).corner(corner).classes()`",
    ),
    (
        "`chip(still, media, icon)`",
        "`ChipFace::default().clickable(!still).media(media).icon(icon).classes()`",
    ),
    (
        "`menu(width, tight, placed)`",
        "`MenuSurface::default().width(width).tight(tight).placed(placed).classes()`",
    ),
    (
        "`popover(sheet, placed)`",
        "`PopoverSurface::default().sheet(sheet).placed(placed).classes()`",
    ),
    (
        "`select(size, width, invalid, disabled, busy)`",
        "`SelectFace::default().size(size).width(width).invalid(invalid).disabled(disabled).busy(busy).classes()`",
    ),
    (
        "`search_select(size, fill, invalid, disabled, busy)`",
        "`SearchSelectField::default().size(size).fill(fill).invalid(invalid).disabled(disabled).busy(busy).classes()`",
    ),
    (
        "`search_select_row(active, more)`",
        "`SearchSelectRow::default().active(active).more(more).classes()`",
    ),
    (
        "`color_select(size, width, invalid, disabled, busy)`",
        "`ColorSelectField::default().size(size).width(width).invalid(invalid).disabled(disabled).busy(busy).classes()`",
    ),
    (
        "`table(fixed)` with `table_mode(cards, foot, top)`",
        "`TableBox::default().fixed(fixed).cards(cards).foot(foot).top(top).classes()`, the whole `<table>` class list",
    ),
    (
        "`table_cell(head, numeric, cut)`, `table_cell_part(wrap, title, actions, full, hidden)`",
        "`TableCellBox::default().head(head).numeric(numeric).cut(cut).wrap(wrap).title(title).actions(actions).full(full).classes()`: `hidden` is not on the cell",
    ),
    (
        "`row_list(divided, boxed)`",
        "`RowListBox::default().divided(divided).boxed(boxed).classes()`",
    ),
    (
        "`inline_edit(empty, multiline)`",
        "`InlineEditField::default().empty(empty).multiline(multiline).classes()`",
    ),
    (
        "`selection_bar(idle, inset, sticky)`",
        "`SelectionBarBox::default().idle(idle).inset(inset).sticky(sticky).classes()`",
    ),
    (
        "`action_row(overlay, nowrap)`",
        "`ActionRowBox::default().overlay(overlay).nowrap(nowrap).classes()`",
    ),
    (
        "`save_bar(idle, sticky)`",
        "`SaveBarBox::default().dirty(!idle).sticky(sticky).classes()`",
    ),
    (
        "`pager(disabled, busy)`",
        "`PagerBox::default().disabled(disabled).busy(busy).classes()`",
    ),
    (
        "`button(variant, size, icon_only, fold)`",
        "`ButtonFace::default().variant(variant).size(size).icon(true).label(!icon_only).fold(fold).classes()`: icon-only from an `icon` with no `label`, `fold` with both",
    ),
    (
        "`action_group(end, quiet, wrap)`",
        "`ActionGroupBox::default().end(end).quiet(quiet).nowrap(!wrap).classes()`",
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
    (
        "`.omit([..])`",
        "`$omit: (..)` in the same `with`; drop the parts that are prop styles now (see Leaving parts out), from a list older than 0.10 too: they warn",
    ),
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
                   list. Releases before 0.10 have \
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
                       component's classes come from its class options (`ButtonFace`, \
                       `StackBox`, `InputBox`, ...): set what differs from the default with \
                       its setters, then call `classes()` for the same classes the \
                       component renders. Builders with one argument or one flag \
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
                       a prop never renders unstyled; naming one warns and is otherwise \
                       ignored. Drop these from the list:") }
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
