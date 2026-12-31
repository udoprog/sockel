use yew::prelude::*;

use sockel_yew023::{
    Align, Button, ButtonSize, Cluster, Field, Gap, InputGroup, InputKind, InputSize, Picker,
    PickerOption, PickerVariant, SearchField, SearchOption, SearchSelect, SelectOption, Stack,
    Stepper, TextInput, Textarea, field_describedby, group_classes,
};

use super::fields::use_control_id;
use super::leptos::inputs as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const SIZES: &[(&str, InputSize)] = &[
    ("Regular", InputSize::Regular),
    ("Small", InputSize::Small),
    ("Touch", InputSize::Touch),
];

const KINDS: &[(&str, InputKind)] = &[
    ("Text", InputKind::Text),
    ("Email", InputKind::Email),
    ("Url", InputKind::Url),
    ("Tel", InputKind::Tel),
];

const BUTTONS: &[(&str, usize)] = &[("2", 2), ("0", 0), ("1", 1), ("3", 3)];

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

#[derive(Clone, Copy, PartialEq)]
pub struct TextSettings {
    pub kind: InputKind,
    pub size: InputSize,
    pub unit: Text,
    pub placeholder: bool,
    pub invalid: bool,
    pub disabled: bool,
    pub readonly: bool,
    pub busy: bool,
}

/// What a page's controls set, and the text its field holds.
#[derive(Clone, PartialEq)]
pub struct Shown<S> {
    pub settings: S,
    pub value: String,
}

#[derive(Properties, PartialEq)]
struct TextCaseProps {
    settings: TextSettings,
    value: AttrValue,
    on_input: Callback<String>,
}

#[function_component]
fn TextCase(props: &TextCaseProps) -> Html {
    let s = props.settings;
    let id = use_control_id();
    let unit_id = format!("{id}-unit");
    let area_id = format!("{id}-area");
    let select_id = format!("{id}-select");
    let error = s
        .invalid
        .then(|| html! { { "Use at least three letters" } });
    let describedby = field_describedby(&select_id, false, s.invalid);
    let placeholder = s.placeholder.then(|| AttrValue::from("Type here"));
    let unit = s.unit.of("ms");

    html! {
        <>
            <Field id={id.clone()} label={html! { "Name" }} error={error.clone()} reserve_error=true
                disabled={s.disabled} busy={s.busy}>
                <TextInput id={id.clone()} value={props.value.clone()} on_input={props.on_input.clone()}
                    kind={s.kind} size={s.size} placeholder={placeholder.clone()} invalid={s.invalid}
                    disabled={s.disabled} readonly={s.readonly} busy={s.busy} />
            </Field>
            <Field id={unit_id.clone()} label={html! { "Delay" }} error={error.clone()}
                reserve_error=true disabled={s.disabled} busy={s.busy}>
                <TextInput id={unit_id} value={props.value.clone()} on_input={props.on_input.clone()}
                    size={s.size} unit={html! { { unit } }} inputmode="numeric" maxlength={Some(6)}
                    placeholder={placeholder.clone()}
                    invalid={s.invalid} disabled={s.disabled} readonly={s.readonly} busy={s.busy} />
            </Field>
            <Field id={select_id.clone()} label={html! { "Unit" }} error={error.clone()}
                reserve_error=true disabled={s.disabled} busy={s.busy}>
                <select id={select_id} class={sockel_yew023::NativeSelect::default().size(s.size).invalid(s.invalid).fill(false).classes()}
                    disabled={s.disabled} aria-invalid={s.invalid.then_some("true")}
                    aria-describedby={describedby}>
                    <option>{ "Milliseconds" }</option>
                    <option>{ "Seconds" }</option>
                    <option>{ "Minutes" }</option>
                </select>
            </Field>
            <Field id={area_id.clone()} label={html! { "Notes" }} error={error} reserve_error=true
                disabled={s.disabled} busy={s.busy}>
                <Textarea id={area_id} value={props.value.clone()} on_input={props.on_input.clone()}
                    size={s.size} placeholder={placeholder} invalid={s.invalid}
                    disabled={s.disabled} readonly={s.readonly} busy={s.busy} />
            </Field>
        </>
    }
}

