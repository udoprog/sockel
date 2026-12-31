use yew::prelude::*;

use sockel_yew023::{
    Cluster, Gap, InputSize, Justify, SecretInput, Stack, Stepper, StepperField, format_number,
    key_step, parse_decimal, step_by,
};

use super::leptos::{inputs as leptos_inputs, numbers as leptos};
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const SIZES: &[(&str, InputSize)] = &[
    ("Regular", InputSize::Regular),
    ("Small", InputSize::Small),
    ("Touch", InputSize::Touch),
];

const MAXES: &[(&str, i64)] = &[("100", 100), ("9", 9), ("99999", 99999)];
const STEPS: &[(&str, i64)] = &[("1", 1), ("5", 5), ("25", 25)];
const SNAPS: &[(&str, i64)] = &[("step", 0), ("1", 1), ("10", 10)];
const DECIMALS: &[(&str, u8)] = &[("0", 0), ("1", 1), ("2", 2)];

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub value: i64,
    pub max: i64,
    pub step: i64,
    pub snap: Option<i64>,
    pub decimals: u8,
    pub size: InputSize,
    pub invalid: bool,
    pub disabled: bool,
    pub busy: bool,
    pub live: bool,
    pub strict: bool,
    pub unit: bool,
    pub fill: bool,
    pub faint: bool,
    pub text: Option<String>,
    pub chars: Option<u8>,
}

/// What the stepper told.
pub enum Told {
    Changed(i64),
    Settled,
}

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

