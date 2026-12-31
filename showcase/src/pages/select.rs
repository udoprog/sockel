use yew::prelude::*;

use sockel_yew023::{
    Button, Field, Gap, Glyph, Icon, InputGroup, InputSize, Select, SelectOption, SelectWidth,
    Stack, field_describedby, group_classes,
};

use super::fields::use_control_id;
use super::leptos::select as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select as Control, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const WIDTHS: &[(&str, SelectWidth)] =
    &[("Widest", SelectWidth::Widest), ("Fill", SelectWidth::Fill)];

const SIZES: &[(&str, InputSize)] = &[
    ("Regular", InputSize::Regular),
    ("Small", InputSize::Small),
    ("Touch", InputSize::Touch),
];

const TEXTS: &[(&str, Text)] = &[
    ("Short", Text::Short),
    ("Long", Text::Long),
    ("Long, unbroken", Text::Unbroken),
];

const VALUES: &[(&str, Option<usize>)] = &[
    ("none (the placeholder)", None),
    ("Small", Some(0)),
    ("Medium", Some(1)),
    ("the last", Some(3)),
];

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub text: Text,
    pub width: SelectWidth,
    pub size: InputSize,
    pub placeholder: bool,
    pub invalid: bool,
    pub disabled: bool,
    pub busy: bool,
    pub option_disabled: bool,
    pub descriptions: bool,
    pub groups: bool,
    pub filter: bool,
    pub multiple: bool,
    pub sheet: bool,
}

/// What the Leptos sample shows.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub settings: Settings,
    pub value: Option<usize>,
    pub values: Vec<usize>,
}

#[derive(Clone, PartialEq)]
pub enum Picked {
    One(usize),
    Several(Vec<usize>),
}

#[derive(Properties, PartialEq)]
struct SampleProps {
    settings: Settings,
    value: Option<usize>,
    on_change: Callback<usize>,
    values: Vec<usize>,
    on_change_values: Callback<Vec<usize>>,
}

/// A Select in a Field and one joined to a button, each frame with ids of
/// its own.
#[function_component]
fn Sample(props: &SampleProps) -> Html {
    let s = props.settings;
    let id = use_control_id();
    let mut options = vec![
        SelectOption::new(0, "Small"),
        SelectOption::new(1, "Medium").icon(html! { <Icon glyph={Glyph::Plus} /> }),
        SelectOption::new(2, "Large").disabled(s.option_disabled),
        SelectOption::new(3, s.text.of("Extra large")),
    ];
    if s.descriptions {
        options[2] = options[2]
            .clone()
            .description(html! { "Out of stock until spring" });
        options[3] = options[3]
            .clone()
            .description(html! { s.text.of("Made to order: two weeks") });
    }
    if s.groups {
        for (i, option) in options.iter_mut().enumerate() {
            *option = option
                .clone()
                .group(if i < 2 { "Everyday" } else { "Special" });
        }
    }
    let placeholder = s.placeholder.then_some(AttrValue::Static("Pick a size"));
    let error = s.invalid.then(|| html! { "Pick a size that is in stock." });
    let joined = group_classes(&[false, false]);
    let filter_from = s.filter.then_some(4);

    html! {
        <Stack>
            <Field id={id.clone()} label={html! { "Size" }} error={error} reserve_error=true
                disabled={s.disabled} busy={s.busy}>
                <Select<usize> id={id.clone()} options={options.clone()} value={props.value}
                    on_change={props.on_change.clone()} placeholder={placeholder.clone()}
                    width={s.width} size={s.size} invalid={s.invalid} disabled={s.disabled}
                    busy={s.busy} {filter_from} describedby={field_describedby(&id, false, s.invalid)}
                    multiple={s.multiple} values={props.values.clone()}
                    on_change_values={props.on_change_values.clone()} sheet={s.sheet} />
            </Field>
            <InputGroup>
                <Select<usize> class={joined[0].clone()} label="Size" {options} value={props.value}
                    on_change={props.on_change.clone()} {placeholder} width={s.width} size={s.size}
                    invalid={s.invalid} disabled={s.disabled} busy={s.busy} {filter_from}
                    multiple={s.multiple} values={props.values.clone()}
                    on_change_values={props.on_change_values.clone()} sheet={s.sheet} />
                <Button class={joined[1].clone()}>{ "Apply" }</Button>
            </InputGroup>
            <p class={class::SAMPLE}>{ "Changing the selection never resizes the trigger. Use the arrow keys, Home, End, PageUp, PageDown, or type-ahead to navigate, Enter or Space to pick, and Escape to close. Enable filter to search by label or group, multiple to check several options while keeping the list open, or sheet to present the list as a bottom sheet on phones." }</p>
        </Stack>
    }
}

