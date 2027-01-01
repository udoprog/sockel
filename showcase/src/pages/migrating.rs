use yew::prelude::*;

use sockel_yew023::{Cluster, Gap, HeadLevel, SectionHead, Stack, Table, TableCell, TableRow};

use super::reference::{PROP_PARTS, head, prose};
use crate::class;
use crate::code::CodeCard;
use crate::controls::{heading_link, section_head};

const ID: &str = "migrating";

const FRAMEWORK_CRATES: &[Change] = &[
    ("`sockel = \"0.26\"`", "`sockel-yew023 = \"0.27\"`"),
    (
        "`sockel::Button`",
        "`sockel_yew023::Button`, or as before with the dependency renamed: `sockel = { package = \"sockel-yew023\", version = \"0.27\" }`",
    ),
    (
        "`@forward \"pkg:sockel\"`",
        "`@forward \"pkg:sockel-yew023\"`, also with the dependency renamed: Sass goes by the package's name",
    ),
    (
        "`[profile.release.package.sockel]`",
        "`[profile.release.package.sockel-yew023]`",
    ),
    (
        "the icon sets `sockel` and `sockel:github`",
        "`sockel-style` and `sockel-style:github`",
    ),
    (
        "`read = [\"pkg:sockel/icons/*.svg\"]`",
        "`read = [\"pkg:sockel-style/icons/*.svg\"]`",
    ),
];

const BRAND_FILES_0_25: &[Change] = &[
    (
        "`GitHub_Invertocat_Black`, `Icon::GitHubInvertocatBlack`",
        "`github-invertocat-black`, `Icon::GithubInvertocatBlack`",
    ),
    (
        "`GitHub_Invertocat_White`, `Icon::GitHubInvertocatWhite`",
        "`github-invertocat-white`, `Icon::GithubInvertocatWhite`",
    ),
    (
        "`GitHub_Invertocat_Black_Clearspace`, `Icon::GitHubInvertocatBlackClearspace`",
        "`github-invertocat-black-clearspace`, `Icon::GithubInvertocatBlackClearspace`",
    ),
    (
        "`GitHub_Invertocat_White_Clearspace`, `Icon::GitHubInvertocatWhiteClearspace`",
        "`github-invertocat-white-clearspace`, `Icon::GithubInvertocatWhiteClearspace`",
    ),
    (
        "`GitHub_Lockup_Black`, `Icon::GitHubLockupBlack`",
        "`github-lockup-black`, `Icon::GithubLockupBlack`",
    ),
    (
        "`GitHub_Lockup_White`, `Icon::GitHubLockupWhite`",
        "`github-lockup-white`, `Icon::GithubLockupWhite`",
    ),
    (
        "`GitHub_Lockup_Black_Clearspace`, `Icon::GitHubLockupBlackClearspace`",
        "`github-lockup-black-clearspace`, `Icon::GithubLockupBlackClearspace`",
    ),
    (
        "`GitHub_Lockup_White_Clearspace`, `Icon::GitHubLockupWhiteClearspace`",
        "`github-lockup-white-clearspace`, `Icon::GithubLockupWhiteClearspace`",
    ),
];

/// Typical 0.24 changes, before and after.
const EXAMPLE_0_24: &str = r#"// 0.23
let classes = ButtonProps { variant, ..Default::default() }.classes();
let anchor = Rect { left, top, width, height };
match tone { Tone::Neutral => .., Tone::Accent => .., /* every variant */ }

// 0.24
let classes = ButtonFace::default().variant(variant).classes();
let anchor = Rect::new(left, top, width, height);
match tone { Tone::Neutral => .., Tone::Accent => .., _ => .. }"#;