#[function_component]
pub fn TextInputPage() -> Html {
    let framework = use_framework();
    let settings = use_state(|| TextSettings {
        kind: InputKind::Text,
        size: InputSize::Regular,
        unit: Text::Short,
        placeholder: true,
        invalid: false,
        disabled: false,
        readonly: false,
        busy: false,
    });
    let value = use_state(|| String::from("Ada Lovelace"));
    let text = use_state(|| Text::Short);

    let pick_text = {
        let value = value.clone();
        let text = text.clone();
        Callback::from(move |t: Text| {
            value.set(t.of("Ada Lovelace"));
            text.set(t);
        })
    };
    let set = |f: fn(&mut TextSettings, bool)| {
        let settings = settings.clone();
        Callback::from(move |on| {
            let mut next = *settings;
            f(&mut next, on);
            settings.set(next);
        })
    };
    let s = *settings;
    let controls = html! {
        <>
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={pick_text} />
            <Select<InputSize> label="Size" options={SIZES} value={s.size} on_change={{
                let settings = settings.clone();
                Callback::from(move |size| settings.set(TextSettings { size, ..*settings }))
            }} />
            <Select<InputKind> label="Kind" options={KINDS} value={s.kind} on_change={{
                let settings = settings.clone();
                Callback::from(move |kind| settings.set(TextSettings { kind, ..*settings }))
            }} />
            <Select<Text> label="Unit" options={Text::OPTIONS} value={s.unit} on_change={{
                let settings = settings.clone();
                Callback::from(move |unit| settings.set(TextSettings { unit, ..*settings }))
            }} />
            <Toggle label="placeholder" value={s.placeholder} on_change={set(|s, on| s.placeholder = on)} />
            <Toggle label="invalid" value={s.invalid} on_change={set(|s, on| s.invalid = on)} />
            <Toggle label="disabled" value={s.disabled} on_change={set(|s, on| s.disabled = on)} />
            <Toggle label="readonly" value={s.readonly} on_change={set(|s, on| s.readonly = on)} />
            <Toggle label="busy" value={s.busy} on_change={set(|s, on| s.busy = on)} />
        </>
    };
    let on_input = bind(&value);
    let placeholder = |el: El| el.text_if(s.placeholder, "placeholder", "Type here");
    let common = |el: El| {
        placeholder(el)
            .variant("size", s.size)
            .flag("invalid", s.invalid)
            .flag("disabled", s.disabled)
            .flag("readonly", s.readonly)
            .flag("busy", s.busy)
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("")
            .child(common(
                El::new("TextInput")
                    .expr("id", "id.clone()")
                    .expr("value", "value.clone()")
                    .expr("on_input", "on_input.clone()")
                    .variant("kind", s.kind),
            ))
            .child(common(
                El::new("TextInput")
                    .expr("value", "value.clone()")
                    .expr("on_input", "on_input.clone()")
                    .expr("unit", framework.words(&s.unit.of("ms")))
                    .text("inputmode", "numeric")
                    .expr(
                        "maxlength",
                        match framework {
                            Framework::Yew023 => "Some(6)",
                            Framework::Leptos08 => "6",
                        },
                    ),
            ))
            .child(
                El::new("select")
                    .expr(
                        "class",
                        format!(
                            "NativeSelect::default().size(InputSize::{:?}).invalid({}).classes()",
                            s.size, s.invalid
                        ),
                    )
                    .flag("disabled", s.disabled),
            )
            .child(common(
                El::new("Textarea")
                    .expr("value", "value.clone()")
                    .expr("on_input", "on_input.clone()"),
            )),
    );

    let case = match framework {
        Framework::Yew023 => html! {
            <TextCase settings={s} value={AttrValue::from((*value).clone())} {on_input} />
        },
        Framework::Leptos08 => {
            let state = Shown {
                settings: s,
                value: (*value).clone(),
            };
            html! {
                <Island<Shown<TextSettings>, String> {state} on_event={on_input}
                    view={leptos::text as fn(_, _) -> _} />
            }
        }
    };
    let quiet = match framework {
        Framework::Yew023 => html! { <QuietFields /> },
        Framework::Leptos08 => html! {
            <Island<(), ()> state={()} on_event={Callback::noop()}
                view={leptos::quiet as fn(_, _) -> _} />
        },
    };
    let column = |&(name, size): &(&'static str, InputSize)| match framework {
        Framework::Yew023 => html! { <FieldColumn {name} {size} /> },
        Framework::Leptos08 => html! {
            <Island<(&'static str, InputSize), ()> state={(name, size)} on_event={Callback::noop()}
                view={leptos::column as fn(_, _) -> _} />
        },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `TextInput` for single-line text entry, `Textarea` for multi-line \
                   notes, and `NativeSelect::default().classes()` when you want a native `<select>` that matches \
                   Sockel's control height and borders. Pass `value` and `on_input` (plus optional \
                   `on_change` on commit), choose a `size` (`InputSize::Regular`, `Small`, or \
                   `Touch`) and `kind` (`InputKind::Text`, `Email`, `Url`, `Tel`, `Number`, or \
                   `DateTime`), and optionally add an inline `unit` suffix such as `ms` without \
                   shifting where the text begins. Inside a `Field`, both `TextInput` and \
                   `Textarea` pick up `id`, `describedby`, and `invalid` automatically; pass \
                   `autofocus`, `readonly`, `disabled`, or `busy` as needed. Use the controls \
                   below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { case }
                { shown("TextInputField::default().size(size).invalid(invalid).busy(busy).classes()", &sockel_yew023::TextInputField::default().size(s.size).invalid(s.invalid).busy(s.busy).classes()) }
                { shown("InputBox::default().size(size).invalid(invalid).disabled(disabled).busy(busy).classes()", &sockel_yew023::InputBox::default().size(s.size).invalid(s.invalid).disabled(s.disabled).busy(s.busy).classes()) }
                { shown("TextareaField::default().size(size).invalid(invalid).busy(busy).classes()", &sockel_yew023::TextareaField::default().size(s.size).invalid(s.invalid).busy(s.busy).classes()) }
                { shown("NativeSelect::default().size(size).invalid(invalid).fill(fill).classes()", &sockel_yew023::NativeSelect::default().size(s.size).invalid(s.invalid).fill(false).classes()) }
            </Demo>
            <p class={class::PROSE}>
                { prose("With `quiet`, a `TextInput`, `Textarea` or `SearchSelect` reads as the \
                   text around it until it is hovered or focused, and nothing moves as its frame \
                   shows. Set `--quiet-out: 0px` where the frame has no room outside the text, \
                   such as a table cell. A `Textarea` with `grow` is as high as its text, and \
                   with `enter_commits` Enter gives the text to `on_change`.") }
            </p>
            { quiet }
            <p class={class::PROSE}>
                { prose("Set `--field-width` on a column and every field in it takes that width: \
                   `TextInput`, `SearchField`, `SearchSelect`, `Select`, `NativeSelect` and \
                   `Picker`. `fill` still wins, and a `Stepper` keeps the width of its number. At \
                   one size they share a height, text size and edge, and their lists open at that \
                   size too (a `Picker` has no touch size).") }
            </p>
            <div style="--field-width: 13.75rem" data-testid="field-columns">
                <Cluster gap={Gap::Loose} align={Align::Top}>
                    { for SIZES.iter().map(column) }
                </Cluster>
            </div>
        </Stack>
    }
}

/// Quiet fields, each under the plain text it lines up with.
#[function_component]
fn QuietFields() -> Html {
    let name = use_state(|| String::from("Ada Lovelace"));
    let unit = use_state(|| String::from("170"));
    let empty = use_state(String::new);
    let hinted = use_state(String::new);
    let wrong = use_state(|| String::from("Nobody"));
    let notes = use_state(|| String::from("Wrote the first program."));
    let kept = use_state(|| String::from("none yet"));
    let plain = |text: &str, testid: &'static str| html! { <div data-testid={testid}>{ text.to_owned() }</div> };

    html! {
        <div data-testid="quiet-fields">
            <Stack gap={Gap::Snug}>
                { plain(&name, "quiet-plain") }
                <TextInput quiet=true label="Name" value={(*name).clone()} on_input={bind(&name)} testid="quiet-input" />
                <TextInput quiet=true label="Height" unit={html! { "cm" }} value={(*unit).clone()} on_input={bind(&unit)} testid="quiet-unit" />
                <TextInput quiet=true label="Alias" value={(*empty).clone()} on_input={bind(&empty)} testid="quiet-empty" />
                <TextInput quiet=true label="Title" placeholder="Title" value={(*hinted).clone()} on_input={bind(&hinted)} testid="quiet-placeholder" />
                <TextInput quiet=true label="Friend" invalid=true value={(*wrong).clone()} on_input={bind(&wrong)} testid="quiet-invalid" />
                { plain(&notes, "quiet-plain-notes") }
                <Textarea quiet=true grow=true enter_commits=true rows={1} label="Notes" value={(*notes).clone()}
                    on_input={bind(&notes)} on_change={bind(&kept)} testid="quiet-area" />
                <Textarea quiet=true rows={2} label="Notes, two lines" value={(*notes).clone()}
                    on_input={bind(&notes)} testid="quiet-rows" />
                <Textarea grow=true rows={1} label="Notes, framed" value={(*notes).clone()}
                    on_input={bind(&notes)} testid="grow-area" />
                <p class={class::CONTROL_LABEL} data-testid="quiet-kept">{ format!("Kept: {}", *kept) }</p>
            </Stack>
        </div>
    }
}

/// Every text-like field in one column at `size`, as wide as `--field-width`
/// (the Stepper keeps its own).
#[derive(Properties, PartialEq)]
struct ColumnProps {
    name: AttrValue,
    size: InputSize,
}

#[function_component]
fn FieldColumn(props: &ColumnProps) -> Html {
    let size = props.size;
    let text = use_state(|| String::from("Longsword"));
    let picked = use_state(|| Some(0usize));
    let count = use_state(|| 3i64);
    let names = ["Longsword", "Shortbow", "Quarterstaff"];
    let on_pick = {
        let picked = picked.clone();
        Callback::from(move |v: usize| picked.set(Some(v)))
    };
    let variant = match size {
        InputSize::Small => Some(PickerVariant::Small),
        InputSize::Regular => Some(PickerVariant::Field),
        InputSize::Touch => None,
        _ => Some(PickerVariant::Field),
    };

    html! {
        <Stack gap={Gap::Tight}>
            <span class={class::CONTROL_LABEL}>{ props.name.clone() }</span>
            <TextInput label="Input" value={(*text).clone()} on_input={bind(&text)} {size} />
            <SearchSelect<usize> label="SearchSelect" chevron=true {size} value={*picked}
                on_change={on_pick.clone()}
                options={names.iter().enumerate().map(|(i, n)| SearchOption::new(i, *n)).collect::<Vec<_>>()} />
            <sockel_yew023::Select<usize> label="Select" {size} value={*picked} on_change={on_pick.clone()}
                options={names.iter().enumerate().map(|(i, n)| SelectOption::new(i, *n)).collect::<Vec<_>>()} />
            if let Some(variant) = variant {
                <Picker<usize> label="Picker" {variant} value={*picked} on_change={on_pick}
                    options={names.iter().enumerate().map(|(i, n)| PickerOption::new(i, *n)).collect::<Vec<_>>()} />
            }
            <Stepper label="Stepper" {size} value={*count} on_change={bind(&count)} min={0} max={99} />
        </Stack>
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct SearchSettings {
    pub size: InputSize,
    pub label: Text,
    pub invalid: bool,
    pub disabled: bool,
    pub busy: bool,
    pub placeholder: bool,
    pub escape_clears: bool,
}

/// The search demo's own placeholder, when it has one.
pub const SEARCH_PLACEHOLDER: &str = "Name, keyword or rule";

#[derive(Properties, PartialEq)]
struct SearchCaseProps {
    settings: SearchSettings,
    value: AttrValue,
    on_input: Callback<String>,
}

#[function_component]
fn SearchCase(props: &SearchCaseProps) -> Html {
    let s = props.settings;
    html! {
        <SearchField value={props.value.clone()} on_input={props.on_input.clone()}
            label={s.label.of("Search")} size={s.size} invalid={s.invalid}
            disabled={s.disabled} busy={s.busy}
            placeholder={s.placeholder.then_some(AttrValue::from(SEARCH_PLACEHOLDER))}
            escape_clears={s.escape_clears} />
    }
}

#[function_component]
pub fn SearchFieldPage() -> Html {
    let framework = use_framework();
    let settings = use_state(|| SearchSettings {
        size: InputSize::Regular,
        label: Text::Short,
        invalid: false,
        disabled: false,
        busy: false,
        placeholder: false,
        escape_clears: true,
    });
    let value = use_state(String::new);
    let text = use_state(|| Text::Empty);
    let pick_text = {
        let value = value.clone();
        let text = text.clone();
        Callback::from(move |t: Text| {
            value.set(t.of("query"));
            text.set(t);
        })
    };
    let set = |f: fn(&mut SearchSettings, bool)| {
        let settings = settings.clone();
        Callback::from(move |on| {
            let mut next = *settings;
            f(&mut next, on);
            settings.set(next);
        })
    };
    let s = *settings;
    let controls = html! {
        <>
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={pick_text} />
            <Select<InputSize> label="Size" options={SIZES} value={s.size} on_change={{
                let settings = settings.clone();
                Callback::from(move |size| settings.set(SearchSettings { size, ..*settings }))
            }} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={s.label} on_change={{
                let settings = settings.clone();
                Callback::from(move |label| settings.set(SearchSettings { label, ..*settings }))
            }} />
            <Toggle label="invalid" value={s.invalid} on_change={set(|s, on| s.invalid = on)} />
            <Toggle label="disabled" value={s.disabled} on_change={set(|s, on| s.disabled = on)} />
            <Toggle label="busy" value={s.busy} on_change={set(|s, on| s.busy = on)} />
            <Toggle label="placeholder" value={s.placeholder} on_change={set(|s, on| s.placeholder = on)} />
            <Toggle label="escape clears" value={s.escape_clears} on_change={set(|s, on| s.escape_clears = on)} />
        </>
    };
    let on_input = bind(&value);
    let code = snippet_in(
        framework,
        &[],
        El::new("SearchField")
            .expr("value", "value.clone()")
            .expr("on_input", "on_input.clone()")
            .text("label", &s.label.of("Search"))
            .variant("size", s.size)
            .flag("invalid", s.invalid)
            .flag("disabled", s.disabled)
            .flag("busy", s.busy)
            .text_if(s.placeholder, "placeholder", SEARCH_PLACEHOLDER)
            .expr_if(!s.escape_clears, "escape_clears", "false"),
    );

    let case = match framework {
        Framework::Yew023 => html! {
            <SearchCase settings={s} value={AttrValue::from((*value).clone())} {on_input} />
        },
        Framework::Leptos08 => {
            let state = Shown {
                settings: s,
                value: (*value).clone(),
            };
            html! {
                <Island<Shown<SearchSettings>, String> {state} on_event={on_input}
                    view={leptos::search as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SearchField` for filtering lists, tables, or navigation menus. It \
                   pairs a leading search icon (which turns into a spinner when `busy` is set) \
                   with a trailing clear button whose space is always reserved, so typing and \
                   clearing never shift the field or its neighbours. Pass `value`, `on_input`, \
                   and `label` (used for both the accessible name and default placeholder, or set \
                   `placeholder` separately). Pressing Escape clears the query by default; set \
                   `escape_clears={false}` when embedding it in a combobox where Escape closes \
                   the dropdown instead, and pass `controls`, `activedescendant`, and `expanded` \
                   for ARIA combobox wiring. Try the controls below and copy the generated \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { case }
                { shown("InputBox::default().size(size).invalid(invalid).disabled(disabled).busy(busy).classes()", &sockel_yew023::InputBox::default().size(s.size).invalid(s.invalid).disabled(s.disabled).busy(s.busy).classes()) }
                <p class={class::CONTROL_LABEL}>{ format!("Current query: {:?}", *value) }</p>
            </Demo>
        </Stack>
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct GroupSettings {
    pub size: InputSize,
    pub buttons: usize,
    pub detached: bool,
    pub invalid: bool,
    pub disabled: bool,
    pub label: Text,
}

impl GroupSettings {
    pub fn button_size(self) -> ButtonSize {
        match self.size {
            InputSize::Small => ButtonSize::Small,
            InputSize::Touch => ButtonSize::Touch,
            _ => ButtonSize::Regular,
        }
    }

    /// Which members stand apart: the last, when the page says so.
    pub fn members(self) -> Vec<bool> {
        let members = 1 + self.buttons;
        (0..members)
            .map(|i| self.detached && i + 1 == members && i > 0)
            .collect()
    }
}

#[derive(Properties, PartialEq)]
struct GroupCaseProps {
    settings: GroupSettings,
    value: AttrValue,
    on_input: Callback<String>,
}

#[function_component]
fn GroupCase(props: &GroupCaseProps) -> Html {
    let s = props.settings;
    let mut classes = group_classes(&s.members()).into_iter();

    html! {
        <InputGroup>
            <TextInput value={props.value.clone()} on_input={props.on_input.clone()}
                size={s.size} invalid={s.invalid} disabled={s.disabled}
                label="Address" placeholder="Address" class={classes.next().unwrap_or_default()} />
            { for (1..=s.buttons).map(|n| html! {
                <Button size={s.button_size()} disabled={s.disabled}
                    class={classes.next().unwrap_or_default()}>
                    { s.label.of(&format!("Go {n}")) }
                </Button>
            }) }
        </InputGroup>
    }
}

#[function_component]
pub fn InputGroupPage() -> Html {
    let framework = use_framework();
    let size = use_state(|| InputSize::Regular);
    let buttons = use_state(|| 2usize);
    let detached = use_state(|| false);
    let invalid = use_state(|| false);
    let disabled = use_state(|| false);
    let label = use_state(|| Text::Short);
    let value = use_state(|| String::from("ada@example.com"));

    let controls = html! {
        <>
            <Select<InputSize> label="Size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Select<usize> label="Buttons" options={BUTTONS} value={*buttons} on_change={bind(&buttons)} />
            <Select<Text> label="Labels" options={Text::OPTIONS} value={*label} on_change={bind(&label)} />
            <Toggle label="detached" value={*detached} on_change={bind(&detached)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };
    let settings = GroupSettings {
        size: *size,
        buttons: *buttons,
        detached: *detached,
        invalid: *invalid,
        disabled: *disabled,
        label: *label,
    };
    let flags = settings.members();
    let calls: Vec<String> = group_classes(&flags)
        .iter()
        .map(|c| format!("\"{}\"", c.to_string()))
        .collect();

    let mut member_classes = group_classes(&flags).into_iter().map(|c| c.to_string());
    let mut member = |el: El| el.text_if(true, "class", &member_classes.next().unwrap_or_default());
    let mut group = El::new("InputGroup").child(member(
        El::new("TextInput")
            .expr("value", "value.clone()")
            .expr("on_input", "on_input.clone()")
            .variant("size", *size)
            .flag("invalid", *invalid)
            .flag("disabled", *disabled),
    ));
    for n in 1..=*buttons {
        group = group.child(member(
            El::new("Button")
                .variant("size", settings.button_size())
                .flag("disabled", *disabled)
                .line(text_node(&label.of(&format!("Go {n}")))),
        ));
    }
    let code = snippet_in(framework, &[], group);

    let on_input = bind(&value);
    let case = match framework {
        Framework::Yew023 => html! {
            <GroupCase {settings} value={AttrValue::from((*value).clone())} {on_input} />
        },
        Framework::Leptos08 => {
            let state = Shown {
                settings,
                value: (*value).clone(),
            };
            html! {
                <Island<Shown<GroupSettings>, String> {state} on_event={on_input}
                    view={leptos::group as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `InputGroup` to join related inputs, selects, and buttons into a \
                   single horizontal row with shared borders and matched heights. Call \
                   `group_classes(&detached)` with one boolean per child and pass each returned \
                   `Classes` to the corresponding child's `class` prop: adjacent controls get \
                   squared inner corners and a single border between them, while setting an \
                   entry to `true` detaches that control after a small gap. Match each child's \
                   size (`InputSize` and `ButtonSize`) so the joined row stays level. Experiment \
                   with the controls below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { case }
                <code class={class::CLASS_CALL}>{ format!("group_classes(detached) → [{}]", calls.join(", ")) }</code>
            </Demo>
        </Stack>
    }
}
