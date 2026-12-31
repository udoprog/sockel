use leptos::prelude::*;
use sockel_leptos08::{
    Field, FieldCheck, FieldInputs, Fieldset, FormRow, FormRows, TextInput, class,
    field_describedby,
};

use super::select::control_id;
use super::{Fields, Twin};
use crate::pages::fields::Settings;

/// What a field is built with, and built again for.
#[derive(Clone, PartialEq)]
struct Shape {
    help: bool,
    hint: bool,
    group: bool,
    inputs: FieldInputs,
}

fn some(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

/// One field, or a row of a form; `sockel` with a control that takes the
/// field's ids, and has none of its own.
fn case(settings: Signal<Settings>, row: bool, sockel: bool) -> impl IntoView {
    let set = move |field: fn(Settings) -> bool| Signal::derive(move || field(settings.get()));
    let id = control_id();
    let value = RwSignal::new("Ada".to_owned());
    let shape = Memo::new(move |_| {
        let s = settings.get();
        Shape {
            help: s.help,
            hint: some(s.hint()).is_some(),
            group: s.group,
            inputs: s.inputs.twin(),
        }
    });
    let label = move || settings.get().label();
    let error = Memo::new(move |_| some(settings.get().error()));
    let (required, disabled) = (set(|s| s.required), set(|s| s.disabled));
    let (reserve_error, busy) = (set(|s| s.reserve_error), set(|s| s.busy));

    move || {
        let Shape {
            help,
            hint,
            group,
            inputs,
        } = shape.get();
        let why = || view! { <a href="#field">"Why?"</a> };
        let help = help.then(|| ViewFn::from(why));
        let hint = hint.then(|| ViewFn::from(move || settings.get().hint()));
        let (has_hint, of) = (hint.is_some(), id.clone());
        // Built inside the field, whose ids it takes.
        let control = move || {
            if group {
                view! {
                    <input class=class::INPUT value="Ada" aria-label="First name"
                        required=required disabled=disabled />
                    <input class=class::INPUT value="Lovelace" aria-label="Last name"
                        required=required disabled=disabled />
                }
                .into_any()
            } else if sockel {
                view! { <TextInput value on_input=move |text| value.set(text) required disabled /> }
                    .into_any()
            } else {
                let id = of.clone();
                let describedby =
                    move || field_describedby(&of, has_hint, error.with(Option::is_some));
                view! {
                    <input id=id class=class::INPUT value="Ada" required=required
                        disabled=disabled
                        aria-invalid=move || error.with(Option::is_some).then_some("true")
                        aria-describedby=describedby />
                }
                .into_any()
            }
        };
        let id = id.clone();
        if row {
            let mut props = sockel_leptos08::FormRowProps::builder()
                .id(id)
                .label(label)
                .error(error)
                .required(required)
                .reserve_error(reserve_error)
                .disabled(disabled)
                .busy(busy)
                .group(group)
                .inputs(inputs)
                .children(Box::new(control))
                .build();
            (props.help, props.hint) = (help, hint.into());
            FormRow(props).into_any()
        } else {
            let mut props = sockel_leptos08::FieldProps::builder()
                .id(id)
                .label(label)
                .error(error)
                .required(required)
                .reserve_error(reserve_error)
                .disabled(disabled)
                .busy(busy)
                .group(group)
                .inputs(inputs)
                .children(Box::new(control))
                .build();
            (props.help, props.hint) = (help, hint.into());
            Field(props).into_any()
        }
    }
}

pub fn fields(state: ArcRwSignal<Settings>, _: Callback<()>) -> AnyView {
    let settings = Fields::new(state).get(|s| *s);
    view! {
        {case(settings, false, false)}
        {case(settings, false, false)}
        {case(settings, false, true)}
    }
    .into_any()
}

pub fn form_rows(state: ArcRwSignal<(Settings, bool)>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let settings = set.get(|s| s.0);
    let disabled = set.get(|s| s.0.disabled);
    view! {
        <FormRows wide_labels=set.get(|s| s.1)>
            {case(settings, true, false)}
            {case(settings, true, false)}
        </FormRows>
        <Fieldset legend=|| "Notifications" hint=|| "Sent to the address on your account">
            <FieldCheck label=|| "Email me when a card lands" disabled>
                <input type="checkbox" disabled=disabled />
            </FieldCheck>
        </Fieldset>
    }
    .into_any()
}