const RUST_0_24: &[Change] = &[
    (
        "`classes()` on a props struct (`ButtonProps`, `StackProps`, ...), `FieldProps::row_classes`, `TableProps::table_classes`, `table_style`",
        "the component's class options: `ButtonFace::default().variant(v).classes()`, `FieldBox::default().row_classes()`, `TableBox::default()..`. The classes are the same",
    ),
    (
        "a class option built as a struct literal (`InputBox { invalid: true, .. }`)",
        "`InputBox::default().invalid(true)`: a setter per field",
    ),
    (
        "an exhaustive `match` on a sockel enum",
        "a `_` arm: every public enum is `#[non_exhaustive]`, so a minor release can add a variant",
    ),
    (
        "a data struct built as a struct literal, or with `..Default::default()` (`PickerOption`, `TabItem`, `SelectOption`, `NavItem`, `Listing`, `Rect`, `Chord`, ...)",
        "`new` with the required fields, then a setter per optional one: `Listing::new(path, \"/\").entries(entries)`. The fields stay readable",
    ),
    (
        "`CompletionQuery`, `ListRequest`, `ReorderSpot`, `ReorderTreeMove` built in a test",
        "their `new`: `CompletionQuery::new(text, cursor, false)`; destructure with `..`",
    ),
    (
        "`RowAction::danger()`; `Shortcut::always()`, `in_fields()`, `hidden()`",
        "the flag as an argument: `.danger(true)`, `.always(true)`, `.in_fields(true)`, `.hidden(true)`",
    ),
    (
        "`Phrases::default()`, `Phrases` compared with `Eq`",
        "`Phrases::empty()`; `PartialEq`. The two now have the same API with `l10n` on or off",
    ),
    ("`key_value`", "`key_step` with `step_by` or `step_within`"),
    ("`pager_slots`, `Slot`", "`page_count` and `Pager`"),
    (
        "`compose_key`, `ComposeKey`",
        "`Composer`'s `enter_sends` with `send_chord`",
    ),
    (
        "`edge_step`, `key_target`, `slot_at`, `tree_slots`, `TreeList`, `swipe_step`, `at_end`, `follows`, `listbox_sized`, `landing`, `grid_target`, `step_from`",
        "no longer exported: copy the function if the app needs it",
    ),
    (
        "`TOOLTIP_DELAY`, `REVEAL_MS`, `LOG_END_SLOP`, `LISTBOX_PAGE`, `MIN_SLOTS`, `JUST_NOW`, `LIGHTBOX_ZOOMS`",
        "no longer exported: copy the value",
    ),
];

const CORE_1_0: &[Change] = &[
    (
        "sockel-core always depends on Yew",
        "its `yew023` feature, off by default: a crate using the types as Yew props or contexts turns it on",
    ),
    (
        "`Translate::message(&self, id, args) -> Option<String>` and `Translate::text(&self, id) -> Option<Rc<str>>`",
        "`Translate::translate(&self, message: &Message) -> Option<Text>`, with `message.id()` and `message.args()`; a `Text` is made from a `&'static str`, `String` or `Arc<str>`",
    ),
    (
        "`translator.message(id, &args)`, `translator.text(id)`",
        "`translator.translate(&Message::new(id).with_args(&args))`, `translator.translate(&Message::new(id))`",
    ),
    (
        "matching a `Value`",
        "matching its `value.kind()`, a `ValueKind`",
    ),
    (
        "a `Translate` or `ManualSource` of any type",
        "one that is `Send + Sync`: `Arc` and `Mutex` in place of `Rc` and `RefCell`. What cannot be, in an app that stays on one thread, goes in a `send_wrapper::SendWrapper`",
    ),
    (
        "a manual as an `Rc`: `ManualRef::new(Rc::new(manual))`, `manual={Rc::new(manual)}`",
        "as an `Arc`: `ManualRef::new(Arc::new(manual))`, `manual={Arc::new(manual)}`",
    ),
    (
        "`ManualSource::navigation(&self) -> Vec<ManualGroup>`",
        "`-> ManualNavigation`, collected from the groups",
    ),
    (
        "`ManualGroup::new(title, items)`, `ManualItem::children(items)`",
        "`ManualGroup::new(title).with_items(items)`, `ManualItem::with_children(items)`",
    ),
    (
        "`ManualPage::heading(true)`, `ManualPage::blob(url)`",
        "`ManualPage::with_heading(true)`, `ManualPage::with_blob(url)`",
    ),
    (
        "the fields of `ManualPage`, `ManualGroup` and `ManualItem`",
        "methods of the same names; `heading` is `has_heading()`",
    ),
];

/// The translator in 0.24, with phrasebook.
const L10N_0_24: &str = r#"// 0.23
let book = Phrasebook::builder()
    .catalog(&APP)
    .catalog(&sockel::l10n::CATALOG)
    .build();
html! {
    <ContextProvider<Phrases> context={phrases}>{ app }</ContextProvider<Phrases>>
}

