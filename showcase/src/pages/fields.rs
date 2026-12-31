use std::sync::atomic::{AtomicUsize, Ordering};

use yew::prelude::*;

use sockel_yew023::{
    Field, FieldBox, FieldCheck, FieldInputs, Fieldset, FormRow, FormRows, Gap, Stack, TextInput,
    field_describedby, field_error, form_rows,
};

use super::leptos::fields as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

/// A control id of its own for each frame's copy of the field.
#[hook]
pub(super) fn use_control_id() -> AttrValue {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = use_state(|| format!("showcase-field-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    AttrValue::from((*id).clone())
}

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub label: Text,
    pub hint: Text,
    pub error: Text,
    pub required: bool,
    pub reserve_error: bool,
    pub disabled: bool,
    pub busy: bool,
    pub help: bool,
    pub group: bool,
    pub inputs: FieldInputs,
}

impl Settings {
    pub fn label(self) -> String {
        self.label.of("Display name")
    }

    /// Empty without one.
    pub fn hint(self) -> String {
        self.hint.of("Shown on your profile")
    }

    /// Empty without one.
    pub fn error(self) -> String {
        self.error.of("Use at least three letters")
    }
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
    let label = s.label();
    let hint = s.hint();
    let error = s.error();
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
fn field_code(framework: Framework, name: &str, s: Settings) -> El {
    let html_of = |text: String| framework.words(&text);
    let error_of = |text: String| framework.message(&text);
    let hint = s.hint();
    let error = s.error();
    let el = El::new(name)
        .expr("id", "id.clone()")
        .expr("label", html_of(s.label()))
        .expr_if(!hint.is_empty(), "hint", html_of(hint.clone()))
        .expr_if(!error.is_empty(), "error", error_of(error.clone()))
        .expr_if(
            s.help,
            "help",
            framework.slot("<a href=\"#field\">{ \"Why?\" }</a>"),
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
                .expr("class", format!("{}::class::INPUT", framework.krate()))
                .text("aria-label", "First name"),
        )
        .child(
            El::new("input")
                .expr("class", format!("{}::class::INPUT", framework.krate()))
                .text("aria-label", "Last name"),
        )
    } else {
        el.child(
            El::new("input")
                .expr("id", "id.clone()")
                .expr("class", format!("{}::class::INPUT", framework.krate()))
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
fn sockel_field_code(framework: Framework, s: Settings) -> El {
    let html_of = |text: String| framework.words(&text);
    let error_of = |text: String| framework.message(&text);
    let hint = s.hint();
    let error = s.error();
    El::new("Field")
        .expr("id", "id.clone()")
        .expr("label", html_of(s.label()))
        .expr_if(!hint.is_empty(), "hint", html_of(hint))
        .expr_if(!error.is_empty(), "error", error_of(error))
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
    let framework = use_framework();
    let settings = use_state(initial);
    let controls = settings_controls(&settings, html! {});
    let classes = FieldBox::default()
        .disabled(settings.disabled)
        .busy(settings.busy)
        .classes();
    let error = field_error(settings.reserve_error);

    let code = snippet_in(
        framework,
        &[],
        El::new("")
            .child(field_code(framework, "Field", *settings))
            .line("// a sockel control takes the field's id, describedby and invalid")
            .child(sockel_field_code(framework, *settings)),
    );

    let cases = match framework {
        Framework::Yew023 => html! {
            <>
                <Case settings={*settings} row={false} />
                <Case settings={*settings} row={false} />
                <Case settings={*settings} row={false} sockel={true} />
            </>
        },
        Framework::Leptos08 => html! {
            <Island<Settings, ()> state={*settings} on_event={Callback::noop()}
                view={leptos::fields as fn(_, _) -> _} />
        },
    };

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
                   below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("FieldBox::default().disabled(disabled).busy(busy).classes() → \"{}\"; field_error(reserve) → \"{}\"", classes.to_string(), error.to_string()) }
                </code>
                { cases }
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn FormRowsPage() -> Html {
    let framework = use_framework();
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

    let code = snippet_in(
        framework,
        &[],
        El::new("")
            .child(
                El::new("FormRows")
                    .flag("wide_labels", *wide)
                    .child(field_code(framework, "FormRow", *settings))
                    .line("// and one more FormRow"),
            )
            .child(
                El::new("Fieldset")
                    .expr("legend", framework.words("Notifications"))
                    .expr(
                        "hint",
                        framework.words("Sent to the address on your account"),
                    )
                    .child(
                        El::new("FieldCheck")
                            .expr("label", framework.words("Email me when a card lands"))
                            .flag("disabled", settings.disabled)
                            .child(
                                El::new("input")
                                    .text("type", "checkbox")
                                    .flag("disabled", settings.disabled),
                            ),
                    ),
            ),
    );

    let rows = match framework {
        Framework::Yew023 => html! {
            <>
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
            </>
        },
        Framework::Leptos08 => html! {
            <Island<(Settings, bool), ()> state={(*settings, *wide)} on_event={Callback::noop()}
                view={leptos::form_rows as fn(_, _) -> _} />
        },
    };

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
                   control height. Adjust the controls below and copy the generated markup \
                   from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("form_rows(wide_labels) → \"{}\"; FieldBox::default().disabled(disabled).busy(busy).row_classes() → \"{}\"", classes.to_string(), row.to_string()) }
                </code>
                { rows }
            </Demo>
        </Stack>
    }
}
