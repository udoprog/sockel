use yew::prelude::*;

use sockel_yew023::{
    Badge, Button, ButtonSize, ButtonVariant, ChoiceList, ChoicePopup, Cluster, Dismiss, Field,
    Gap, Glyph, Icon, PickerDialog, PickerMenu, PickerOption, PickerVariant, Stack,
    field_describedby, toggled,
};

use super::fields::use_control_id;
use super::leptos::picker as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select as Control, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const VARIANTS: &[(&str, PickerVariant)] = &[
    ("Field", PickerVariant::Field),
    ("Small", PickerVariant::Small),
];

const TEXTS: &[(&str, Text)] = &[
    ("Short", Text::Short),
    ("Medium", Text::Medium),
    ("Long", Text::Long),
    ("Long, unbroken", Text::Unbroken),
];

/// What an option carries before its label.
#[derive(Clone, Copy, PartialEq)]
pub enum Icons {
    None,
    Glyph,
    /// A boxed tile, as large as a row.
    Tile,
    /// A boxed tile in the list and a bare glyph in the field.
    TileAndField,
}

const ICONS: &[(&str, Icons)] = &[
    ("None", Icons::None),
    ("Glyph", Icons::Glyph),
    ("Tile", Icons::Tile),
    ("Tile, field_icon glyph", Icons::TileAndField),
];

/// How many options a picker offers.
const COUNTS: &[(&str, usize)] = &[("5 (no search)", 5), ("24 (searches)", 24), ("0", 0)];

pub const LANGUAGES: [(&str, &str, &str); 24] = [
    ("Swedish", "sv", "svenska"),
    ("Swedish (Finland)", "sv-FI", "svenska"),
    ("English (Sweden)", "en-SE", ""),
    ("English", "en", ""),
    ("Finnish", "fi", "suomi"),
    ("Norwegian", "nb", "norsk bokmal"),
    ("Danish", "da", "dansk"),
    ("Icelandic", "is", "islenska"),
    ("Lule Sami (Sweden)", "smj-SE", ""),
    ("Dutch", "nl", "nederlands"),
    ("German", "de", "deutsch"),
    ("French", "fr", "francais"),
    ("Spanish", "es", "espanol"),
    ("Portuguese", "pt", "portugues"),
    ("Italian", "it", "italiano"),
    ("Polish", "pl", "polski"),
    ("Czech", "cs", "cestina"),
    ("Hungarian", "hu", "magyar"),
    ("Estonian", "et", "eesti"),
    ("Latvian", "lv", "latviesu"),
    ("Lithuanian", "lt", "lietuviu"),
    ("Greek", "el", ""),
    ("Turkish", "tr", "turkce"),
    ("Japanese", "ja", "nihongo"),
];

/// The groups the options are in, the first two in none.
#[derive(Clone, Copy, PartialEq)]
pub enum Groups {
    None,
    Two,
    Many,
}

const GROUPS: &[(&str, Groups)] = &[
    ("None", Groups::None),
    ("Two", Groups::Two),
    ("Many", Groups::Many),
];

impl Groups {
    pub fn of(self, i: usize) -> Option<String> {
        match self {
            Groups::None => None,
            _ if i < 2 => None,
            Groups::Two => Some(if i < 9 { "Nordic" } else { "Europe" }.to_owned()),
            Groups::Many => Some(format!("Group {}", (i + 1) / 3)),
        }
    }
}

fn languages(
    count: usize,
    text: Text,
    icons: Icons,
    badge: bool,
    marked: bool,
) -> Vec<PickerOption<usize>> {
    LANGUAGES
        .iter()
        .take(count)
        .enumerate()
        .map(|(i, &(name, code, native))| {
            let label = if i == 0 {
                text.of(name)
            } else {
                name.to_owned()
            };
            let mut option = PickerOption::new(i, label).detail(code).keywords(native);
            let glyph = html! { <Icon glyph={Glyph::Search} /> };
            option = match icons {
                Icons::None => option,
                Icons::Glyph => option.icon(glyph),
                Icons::Tile => option.icon(tile(glyph)),
                Icons::TileAndField => option.icon(tile(glyph.clone())).field_icon(glyph),
            };
            if badge && i == 1 {
                option = option.badge(html! { <Badge>{ "New" }</Badge> });
            }
            option.disabled(i == 3).marked(marked && i == 2)
        })
        .collect()
}