// 0.24: phrasebook 0.3's `sockel024` feature holds the glue.
static SOCKEL: Catalog = phrasebook::sockel024::catalog!(sockel::l10n::SOURCES);

let book = Phrasebook::builder()
    .catalog(&APP)
    .catalog(&SOCKEL)
    .build();
html! {
    <ContextProvider<Phrases> context={phrases}>
        <phrasebook::sockel024::Provide>{ app }</phrasebook::sockel024::Provide>
    </ContextProvider<Phrases>>
}"#;

const L10N_RUST_0_24: &[Change] = &[
    (
        "`ContextProvider<Phrases>` translating sockel's components",
        "`ContextProvider<Translator>`: `Translator::new` wraps any `Translate`, which phrasebook's `sockel024` feature implements for `Phrases`",
    ),
    (
        "`sockel::l10n::CATALOG`",
        "`phrasebook::sockel024::catalog!(sockel::l10n::SOURCES)`, added after the app's own catalogs",
    ),
    (
        "`sockel::l10n::Phrases`, `Phrases::empty()`, `Phrases::text`",
        "`Option<Translator>` and `Translator::text`; without a translator, components say sockel's English",
    ),
    (
        "`sockel::l10n::missing(lang, catalogs)`",
        "`phrasebook::sockel024::missing(lang, sockel::l10n::ids(), &[&APP, &SOCKEL])`: `ids()` lists the ids the build's features say",
    ),
    (
        "`manual_title(&phrases, ..)`",
        "`manual_title(translator.as_ref(), ..)`: an `Option<&Translator>`",
    ),
];

const MANUAL_RUST_0_24: &[Change] = &[
    (
        "`manual={trug_manual::include!()}` with sockel's `manual` feature",
        "the same, with trug-manual's sockel-core feature on: trug-manual's `Manual` is a `ManualSource`",
    ),
    (
        "`ManualRef::get() -> Option<&trug_manual::Manual>`",
        "`ManualRef::get() -> Option<&dyn ManualSource>`: a page is `ManualPage`, the navigation `ManualGroup`s of `ManualItem`s",
    ),
    (
        "`manual_title(.., Some(&manual), ..)` with a `&trug_manual::Manual`",
        "`Option<&dyn ManualSource>`",
    ),
    (
        "two `ManualRef`s of equal manuals behind different pointers are equal",
        "equal only when they are the same manual: a manual fetched again re-renders once",
    ),
];

const SASS_0_24: &[Change] = &[
    (
        "`button-part`, `code-empty-mark`, `code-mark`, `quiet-field`, `quiet-rest`, `scrim-blur`, `scroll-fade`, `sheet`, `sheet-scrim`, `tones` mixins",
        "no longer forwarded by `pkg:sockel`: the mixins reference lists the public ones",
    ),
    (
        "`emits`, `quiet-out`, `quiet-pad`, `quiet-width`, `table-cell-room` functions",
        "no longer forwarded by `pkg:sockel`",
    ),
    (
        "`@use \"pkg:sockel/tokens\"`",
        "`@use \"sockel\" as p;`: only what `pkg:sockel` forwards is API, `pkg:sockel/tokens` is not",
    ),
];

/// The defaults 0.16 changed, and the value that brings the 0.15 look back.
const DEFAULTS_0_16: &[Change] = &[
    ("`$choice-fill`", "`var(--surface)`"),
    ("`$choice-edge` (new)", "`var(--field-border)`"),
    ("`$choice-radius`", "`var(--radius-md)`"),
    ("`$choice-ink`", "`var(--text)`"),
    ("`$choice-hover-ink`", "`null`"),
    ("`$choice-selected-fill`", "`var(--accent)`"),
    ("`$choice-selected-ink`", "`var(--on-accent)`"),
    ("`$dialog-shadow`", "`var(--shadow-1)`"),
    ("`$popover-shadow`", "`var(--shadow-1)`"),
    ("`$row-list-item-height`", "`var(--control-height)`"),
    (
        "`$row-list-hover-fill`",
        "`color-mix(in srgb, var(--text) 4%, transparent)`",
    ),
];

/// Two typical 0.11 changes, before and after.
const EXAMPLE_0_11: &str = r#"// 0.10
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

/// A subsection's head under a release's, linkable like a section's.
fn sub_head(title: &'static str) -> Html {
    html! {
        <SectionHead
            title={heading_link(crate::route::section(ID, title), title)}
            level={HeadLevel::H3}
        />
    }
}