#[function_component]
pub fn SelectPage() -> Html {
    let framework = use_framework();
    let settings = use_state(|| Settings {
        text: Text::Short,
        width: SelectWidth::Widest,
        size: InputSize::Regular,
        placeholder: true,
        invalid: false,
        disabled: false,
        busy: false,
        option_disabled: true,
        descriptions: false,
        groups: false,
        filter: false,
        multiple: false,
        sheet: false,
    });
    let value = use_state(|| Some(1usize));
    let values = use_state(|| vec![0usize, 3]);
    let s = *settings;
    let set = |f: fn(&mut Settings, bool)| {
        let settings = settings.clone();
        Callback::from(move |on| {
            let mut next = *settings;
            f(&mut next, on);
            settings.set(next);
        })
    };
    let pick = {
        let value = value.clone();
        Callback::from(move |v: usize| value.set(Some(v)))
    };
    let pick_many = {
        let values = values.clone();
        Callback::from(move |v: Vec<usize>| values.set(v))
    };

    let controls = html! {
        <>
            <Control<Option<usize>> label="value" options={VALUES} value={*value} on_change={bind(&value)} />
            <Control<Text> label="Option text" options={TEXTS} value={s.text} on_change={{
                let settings = settings.clone();
                Callback::from(move |text| settings.set(Settings { text, ..*settings }))
            }} />
            <Control<SelectWidth> label="width" options={WIDTHS} value={s.width} on_change={{
                let settings = settings.clone();
                Callback::from(move |width| settings.set(Settings { width, ..*settings }))
            }} />
            <Control<InputSize> label="size" options={SIZES} value={s.size} on_change={{
                let settings = settings.clone();
                Callback::from(move |size| settings.set(Settings { size, ..*settings }))
            }} />
            <Toggle label="placeholder" value={s.placeholder} on_change={set(|s, on| s.placeholder = on)} />
            <Toggle label="invalid" value={s.invalid} on_change={set(|s, on| s.invalid = on)} />
            <Toggle label="disabled" value={s.disabled} on_change={set(|s, on| s.disabled = on)} />
            <Toggle label="busy" value={s.busy} on_change={set(|s, on| s.busy = on)} />
            <Toggle label="an option disabled" value={s.option_disabled} on_change={set(|s, on| s.option_disabled = on)} />
            <Toggle label="descriptions" value={s.descriptions} on_change={set(|s, on| s.descriptions = on)} />
            <Toggle label="groups" value={s.groups} on_change={set(|s, on| s.groups = on)} />
            <Toggle label="filter" value={s.filter} on_change={set(|s, on| s.filter = on)} />
            <Toggle label="multiple" value={s.multiple} on_change={set(|s, on| s.multiple = on)} />
            <Toggle label="sheet" value={s.sheet} on_change={set(|s, on| s.sheet = on)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[
            "let options = vec![".to_owned(),
            "    SelectOption::new(Size::Small, \"Small\"),".to_owned(),
            "    SelectOption::new(Size::Medium, \"Medium\"),".to_owned(),
            format!(
                "    SelectOption::new(Size::Large, \"Large\").disabled({}){}{},",
                s.option_disabled,
                if s.descriptions {
                    "\n        .description(html! { \"Out of stock until spring\" })"
                } else {
                    ""
                },
                if s.groups {
                    "\n        .group(\"Special\")"
                } else {
                    ""
                },
            ),
            "];".to_owned(),
        ],
        El::new("Select<Size>")
            .expr("id", "id")
            .expr("options", "options")
            .expr("value", "size")
            .expr("on_change", "set_size")
            .text_if(s.placeholder, "placeholder", "Pick a size")
            .variant("width", s.width)
            .variant("size", s.size)
            .flag("invalid", s.invalid)
            .flag("disabled", s.disabled)
            .flag("busy", s.busy)
            .expr_if(s.filter, "filter_from", "Some(4)")
            .flag("multiple", s.multiple)
            .expr_if(s.multiple, "values", "sizes")
            .expr_if(s.multiple, "on_change_values", "set_sizes")
            .flag("sheet", s.sheet),
    );

    let demo = match framework {
        Framework::Yew023 => html! {
            <Sample settings={s} value={*value} on_change={pick}
                values={(*values).clone()} on_change_values={pick_many} />
        },
        Framework::Leptos08 => {
            let state = Shown {
                settings: s,
                value: *value,
                values: (*values).clone(),
            };
            let on_event = Callback::from(move |picked: Picked| match picked {
                Picked::One(value) => pick.emit(value),
                Picked::Several(values) => pick_many.emit(values),
            });
            html! {
                <Island<Shown, Picked> {state} {on_event} view={leptos::select as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Select<T>` for form dropdowns with typed option values, optional \
                   icons, descriptions, and groups (`SelectOption::new(value, label)`). For \
                   single-select fields, pass `options`, `value`, and `on_change`; for \
                   multi-select, set `multiple=true` with `values` and `on_change_values`. Set \
                   `width` to `SelectWidth::Widest` (default, matching the widest option or \
                   `placeholder`) or `SelectWidth::Fill` so changing the selection never shifts \
                   surrounding controls, and pair with `InputGroup` or `Field` cleanly. Add \
                   `filter_from` to show a search box once a list exceeds a threshold, or \
                   `sheet=true` for a mobile bottom sheet; Sockel also exports `Listbox` for \
                   custom list keyboard state. Try the controls below and copy the generated Yew \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>{ demo }</Demo>
        </Stack>
    }
}