fn tile(glyph: Html) -> Html {
    html! { <span class={class::TILE_ICON}>{ glyph }</span> }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub count: usize,
    pub text: Text,
    pub variant: PickerVariant,
    pub icons: Icons,
    pub fill: bool,
    pub invalid: bool,
    pub disabled: bool,
    pub always_search: bool,
    pub marked: bool,
    pub paged: bool,
    pub detail_below: bool,
    pub chevron: bool,
    pub trailing: bool,
    pub busy: bool,
    pub filter: bool,
    pub sheet: bool,
    pub fit: bool,
    pub groups: Groups,
}

impl Settings {
    pub fn page_size(&self) -> Option<usize> {
        self.paged.then_some(10)
    }

    fn options(&self) -> Vec<PickerOption<usize>> {
        let options = languages(self.count, self.text, self.icons, true, self.marked)
            .into_iter()
            .map(|o| match self.groups.of(o.value) {
                Some(group) => o.group(group),
                None => o,
            })
            .collect::<Vec<_>>();
        if !self.trailing {
            return options;
        }
        options
            .into_iter()
            .map(|o| {
                let origin = if o.value < 9 { "Nordic" } else { "Europe" };
                o.trailing(html! { origin })
            })
            .collect()
    }
}

#[derive(Clone, PartialEq)]
pub struct PickerShown {
    pub settings: Settings,
    pub value: Option<usize>,
}

#[derive(Clone, PartialEq)]
pub struct MenuShown {
    pub settings: Settings,
    pub added: Vec<usize>,
    pub multi: bool,
    pub field: bool,
}

#[derive(Clone, PartialEq)]
pub struct DialogShown {
    pub settings: Settings,
    pub value: Option<usize>,
    pub chosen: Vec<usize>,
    pub multi: bool,
}

#[derive(Clone, PartialEq)]
pub struct PopupShown {
    pub chosen: Vec<usize>,
}

#[derive(Properties, PartialEq)]
struct SampleProps {
    settings: Settings,
    value: Option<usize>,
    on_change: Callback<usize>,
}

#[function_component]
fn PickerSample(props: &SampleProps) -> Html {
    let s = props.settings;
    let id = use_control_id();
    let nordic = use_state_eq(|| false);
    let error = s.invalid.then(|| html! { "Pick a language you read." });
    let mut options = s.options();
    let filter = if s.filter {
        if *nordic {
            options.truncate(9);
        }
        let onclick = {
            let nordic = nordic.clone();
            Callback::from(move |_: MouseEvent| nordic.set(!*nordic))
        };
        html! {
            <Button size={ButtonSize::Small} selected={*nordic} {onclick} testid="picker-nordic">
                { "Nordic only" }
            </Button>
        }
    } else {
        Html::default()
    };
    html! {
        <Stack>
            <Field id={id.clone()} label={html! { "Language" }} error={error} reserve_error=true
                disabled={s.disabled}>
                <sockel_yew023::Picker<usize> id={id.clone()} {options} page_size={s.page_size()}
                    busy={s.busy} {filter} sheet={s.sheet} fit={s.fit}
                    value={props.value} on_change={props.on_change.clone()}
                    label="Language" placeholder="Choose a language" variant={s.variant}
                    fill={s.fill} invalid={s.invalid} disabled={s.disabled}
                    always_search={s.always_search} detail_below={s.detail_below}
                    describedby={field_describedby(&id, false, s.invalid)} testid="picker" />
            </Field>
            <p class={class::SAMPLE}>{ "The trigger holds its width regardless of what is selected. Once there are more than eight options, a ranked search field appears automatically and the popup keeps a fixed height." }</p>
        </Stack>
    }
}

#[derive(Properties, PartialEq)]
struct MenuFrameProps {
    state: MenuShown,
    on_pick: Callback<usize>,
}