#[function_component]
pub fn StepperPage() -> Html {
    let framework = use_framework();
    let size = use_state(|| InputSize::Regular);
    let max = use_state(|| 100i64);
    let step = use_state(|| 1i64);
    let invalid = use_state(|| false);
    let disabled = use_state(|| false);
    let busy = use_state(|| false);
    let live = use_state(|| false);
    let snap = use_state(|| 0i64);
    let decimals = use_state(|| 0u8);
    let unit = use_state(|| false);
    let fill = use_state(|| false);
    let faint = use_state(|| false);
    let text = use_state(|| false);
    let strict = use_state(|| false);
    let value = use_state(|| 7i64);
    let commits = use_state(|| 0usize);
    let on_commit = {
        let commits = commits.clone();
        Callback::from(move |_: i64| commits.set(*commits + 1))
    };

    let controls = html! {
        <>
            <Select<InputSize> label="Size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Select<i64> label="Max" options={MAXES} value={*max} on_change={bind(&max)} />
            <Select<i64> label="Step" options={STEPS} value={*step} on_change={bind(&step)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="live" value={*live} on_change={bind(&live)} />
            <Select<i64> label="Snap" options={SNAPS} value={*snap} on_change={bind(&snap)} />
            <Select<u8> label="Decimals" options={DECIMALS} value={*decimals} on_change={bind(&decimals)} />
            <Toggle label="unit" value={*unit} on_change={bind(&unit)} />
            <Toggle label="fill" value={*fill} on_change={bind(&fill)} />
            <Toggle label="faint" value={*faint} on_change={bind(&faint)} />
            <Toggle label="text" value={*text} on_change={bind(&text)} />
            <Toggle label="strict" value={*strict} on_change={bind(&strict)} />
        </>
    };
    let snap_to = (*snap != 0).then_some(*snap);
    let clamped = (*value).clamp(0, *max);
    let shown_text = text.then(|| {
        let n = format_number(clamped, *decimals, 0);
        AttrValue::from(format!("{n} of {}", format_number(*max, *decimals, 0)))
    });
    // Room for "{max} of {max}".
    let chars = (2 * format_number(*max, *decimals, 0).len() + 4) as u8;
    let code = snippet_in(
        framework,
        &[],
        El::new("Stepper")
            .expr("value", "value")
            .expr("on_change", "on_change.clone()")
            .expr(
                "on_commit",
                match framework {
                    Framework::Yew023 => "Some(on_commit.clone())",
                    Framework::Leptos08 => "on_commit",
                },
            )
            .expr("min", "0")
            .expr("max", max.to_string())
            .expr_if(*step != 1, "step", step.to_string())
            .expr_if(*snap != 0, "snap", format!("Some({})", *snap))
            .expr_if(*decimals != 0, "decimals", decimals.to_string())
            .text("label", "Copies")
            .variant("size", *size)
            .flag("invalid", *invalid)
            .flag("disabled", *disabled)
            .flag("busy", *busy)
            .flag("live", *live)
            .flag("strict", *strict)
            .text_if(*unit, "unit", "cm")
            .flag("fill", *fill)
            .flag("faint", *faint)
            .expr_if(
                *text,
                "text",
                match framework {
                    Framework::Yew023 => "Some(format!(\"{n} of {max}\").into())",
                    Framework::Leptos08 => "text",
                },
            )
            .expr_if(*text, "chars", format!("Some({chars})")),
    );

    let (sample, quiet) = match framework {
        Framework::Yew023 => (
            html! {
                <Stepper value={clamped} on_change={bind(&value)} on_commit={Some(on_commit)} min={0} max={*max} step={*step}
                    snap={snap_to} decimals={*decimals} label="Copies" size={*size} invalid={*invalid}
                    disabled={*disabled} busy={*busy} live={*live} strict={*strict}
                    unit={unit.then_some(AttrValue::from("cm"))} fill={*fill} faint={*faint} text={shown_text}
                    chars={text.then_some(chars)} />
            },
            html! { <QuietSteppers /> },
        ),
        Framework::Leptos08 => {
            let state = Shown {
                value: clamped,
                max: *max,
                step: *step,
                snap: snap_to,
                decimals: *decimals,
                size: *size,
                invalid: *invalid,
                disabled: *disabled,
                busy: *busy,
                live: *live,
                strict: *strict,
                unit: *unit,
                fill: *fill,
                faint: *faint,
                text: shown_text.map(|text| text.to_string()),
                chars: text.then_some(chars),
            };
            let on_event = {
                let value = value.clone();
                Callback::from(move |told: Told| match told {
                    Told::Changed(n) => value.set(n),
                    Told::Settled => on_commit.emit(0),
                })
            };
            (
                html! {
                    <Island<Shown, Told> {state} {on_event}
                        view={leptos::stepper as fn(_, _) -> _} />
                },
                html! {
                    <Island<(), ()> state={()} on_event={Callback::noop()}
                        view={leptos::quiet_steppers as fn(_, _) -> _} />
                },
            )
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Stepper` for bounded numeric inputs that users can either type \
                   directly or adjust with minus and plus buttons. It sizes the input to the \
                   widest value allowed by `min`, `max`, and `decimals` so the control never \
                   resizes as digits change, and supports Up/Down arrows, PageUp/PageDown (ten \
                   steps), and Home/End (bounds). Pass `value`, `on_change`, `min`, `max`, and \
                   `label`; add `on_commit` to fire once after a burst of steps settles (default \
                   `500` ms `commit_delay`), `step` and `snap` for increments, `decimals` for \
                   fixed-point numbers, `live` to emit valid typed values immediately, or \
                   `strict` to mark out-of-range input instead of clamping. You can also attach a \
                   `unit`, stretch it with `fill`, mute default values with `faint`, or pass \
                   formatted `text` and `chars` for non-editable step readouts. Try the controls \
                   below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                { shown("StepperField::default().size(size).invalid(invalid).disabled(disabled).busy(busy).fill(fill).faint(faint).classes()", &StepperField::default().size(*size).invalid(*invalid).disabled(*disabled).busy(*busy).fill(*fill).faint(*faint).classes()) }
                <code class={class::CLASS_CALL}>
                    { format!("format_number(1250, 2, 3) → \"{}\"; parse_decimal(\"12,5\", 2) → {:?}",
                        format_number(1250, 2, 3), parse_decimal("12,5", 2)) }
                </code>
                <code class={class::CLASS_CALL}>
                    { format!("step_by(value, step, step, 0, max) → {}; key_step(\"PageUp\", step, step, None) → {:?}",
                        step_by(clamped, *step, *step, 0, *max), key_step("PageUp", *step, *step, None)) }
                </code>
                <p class={class::CONTROL_LABEL}>{ format!("Current value: {clamped} (committed {} times)", *commits) }</p>
            </Demo>
            <p class={class::PROSE}>
                { prose("With `quiet`, a `Stepper` reads as a number in the text around it until \
                   it is hovered or focused. Its field then opens towards the start, over what is \
                   there, with both buttons before the number, so nothing moves. `size` and \
                   `fill` do nothing there.") }
            </p>
            { quiet }
        </Stack>
    }
}

/// Quiet steppers, each under the plain number it lines up with.
#[function_component]
fn QuietSteppers() -> Html {
    let value = use_state(|| 12i64);
    let bound = use_state(|| 0i64);
    let reach = use_state(|| 30i64);
    let wrong = use_state(|| 7i64);
    let empty = use_state(|| None::<i64>);
    let row = |name: &'static str, number: Html| {
        html! {
            <Cluster nowrap=true justify={Justify::Between}>
                <span data-testid={format!("{name}-name")}>{ name }</span>
                { number }
            </Cluster>
        }
    };
    let set_empty = {
        let empty = empty.clone();
        Callback::from(move |n: i64| empty.set(Some(n)))
    };
    let clear = {
        let empty = empty.clone();
        Callback::from(move |()| empty.set(None))
    };

    html! {
        <div data-testid="quiet-steppers" class={class::WIDTH_MEDIUM}>
            <Stack gap={Gap::Snug}>
                { row("Plain", html! { <span class={sockel_yew023::class::NUMERIC} data-testid="quiet-plain">{ *value }</span> }) }
                { row("Strength", html! {
                    <Stepper quiet=true label="Strength" min={0} max={100} value={*value} on_change={bind(&value)} testid="quiet-number" />
                }) }
                { row("Wounds", html! {
                    <Stepper quiet=true label="Wounds" min={0} max={9} value={*bound} on_change={bind(&bound)} testid="quiet-bound" />
                }) }
                { row("Reach", html! {
                    <Stepper quiet=true label="Reach" unit="ft" min={0} max={100} step={5} value={*reach} on_change={bind(&reach)} testid="quiet-unit" />
                }) }
                { row("Armour", html! {
                    <Stepper quiet=true label="Armour" invalid=true min={0} max={100} value={*wrong} on_change={bind(&wrong)} testid="quiet-invalid" />
                }) }
                { row("Luck", html! {
                    <Stepper quiet=true label="Luck" min={0} max={100} value={empty.unwrap_or_default()} mixed={empty.is_none()}
                        on_change={set_empty} on_empty={Some(clear)} testid="quiet-empty" />
                }) }
            </Stack>
        </div>
    }
}

/// What the SecretInput page's controls set.
#[derive(Clone, PartialEq)]
pub struct SecretShown {
    pub value: String,
    pub size: InputSize,
    pub invalid: bool,
    pub disabled: bool,
    pub busy: bool,
    pub commit: bool,
    pub titles: bool,
}

pub enum SecretTold {
    Input(String),
    Copied,
}

#[function_component]
pub fn SecretInputPage() -> Html {
    let framework = use_framework();
    let size = use_state(|| InputSize::Regular);
    let text = use_state(|| Text::Short);
    let value = use_state(|| Text::Short.of("sk-live-4f9a"));
    let invalid = use_state(|| false);
    let disabled = use_state(|| false);
    let busy = use_state(|| false);
    let copied = use_state(|| 0usize);
    let commit = use_state(|| false);
    let titles = use_state(|| false);
    let edits = use_state(|| 0usize);

    let pick_text = {
        let value = value.clone();
        let text = text.clone();
        Callback::from(move |t: Text| {
            value.set(t.of("sk-live-4f9a"));
            text.set(t);
        })
    };
    let controls = html! {
        <>
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={pick_text} />
            <Select<InputSize> label="Size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="commit" value={*commit} on_change={bind(&commit)} />
            <Toggle label="titles" value={*titles} on_change={bind(&titles)} />
        </>
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("SecretInput")
            .expr("value", "value.clone()")
            .expr("on_input", "on_input.clone()")
            .text("label", "API key")
            .variant("size", *size)
            .flag("invalid", *invalid)
            .flag("disabled", *disabled)
            .flag("busy", *busy)
            .flag("commit", *commit)
            .flag("titles", *titles),
    );
    let on_input = {
        let value = value.clone();
        let edits = edits.clone();
        Callback::from(move |text: String| {
            value.set(text);
            edits.set(*edits + 1);
        })
    };
    let on_copy = {
        let copied = copied.clone();
        Callback::from(move |_: String| copied.set(*copied + 1))
    };

    let field = match framework {
        Framework::Yew023 => html! {
            <SecretInput value={AttrValue::from((*value).clone())} {on_input}
                {on_copy} label="API key" placeholder="Paste a key" size={*size}
                invalid={*invalid} disabled={*disabled} busy={*busy} commit={*commit} titles={*titles} />
        },
        Framework::Leptos08 => {
            let state = SecretShown {
                value: (*value).clone(),
                size: *size,
                invalid: *invalid,
                disabled: *disabled,
                busy: *busy,
                commit: *commit,
                titles: *titles,
            };
            let on_event = Callback::from(move |told: SecretTold| match told {
                SecretTold::Input(text) => on_input.emit(text),
                SecretTold::Copied => on_copy.emit(String::new()),
            });
            html! {
                <Island<SecretShown, SecretTold> {state} {on_event}
                    view={leptos_inputs::secret as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SecretInput` for passwords, API keys, and tokens that users may \
                   need to reveal briefly, copy, or clear. The show/hide, copy, and clear action \
                   slots always keep their space—even when the field is empty or toggled between \
                   dots and plain text—so nothing shifts while typing or inspecting a value. A \
                   revealed secret automatically masks itself again after `reveal_ms` (default \
                   `3000` ms) or when cleared. Pass `value`, `on_input`, `label`, \
                   and optional `on_copy`; enable `commit` to emit `on_input` only on blur or \
                   Enter (while still emitting immediately on clear), and `titles` to repeat \
                   button names as native tooltips. Try the controls below and copy the generated \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { field }
                <p class={class::CONTROL_LABEL}>{ format!("Copied {} times, {} edits", *copied, *edits) }</p>
            </Demo>
        </Stack>
    }
}