/// What a release that breaks asks of the apps on the one before.
///
/// One section per breaking release, newest first: a new one goes on top.
#[function_component]
pub fn MigratingPage() -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("What each breaking release changes that an app may meet, and what to \
                   write instead, newest first. Releases not listed here only added things \
                   or changed the look: they need no change. To cross several releases, \
                   follow each section from the oldest up. Releases before 0.10 have no \
                   list here: move to 0.10 first.") }
            </p>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.26 to 0.27") }
                <p class={class::PROSE}>
                    { prose("sockel has a crate per framework now. The `sockel` crate is \
                       deprecated and re-exports `sockel-yew023`, with the same features and \
                       styles, so an app on it keeps building; new apps depend on \
                       `sockel-yew023`.") }
                </p>
                { table("From sockel to sockel-yew023", &["sockel", "sockel-yew023"], FRAMEWORK_CRATES) }
                { sub_head("sockel-core 1.0") }
                <p class={class::PROSE}>
                    { prose("The types a translation engine or a manual format implements are \
                       in sockel-core 1.0, which no longer follows sockel's version. An app \
                       that takes its translator or manual from another crate needs a \
                       version of that crate for sockel-core 1. One that implements \
                       `Translate` or `ManualSource` itself changes this:") }
                </p>
                { table("sockel-core, 0.26 to 1.0", &["0.26", "1.0"], CORE_1_0) }
                { sub_head("phrasebook 0.5") }
                <p class={class::PROSE}>
                    { prose("With `l10n`, an app on phrasebook takes phrasebook 0.5.0, which \
                       needs Rust 1.95, and turns on `sockel` in place of `sockel026`; the \
                       `phrasebook::sockel026` module becomes `phrasebook::sockel`. \
                       `Phrases` is no longer itself a `Translate`, so \
                       `Translator::new(phrases)` becomes \
                       `phrasebook::sockel::translator(phrases)`. A fixed language is written \
                       `lang!(\"sv-SE\")` rather than `Lang::new(\"sv-SE\")`, \
                       `phrases.store()` is `browser::store(phrases.lang())`, \
                       `html_around(phrases, id, args, name, element)` is \
                       `html_msg(phrases, id, args, [(name, element)])`, and `Phrases::text` \
                       returns a `Text` rather than an `Rc<str>`.") }
                </p>
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.25 to 0.26") }
                <p class={class::PROSE}>
                    { prose("Nothing in sockel itself changed, but the crates that implement its \
                       traits have a feature for each breaking release. With `l10n`, take \
                       phrasebook 0.3.2 and turn on `sockel026` in place of `sockel024`; the \
                       `phrasebook::sockel024` module becomes `phrasebook::sockel026`. With \
                       `manual`, take trug-manual 0.4.2 and turn on `sockel-core026` in place \
                       of `sockel-core024`.") }
                </p>
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.24 to 0.25") }
                <p class={class::PROSE}>
                    { prose("The GitHub logo files in the `sockel:github` set, new in 0.24.9, \
                       are renamed to kebab-case. An app using the set renames its entries \
                       under `sets` and the matching `style::Icon` variants; the grant and \
                       the files' contents are the same.") }
                </p>
                { table("Brand logos, 0.24 to 0.25", &["0.24.9", "0.25"], BRAND_FILES_0_25) }
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.23 to 0.24") }
                <p class={class::PROSE}>
                    { prose("The last cleanup before 1.0: what an app builds is built through \
                       `new`, `default()` and setters, and what an app matches on is \
                       `#[non_exhaustive]`, so later releases can add without breaking. \
                       The compiler names each place to change. sockel now declares its \
                       minimum versions: Rust 1.88 and trug 0.4.0.") }
                </p>
                <CodeCard code={EXAMPLE_0_24} />
                { sub_head("Rust in 0.24") }
                { table("Rust, 0.23 to 0.24", &["0.23", "0.24"], RUST_0_24) }
                { sub_head("Sass in 0.24") }
                <p class={class::PROSE}>
                    { prose("`$omit` naming a part sockel lacks, or one its feature already \
                       leaves out, now warns instead of failing. sockel's own mixins and \
                       functions are no longer forwarded:") }
                </p>
                { table("Sass, 0.23 to 0.24", &["0.23", "0.24"], SASS_0_24) }
                { sub_head("Translations in 0.24") }
                <p class={class::PROSE}>
                    { prose("sockel no longer depends on phrasebook. With `l10n`, components \
                       ask a `Translator` the app provides, and the glue to phrasebook moved \
                       into phrasebook 0.3, behind its `sockel024` feature. An app on phrasebook \
                       turns that feature on, builds sockel's catalog with \
                       `phrasebook::sockel024::catalog!`, and wraps its root in \
                       `phrasebook::sockel024::Provide`, inside the existing \
                       `ContextProvider<Phrases>`. Its own words still read `Phrases`.") }
                </p>
                <CodeCard code={L10N_0_24} />
                { table("Translations, 0.23 to 0.24", &["0.23", "0.24"], L10N_RUST_0_24) }
                { sub_head("Manuals in 0.24") }
                <p class={class::PROSE}>
                    { prose("sockel no longer depends on trug-manual. `Manual` reads any \
                       `ManualSource`, which trug-manual implements behind its sockel-core \
                       feature. A site turns that feature on; its markup stays the same.") }
                </p>
                { table("Manuals, 0.23 to 0.24", &["0.23", "0.24"], MANUAL_RUST_0_24) }
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.19 to 0.20") }
                <p class={class::PROSE}>
                    { prose("`PickerOption` gained a `group` field. A `PickerOption` built as a \
                       struct literal must set it (`group: None`); one built with \
                       `PickerOption::new` needs no change.") }
                </p>
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.15 to 0.16") }
                <p class={class::PROSE}>
                    { prose("No Sass variable was removed, but several defaults changed: \
                       `Choice` took the segmented look it shares with `Tabs` `segmented`, \
                       and dialogs, popovers and row lists read the new elevation and table \
                       settings. An app that wants the 0.15 look back sets these in its \
                       `style/_sockel.scss`:") }
                </p>
                { table("Defaults, 0.15 to 0.16", &["Variable", "0.15 value"], DEFAULTS_0_16) }
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.14 to 0.15") }
                <p class={class::PROSE}>
                    { prose("`Table`'s `columns` is a `Columns` rather than a `usize`. Markup \
                       is unchanged (`columns=3` and `columns={n}` still take a count), but \
                       code that reads `props.columns` as a number calls \
                       `props.columns.len()`, and a `TableProps` built in Rust takes \
                       `Columns::from(n)`.") }
                </p>
            </Stack>
            <Stack gap={Gap::Snug}>
                { section_head(ID, "0.10 to 0.11") }
                <p class={class::PROSE}>
                    { prose("Nearly every change below is a rename or a removed function, so \
                       the compiler names each place to change; work down its list.") }
                </p>
                <CodeCard code={EXAMPLE_0_11} />
                <Stack gap={Gap::Snug}>
                    { sub_head("Callback props") }
                    <p class={class::PROSE}>
                        { prose("One rule names them now: a DOM event passed through keeps Yew's \
                           name (`onclick`, `onkeydown`), a component's own event is `on_<verb>`, \
                           and closing is always `on_dismiss`. `on_input`, `on_change` and the \
                           existing `on_dismiss` props are unchanged.") }
                    </p>
                    { table("Callback props", &["0.10", "0.11"], CALLBACKS) }
                </Stack>
                <Stack gap={Gap::Snug}>
                    { sub_head("Class builders") }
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
                    { sub_head("Translations and styles") }
                    { table("Translations and styles", &["0.10", "0.11"], OTHER) }
                </Stack>
                <Stack gap={Gap::Snug}>
                    { sub_head("Leaving parts out") }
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
                    { sub_head("trug") }
                    <p class={class::PROSE}>
                        { prose("sockel-build is retired: trug compiles the app's Sass with \
                           sockel's, and checks its classes. An app on sockel-build moves \
                           over as follows. The published sockel-build 0.10 keeps working \
                           with sockel 0.10.") }
                    </p>
                    { table("trug", &["0.10", "0.11"], BUILD) }
                </Stack>
                <Stack gap={Gap::Snug}>
                    { sub_head("New in 0.11") }
                    <p class={class::PROSE}>
                        { "Nothing here needs a change; each replaces something apps built themselves." }
                    </p>
                    { table("New in 0.11", &["Added", "What it is for"], ADDED) }
                </Stack>
            </Stack>
        </Stack>
    }
}