/// One frame's, open by itself.
#[function_component]
fn MenuFrame(props: &MenuFrameProps) -> Html {
    let open = use_state(|| false);
    let MenuShown {
        settings: s,
        added,
        multi,
        field,
    } = &props.state;
    let options = s.options();
    let names: Vec<String> = added
        .iter()
        .filter_map(|&i| options.get(i).map(|o| o.label.to_string()))
        .collect();
    let on_toggle = {
        let open = open.clone();
        Callback::from(move |to: bool| open.set(to))
    };
    let done = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(false))
    };
    html! {
                <Stack>
                    <Cluster>
                        <PickerMenu<usize> {options} on_pick={props.on_pick.clone()} text={html! { "Add a language" }}
                            label="Add a language" always_search={s.always_search} page_size={s.page_size()}
                            icon={s.chevron.then(|| html! { <Icon glyph={Glyph::Plus} /> })} chevron={s.chevron}
                            detail_below={s.detail_below} multi={*multi} chosen={added.clone()}
                            open={multi.then_some(*open)} {on_toggle} field={*field}
                            fit={s.fit} disabled={s.disabled} testid="picker-menu">
                            if *multi {
                                <Button variant={ButtonVariant::Primary} size={ButtonSize::Small} onclick={done}>
                                    { "Done" }
                                </Button>
                            }
                        </PickerMenu<usize>>
                    </Cluster>
                    <p class={class::SAMPLE}>{ format!("Added: {}", if names.is_empty() { "none".to_owned() } else { names.join(", ") }) }</p>
                </Stack>
    }
}

#[derive(Properties, PartialEq)]
struct DialogFrameProps {
    state: DialogShown,
    on_pick: Callback<usize>,
}

/// One frame's, open by itself.
#[function_component]
fn DialogFrame(props: &DialogFrameProps) -> Html {
    let open = use_state(|| false);
    let DialogShown {
        settings: s,
        value,
        chosen,
        multi,
    } = &props.state;
    let options = s.options();
    let on_pick = {
        let (open, multi, on_pick) = (open.clone(), *multi, props.on_pick.clone());
        Callback::from(move |v: usize| {
            on_pick.emit(v);
            if !multi {
                open.set(false);
            }
        })
    };
    let close = {
        let open = open.clone();
        Callback::from(move |()| open.set(false))
    };
    let actions = multi.then(|| {
        html! { <Button variant={ButtonVariant::Primary} onclick={close.reform(|_: MouseEvent| ())}>{ "Done" }</Button> }
    });
    html! {
                <Stack>
                    <Cluster>
                        <Button onclick={{ let open = open.clone(); Callback::from(move |_| open.set(true)) }}
                            disabled={s.disabled} testid="picker-dialog-open">{ "Choose languages" }</Button>
                    </Cluster>
                    <ChoiceList<usize> options={options.clone()} value={*value} multi={*multi}
                        chosen={chosen.clone()} on_pick={on_pick.clone()} label="Languages"
                        always_search={s.always_search} page_size={s.page_size()} testid="choice-list" />
                    <p class={class::SAMPLE}>{ "The same ChoiceList rendered inline: filtering keeps its height steady, and the dialog opens it with the search field already focused." }</p>
                    <PickerDialog<usize> open={*open} on_dismiss={close.reform(|_: sockel_yew023::Dismiss| ())} title="Languages"
                        {options} value={*value} multi={*multi} chosen={chosen.clone()} {on_pick}
                        actions={actions.unwrap_or_default()} testid="picker-dialog" />
                </Stack>
    }
}

#[derive(Properties, PartialEq)]
struct PopupFrameProps {
    state: PopupShown,
    on_pick: Callback<usize>,
}

/// One frame's, open by itself.
#[function_component]
fn PopupFrame(props: &PopupFrameProps) -> Html {
    let opener = use_node_ref();
    let open = use_state_eq(|| false);
    let chosen = &props.state.chosen;
    let options = languages(12, Text::Short, Icons::None, true, false);
    let close = {
        let open = open.clone();
        Callback::from(move |_: Dismiss| open.set(false))
    };
    let onclick = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    let done = close.reform(|_: MouseEvent| Dismiss::Outside);
    html! {
                <Cluster>
                    <Button node_ref={opener.clone()} variant={ButtonVariant::Ghost}
                        icon={html! { <Icon glyph={Glyph::Plus} /> }} chevron=true
                        expanded={Some(*open)} haspopup={AttrValue::Static("listbox")} {onclick}
                        testid="choice-popup-opener">
                        { format!("Readers: {}", chosen.len()) }
                    </Button>
                    <ChoicePopup anchor={opener} open={*open} on_dismiss={close} testid="choice-popup">
                        <Stack>
                            <p class={class::SAMPLE}>{ "Choose who can read this item" }</p>
                            <ChoiceList<usize> {options} multi=true chosen={chosen.clone()} on_pick={props.on_pick.clone()}
                                label="Readers" autofocus=true />
                            <Cluster>
                                <Button variant={ButtonVariant::Primary} onclick={done}>{ "Done" }</Button>
                            </Cluster>
                        </Stack>
                    </ChoicePopup>
                </Cluster>
    }
}

