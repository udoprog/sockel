//! Stepper (`style/_stepper.scss`).

use crate::input::{InputBox, InputSize, quiet_classes, shows_nothing};
use crate::l10n::id;
use crate::l10n::label;
use crate::l10n::use_translator;
use crate::numbers::{
    COMMIT_DELAY, Commit, Count, Step, commit_due, format_number, key_step, parse_decimal,
};
use crate::testid::with_testid;
use crate::timer::Timer;
use crate::{Glyph, Icon, class, use_field};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct StepperProps {
    /// The number, in units of the last of [`StepperProps::decimals`].
    pub value: i64,
    /// A number typed or stepped to, always within `min..=max`.
    pub on_change: Callback<i64>,
    /// The settled number, once: when a burst of steps has been quiet for
    /// `commit_delay`, when focus leaves the control, or when a typed number
    /// is committed (Enter, blur); never the number last committed again.
    /// `on_change` still fires on each step.
    #[prop_or_default]
    pub on_commit: Option<Callback<i64>>,
    /// The quiet after the last step before `on_commit`, in milliseconds.
    #[prop_or(COMMIT_DELAY)]
    pub commit_delay: u32,
    pub min: i64,
    pub max: i64,
    /// How far the buttons and arrow keys step, onto its multiples.
    #[prop_or(1)]
    pub step: i64,
    /// What the buttons and arrow keys step onto multiples of, in their
    /// direction; `step` when unset.
    #[prop_or_default]
    pub snap: Option<i64>,
    /// How far the arrow keys step, onto no multiple, instead of `step`
    /// onto multiples of `snap`.
    #[prop_or_default]
    pub arrow: Option<i64>,
    /// How many of the value's last digits follow the decimal point.
    #[prop_or_default]
    pub decimals: u8,
    /// The fewest digits shown before the point, padded with zeros.
    #[prop_or_default]
    pub pad: u8,
    /// The accessible name of the number.
    pub label: AttrValue,
    #[prop_or_default]
    pub less_label: Option<AttrValue>,
    #[prop_or_default]
    pub more_label: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub size: InputSize,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub busy: bool,
    /// Report each number typed within the bounds at once, not only when
    /// it is committed; the typed text stays until then.
    #[prop_or_default]
    pub live: bool,
    /// Nothing is clamped: what is typed outside the bounds, or no number,
    /// stays, marked, until it is a number within them (a step from it
    /// lands on the nearest bound), and a step that would pass a bound is
    /// refused.
    #[prop_or_default]
    pub strict: bool,
    /// Whether what is typed is a number within `min..=max`, told as it
    /// changes and when it is left.
    #[prop_or_default]
    pub on_valid: Callback<bool>,
    /// Takes the steps instead, as how far and onto what multiple, for an
    /// owner whose step carries into other fields; the Home and End keys
    /// are then idle, and `can_less` and `can_more` say which way it may
    /// step.
    #[prop_or_default]
    pub on_step: Option<Callback<(i64, i64)>>,
    #[prop_or(true)]
    pub can_less: bool,
    #[prop_or(true)]
    pub can_more: bool,
    /// The values it stands for differ, or it has none (see `on_empty`):
    /// the field shows none, `placeholder` in its place, until a number is
    /// typed or stepped to (from `value`).
    #[prop_or_default]
    pub mixed: bool,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    /// The number may be left out: an emptied field tells this instead of
    /// being marked, and its owner then shows it `mixed`.
    #[prop_or_default]
    pub on_empty: Option<Callback<()>>,
    /// Takes the focus when its dialog or popup opens (`data-autofocus`).
    #[prop_or_default]
    pub autofocus: bool,
    /// What the number counts (%, cells, ft), shown after the box on its
    /// line as part of the control (`.sockel-stepper-field`).
    #[prop_or_default]
    pub unit: Option<AttrValue>,
    /// The unit follows the box as an item of its own, not wrapped with it
    /// in `.sockel-stepper-field`, for a grid with a column of units.
    #[prop_or_default]
    pub unit_apart: bool,
    /// As wide as its container, the number taking the room
    /// (`.sockel-fill`).
    #[prop_or_default]
    pub fill: bool,
    /// Reads as a number in the text around it until hovered or focused
    /// (`.sockel-quiet`): it ends where that text would, and the field, both
    /// buttons before the number, opens towards the start over what is there,
    /// so nothing moves. `unit` is then inside the field (with `unit_apart`
    /// the gap before it needs room for the frame, `--quiet-out`); `size` and
    /// `fill` do nothing. `mixed` without a placeholder shows a faint line.
    #[prop_or_default]
    pub quiet: bool,
    /// A default stands in for the value: the number is quieter
    /// (`.sockel-faint`).
    #[prop_or_default]
    pub faint: bool,
    /// Shown in place of the number, which is then stepped and never typed,
    /// as a length written "4 h 30 min" (`aria-valuetext`).
    #[prop_or_default]
    pub text: Option<AttrValue>,
    /// The number's room in characters, for a `text` whose longest the
    /// stepper cannot tell (the longest of `min`, `max` and `placeholder`
    /// when unset).
    #[prop_or_default]
    pub chars: Option<u8>,
    #[prop_or_default]
    pub class: Classes,
    /// The number's test id; the buttons have it with `-less` and `-more`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl Default for StepperProps {
    fn default() -> Self {
        Self {
            value: Default::default(),
            on_change: Default::default(),
            on_commit: Default::default(),
            commit_delay: COMMIT_DELAY,
            min: Default::default(),
            max: Default::default(),
            step: ::yew::html::IntoPropValue::into_prop_value(1),
            snap: Default::default(),
            arrow: Default::default(),
            decimals: Default::default(),
            pad: Default::default(),
            label: Default::default(),
            less_label: Default::default(),
            more_label: Default::default(),
            id: Default::default(),
            size: Default::default(),
            invalid: Default::default(),
            disabled: Default::default(),
            busy: Default::default(),
            live: Default::default(),
            strict: Default::default(),
            on_valid: Default::default(),
            on_step: Default::default(),
            can_less: ::yew::html::IntoPropValue::into_prop_value(true),
            can_more: ::yew::html::IntoPropValue::into_prop_value(true),
            mixed: Default::default(),
            placeholder: Default::default(),
            on_empty: Default::default(),
            autofocus: Default::default(),
            unit: Default::default(),
            unit_apart: Default::default(),
            fill: Default::default(),
            quiet: Default::default(),
            faint: Default::default(),
            text: Default::default(),
            chars: Default::default(),
            class: Default::default(),
            testid: Default::default(),
        }
    }
}

