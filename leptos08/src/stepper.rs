//! Stepper (`style/_stepper.scss`).

use leptos::attr::{self, custom::custom_attribute};
use leptos::ev::{Event, FocusEvent, KeyboardEvent, MouseEvent};
use leptos::html::Input;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::input::{InputBox, InputSize, quiet_classes, shows_nothing};
use crate::l10n::{id, use_phrases};
use crate::local::{Local, after_render};
use crate::numbers::{COMMIT_DELAY, Commit, Count, Step, commit_due, format_number, key_step};
use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::timer::Timer;
use crate::{Glyph, Icon, class, use_field};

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
    pub fn classes(&self) -> String {
        let size = if self.quiet {
            InputSize::Regular
        } else {
            self.size
        };
        classes!(
            InputBox::default()
                .size(size)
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

/// How the parts of a stepper stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shape {
    quiet: bool,
    unit: bool,
    unit_apart: bool,
}

/// A number between a minus and a plus button, in one box. What is typed is
/// kept while it is no number within the bounds (marked invalid) and
/// clamped when committed (unless `strict`); the buttons are out of the tab
/// order since the arrow keys step it. The number's room is that of the
/// longest of `min` and `max` in figures of one width (with every decimal
/// place counted), so the box does not change from the least value to the
/// most.
#[component]
pub fn Stepper(
    /// The number, in units of the last of its `decimals`.
    #[prop(into)]
    value: Signal<i64>,
    /// A number typed or stepped to, always within `min..=max`.
    #[prop(into)]
    on_change: Callback<i64>,
    /// The settled number, once: when a burst of steps has been quiet for
    /// `commit_delay`, when focus leaves the control, or when a typed number
    /// is committed (Enter, blur); never the number last committed again.
    /// `on_change` still fires on each step.
    #[prop(into, optional)]
    on_commit: Option<Callback<i64>>,
    /// The quiet after the last step before `on_commit`, in milliseconds.
    #[prop(into, default = COMMIT_DELAY.into())]
    commit_delay: Signal<u32>,
    #[prop(into)] min: Signal<i64>,
    #[prop(into)] max: Signal<i64>,
    /// How far the buttons and arrow keys step, onto its multiples.
    #[prop(into, default = 1.into())]
    step: Signal<i64>,
    /// What the buttons and arrow keys step onto multiples of, in their
    /// direction; `step` when unset.
    #[prop(into, optional)]
    snap: MaybeProp<i64>,
    /// How far the arrow keys step, onto no multiple, instead of `step`
    /// onto multiples of `snap`.
    #[prop(into, optional)]
    arrow: MaybeProp<i64>,
    /// How many of the value's last digits follow the decimal point.
    #[prop(into, optional)]
    decimals: Signal<u8>,
    /// The fewest digits shown before the point, padded with zeros.
    #[prop(into, optional)]
    pad: Signal<u8>,
    /// The accessible name of the number.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] less_label: MaybeProp<String>,
    #[prop(into, optional)] more_label: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<InputSize>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] busy: Signal<bool>,
    /// Report each number typed within the bounds at once, not only when
    /// it is committed; the typed text stays until then.
    #[prop(into, optional)]
    live: Signal<bool>,
    /// Nothing is clamped: what is typed outside the bounds, or no number,
    /// stays, marked, until it is a number within them (a step from it
    /// lands on the nearest bound), and a step that would pass a bound is
    /// refused.
    #[prop(into, optional)]
    strict: Signal<bool>,
    /// Whether what is typed is a number within `min..=max`, told as it
    /// changes and when it is left.
    #[prop(into, optional)]
    on_valid: Option<Callback<bool>>,
    /// Takes the steps instead, as how far and onto what multiple, for an
    /// owner whose step carries into other fields; the Home and End keys
    /// are then idle, and `can_less` and `can_more` say which way it may
    /// step.
    #[prop(into, optional)]
    on_step: Option<Callback<(i64, i64)>>,
    #[prop(into, default = true.into())] can_less: Signal<bool>,
    #[prop(into, default = true.into())] can_more: Signal<bool>,
    /// The values it stands for differ, or it has none (see `on_empty`):
    /// the field shows none, `placeholder` in its place, until a number is
    /// typed or stepped to (from `value`).
    #[prop(into, optional)]
    mixed: Signal<bool>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    /// The number may be left out: an emptied field tells this instead of
    /// being marked, and its owner then shows it `mixed`.
    #[prop(into, optional)]
    on_empty: Option<Callback<()>>,
    /// Takes the focus when its dialog or popup opens (`data-autofocus`).
    #[prop(optional)]
    autofocus: bool,
    /// What the number counts (%, cells, ft), shown after the box on its
    /// line as part of the control (`.sockel-stepper-field`).
    #[prop(into, optional)]
    unit: MaybeProp<String>,
    /// The unit follows the box as an item of its own, not wrapped with it
    /// in `.sockel-stepper-field`, for a grid with a column of units.
    #[prop(into, optional)]
    unit_apart: Signal<bool>,
    /// As wide as its container, the number taking the room
    /// (`.sockel-fill`).
    #[prop(into, optional)]
    fill: Signal<bool>,
    /// Reads as a number in the text around it until hovered or focused
    /// (`.sockel-quiet`): it ends where that text would, and the field, both
    /// buttons before the number, opens towards the start over what is there,
    /// so nothing moves. `unit` is then inside the field (with `unit_apart`
    /// the gap before it needs room for the frame, `--quiet-out`); `size` and
    /// `fill` do nothing. `mixed` without a placeholder shows a faint line.
    #[prop(into, optional)]
    quiet: Signal<bool>,
    /// A default stands in for the value: the number is quieter
    /// (`.sockel-faint`).
    #[prop(into, optional)]
    faint: Signal<bool>,
    /// Shown in place of the number, which is then stepped and never typed,
    /// as a length written "4 h 30 min" (`aria-valuetext`).
    #[prop(into, optional, name = "text")]
    spelled: MaybeProp<String>,
    /// The number's room in characters, for a `text` whose longest the
    /// stepper cannot tell (the longest of `min`, `max` and `placeholder`
    /// when unset).
    #[prop(into, optional)]
    chars: MaybeProp<u8>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The number's test id; the buttons have it with `-less` and `-more`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView {
    let field = use_field()
        .unwrap_or_default()
        .control(id, MaybeProp::default(), invalid);
    let phrases = use_phrases();
    let less_label = phrases.label(less_label, id!("sockel-stepper-decrease"));
    let more_label = phrases.label(more_label, id!("sockel-stepper-increase"));
    let input = NodeRef::<Input>::new();
    let draft = RwSignal::new(None::<String>);
    let typed = move || draft.try_get().flatten();
    let count = move || Count {
        value: get(value),
        min: get(min),
        max: get(max).max(get(min)),
        decimals: get(decimals),
        strict: get(strict),
        live: get(live),
    };
    let shown = move || {
        if let Some(spelled) = own(spelled) {
            return spelled;
        }
        match typed() {
            Some(draft) => draft,
            None if get(mixed) => String::new(),
            None => format_number(get(value), get(decimals), get(pad)),
        }
    };
    let is_valid = move || count().valid(typed().as_deref());
    let marked = move || get(field.invalid) || !is_valid();

    let tell_valid = move |valid: bool| {
        if let Some(on_valid) = on_valid {
            on_valid.try_run(valid);
        }
    };

    // A draft the value has left stays only while it says the value, such
    // as `1.` on the way to `1.5`.
    Effect::new(move |before: Option<i64>| {
        let now = get(value);
        if before.is_some_and(|before| before != now)
            && let Some(text) = untrack(typed)
            && untrack(count).typed(Some(&text)) != Some(now)
        {
            draft.try_set(None);
            untrack(|| tell_valid(true));
        }
        now
    });

    // What `on_commit` has yet to tell, what it last told, and the wait.
    let told = move || (!get(mixed)).then(|| get(value));
    let pending = StoredValue::new(None::<i64>);
    let committed = StoredValue::new(untrack(told));
    let timer = Local::<Timer>::empty();
    Effect::new(move |_| {
        let now = told();
        if pending.try_get_value().flatten().is_none() {
            committed.try_set_value(now);
        }
    });
    let settle = move || {
        let last = pending.try_update_value(Option::take).flatten();
        let due = commit_due(last, committed.try_get_value().flatten());
        if let (Some(n), Some(on_commit)) = (due, on_commit) {
            committed.try_set_value(Some(n));
            on_commit.try_run(n);
        }
    };
    // Tells `on_commit` now, and stops the wait.
    let flush = move || {
        timer.take();
        settle();
    };
    let set = move |n: i64| {
        draft.try_set(None);
        tell_valid(true);
        if value.try_get_untracked() != Some(n) || mixed.try_get_untracked() == Some(true) {
            on_change.try_run(n);
        }
        if on_commit.is_some() {
            pending.try_set_value(Some(n));
            let delay = commit_delay.try_get_untracked().unwrap_or(COMMIT_DELAY);
            timer.put(Timer::start(delay, settle));
        }
    };
    let commit = move || {
        let Some(text) = untrack(typed) else {
            return;
        };
        match untrack(count).commit(&text) {
            Commit::Keep => {}
            Commit::Drop => {
                draft.try_set(None);
            }
            Commit::Told => {
                draft.try_set(None);
                tell_valid(true);
            }
            Commit::Set(n) => set(n),
        }
        flush();
    };

    let on_input = move |e: Event| {
        let text = event_target_value(&e);
        let on_empty = on_empty.filter(|_| text.trim().is_empty());
        if let Some(on_empty) = on_empty {
            draft.try_set(None);
            tell_valid(true);
            // The number before is not to be committed any more.
            pending.try_set_value(None);
            timer.take();
            if mixed.try_get_untracked() != Some(true) {
                on_empty.try_run(());
            }
            // An owner that keeps its number has it shown again.
            after_render(move || {
                if let Some(input) = input.try_get_untracked().flatten() {
                    let shown = untrack(shown);
                    if input.value() != shown {
                        input.set_value(&shown);
                    }
                }
            });
            return;
        }
        let count = untrack(count);
        tell_valid(count.valid(Some(&text)));
        if let Some(n) = count.live(&text) {
            on_change.try_run(n);
            if on_commit.is_some() {
                pending.try_set_value(Some(n));
            }
        }
        draft.try_set(Some(text));
    };
    // Focus leaving the whole control, not moving between its parts.
    let on_focusout = move |e: FocusEvent| {
        let to = e
            .related_target()
            .and_then(|to| to.dyn_into::<web_sys::Node>().ok());
        let group = e
            .target()
            .and_then(|from| from.dyn_into::<web_sys::Element>().ok())
            .and_then(|from| from.closest("[role=group]").ok().flatten());
        let inside = to
            .zip(group)
            .is_some_and(|(to, group)| group.contains(Some(&to)));
        if !inside {
            flush();
        }
    };
    let on_focus = move |_: FocusEvent| {
        if let Some(input) = input.try_get_untracked().flatten() {
            input.select();
        }
    };

    let take_step = move |by: (i64, i64)| {
        let (count, typed) = untrack(|| (count(), typed()));
        let step = count.step(count.base(typed.as_deref()), by, on_step.is_some());
        match step {
            Step::Refused => {}
            Step::Owner => {
                draft.try_set(None);
                if let Some(on_step) = on_step {
                    on_step.try_run(by);
                }
            }
            Step::Set(n) => set(n),
        }
    };
    let snap = move || own(snap).unwrap_or_else(|| get(step));
    let on_keydown = move |e: KeyboardEvent| {
        let key = e.key();
        let by = untrack(|| key_step(&key, get(step), snap(), own(arrow)));
        if key == "Enter" {
            commit();
        } else if let Some(by) = by {
            e.prevent_default();
            take_step(by);
        } else if on_step.is_none() && (key == "Home" || key == "End") {
            let (count, draft) = untrack(|| (count(), typed()));
            if count.base(draft.as_deref()).is_some() {
                e.prevent_default();
                set(if key == "End" { count.max } else { count.min });
            }
        }
    };
    let button = move |dir: i64| {
        let (glyph, label, suffix, may) = if dir < 0 {
            (Glyph::Minus, less_label, "less", can_less)
        } else {
            (Glyph::Plus, more_label, "more", can_more)
        };
        let can = move || !get(disabled) && count().can(typed().as_deref(), dir, get(may));
        let on_click = move |_: MouseEvent| {
            take_step(untrack(|| (dir.saturating_mul(get(step)), snap())));
        };
        let testid = move || own(testid).map(|id| format!("{id}-{suffix}"));
        view! {
            <button type="button" class=class::STEPPER_BUTTON tabindex="-1"
                aria-label=move || get(label) data-tip=move || get(label)
                disabled=move || !can() on:click={on_click}
                {..custom_attribute(ATTR, testid)}>
                <Icon glyph />
            </button>
        }
    };

    let chars = move || {
        let chars = own(chars).map(usize::from);
        chars.unwrap_or_else(|| count().chars(get(pad), own(placeholder).as_deref()))
    };
    let classes = move || {
        let empty =
            get(mixed) && own(spelled).is_none() && shows_nothing("", own(placeholder).as_deref());
        let options = StepperField::default()
            .size(get(size))
            .invalid(marked())
            .disabled(get(disabled))
            .busy(get(busy))
            .fill(get(fill))
            .quiet(get(quiet))
            .faint(get(faint))
            .empty(empty);
        classes!(options.classes(), own(class))
    };
    let zero = move || (get(value) == 0 && !get(mixed)).then_some(class::ZERO);
    let bound = move |bound: fn(Count) -> i64| {
        move || {
            let count = count();
            format_number(bound(count), count.decimals, 0)
        }
    };
    let now = move || {
        let (count, draft) = (count(), typed());
        let shows = !get(mixed) || draft.is_some();
        let n = count.typed(draft.as_deref()).filter(|_| shows);
        n.map(|n| format_number(n, count.decimals, 0))
    };
    let number = move || {
        view! {
            <input class=move || classes!(class::INPUT_CONTROL, class::STEPPER_CONTROL, zero())
                id=text(field.id) type="text" role="spinbutton" autocomplete="off"
                inputmode=move || count().inputmode()
                value=shown prop:value=shown
                aria-label=move || get(label)
                placeholder=move || own(placeholder).filter(|_| get(mixed))
                readonly=move || own(spelled).is_some()
                disabled=is(disabled) data-autofocus=autofocus.then_some("")
                node_ref=input
                on:input=on_input on:change=move |_| commit() on:blur=move |_| commit()
                on:focus=on_focus on:keydown={on_keydown}
                {..(
                    attr::aria_valuetext(text(spelled)),
                    attr::aria_valuenow(now),
                    attr::aria_valuemin(bound(|count| count.min)),
                    attr::aria_valuemax(bound(|count| count.max)),
                    attr::aria_describedby(text(field.describedby)),
                    attr::aria_invalid(move || marked().then_some("true")),
                    custom_attribute(ATTR, text(testid)),
                )} />
        }
    };
    let unit_mark = move || view! { <span class=class::STEPPER_UNIT>{text(unit)}</span> };
    // The focus stays in the number: a quiet field would close without it.
    let on_mousedown = move |e: MouseEvent| {
        let target = e.target();
        let number = target.is_some_and(|t| t.dyn_into::<web_sys::HtmlInputElement>().is_ok());
        if quiet.try_get_untracked() == Some(true) && !number {
            e.prevent_default();
        }
    };

    let shape = Memo::new(move |_| Shape {
        quiet: get(quiet),
        unit: own(unit).is_some(),
        unit_apart: get(unit_apart),
    });
    move || {
        let Shape {
            quiet,
            unit,
            unit_apart,
        } = shape.try_get().unwrap_or_default();
        let inside = unit && quiet && !unit_apart;
        let stepper = view! {
            <span class=classes role="group"
                aria-busy=move || get(busy).then_some("true")
                style=move || format!("--stepper-chars: {}", chars())
                on:focusout=on_focusout on:mousedown=on_mousedown>
                {button(-1)}
                {quiet.then(|| button(1))}
                {number()}
                {inside.then(unit_mark)}
                {(!quiet).then(|| button(1))}
            </span>
        };
        if !unit || inside {
            stepper.into_any()
        } else if unit_apart {
            view! { {stepper} {unit_mark()} }.into_any()
        } else {
            view! {
                <span class=move || {
                    classes!(class::STEPPER_FIELD, get(fill).then_some(class::FILL))
                }>
                    {stepper}
                    {unit_mark()}
                </span>
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_is_an_input_box_with_modifiers() {
        assert_eq!(
            StepperField::default().size(InputSize::Small).classes(),
            [class::INPUT_BOX, class::SMALL, class::STEPPER].join(" ")
        );
        assert_eq!(
            StepperField::default()
                .size(InputSize::Touch)
                .fill(true)
                .quiet(true)
                .empty(true)
                .classes(),
            [class::INPUT_BOX, class::STEPPER, class::QUIET, class::EMPTY].join(" ")
        );
    }
}
