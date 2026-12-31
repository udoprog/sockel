//! QuantityField (`style/_quantity.scss`).

use leptos::context::Provider;
use leptos::prelude::*;

use crate::field_context::FieldSlot;
use crate::l10n::{id, use_phrases};
use crate::numbers::COMMIT_DELAY;
use crate::props::{get, own};
use crate::units::{convert, number_room, readable_unit, to_base, unit_bounds};
use crate::{InputSize, Select, SelectOption, Stepper, StepperProps, Unit, class};

/// The classes of a [`QuantityField`]: `quantity`.
pub fn quantity() -> String {
    class::QUANTITY.to_owned()
}

/// A [`Stepper`] and a unit [`Select`] holding one quantity in base units.
/// The number shows in the largest unit that divides it exactly; picking
/// another unit converts it, rounding and clamping when it does not divide.
/// The select and the number keep their width across units.
#[component]
pub fn QuantityField(
    /// The quantity in base units; `None` is off (see `off_label`).
    #[prop(into)]
    value: Signal<Option<i64>>,
    /// A quantity typed, stepped or converted to, within `min..=max`; `None`
    /// when off is picked.
    #[prop(into)]
    on_change: Callback<Option<i64>>,
    /// The settled quantity, once, in base units, as the [`Stepper`]'s
    /// `on_commit` settles its number; a unit picked (off included) is settled
    /// at once. `on_change` still fires on each change.
    #[prop(into, optional)]
    on_commit: Option<Callback<Option<i64>>>,
    /// The quiet after the last step before `on_commit`, in milliseconds.
    #[prop(into, default = COMMIT_DELAY.into())]
    commit_delay: Signal<u32>,
    /// The units, ascending by factor. The base unit need not be among them.
    #[prop(into)]
    units: Signal<Vec<Unit>>,
    /// The least and greatest quantity, in base units. The number's room is
    /// that of the longest bound in any unit, so set a real `max`.
    #[prop(into)]
    min: Signal<i64>,
    #[prop(into)] max: Signal<i64>,
    /// The accessible name of the number.
    #[prop(into)]
    label: Signal<String>,
    /// The accessible name of the unit select.
    #[prop(into, optional)]
    unit_label: MaybeProp<String>,
    /// Offers off as a choice in the unit select, with this label.
    #[prop(into, optional)]
    off_label: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<InputSize>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// The number's test id; the unit select's is it suffixed `-unit`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView {
    let unit_label = use_phrases().label(unit_label, id!("sockel-quantity-unit"));
    let bounds = move || {
        let min = get(min);
        (min, get(max).max(min))
    };
    let first = untrack(|| get(value).map_or(0, |v| readable_unit(v, &get(units))));
    let unit = RwSignal::new(first);
    // What this field last reported: a value other than it came from outside
    // and is shown in its most readable unit.
    let sent = StoredValue::new(untrack(|| get(value)));
    // The number last stepped or typed and what it was in base units, for
    // `on_commit`: the unit may have changed since.
    let last_set = StoredValue::new(None::<(i64, i64)>);

    // The unit it is shown in, and that unit's factor.
    let shown = Memo::new(move |_| {
        let (value, units) = (get(value), get(units));
        let picked = unit.try_get().unwrap_or_default();
        let current = picked.min(units.len().saturating_sub(1));
        let divides = |v: i64| {
            let unit = units.get(current);
            unit.is_some_and(|unit| v.checked_rem(unit.factor) == Some(0))
        };
        let shown = match value {
            Some(v) if sent.try_get_value() != Some(value) || !divides(v) => {
                readable_unit(v, &units)
            }
            _ => current,
        };
        (shown, units.get(shown).map_or(1, |unit| unit.factor))
    });
    let shown = move || {
        // Before the memo made of it: see `props`.
        get(value);
        shown.try_get().unwrap_or((0, 1))
    };
    let number_bounds = move || {
        let (min, max) = bounds();
        let (lo, hi) = unit_bounds(min, max, shown().1);
        (lo, hi.max(lo))
    };
    let off = move || get(value).is_none();

    let on_number = move |n: i64| {
        let ((shown, factor), (min, max)) = untrack(|| (shown(), bounds()));
        let next = to_base(n, factor, min, max);
        sent.try_set_value(Some(next));
        last_set.try_set_value(Some((n, next)));
        // The unit it is shown in, which an outside value may have picked.
        unit.try_set(shown);
        on_change.try_run(Some(next));
    };
    let on_settle = on_commit.map(|on_commit| {
        Callback::new(move |n: i64| {
            let last = last_set.try_update_value(|last| last.take_if(|(number, _)| *number == n));
            let base = last.flatten().map_or_else(
                || {
                    let ((_, factor), (min, max)) = untrack(|| (shown(), bounds()));
                    to_base(n, factor, min, max)
                },
                |(_, base)| base,
            );
            on_commit.try_run(Some(base));
        })
    });
    let on_unit = move |pick: Option<usize>| {
        let (value, (min, max)) = untrack(|| (get(value), bounds()));
        let next = match pick {
            Some(i) => {
                let factor = untrack(|| get(units).get(i).map(|unit| unit.factor));
                let Some(factor) = factor else {
                    return;
                };
                Some(match value {
                    Some(v) => convert(v, factor, min, max),
                    None => factor.clamp(min, max),
                })
            }
            None => None,
        };
        sent.try_set_value(next);
        if let Some(i) = pick {
            unit.try_set(i);
        }
        if next != value {
            on_change.try_run(next);
            if let Some(on_commit) = on_commit {
                on_commit.try_run(next);
            }
        }
    };

    let options = Signal::derive(move || {
        let units = get(units).into_iter().enumerate();
        let units = units.map(|(i, unit)| SelectOption::new(Some(i), unit.label));
        let off = own(off_label).map(|off| SelectOption::new(None, off));
        units.chain(off).collect::<Vec<_>>()
    });
    let picked = Signal::derive(move || {
        let is_off = off() && own(off_label).is_some();
        Some((!is_off).then(|| shown().0))
    });
    let number = Signal::derive(move || {
        let (lo, _) = number_bounds();
        let n = get(value).map(|v| v.checked_div(shown().1).unwrap_or(lo));
        n.unwrap_or(lo)
    });
    let room = move || {
        let (min, max) = bounds();
        Some(number_room(&get(units), min, max))
    };
    let has_units = Memo::new(move |_| !get(units).is_empty());
    let field = move || {
        let mut stepper = StepperProps::builder()
            .value(number)
            .on_change(on_number)
            .commit_delay(commit_delay)
            .min(Signal::derive(move || number_bounds().0))
            .max(Signal::derive(move || number_bounds().1))
            .label(label)
            .id(id)
            .size(size)
            .invalid(invalid)
            .disabled(Signal::derive(move || get(disabled) || off()))
            .mixed(Signal::derive(off))
            .placeholder(MaybeProp::derive(move || off().then(|| "–".to_owned())))
            .chars(MaybeProp::derive(room))
            .testid(testid)
            .build();
        stepper.on_commit = on_settle;
        let slot = FieldSlot { field: None };
        view! {
            <div class=quantity()>
                {Stepper(stepper)}
                <Provider value=slot>
                    <Select options value=picked on_change=on_unit label=unit_label size invalid
                        disabled
                        testid=MaybeProp::derive(move || {
                            own(testid).map(|id| format!("{id}-unit"))
                        }) />
                </Provider>
            </div>
        }
    };
    move || has_units.try_get().unwrap_or_default().then(field)
}
