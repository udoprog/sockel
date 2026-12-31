//! Field, FormRows and Fieldset (`style/_fields.scss`).

use crate::class;
use crate::field_context::{FieldContext, FieldSlot};
use crate::testid::with_testid;
use yew::prelude::*;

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

#[derive(Properties, Default, PartialEq)]
pub struct FieldProps {
    /// The control's `id`, which the label's `for` names; the control in
    /// `children` takes it. With `group`, no element has it: the ids of the
    /// label, hint and error start with it.
    pub id: AttrValue,
    pub label: Html,
    /// Marks the label with `*`; the control sets `required` itself.
    #[prop_or_default]
    pub required: bool,
    /// Help for the field, at the end of the label's row.
    #[prop_or_default]
    pub help: Option<Html>,
    /// A hint under the control.
    #[prop_or_default]
    pub hint: Option<Html>,
    /// The error under the control and the hint.
    #[prop_or_default]
    pub error: Option<Html>,
    /// Keeps the error line's room while there is no error, so one
    /// appearing moves nothing below; a longer error is cut to the
    /// reserved lines (`--field-error-lines`).
    #[prop_or_default]
    pub reserve_error: bool,
    /// Mutes the field; the control disables itself.
    #[prop_or_default]
    pub disabled: bool,
    /// Waiting on something (`aria-busy`).
    #[prop_or_default]
    pub busy: bool,
    /// The field is a group (`role="group"`) named by its label, whose
    /// id is `{id}-label`, for several controls or one without an `id`.
    #[prop_or_default]
    pub group: bool,
    /// Wraps the controls in a row or a column.
    #[prop_or_default]
    pub inputs: FieldInputs,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The control.
    #[prop_or_default]
    pub children: Html,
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
    pub fn classes(&self) -> Classes {
        self.classes_as(class::FIELD)
    }

    /// The classes of a [`FormRow`].
    pub fn row_classes(&self) -> Classes {
        self.classes_as(class::FORM_ROW)
    }

    fn classes_as(&self, base: &'static str) -> Classes {
        classes!(
            base,
            self.disabled.then_some(class::DISABLED),
            self.busy.then_some(class::BUSY)
        )
    }
}

impl FieldProps {
    fn options(&self) -> FieldBox {
        FieldBox::default().disabled(self.disabled).busy(self.busy)
    }
}

/// The classes of a `FormRows` grid: `wide_labels` fixes the label column.
pub fn form_rows(wide_labels: bool) -> Classes {
    classes!(class::FORM_ROWS, wide_labels.then_some(class::WIDE_LABELS))
}

/// The error line's classes, `reserve` for one that keeps its room.
pub fn field_error(reserve: bool) -> Classes {
    classes!(class::FIELD_ERROR, reserve.then_some(class::RESERVE))
}

/// The classes of a field's controls laid out by `inputs`: `field-inputs`,
/// and `stacked` for a column; none for [`FieldInputs::Bare`].
pub fn field_inputs(inputs: FieldInputs) -> Classes {
    match inputs {
        FieldInputs::Bare => Classes::new(),
        FieldInputs::Row => classes!(class::FIELD_INPUTS),
        FieldInputs::Stack => classes!(class::FIELD_INPUTS, class::STACKED),
    }
}

/// The `aria-describedby` of a field's control: its hint and error, as the
/// field names them. Pass whether the field has each.
pub fn field_describedby(id: &str, hint: bool, error: bool) -> Option<AttrValue> {
    let ids: Vec<String> = [(hint, "hint"), (error, "error")]
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, part)| format!("{id}-{part}"))
        .collect();
    (!ids.is_empty()).then(|| ids.join(" ").into())
}