fn settings_controls(settings: &UseStateHandle<Settings>) -> Html {
    let s = **settings;
    let set = |f: fn(&mut Settings, bool)| {
        let settings = settings.clone();
        Callback::from(move |on| {
            let mut next = *settings;
            f(&mut next, on);
            settings.set(next);
        })
    };
    html! {
        <>
            <Control<usize> label="options" options={COUNTS} value={s.count} on_change={{
                let settings = settings.clone();
                Callback::from(move |count| settings.set(Settings { count, ..*settings }))
            }} />
            <Control<Text> label="Option text" options={TEXTS} value={s.text} on_change={{
                let settings = settings.clone();
                Callback::from(move |text| settings.set(Settings { text, ..*settings }))
            }} />
            <Control<PickerVariant> label="variant" options={VARIANTS} value={s.variant} on_change={{
                let settings = settings.clone();
                Callback::from(move |variant| settings.set(Settings { variant, ..*settings }))
            }} />
            <Control<Icons> label="icons" options={ICONS} value={s.icons} on_change={{
                let settings = settings.clone();
                Callback::from(move |icons| settings.set(Settings { icons, ..*settings }))
            }} />
            <Control<Groups> label="groups" options={GROUPS} value={s.groups} on_change={{
                let settings = settings.clone();
                Callback::from(move |groups| settings.set(Settings { groups, ..*settings }))
            }} />
            <Toggle label="always_search" value={s.always_search} on_change={set(|s, on| s.always_search = on)} />
            <Toggle label="page_size 10" value={s.paged} on_change={set(|s, on| s.paged = on)} />
            <Toggle label="marked (English (Sweden))" value={s.marked} on_change={set(|s, on| s.marked = on)} />
            <Toggle label="detail_below" value={s.detail_below} on_change={set(|s, on| s.detail_below = on)} />
            <Toggle label="trailing (Picker)" value={s.trailing} on_change={set(|s, on| s.trailing = on)} />
            <Toggle label="busy (Picker)" value={s.busy} on_change={set(|s, on| s.busy = on)} />
            <Toggle label="filter (Picker)" value={s.filter} on_change={set(|s, on| s.filter = on)} />
            <Toggle label="sheet (Picker, on a phone)" value={s.sheet} on_change={set(|s, on| s.sheet = on)} />
            <Toggle label="fit (Picker, PickerMenu)" value={s.fit} on_change={set(|s, on| s.fit = on)} />
            <Toggle label="chevron (PickerMenu, with an icon)" value={s.chevron} on_change={set(|s, on| s.chevron = on)} />
            <Toggle label="fill" value={s.fill} on_change={set(|s, on| s.fill = on)} />
            <Toggle label="invalid" value={s.invalid} on_change={set(|s, on| s.invalid = on)} />
            <Toggle label="disabled" value={s.disabled} on_change={set(|s, on| s.disabled = on)} />
        </>
    }
}

pub fn initial() -> Settings {
    Settings {
        count: 24,
        text: Text::Short,
        variant: PickerVariant::Field,
        icons: Icons::None,
        fill: false,
        invalid: false,
        disabled: false,
        always_search: false,
        marked: false,
        paged: false,
        detail_below: false,
        chevron: false,
        trailing: false,
        busy: false,
        filter: false,
        sheet: false,
        fit: false,
        groups: Groups::None,
    }
}

const OPTIONS_LET: &str = "let options = vec![PickerOption::new(Lang::Sv, \"Swedish\").detail(\"sv\").keywords(\"svenska\"), ..];";

