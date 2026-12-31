use std::sync::atomic::{AtomicUsize, Ordering};

use yew::prelude::*;

use sockel_yew023::{
    Field, FieldBox, FieldCheck, FieldInputs, Fieldset, FormRow, FormRows, Gap, Stack, TextInput,
    field_describedby, field_error, form_rows,
};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::{Demo, Select, Text, Toggle, bind};

/// A control id of its own for each frame's copy of the field.
#[hook]
pub(super) fn use_control_id() -> AttrValue {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = use_state(|| format!("showcase-field-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    AttrValue::from((*id).clone())
}

#[derive(Clone, Copy, PartialEq)]
struct Settings {
    label: Text,
    hint: Text,
    error: Text,
    required: bool,
    reserve_error: bool,
    disabled: bool,
    busy: bool,
    help: bool,
    group: bool,
    inputs: FieldInputs,
}

const INPUTS_OPTIONS: &[(&str, FieldInputs)] = &[
    ("Bare", FieldInputs::Bare),
    ("Row", FieldInputs::Row),
    ("Stack", FieldInputs::Stack),
];

#[derive(Properties, PartialEq)]
struct CaseProps {
    settings: Settings,
    row: bool,
    /// A sockel `TextInput` without ids of its own, which takes the field's.
    #[prop_or_default]
    sockel: bool,
}

#[function_component]
fn Case(props: &CaseProps) -> Html {
    let id = use_control_id();
    let value = use_state(|| AttrValue::from("Ada"));
    let s = props.settings;
    let label = s.label.of("Display name");
    let hint = s.hint.of("Shown on your profile");
    let error = s.error.of("Use at least three letters");
    let (hint, error) = (
        (!hint.is_empty()).then_some(hint),
        (!error.is_empty()).then_some(error),
    );
    let describedby = field_describedby(&id, hint.is_some(), error.is_some());
    let control = if s.group {
        html! {
            <>
                <input class={sockel_yew023::class::INPUT} value="Ada" aria-label="First name"
                    required={s.required} disabled={s.disabled} />
                <input class={sockel_yew023::class::INPUT} value="Lovelace" aria-label="Last name"
                    required={s.required} disabled={s.disabled} />
            </>
        }
    } else if props.sockel {
        let on_input = {
            let value = value.clone();
            Callback::from(move |text: String| value.set(text.into()))
        };
        html! {
            <TextInput value={(*value).clone()} {on_input}
                required={s.required} disabled={s.disabled} />
        }
    } else {
        html! {
            <input id={id.clone()} class={sockel_yew023::class::INPUT} value="Ada"
                required={s.required} disabled={s.disabled}
                aria-invalid={error.is_some().then_some("true")}
                aria-describedby={describedby} />
        }
    };
    let (group, inputs) = (s.group, s.inputs);
    let help = s.help.then(|| html! { <a href="#field">{ "Why?" }</a> });
    let label = html! { { label } };
    let hint = hint.map(|h| html! { { h } });
    let error = error.map(|e| html! { { e } });

    if props.row {
        html! {
            <FormRow id={id.clone()} {label} {hint} {error} {help} required={s.required}
                reserve_error={s.reserve_error} disabled={s.disabled} busy={s.busy}
                {group} {inputs}>
                { control }
            </FormRow>
        }
    } else {
        html! {
            <Field id={id.clone()} {label} {hint} {error} {help} required={s.required}
                reserve_error={s.reserve_error} disabled={s.disabled} busy={s.busy}
                {group} {inputs}>
                { control }
            </Field>
        }
    }
}

const HINT_OPTIONS: &[(&str, Text)] = &[
    ("none", Text::Empty),
    ("short", Text::Short),
    ("long", Text::Long),
    ("long, unbroken", Text::Unbroken),
];

fn settings_controls(s: &UseStateHandle<Settings>, extra: Html) -> Html {
    let set = |f: fn(&mut Settings, bool)| {
        let s = s.clone();
        Callback::from(move |on| {
            let mut next = *s;
            f(&mut next, on);
            s.set(next);
        })
    };
    let pick = |f: fn(&mut Settings, Text)| {
        let s = s.clone();
        Callback::from(move |text| {
            let mut next = *s;
            f(&mut next, text);
            s.set(next);
        })
    };

    html! {
        <>
            <Select<Text> label="label" options={Text::OPTIONS} value={s.label}
                on_change={pick(|s, t| s.label = t)} />
            <Select<Text> label="hint" options={HINT_OPTIONS} value={s.hint}
                on_change={pick(|s, t| s.hint = t)} />
            <Select<Text> label="error" options={HINT_OPTIONS} value={s.error}
                on_change={pick(|s, t| s.error = t)} />
            <Toggle label="required" value={s.required} on_change={set(|s, on| s.required = on)} />
            <Toggle label="reserve_error" value={s.reserve_error}
                on_change={set(|s, on| s.reserve_error = on)} />
            <Toggle label="disabled" value={s.disabled} on_change={set(|s, on| s.disabled = on)} />
            <Toggle label="busy" value={s.busy} on_change={set(|s, on| s.busy = on)} />
            <Toggle label="help" value={s.help} on_change={set(|s, on| s.help = on)} />
            <Toggle label="group" value={s.group} on_change={set(|s, on| s.group = on)} />
            <Select<FieldInputs> label="inputs" options={INPUTS_OPTIONS} value={s.inputs}
                on_change={{
                    let s = s.clone();
                    Callback::from(move |inputs| s.set(Settings { inputs, ..*s }))
                }} />
            { extra }
        </>
    }
}

/// A field's or a row's code, as the settings set it.
fn field_code(name: &str, s: Settings) -> El {
    let html_of = |text: String| format!("html! {{ {text:?} }}");
    let hint = s.hint.of("Shown on your profile");
    let error = s.error.of("Use at least three letters");
    let el = El::new(name)
        .expr("id", "id.clone()")
        .expr("label", html_of(s.label.of("Display name")))
        .expr_if(!hint.is_empty(), "hint", html_of(hint.clone()))
        .expr_if(!error.is_empty(), "error", html_of(error.clone()))
        .expr_if(
            s.help,
            "help",
            "html! { <a href=\"#field\">{ \"Why?\" }</a> }",
        )
        .flag("required", s.required)
        .flag("reserve_error", s.reserve_error)
        .flag("disabled", s.disabled)
        .flag("busy", s.busy)
        .flag("group", s.group)
        .variant("inputs", s.inputs);
    if s.group {
        el.child(
            El::new("input")
                .expr("class", "sockel_yew023::class::INPUT")
                .text("aria-label", "First name"),
        )
        .child(
            El::new("input")
                .expr("class", "sockel_yew023::class::INPUT")
                .text("aria-label", "Last name"),
        )
    } else {
        el.child(
            El::new("input")
                .expr("id", "id")
                .expr("class", "sockel_yew023::class::INPUT")
                .expr(
                    "aria-describedby",
                    format!(
                        "field_describedby(&id, {}, {})",
                        !hint.is_empty(),
                        !error.is_empty()
                    ),
                ),
        )
    }
}

/// The field around a sockel control, which names no ids.
fn sockel_field_code(s: Settings) -> El {
    let html_of = |text: String| format!("html! {{ {text:?} }}");
    let hint = s.hint.of("Shown on your profile");
    let error = s.error.of("Use at least three letters");
    El::new("Field")
        .expr("id", "id.clone()")
        .expr("label", html_of(s.label.of("Display name")))
        .expr_if(!hint.is_empty(), "hint", html_of(hint))
        .expr_if(!error.is_empty(), "error", html_of(error))
        .flag("reserve_error", s.reserve_error)
        .child(
            El::new("TextInput")
                .expr("value", "value")
                .expr("on_input", "on_input"),
        )
}

fn initial() -> Settings {
    Settings {
        label: Text::Short,
        hint: Text::Short,
        error: Text::Empty,
        required: false,
        reserve_error: true,
        disabled: false,
        busy: false,
        help: false,
        group: false,
        inputs: FieldInputs::Bare,
    }
}

#[function_component]
pub fn FieldPage() -> Html {
    let settings = use_state(initial);
    let controls = settings_controls(&settings, html! {});
    let classes = FieldBox::default()
        .disabled(settings.disabled)
        .busy(settings.busy)
        .classes();
    let error = field_error(settings.reserve_error);

    let code = snippet(
        &[],
        El::new("")
            .child(field_code("Field", *settings))
            .line("// a sockel control takes the field's id, describedby and invalid")
            .child(sockel_field_code(*settings)),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Field` to wrap a form control with a stacked `label`, optional \
                   `help` link, `hint`, and validation `error`. Enable `reserve_error` so the \
                   error line keeps its height even when empty, preventing fields below from \
                   jumping when validation errors appear. Sockel controls placed inside `Field` \
                   automatically inherit `id`, `describedby`, and `invalid` through `FieldContext` \
                   (demonstrated by the third field below); custom controls can read the same \
                   values with `use_field`, or wire raw HTML inputs with `field_describedby`. Use \
                   `group` when wrapping multiple controls under one label, and set `inputs` \
                   (`FieldInputs::Bare`, `Row`, or `Stack`) to arrange them. Try the controls \
                   below and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("FieldBox::default().disabled(disabled).busy(busy).classes() → \"{}\"; field_error(reserve) → \"{}\"", classes.to_string(), error.to_string()) }
                </code>
                <Case settings={*settings} row={false} />
                <Case settings={*settings} row={false} />
                <Case settings={*settings} row={false} sockel={true} />
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn FormRowsPage() -> Html {
    let settings = use_state(initial);
    let wide = use_state(|| true);
    let controls = settings_controls(
        &settings,
        html! { <Toggle label="wide_labels" value={*wide} on_change={bind(&wide)} /> },
    );
    let classes = form_rows(*wide);
    let row = FieldBox::default()
        .disabled(settings.disabled)
        .busy(settings.busy)
        .row_classes();

    let code = snippet(
        &[],
        El::new("")
            .child(
                El::new("FormRows")
                    .flag("wide_labels", *wide)
                    .child(field_code("FormRow", *settings))
                    .line("// and one more FormRow"),
            )
            .child(
                El::new("Fieldset")
                    .expr("legend", "html! { \"Notifications\" }")
                    .expr("hint", "html! { \"Sent to the address on your account\" }")
                    .child(
                        El::new("FieldCheck")
                            .expr("label", "html! { \"Email me when a card lands\" }")
                            .flag("disabled", settings.disabled)
                            .child(
                                El::new("input")
                                    .text("type", "checkbox")
                                    .flag("disabled", settings.disabled),
                            ),
                    ),
            ),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `FormRows` and `FormRow` when you want a two-column form layout \
                   where labels align in a shared left column on desktop and stack above their \
                   controls on narrow screens. `FormRow` accepts the exact same props as `Field` \
                   (`id`, `label`, `hint`, `error`, `reserve_error`, `required`, `help`, \
                   `disabled`, `busy`, `group`, and `inputs`), while `wide_labels` on `FormRows` \
                   locks the label column to `--field-label-width` so separate sections line up. \
                   Pair them with `Fieldset` (`legend` and optional `hint`) to group related \
                   settings and `FieldCheck` to align a native checkbox with a label at standard \
                   control height. Adjust the controls below and copy the generated Yew markup \
                   from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("form_rows(wide_labels) → \"{}\"; FieldBox::default().disabled(disabled).busy(busy).row_classes() → \"{}\"", classes.to_string(), row.to_string()) }
                </code>
                <FormRows wide_labels={*wide}>
                    <Case settings={*settings} row={true} />
                    <Case settings={*settings} row={true} />
                </FormRows>
                <Fieldset legend={html! { "Notifications" }}
                    hint={html! { "Sent to the address on your account" }}>
                    <FieldCheck label={html! { "Email me when a card lands" }} disabled={settings.disabled}>
                        <input type="checkbox" disabled={settings.disabled} />
                    </FieldCheck>
                </Fieldset>
            </Demo>
        </Stack>
    }
}