fn label_parts(props: &FieldProps, label_class: Classes) -> Html {
    let label = if props.group {
        html! { <span class={label_class} id={label_id(props)}>{ props.label.clone() }</span> }
    } else {
        html! { <label class={label_class} for={props.id.clone()}>{ props.label.clone() }</label> }
    };
    html! {
        <>
            { label }
            if props.required {
                <span class={class::FIELD_REQUIRED} aria-hidden="true">{ "*" }</span>
            }
            if let Some(help) = &props.help {
                <span class={class::FIELD_HELP}>{ help.clone() }</span>
            }
        </>
    }
}

fn label_id(props: &FieldProps) -> String {
    format!("{}-label", props.id)
}

fn controls(props: &FieldProps) -> Html {
    match props.inputs {
        FieldInputs::Bare => props.children.clone(),
        inputs => html! { <div class={field_inputs(inputs)}>{ props.children.clone() }</div> },
    }
}

fn provide(props: &FieldProps, html: Html) -> Html {
    let context = FieldSlot(Some(FieldContext {
        id: (!props.group).then(|| props.id.clone()),
        describedby: field_describedby(
            &props.id,
            props.hint.is_some(),
            props.error.is_some() || props.reserve_error,
        ),
        invalid: props.error.is_some(),
    }));
    html! { <ContextProvider<FieldSlot> {context}>{ html }</ContextProvider<FieldSlot>> }
}

fn messages(props: &FieldProps) -> Html {
    let hint = props.hint.as_ref().map(|hint| {
        html! { <p id={format!("{}-hint", props.id)} class={class::FIELD_HINT}>{ hint.clone() }</p> }
    });
    let error = (props.error.is_some() || props.reserve_error).then(|| {
        html! {
            <p id={format!("{}-error", props.id)}
                class={field_error(props.reserve_error)}
                aria-live="polite">
                { props.error.clone() }
            </p>
        }
    });
    html! { <>{ for hint }{ for error }</> }
}

