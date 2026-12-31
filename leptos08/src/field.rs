//! Field, FormRows and Fieldset (`style/_fields.scss`).

use crate::class;
use crate::field_context::{FieldContext, FieldSlot};
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::prelude::*;

/// How a field lays out its controls ([`FieldProps::inputs`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldInputs {
    /// The control as given.
    #[default]
    Bare,
    /// The controls in a wrapping row, centred on a control's height.
    Row,
    /// The controls in a column, each as wide as the field.
    Stack,
}

class_options! {
    /// A [`Field`]'s classes, or with `row_classes` a [`FormRow`]'s, for
    /// markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct FieldBox {
        pub disabled: bool,
        pub busy: bool,
    }
}

impl FieldBox {
    pub fn classes(&self) -> String {
        self.classes_as(class::FIELD)
    }

    /// The classes of a [`FormRow`].
    pub fn row_classes(&self) -> String {
        self.classes_as(class::FORM_ROW)
    }

    fn classes_as(&self, base: &'static str) -> String {
        classes!(
            base,
            self.disabled.then_some(class::DISABLED),
            self.busy.then_some(class::BUSY)
        )
    }
}

/// The classes of a `FormRows` grid: `wide_labels` fixes the label column.
pub fn form_rows(wide_labels: bool) -> String {
    classes!(class::FORM_ROWS, wide_labels.then_some(class::WIDE_LABELS))
}

/// The error line's classes, `reserve` for one that keeps its room.
pub fn field_error(reserve: bool) -> String {
    classes!(class::FIELD_ERROR, reserve.then_some(class::RESERVE))
}

/// The classes of a field's controls laid out by `inputs`: `field-inputs`,
/// and `stacked` for a column; none for [`FieldInputs::Bare`].
pub fn field_inputs(inputs: FieldInputs) -> String {
    match inputs {
        FieldInputs::Bare => String::new(),
        FieldInputs::Row => classes!(class::FIELD_INPUTS),
        FieldInputs::Stack => classes!(class::FIELD_INPUTS, class::STACKED),
    }
}

/// The `aria-describedby` of a field's control: its hint and error, as the
/// field names them. Pass whether the field has each.
pub fn field_describedby(id: &str, hint: bool, error: bool) -> Option<String> {
    let ids: Vec<String> = [(hint, "hint"), (error, "error")]
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, part)| format!("{id}-{part}"))
        .collect();
    (!ids.is_empty()).then(|| ids.join(" "))
}

/// What [`Field`] and [`FormRow`] lay out, each in its own way.
struct FieldParts {
    id: String,
    label: ViewFn,
    required: Signal<bool>,
    help: Option<ViewFn>,
    hint: MaybeProp<ViewFn>,
    error: MaybeProp<String>,
    reserve_error: Signal<bool>,
    group: bool,
    inputs: FieldInputs,
    children: Option<Children>,
}

struct Parts {
    label: AnyView,
    control: AnyView,
    messages: AnyView,
}

impl Parts {
    fn new(props: FieldParts) -> Self {
        let FieldParts {
            id,
            label,
            required,
            help,
            hint,
            error,
            reserve_error,
            group,
            inputs,
            children,
        } = props;

        let name = if group {
            let id = format!("{id}-label");
            view! { <span class=class::FIELD_LABEL id=id>{live(label)}</span> }.into_any()
        } else {
            view! { <label class=class::FIELD_LABEL for=id.clone()>{live(label)}</label> }
                .into_any()
        };
        let star = move || {
            get(required).then(|| {
                view! { <span class=class::FIELD_REQUIRED aria-hidden="true">"*"</span> }
            })
        };
        let help = help.map(|help| view! { <span class=class::FIELD_HELP>{live(help)}</span> });

        let has_hint = Memo::new(move |_| own(hint).is_some());
        let has_error = Memo::new(move |_| own(error).is_some() || get(reserve_error));
        let slot = FieldSlot {
            field: Some(FieldContext {
                id: if group {
                    MaybeProp::default()
                } else {
                    id.clone().into()
                },
                describedby: {
                    let id = id.clone();
                    MaybeProp::derive(move || {
                        field_describedby(&id, has_hint.get(), has_error.get())
                    })
                },
                invalid: Signal::derive(move || own(error).is_some()),
            }),
        };
        let control = view! {
            <Provider value=slot>
                {
                    let controls = children.map(|children| children());
                    match inputs {
                        FieldInputs::Bare => controls.into_any(),
                        inputs => view! { <div class=field_inputs(inputs)>{controls}</div> }
                            .into_any(),
                    }
                }
            </Provider>
        };

        let hint_id = format!("{id}-hint");
        let hint = move || {
            own(hint).map(|hint| {
                view! { <p id=hint_id.clone() class=class::FIELD_HINT>{live(hint)}</p> }
            })
        };
        let message = move || {
            has_error.get().then(|| {
                let id = format!("{id}-error");
                view! {
                    <p id=id class=move || field_error(get(reserve_error)) aria-live="polite">
                        {text(error)}
                    </p>
                }
            })
        };
        Self {
            label: view! { {name}{star}{help} }.into_any(),
            control: control.into_any(),
            messages: view! { {hint}{message} }.into_any(),
        }
    }
}