class_options! {
    /// A [`Stepper`]'s box's classes, for markup that is not one. `empty` marks
    /// a `quiet` one that shows neither a number nor a placeholder.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct StepperField {
        pub size: InputSize,
        pub invalid: bool,
        pub disabled: bool,
        pub busy: bool,
        pub fill: bool,
        pub quiet: bool,
        pub faint: bool,
        pub empty: bool,
    }
}

impl StepperField {
    pub fn classes(&self) -> Classes {
        classes!(
            InputBox::default()
                .size(if self.quiet {
                    InputSize::Regular
                } else {
                    self.size
                })
                .invalid(self.invalid)
                .disabled(self.disabled)
                .busy(self.busy)
                .classes(),
            class::STEPPER,
            (self.fill && !self.quiet).then_some(class::FILL),
            quiet_classes(self.quiet, self.empty),
            self.faint.then_some(class::FAINT)
        )
    }
}

impl StepperProps {
    fn options(&self) -> StepperField {
        StepperField::default()
            .size(self.size)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .busy(self.busy)
            .fill(self.fill)
            .quiet(self.quiet)
            .faint(self.faint)
            .empty(
                self.mixed && self.text.is_none() && shows_nothing("", self.placeholder.as_deref()),
            )
    }
}

/// A number between a minus and a plus button, in one box. What is typed is
/// kept while it is no number within the bounds (marked invalid) and
/// clamped when committed (unless `strict`); the buttons are out of the tab
/// order since the arrow keys step it. The number's room is that of the
/// longest of `min` and `max` in figures of one width (with every decimal place counted), so the box does not
/// change from the least value to the most.
#[function_component]
pub fn Stepper(props: &StepperProps) -> Html {
    let (field_id, describedby, invalid) =
        use_field()
            .unwrap_or_default()
            .control(&props.id, &None, props.invalid);
    let phrases = use_translator();
    let less_label = label(&phrases, &props.less_label, id!("sockel-stepper-decrease"));
    let more_label = label(&phrases, &props.more_label, id!("sockel-stepper-increase"));
    let draft = use_state(|| None::<String>);
    let count = Count {
        value: props.value,
        min: props.min,
        max: props.max.max(props.min),
        decimals: props.decimals,
        strict: props.strict,
        live: props.live,
    };
    let Count {
        min, max, decimals, ..
    } = count;
    let mixed = props.mixed;
    let chars = props.chars.map_or_else(
        || count.chars(props.pad, props.placeholder.as_deref()),
        usize::from,
    );
    let shown = match draft.as_deref() {
        _ if props.text.is_some() => props.text.as_deref().unwrap_or_default().to_owned(),
        Some(draft) => draft.to_owned(),
        None if mixed => String::new(),
        None => format_number(props.value, decimals, props.pad),
    };
    let typed = count.typed(draft.as_deref());
    let typed_ok = count.valid(draft.as_deref());

    // A draft the value has left stays only while it says the value, such
    // as `1.` on the way to `1.5`.
    {
        let draft = draft.clone();
        let on_valid = props.on_valid.clone();
        use_effect_with(props.value, move |value| {
            if let Some(text) = draft.as_deref()
                && parse_decimal(text, decimals) != Some(*value)
            {
                draft.set(None);
                on_valid.emit(true);
            }
        });
    }

    // What `on_commit` has yet to tell, what it last told, and the wait.
    let on_commit = use_mut_ref(|| None::<Callback<i64>>);
    *on_commit.borrow_mut() = props.on_commit.clone();
    let pending = use_mut_ref(|| None::<i64>);
    let committed = use_mut_ref(|| (!mixed).then_some(props.value));
    let timer = use_mut_ref(|| None::<Timer>);
    {
        let (pending, committed) = (pending.clone(), committed.clone());
        use_effect_with((props.value, mixed), move |(value, mixed)| {
            if pending.borrow().is_none() {
                *committed.borrow_mut() = (!mixed).then_some(*value);
            }
        });
    }
    let settle = {
        let (on_commit, pending, committed) =
            (on_commit.clone(), pending.clone(), committed.clone());
        Rc::new(move || {
            let due = commit_due(pending.borrow_mut().take(), *committed.borrow());
            if let (Some(n), Some(on_commit)) = (due, on_commit.borrow().as_ref()) {
                *committed.borrow_mut() = Some(n);
                on_commit.emit(n);
            }
        })
    };
    // Tells `on_commit` now, and stops the wait.
    let flush = {
        let (settle, timer) = (settle.clone(), timer.clone());
        Callback::from(move |()| {
            timer.borrow_mut().take();
            settle();
        })
    };
    let delay = props.commit_delay;
    let set = {
        let draft = draft.clone();
        let on_change = props.on_change.clone();
        let on_valid = props.on_valid.clone();
        let value = props.value;
        let (settle, pending, timer) = (settle.clone(), pending.clone(), timer.clone());
        let wanted = props.on_commit.is_some();
        Callback::from(move |n: i64| {
            draft.set(None);
            on_valid.emit(true);
            if n != value || mixed {
                on_change.emit(n);
            }
            if wanted {
                *pending.borrow_mut() = Some(n);
                let settle = settle.clone();
                *timer.borrow_mut() = Timer::start(delay, move || settle());
            }
        })
    };
    let commit = {
        let draft = draft.clone();
        let set = set.clone();
        let flush = flush.clone();
        let on_valid = props.on_valid.clone();
        Callback::from(move |()| {
            let Some(text) = draft.as_deref() else {
                return;
            };
            match count.commit(text) {
                Commit::Keep => {}
                Commit::Drop => draft.set(None),
                Commit::Told => {
                    draft.set(None);
                    on_valid.emit(true);
                }
                Commit::Set(n) => set.emit(n),
            }
            flush.emit(());
        })
    };

    let oninput = {
        let draft = draft.clone();
        let on_change = props.on_change.clone();
        let on_valid = props.on_valid.clone();
        let on_empty = props.on_empty.clone();
        let (pending, timer) = (pending.clone(), timer.clone());
        let wanted = props.on_commit.is_some();
        Callback::from(move |e: InputEvent| {
            let text = e.target_unchecked_into::<HtmlInputElement>().value();

            if let Some(on_empty) = on_empty.as_ref().filter(|_| text.trim().is_empty()) {
                draft.set(None);
                on_valid.emit(true);
                // The number before is not to be committed any more.
                pending.borrow_mut().take();
                timer.borrow_mut().take();
                if !mixed {
                    on_empty.emit(());
                }
                return;
            }

            on_valid.emit(count.valid(Some(&text)));
            if let Some(n) = count.live(&text) {
                on_change.emit(n);
                if wanted {
                    *pending.borrow_mut() = Some(n);
                }
            }
            draft.set(Some(text));
        })
    };
    let onchange = commit.reform(|_: Event| ());
    let onblur = commit.reform(|_: FocusEvent| ());
    // Focus leaving the whole control, not moving between its parts. The
    // control is found from the target: yew's `current_target` is the app's
    // root.
    let onfocusout = {
        let flush = flush.clone();
        Callback::from(move |e: FocusEvent| {
            let inside = e
                .related_target()
                .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                .zip(
                    e.target_dyn_into::<web_sys::Element>()
                        .and_then(|t| t.closest("[role=group]").ok().flatten()),
                )
                .is_some_and(|(target, group)| group.contains(Some(&target)));
            if !inside {
                flush.emit(());
            }
        })
    };
    let onfocus = Callback::from(|e: FocusEvent| {
        e.target_unchecked_into::<HtmlInputElement>().select();
    });

    // Taken as it is rendered: the first of two steps before the next render
    // clears the draft, which the second still starts from.
    let base = count.base(draft.as_deref());
    let step = {
        let set = set.clone();
        let draft = draft.clone();
        let on_step = props.on_step.clone();
        Callback::from(
            move |by: (i64, i64)| match count.step(base, by, on_step.is_some()) {
                Step::Refused => {}
                Step::Owner => {
                    draft.set(None);
                    if let Some(on_step) = &on_step {
                        on_step.emit(by);
                    }
                }
                Step::Set(n) => set.emit(n),
            },
        )
    };
    let snap = props.snap.unwrap_or(props.step);
    let onkeydown = {
        let set = set.clone();
        let step = step.clone();
        let commit = commit.clone();
        let (by, arrow, on_step) = (props.step, props.arrow, props.on_step.is_some());
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();

            if key == "Enter" {
                commit.emit(());
            } else if let Some(by_snap) = key_step(&key, by, snap, arrow) {
                e.prevent_default();
                step.emit(by_snap);
            } else if !on_step && (key == "Home" || key == "End") && base.is_some() {
                e.prevent_default();
                set.emit(if key == "End" { max } else { min });
            }
        })
    };
    let button = |dir: i64, glyph: Glyph, label: &AttrValue, suffix: &str, may: bool| {
        let step = step.clone();
        let by = dir.saturating_mul(props.step);
        let can = !props.disabled && count.can(draft.as_deref(), dir, may);
        let onclick = Callback::from(move |_: MouseEvent| step.emit((by, snap)));
        with_testid(
            html! {
                <button type="button" class={class::STEPPER_BUTTON} tabindex="-1"
                    aria-label={label.clone()} data-tip={label.clone()}
                    disabled={!can} {onclick}>
                    <Icon {glyph} />
                </button>
            },
            props.testid.as_ref().map(|id| format!("{id}-{suffix}")),
        )
    };
    let invalid = invalid || !typed_ok;
    let less = button(-1, Glyph::Minus, &less_label, "less", props.can_less);
    let more = button(1, Glyph::Plus, &more_label, "more", props.can_more);
    let (before, after) = if props.quiet {
        (html! { <>{ less }{ more }</> }, None)
    } else {
        (less, Some(more))
    };
    let unit = props
        .unit
        .as_ref()
        .map(|unit| html! { <span class={class::STEPPER_UNIT}>{ unit.clone() }</span> });
    let (inner_unit, unit) = if props.quiet && !props.unit_apart {
        (unit, None)
    } else {
        (None, unit)
    };
    // The focus stays in the number: a quiet field would close without it.
    let onmousedown = props.quiet.then(|| {
        Callback::from(|e: MouseEvent| {
            if e.target_dyn_into::<HtmlInputElement>().is_none() {
                e.prevent_default();
            }
        })
    });

    let stepper = html! {
        <span class={classes!(
            props.options().invalid(invalid).classes(),
            props.class.clone()
        )} role="group" aria-busy={props.busy.then_some("true")} {onfocusout} {onmousedown}
            style={format!("--stepper-chars: {chars}")}>
            { before }
            { with_testid(html! { <input class={classes!(class::INPUT_CONTROL, class::STEPPER_CONTROL, (props.value == 0 && !mixed).then_some(class::ZERO))}
                id={field_id} type="text" role="spinbutton" autocomplete="off"
                inputmode={count.inputmode()}
                value={shown} aria-label={props.label.clone()}
                placeholder={props.placeholder.clone().filter(|_| mixed)}
                readonly={props.text.is_some()} aria-valuetext={props.text.clone()}
                aria-valuenow={typed.filter(|_| !mixed || draft.is_some()).map(|n| format_number(n, decimals, 0))}
                aria-valuemin={format_number(min, decimals, 0)}
                aria-valuemax={format_number(max, decimals, 0)}
                aria-describedby={describedby} aria-invalid={invalid.then_some("true")}
                data-autofocus={props.autofocus.then_some("")}
                disabled={props.disabled}
                {oninput} {onchange} {onblur} {onfocus} {onkeydown} /> }, props.testid.clone()) }
            { for inner_unit }
            { for after }
        </span>
    };

    match unit {
        Some(unit) if props.unit_apart => html! {
            <>
                { stepper }
                { unit }
            </>
        },
        Some(unit) => html! {
            <span class={classes!(class::STEPPER_FIELD, props.fill.then_some(class::FILL))}>
                { stepper }
                { unit }
            </span>
        },
        None => stepper,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn stepper(size: InputSize, invalid: bool, disabled: bool, busy: bool) -> Classes {
        StepperField::default()
            .size(size)
            .invalid(invalid)
            .disabled(disabled)
            .busy(busy)
            .classes()
    }

    fn render(props: StepperProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Stepper>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props(value: i64) -> StepperProps {
        StepperProps {
            value,
            on_change: Callback::noop(),
            on_commit: None,
            commit_delay: COMMIT_DELAY,
            min: 0,
            max: 100,
            step: 1,
            snap: None,
            arrow: None,
            decimals: 0,
            pad: 0,
            label: "Count".into(),
            less_label: None,
            more_label: None,
            id: None,
            size: InputSize::Regular,
            invalid: false,
            disabled: false,
            busy: false,
            live: false,
            strict: false,
            on_valid: Callback::noop(),
            on_step: None,
            can_less: true,
            can_more: true,
            mixed: false,
            placeholder: None,
            on_empty: None,
            autofocus: false,
            unit: None,
            unit_apart: false,
            fill: false,
            quiet: false,
            faint: false,
            text: None,
            chars: None,
            class: Classes::new(),
            testid: None,
        }
    }

    #[test]
    fn the_box_is_an_input_box_with_modifiers() {
        assert_eq!(
            names(stepper(InputSize::Regular, false, false, false)),
            [class::INPUT_BOX, class::STEPPER]
        );
        assert_eq!(
            names(stepper(InputSize::Touch, true, true, true)),
            [
                class::INPUT_BOX,
                class::TOUCH,
                class::INVALID,
                class::DISABLED,
                class::BUSY,
                class::STEPPER
            ]
        );
        assert_eq!(
            names(stepper(InputSize::Small, false, false, false)),
            [class::INPUT_BOX, class::SMALL, class::STEPPER]
        );
    }

    #[test]
    fn the_number_is_marked_at_zero() {
        assert!(render(props(0)).contains(class::ZERO));
        assert!(!render(props(5)).contains(class::ZERO));
    }

    #[test]
    fn the_number_has_the_room_of_its_longest_bound() {
        let at_min = render(props(0));
        let at_max = render(props(100));
        assert!(at_min.contains("--stepper-chars: 3"), "{at_min}");
        assert!(at_max.contains("--stepper-chars: 3"), "{at_max}");
        let negative = render(StepperProps {
            min: -50,
            max: 9,
            ..props(0)
        });
        assert!(negative.contains("--stepper-chars: 3"), "{negative}");
    }

    #[test]
    fn a_button_at_its_bound_is_disabled_in_place() {
        let at_min = render(props(0));
        let mid = render(props(5));
        assert_eq!(at_min.matches(class::STEPPER_BUTTON).count(), 2);
        assert_eq!(
            at_min.matches("disabled=\"disabled\"").count(),
            1,
            "{at_min}"
        );
        assert_eq!(mid.matches("disabled=\"disabled\"").count(), 0, "{mid}");
        let off = render(StepperProps {
            disabled: true,
            ..props(5)
        });
        assert_eq!(off.matches("disabled=\"disabled\"").count(), 3, "{off}");
    }

    #[test]
    fn a_unit_wraps_the_box_and_the_buttons_carry_the_test_id() {
        let html = render(StepperProps {
            unit: Some("ft".into()),
            testid: Some("reach".into()),
            ..props(5)
        });
        assert!(html.contains(class::STEPPER_FIELD), "{html}");
        assert!(
            html.contains(&format!("{}=\"reach-less\"", crate::testid::ATTR)),
            "{html}"
        );
        assert!(
            html.contains(&format!("{}=\"reach-more\"", crate::testid::ATTR)),
            "{html}"
        );
    }

    #[test]
    fn a_mixed_stepper_shows_its_placeholder_in_place_of_a_number() {
        let html = render(StepperProps {
            mixed: true,
            placeholder: Some("mixed".into()),
            ..props(5)
        });
        assert!(html.contains("placeholder=\"mixed\""), "{html}");
        assert!(html.contains("value=\"\""), "{html}");
    }

    #[test]
    fn a_text_stands_in_for_the_number_read_only() {
        let html = render(StepperProps {
            text: Some("4 h 30 min".into()),
            chars: Some(11),
            ..props(270)
        });
        assert!(html.contains("value=\"4 h 30 min\""), "{html}");
        assert!(html.contains("aria-valuetext=\"4 h 30 min\""), "{html}");
        assert!(html.contains("readonly"), "{html}");
        assert!(html.contains("--stepper-chars: 11"), "{html}");
    }

    #[test]
    fn fill_faint_and_a_unit_apart_are_on_the_box() {
        let html = render(StepperProps {
            unit: Some("ft".into()),
            unit_apart: true,
            fill: true,
            faint: true,
            ..props(5)
        });
        assert!(!html.contains(class::STEPPER_FIELD), "{html}");
        assert!(html.contains(class::STEPPER_UNIT), "{html}");
        assert!(html.contains(class::FILL), "{html}");
        assert!(html.contains(class::FAINT), "{html}");
        let field = render(StepperProps {
            unit: Some("ft".into()),
            fill: true,
            ..props(5)
        });
        assert_eq!(field.matches(class::FILL).count(), 2, "{field}");
    }

    #[test]
    fn a_quiet_stepper_has_both_buttons_before_the_number() {
        let order = |quiet| {
            let html = render(StepperProps {
                quiet,
                unit: Some("ft".into()),
                testid: Some("n".into()),
                ..props(5)
            });
            let at = |part: &str| html.find(part).unwrap();
            let mut parts = [
                ("less", at("\"n-less\"")),
                ("more", at("\"n-more\"")),
                ("number", at("<input")),
                ("unit", at(class::STEPPER_UNIT)),
            ];
            parts.sort_by_key(|(_, at)| *at);
            (
                parts.map(|(part, _)| part),
                html.contains(class::STEPPER_FIELD),
            )
        };
        assert_eq!(order(true), (["less", "more", "number", "unit"], false));
        assert_eq!(order(false), (["less", "number", "more", "unit"], true));
    }

    #[test]
    fn a_quiet_stepper_has_no_size_or_fill_and_is_marked_empty() {
        let quiet = |mixed, placeholder: Option<&'static str>| {
            names(
                StepperProps {
                    quiet: true,
                    size: InputSize::Touch,
                    fill: true,
                    mixed,
                    placeholder: placeholder.map(Into::into),
                    ..props(0)
                }
                .options()
                .classes(),
            )
        };
        let plain = [class::INPUT_BOX, class::STEPPER, class::QUIET];
        assert_eq!(quiet(false, None), plain);
        assert_eq!(quiet(true, Some("mixed")), plain);
        assert_eq!(
            quiet(true, None),
            [class::INPUT_BOX, class::STEPPER, class::QUIET, class::EMPTY]
        );
    }

    #[test]
    fn can_less_and_can_more_disable_the_buttons() {
        let html = render(StepperProps {
            can_less: false,
            ..props(5)
        });
        assert_eq!(html.matches("disabled=\"disabled\"").count(), 1, "{html}");
    }
}