#[function_component]
pub fn PickerPage() -> Html {
    let framework = use_framework();
    let settings = use_state(initial);
    let value = use_state(|| None::<usize>);
    let s = *settings;
    let code = snippet_in(
        framework,
        &[OPTIONS_LET.to_owned()],
        El::new("Picker<Lang>")
            .expr("options", "options")
            .expr("value", "lang")
            .expr("on_change", "set_lang")
            .text("label", "Language")
            .text("placeholder", "Choose a language")
            .variant("variant", s.variant)
            .flag("always_search", s.always_search)
            .expr_if(s.paged, "page_size", "Some(10)")
            .flag("detail_below", s.detail_below)
            .flag("busy", s.busy)
            .expr_if(
                s.filter,
                "filter",
                "html! { <Button ..>{ \"Nordic only\" }</Button> }",
            )
            .flag("sheet", s.sheet)
            .flag("fit", s.fit)
            .flag("fill", s.fill)
            .flag("invalid", s.invalid)
            .flag("disabled", s.disabled),
    );
    let on_change = {
        let value = value.clone();
        Callback::from(move |v: usize| value.set(Some(v)))
    };
    let sample = match framework {
        Framework::Yew023 => html! {
                <PickerSample settings={s} value={*value} {on_change} />
        },
        Framework::Leptos08 => {
            html! {
                <Island<PickerShown, usize> state={PickerShown { settings: s, value: *value }}
                    on_event={on_change} view={leptos::picker as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Picker<T>` when users choose from rich or lengthy option sets that \
                   benefit from icons, secondary details, badges, and ranked search. Build items \
                   with `PickerOption::new(value, label)` (plus `.detail(...)`, `.keywords(...)`, \
                   `.icon(...)`, `.badge(...)`, `.trailing(...)`, `.marked(...)`, \
                   `.disabled(...)`, and `.group(...)` to list adjacent ones under a heading), then pass `options`, `value`, `on_change`, `label`, and \
                   `placeholder`. The field fits an option's icon into a glyph's box; give \
                   `.field_icon(...)` to show another there, such as a bare glyph where \
                   `.icon(...)` is a list tile. Past `SEARCH_FROM` (8) options—or when `always_search` is \
                   set—a search field appears with prefix matches ranked first, while the popup \
                   holds a fixed `--picker-rows` height. Use `variant` (`PickerVariant::Field` or \
                   `Small`), `detail_below`, `page_size`, `filter`, `busy`, `fit`, or `sheet` to \
                   tailor the popup. Try the controls below and copy the generated Yew markup \
                   from the Code panel.") }
            </p>
            <Demo controls={settings_controls(&settings)} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn PickerMenuPage() -> Html {
    let framework = use_framework();
    let settings = use_state(initial);
    let added = use_state(Vec::<usize>::new);
    let multi = use_state(|| false);
    let field = use_state(|| false);
    let s = *settings;
    let on_pick = {
        let (added, multi) = (added.clone(), *multi);
        Callback::from(move |v: usize| {
            if multi {
                added.set(toggled(&added, &v));
            } else if !added.contains(&v) {
                added.set(added.iter().copied().chain([v]).collect());
            }
        })
    };
    let code = snippet_in(
        framework,
        &[OPTIONS_LET.to_owned()],
        El::new("PickerMenu<Lang>")
            .expr("options", "options")
            .expr("on_pick", "add_lang")
            .expr("text", "html! { \"Add a language\" }")
            .flag("field", *field)
            .text("label", "Add a language")
            .expr_if(
                s.chevron,
                "icon",
                "Some(html! { <Icon glyph={Glyph::Plus} /> })",
            )
            .flag("chevron", s.chevron)
            .flag("always_search", s.always_search)
            .expr_if(s.paged, "page_size", "Some(10)")
            .flag("detail_below", s.detail_below)
            .flag("fit", s.fit)
            .flag("multi", *multi)
            .expr_if(*multi, "chosen", "chosen")
            .expr_if(*multi, "open", "Some(*open)")
            .expr_if(*multi, "on_toggle", "set_open")
            .flag("disabled", s.disabled),
    );
    let controls = html! {
        <>
            { settings_controls(&settings) }
            <Toggle label="multi, with Done" value={*multi} on_change={bind(&multi)} />
            <Toggle label="field" value={*field} on_change={bind(&field)} />
        </>
    };
    let state = MenuShown {
        settings: s,
        added: (*added).clone(),
        multi: *multi,
        field: *field,
    };
    let sample = match framework {
        Framework::Yew023 => html! { <MenuFrame {state} {on_pick} /> },
        Framework::Leptos08 => html! {
            <Island<MenuShown, usize> {state} on_event={on_pick}
                view={leptos::menu as fn(_, _) -> _} />
        },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `PickerMenu<T>` when an action button—such as \"Add a language\"—opens \
                   a searchable `ChoiceList` to pick an item rather than displaying the current \
                   value like a form field. Pass `options`, `on_pick`, button `text` or `icon`, \
                   and an accessible `label`; picking an option invokes `on_pick` and closes the \
                   popup by default. Set `multi=true` with `chosen`, controlled `open` and \
                   `on_toggle`, and footer children (such as a Done button) when users should \
                   toggle several items before closing, or set `field=true` and `chevron=true` to \
                   style the trigger like a field. Try the controls below and copy the generated \
                   Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn PickerDialogPage() -> Html {
    let framework = use_framework();
    let settings = use_state(|| Settings {
        always_search: true,
        ..initial()
    });
    let multi = use_state(|| true);
    let chosen = use_state(|| vec![0usize, 4]);
    let value = use_state(|| Some(0usize));
    let s = *settings;
    let on_pick = {
        let (chosen, value, multi) = (chosen.clone(), value.clone(), *multi);
        Callback::from(move |v: usize| {
            if multi {
                chosen.set(toggled(&chosen, &v));
            } else {
                value.set(Some(v));
            }
        })
    };
    let controls = html! {
        <>
            { settings_controls(&settings) }
            <Toggle label="multi" value={*multi} on_change={bind(&multi)} />
        </>
    };
    let code = snippet_in(
        framework,
        &[OPTIONS_LET.to_owned()],
        El::new("PickerDialog<Lang>")
            .expr("open", "open")
            .expr("on_dismiss", "close")
            .text("title", "Languages")
            .expr("options", "options")
            .flag("multi", *multi)
            .expr_if(*multi, "chosen", "langs")
            .expr_if(!*multi, "value", "lang")
            .expr("on_pick", "pick")
            .expr_if(
                *multi,
                "actions",
                "html! { <Button onclick={done}>{ \"Done\" }</Button> }",
            ),
    );
    let state = DialogShown {
        settings: s,
        value: *value,
        chosen: (*chosen).clone(),
        multi: *multi,
    };
    let sample = match framework {
        Framework::Yew023 => html! { <DialogFrame {state} {on_pick} /> },
        Framework::Leptos08 => html! {
            <Island<DialogShown, usize> {state} on_event={on_pick}
                view={leptos::dialog as fn(_, _) -> _} />
        },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `PickerDialog<T>` when choosing from a large option set (such as \
                   languages, countries, or team members) works best in a dedicated modal with \
                   its search box focused on open. Pass `open`, `on_dismiss`, `title`, `options`, \
                   and `on_pick`, choosing single-select (`value`) or multi-select (`multi=true`, \
                   `chosen`, and footer `actions` such as a Done button). You can also embed the \
                   underlying `ChoiceList<T>` directly inline on a page, as shown below; in both \
                   places its height stays steady as you filter or see an empty result. Try the \
                   inline list and dialog below, then copy the generated Yew markup from the Code \
                   panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn ChoicePopupPage() -> Html {
    let framework = use_framework();
    let chosen = use_state(Vec::<usize>::new);
    let on_pick = {
        let chosen = chosen.clone();
        Callback::from(move |v: usize| chosen.set(toggled(&chosen, &v)))
    };
    let code = snippet_in(
        framework,
        &["let opener = use_node_ref();".to_owned()],
        El::new("ChoicePopup")
            .expr("anchor", "opener")
            .expr("open", "*open")
            .expr("on_dismiss", "close")
            .expr(
                "children",
                "html! { <ChoiceList<Lang> multi=true autofocus=true .. /> }",
            ),
    );
    let state = PopupShown {
        chosen: (*chosen).clone(),
    };
    let sample = match framework {
        Framework::Yew023 => html! { <PopupFrame {state} {on_pick} /> },
        Framework::Leptos08 => html! {
            <Island<PopupShown, usize> {state} on_event={on_pick}
                view={leptos::popup as fn(_, _) -> _} />
        },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `ChoicePopup` when you want to render your own trigger control and \
                   compose a `ChoiceList` alongside custom headers, explanatory notes, or footer \
                   buttons inside a positioned overlay. Pass your trigger's `NodeRef` in \
                   `anchor`, control visibility with `open` and `on_dismiss`, and optionally set \
                   `align`, `width`, `fit`, or `sheet` (with `title` on phones). Pressing Escape, \
                   tabbing away, or clicking outside dismisses the popup and returns focus to the \
                   trigger. Click the button below to try it out and copy the generated Yew \
                   markup from the Code panel.") }
            </p>
            <Demo controls={Html::default()} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}