/// A label, the control, a hint and an error, stacked; the label's `for`
/// names `id`, and the hint and error carry the ids
/// [`field_describedby`] gives. sockel's controls inside take `id`,
/// `describedby` and `invalid` from it unless set; a control of your own
/// reads them with [`use_field`](crate::use_field).
#[function_component]
pub fn Field(props: &FieldProps) -> Html {
    with_testid(
        html! {
            <div class={classes!(props.options().classes(), props.class.clone())}
                role={props.group.then_some("group")}
                aria-labelledby={props.group.then(|| label_id(props))}
                aria-busy={props.busy.then_some("true")}>
                <div class={class::FIELD_HEAD}>
                    { label_parts(props, classes!(class::FIELD_LABEL)) }
                </div>
                { provide(props, controls(props)) }
                { messages(props) }
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct FormRowsProps {
    /// Fixes the label column at `--field-label-width` (on a wide
    /// screen), so every section's controls start on one line.
    #[prop_or_default]
    pub wide_labels: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub children: Html,
}

/// A grid of [`FormRow`]s sharing one label column; below the phone
/// breakpoint each label sits above its control.
#[function_component]
pub fn FormRows(props: &FormRowsProps) -> Html {
    html! {
        <div class={classes!(form_rows(props.wide_labels), props.class.clone())}>
            { props.children.clone() }
        </div>
    }
}

/// A [`Field`] as a row of [`FormRows`]: the label in the shared column,
/// the control with its hint and error beside it.
#[function_component]
pub fn FormRow(props: &FieldProps) -> Html {
    with_testid(
        html! {
            <div class={classes!(props.options().row_classes(), props.class.clone())}
                role={props.group.then_some("group")}
                aria-labelledby={props.group.then(|| label_id(props))}
                aria-busy={props.busy.then_some("true")}>
                <div class={class::FORM_LABEL}>
                    { label_parts(props, classes!(class::FIELD_LABEL)) }
                </div>
                <div class={class::FORM_CONTROL}>
                    { provide(props, controls(props)) }
                    { messages(props) }
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct FieldsetProps {
    /// The group's title.
    pub legend: Html,
    #[prop_or_default]
    pub hint: Option<Html>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

/// A `<fieldset>` with its legend and an optional hint under it.
#[function_component]
pub fn Fieldset(props: &FieldsetProps) -> Html {
    with_testid(
        html! {
            <fieldset class={classes!(class::FIELDSET, props.class.clone())}>
                <legend class={class::LEGEND}>{ props.legend.clone() }</legend>
                if let Some(hint) = &props.hint {
                    <p class={class::FIELD_HINT}>{ hint.clone() }</p>
                }
                { props.children.clone() }
            </fieldset>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct FieldCheckProps {
    /// The text after the checkbox.
    pub label: Html,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    /// The checkbox.
    #[prop_or_default]
    pub children: Html,
}

/// A checkbox, in `children`, with its label after it, as high as an input.
#[function_component]
pub fn FieldCheck(props: &FieldCheckProps) -> Html {
    let class = classes!(
        class::FIELD_CHECK,
        props.disabled.then_some(class::DISABLED),
        props.class.clone()
    );
    html! { <label {class}>{ props.children.clone() }<span>{ props.label.clone() }</span></label> }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::use_field;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn render<C: BaseComponent>(props: C::Properties) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props() -> FieldProps {
        FieldProps {
            id: "name".into(),
            label: html! { "Name" },
            required: false,
            help: None,
            hint: None,
            error: None,
            reserve_error: false,
            disabled: false,
            busy: false,
            group: false,
            inputs: FieldInputs::Bare,
            class: Classes::new(),
            testid: None,
            children: html! { <input id="name" /> },
        }
    }

    #[test]
    fn field_modifiers() {
        let of = |disabled, busy| FieldBox::default().disabled(disabled).busy(busy);
        assert_eq!(names(of(false, false).classes()), [class::FIELD]);
        assert_eq!(
            names(of(true, false).classes()),
            [class::FIELD, class::DISABLED]
        );
        assert_eq!(
            names(of(false, true).classes()),
            [class::FIELD, class::BUSY]
        );
        assert_eq!(
            names(of(true, true).row_classes()),
            [class::FORM_ROW, class::DISABLED, class::BUSY]
        );
    }

    #[test]
    fn form_rows_and_error_modifiers() {
        assert_eq!(names(form_rows(false)), [class::FORM_ROWS]);
        assert_eq!(
            names(form_rows(true)),
            [class::FORM_ROWS, class::WIDE_LABELS]
        );
        assert_eq!(names(field_error(false)), [class::FIELD_ERROR]);
        assert_eq!(
            names(field_error(true)),
            [class::FIELD_ERROR, class::RESERVE]
        );
    }

    #[test]
    fn the_label_names_the_control() {
        for html in [render::<Field>(props()), render::<FormRow>(props())] {
            assert!(html.contains("<label for=\"name\""), "{html}");
            assert!(html.contains(">Name</label>"), "{html}");
            assert!(html.contains("<input id=\"name\""), "{html}");
        }
    }

    #[test]
    fn hint_and_error_have_the_ids_the_control_describes_itself_by() {
        let html = render::<Field>(FieldProps {
            hint: Some(html! { "A hint" }),
            error: Some(html! { "Wrong" }),
            ..props()
        });
        assert!(html.contains("id=\"name-hint\""), "{html}");
        assert!(html.contains("id=\"name-error\""), "{html}");
        assert_eq!(
            field_describedby("name", true, true).as_deref(),
            Some("name-hint name-error")
        );
        assert_eq!(
            field_describedby("name", false, true).as_deref(),
            Some("name-error")
        );
        assert_eq!(field_describedby("name", false, false), None);
    }

    #[test]
    fn the_error_line_exists_only_with_an_error_or_a_reserve() {
        assert!(!render::<Field>(props()).contains(class::FIELD_ERROR));
        let reserved = render::<Field>(FieldProps {
            reserve_error: true,
            ..props()
        });
        assert!(reserved.contains(class::RESERVE), "{reserved}");
        let shown = render::<Field>(FieldProps {
            error: Some(html! { "Wrong" }),
            ..props()
        });
        assert!(shown.contains(">Wrong</p>"), "{shown}");
        assert!(!shown.contains(class::RESERVE), "{shown}");
    }

    #[test]
    fn a_group_is_named_by_its_label() {
        let props = || FieldProps {
            group: true,
            children: html! { <><input /><input /></> },
            ..props()
        };
        for html in [render::<Field>(props()), render::<FormRow>(props())] {
            assert!(html.contains("role=\"group\""), "{html}");
            assert!(html.contains("aria-labelledby=\"name-label\""), "{html}");
            assert!(
                html.contains("<span id=\"name-label\" class=\"sockel-field-label\">Name</span>"),
                "{html}"
            );
            assert!(!html.contains("<label"), "{html}");
        }
        assert!(!render::<FormRow>(super::tests::props()).contains("role="));
    }

    #[test]
    fn inputs_wrap_the_controls() {
        assert_eq!(names(field_inputs(FieldInputs::Bare)), Vec::<String>::new());
        assert_eq!(names(field_inputs(FieldInputs::Row)), [class::FIELD_INPUTS]);
        assert_eq!(
            names(field_inputs(FieldInputs::Stack)),
            [class::FIELD_INPUTS, class::STACKED]
        );
        let html = render::<FormRow>(FieldProps {
            inputs: FieldInputs::Stack,
            ..props()
        });
        assert!(
            html.contains("<div class=\"sockel-field-inputs sockel-stacked\"><input id=\"name\""),
            "{html}"
        );
        assert!(!render::<FormRow>(props()).contains(class::FIELD_INPUTS));
    }

    #[cfg(feature = "input")]
    #[test]
    fn a_control_takes_the_fields_ids_unless_it_has_its_own() {
        use crate::TextInput;
        let field = |children| FieldProps {
            hint: Some(html! { "A hint" }),
            error: Some(html! { "Wrong" }),
            children,
            ..props()
        };
        let html = render::<Field>(field(html! {
            <TextInput value="" on_input={Callback::noop()} />
        }));
        assert!(html.contains("<input value=\"\" id=\"name\""), "{html}");
        assert!(
            html.contains("aria-describedby=\"name-hint name-error\""),
            "{html}"
        );
        assert!(html.contains("aria-invalid=\"true\""), "{html}");

        let html = render::<FormRow>(field(html! {
            <TextInput id="own" describedby="own-hint" value="" on_input={Callback::noop()} />
        }));
        assert!(html.contains("id=\"own\""), "{html}");
        assert!(html.contains("aria-describedby=\"own-hint\""), "{html}");

        let reserved = render::<Field>(FieldProps {
            reserve_error: true,
            children: html! { <TextInput value="" on_input={Callback::noop()} /> },
            ..props()
        });
        assert!(
            reserved.contains("aria-describedby=\"name-error\""),
            "{reserved}"
        );
        assert!(!reserved.contains("aria-invalid"), "{reserved}");

        let group = render::<Field>(FieldProps {
            group: true,
            children: html! { <TextInput value="" on_input={Callback::noop()} /> },
            ..props()
        });
        assert!(group.contains("<input value=\"\" type="), "{group}");
    }

    #[cfg(feature = "input")]
    #[test]
    fn use_field_is_none_outside_a_field() {
        #[function_component]
        fn Probe() -> Html {
            let field = use_field();
            html! { { format!("{field:?}") } }
        }
        assert!(render::<Probe>(()).contains("None"));
        let html = render::<Field>(FieldProps {
            children: html! { <Probe /> },
            ..props()
        });
        assert!(html.contains("Some(FieldContext"), "{html}");
    }

    #[test]
    fn required_is_a_hidden_mark_and_busy_is_aria_busy() {
        let html = render::<Field>(FieldProps {
            required: true,
            busy: true,
            ..props()
        });
        assert!(html.contains(">*</span>"), "{html}");
        assert!(html.contains("aria-busy=\"true\""), "{html}");
    }
}