/// A label, the control, a hint and an error, stacked; the label's `for`
/// names `id`, and the hint and error carry the ids
/// [`field_describedby`] gives. sockel's controls inside take `id`,
/// `describedby` and `invalid` from it unless set; a control of your own
/// reads them with [`use_field`](crate::use_field).
#[component]
pub fn Field(
    /// The control's `id`, which the label's `for` names; the control in
    /// `children` takes it. With `group`, no element has it: the ids of the
    /// label, hint and error start with it.
    #[prop(into)]
    id: String,
    #[prop(into)] label: ViewFn,
    /// Marks the label with `*`; the control sets `required` itself.
    #[prop(into, optional)]
    required: Signal<bool>,
    /// Help for the field, at the end of the label's row.
    #[prop(into, optional)]
    help: Option<ViewFn>,
    /// A hint under the control.
    #[prop(into, optional)]
    hint: MaybeProp<ViewFn>,
    /// The error under the control and the hint.
    #[prop(into, optional)]
    error: MaybeProp<String>,
    /// Keeps the error line's room while there is no error, so one
    /// appearing moves nothing below; a longer error is cut to the
    /// reserved lines (`--field-error-lines`).
    #[prop(into, optional)]
    reserve_error: Signal<bool>,
    /// Mutes the field; the control disables itself.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Waiting on something (`aria-busy`).
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// The field is a group (`role="group"`) named by its label, whose
    /// id is `{id}-label`, for several controls or one without an `id`.
    #[prop(optional)]
    group: bool,
    /// Wraps the controls in a row or a column.
    #[prop(optional)]
    inputs: FieldInputs,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The control.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let label_id = group.then(|| format!("{id}-label"));
    let parts = Parts::new(FieldParts {
        id,
        label,
        required,
        help,
        hint,
        error,
        reserve_error,
        group,
        inputs,
        children,
    });
    let classes = move || {
        let options = FieldBox::default().disabled(get(disabled)).busy(get(busy));
        classes!(options.classes(), own(class))
    };
    view! {
        <div class=classes role=group.then_some("group") aria-labelledby=label_id
            aria-busy=move || get(busy).then_some("true") {..custom_attribute(ATTR, text(testid))}>
            <div class=class::FIELD_HEAD>{parts.label}</div>
            {parts.control}
            {parts.messages}
        </div>
    }
}

/// A [`Field`] as a row of [`FormRows`]: the label in the shared column,
/// the control with its hint and error beside it.
#[component]
pub fn FormRow(
    /// The control's `id`, which the label's `for` names; the control in
    /// `children` takes it. With `group`, no element has it: the ids of the
    /// label, hint and error start with it.
    #[prop(into)]
    id: String,
    #[prop(into)] label: ViewFn,
    /// Marks the label with `*`; the control sets `required` itself.
    #[prop(into, optional)]
    required: Signal<bool>,
    /// Help for the field, at the end of the label's row.
    #[prop(into, optional)]
    help: Option<ViewFn>,
    /// A hint under the control.
    #[prop(into, optional)]
    hint: MaybeProp<ViewFn>,
    /// The error under the control and the hint.
    #[prop(into, optional)]
    error: MaybeProp<String>,
    /// Keeps the error line's room while there is no error, so one
    /// appearing moves nothing below; a longer error is cut to the
    /// reserved lines (`--field-error-lines`).
    #[prop(into, optional)]
    reserve_error: Signal<bool>,
    /// Mutes the field; the control disables itself.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Waiting on something (`aria-busy`).
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// The field is a group (`role="group"`) named by its label, whose
    /// id is `{id}-label`, for several controls or one without an `id`.
    #[prop(optional)]
    group: bool,
    /// Wraps the controls in a row or a column.
    #[prop(optional)]
    inputs: FieldInputs,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The control.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let label_id = group.then(|| format!("{id}-label"));
    let parts = Parts::new(FieldParts {
        id,
        label,
        required,
        help,
        hint,
        error,
        reserve_error,
        group,
        inputs,
        children,
    });
    let classes = move || {
        let options = FieldBox::default().disabled(get(disabled)).busy(get(busy));
        classes!(options.row_classes(), own(class))
    };
    view! {
        <div class=classes role=group.then_some("group") aria-labelledby=label_id
            aria-busy=move || get(busy).then_some("true") {..custom_attribute(ATTR, text(testid))}>
            <div class=class::FORM_LABEL>{parts.label}</div>
            <div class=class::FORM_CONTROL>{parts.control}{parts.messages}</div>
        </div>
    }
}

/// A grid of [`FormRow`]s sharing one label column; below the phone
/// breakpoint each label sits above its control.
#[component]
pub fn FormRows(
    /// Fixes the label column at `--field-label-width` (on a wide
    /// screen), so every section's controls start on one line.
    #[prop(into, optional)]
    wide_labels: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=move || classes!(form_rows(get(wide_labels)), own(class))>
            {children.map(|children| children())}
        </div>
    }
}

/// A `<fieldset>` with its legend and an optional hint under it.
#[component]
pub fn Fieldset(
    /// The group's title.
    #[prop(into)]
    legend: ViewFn,
    #[prop(into, optional)] hint: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <fieldset class=move || classes!(class::FIELDSET, own(class)) {..custom_attribute(ATTR, text(testid))}>
            <legend class=class::LEGEND>{live(legend)}</legend>
            {hint.map(|hint| view! { <p class=class::FIELD_HINT>{live(hint)}</p> })}
            {children.map(|children| children())}
        </fieldset>
    }
}

/// A checkbox, in `children`, with its label after it, as high as an input.
#[component]
pub fn FieldCheck(
    /// The text after the checkbox.
    #[prop(into)]
    label: ViewFn,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The checkbox.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        classes!(
            class::FIELD_CHECK,
            get(disabled).then_some(class::DISABLED),
            own(class)
        )
    };
    view! {
        <label class=classes>
            {children.map(|children| children())}
            <span>{live(label)}</span>
        </label>
    }
}
