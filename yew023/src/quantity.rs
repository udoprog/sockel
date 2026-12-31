//! QuantityField (`style/_quantity.scss`).

use crate::field_context::NoField;
use crate::l10n::id;
use crate::l10n::label;
use crate::l10n::use_translator;
use crate::numbers::COMMIT_DELAY;
use crate::units::{convert, number_room, readable_unit, to_base, unit_bounds};
use crate::{InputSize, Select, SelectOption, Stepper, Unit, class};
use yew::prelude::*;

/// The classes of a [`QuantityField`]: `quantity`.
pub fn quantity() -> Classes {
    classes!(class::QUANTITY)
}

#[derive(Properties, PartialEq)]
pub struct QuantityFieldProps {
    /// The quantity in base units; `None` is off (see `off_label`).
    pub value: Option<i64>,
    /// A quantity typed, stepped or converted to, within `min..=max`; `None`
    /// when off is picked.
    pub on_change: Callback<Option<i64>>,
    /// The settled quantity, once, in base units, as the [`Stepper`]'s
    /// `on_commit` settles its number; a unit picked (off included) is settled
    /// at once. `on_change` still fires on each change.
    #[prop_or_default]
    pub on_commit: Option<Callback<Option<i64>>>,
    /// The quiet after the last step before `on_commit`, in milliseconds.
    #[prop_or(COMMIT_DELAY)]
    pub commit_delay: u32,
    /// The units, ascending by factor. The base unit need not be among them.
    pub units: Vec<Unit>,
    /// The least and greatest quantity, in base units. The number's room is
    /// that of the longest bound in any unit, so set a real `max`.
    pub min: i64,
    pub max: i64,
    /// The accessible name of the number.
    pub label: AttrValue,
    /// The accessible name of the unit select.
    #[prop_or_default]
    pub unit_label: Option<AttrValue>,
    /// Offers off as a choice in the unit select, with this label.
    #[prop_or_default]
    pub off_label: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub size: InputSize,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// The number's test id; the unit select's is it suffixed `-unit`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A [`Stepper`] and a unit [`Select`] holding one quantity in base units.
/// The number shows in the largest unit that divides it exactly; picking
/// another unit converts it, rounding and clamping when it does not divide.
/// The select and the number keep their width across units.
#[function_component]
pub fn QuantityField(props: &QuantityFieldProps) -> Html {
    let phrases = use_translator();
    let unit_label = label(&phrases, &props.unit_label, id!("sockel-quantity-unit"));
    let units = &props.units;
    let last = units.len().saturating_sub(1);
    let (min, max) = (props.min, props.max.max(props.min));
    let unit = use_state_eq(|| props.value.map_or(0, |v| readable_unit(v, units)));
    // What this field last reported: a value other than it came from outside
    // and is shown in its most readable unit.
    let sent = use_mut_ref(|| props.value);
    // The number last stepped or typed and what it was in base units, for
    // `on_commit`: the unit may have changed since.
    let last_set = use_mut_ref(|| None::<(i64, i64)>);

    if units.is_empty() {
        return html! {};
    }

    let current = (*unit).min(last);
    let shown = match props.value {
        Some(v)
            if *sent.borrow() == props.value
                && units
                    .get(current)
                    .is_some_and(|u| v.checked_rem(u.factor) == Some(0)) =>
        {
            current
        }
        Some(v) => readable_unit(v, units),
        None => current,
    };
    let factor = units.get(shown).map_or(1, |u| u.factor);
    let (lo, hi) = unit_bounds(min, max, factor);
    let chars = number_room(units, min, max);
    let off = props.value.is_none();

    let on_number = {
        let (on_change, sent) = (props.on_change.clone(), sent.clone());
        let (unit, last_set) = (unit.clone(), last_set.clone());
        Callback::from(move |n: i64| {
            let next = to_base(n, factor, min, max);
            *sent.borrow_mut() = Some(next);
            *last_set.borrow_mut() = Some((n, next));
            // The unit it is shown in, which an outside value may have picked.
            unit.set(shown);
            on_change.emit(Some(next));
        })
    };

    let on_settle = props.on_commit.clone().map(|on_commit| {
        let last_set = last_set.clone();
        Callback::from(move |n: i64| {
            let base = last_set
                .borrow_mut()
                .take_if(|(number, _)| *number == n)
                .map_or_else(|| to_base(n, factor, min, max), |(_, base)| base);
            on_commit.emit(Some(base));
        })
    });

    let on_unit = {
        let (on_change, sent, unit) = (props.on_change.clone(), sent.clone(), unit.clone());
        let on_commit = props.on_commit.clone();
        let (units, value) = (units.clone(), props.value);
        Callback::from(move |pick: Option<usize>| {
            let next = match pick {
                Some(i) => {
                    let Some(Unit { factor, .. }) = units.get(i) else {
                        return;
                    };
                    unit.set(i);
                    Some(match value {
                        Some(v) => convert(v, *factor, min, max),
                        None => (*factor).clamp(min, max),
                    })
                }
                None => None,
            };
            *sent.borrow_mut() = next;

            if next != value {
                on_change.emit(next);

                if let Some(on_commit) = &on_commit {
                    on_commit.emit(next);
                }
            }
        })
    };

    let mut options: Vec<_> = units
        .iter()
        .enumerate()
        .map(|(i, unit)| SelectOption::new(Some(i), unit.label.clone()))
        .collect();

    if let Some(off_label) = &props.off_label {
        options.push(SelectOption::new(None, off_label.clone()));
    }

    let picked = if off && props.off_label.is_some() {
        None
    } else {
        Some(shown)
    };
    let unit_testid = props
        .testid
        .as_ref()
        .map(|id| AttrValue::from(format!("{id}-unit")));

    html! {
        <div class={quantity()}>
            <Stepper value={props.value.map_or(lo, |v| v.checked_div(factor).unwrap_or(lo))} on_change={on_number}
                on_commit={on_settle} commit_delay={props.commit_delay}
                min={lo} max={hi.max(lo)} label={props.label.clone()} id={props.id.clone()}
                size={props.size} invalid={props.invalid} disabled={props.disabled || off}
                mixed={off} placeholder={off.then(|| AttrValue::from("–"))}
                chars={Some(chars)}
                testid={props.testid.clone()} />
            <NoField>
                <Select<Option<usize>> {options} value={Some(picked)} on_change={on_unit}
                    label={unit_label} size={props.size} invalid={props.invalid}
                    disabled={props.disabled} testid={unit_testid} />
            </NoField>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::durations;

    fn render(props: QuantityFieldProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<QuantityField>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props(value: Option<i64>) -> QuantityFieldProps {
        QuantityFieldProps {
            value,
            on_change: Callback::noop(),
            on_commit: None,
            commit_delay: COMMIT_DELAY,
            units: durations(),
            min: 0,
            max: 4 * 604_800,
            label: "TTL".into(),
            unit_label: None,
            off_label: None,
            id: None,
            size: InputSize::Regular,
            invalid: false,
            disabled: false,
            testid: None,
        }
    }

    #[test]
    fn the_field_is_the_quantity_class() {
        assert_eq!(
            quantity()
                .into_iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>(),
            [class::QUANTITY]
        );
    }

    #[test]
    fn it_shows_the_number_in_the_readable_unit() {
        let html = render(props(Some(7_200)));
        assert!(html.contains(class::QUANTITY), "{html}");
        assert!(html.contains("value=\"2\""), "{html}");
        assert!(html.contains(">h<"), "{html}");
    }

    #[test]
    fn off_disables_the_number_and_names_the_off_choice() {
        let html = render(QuantityFieldProps {
            off_label: Some("Off".into()),
            ..props(None)
        });
        assert!(html.contains("placeholder=\"–\""), "{html}");
        assert!(html.contains(">Off<"), "{html}");
        assert!(html.contains("disabled=\"disabled\""), "{html}");
    }

    #[test]
    fn the_number_has_the_room_of_its_widest_unit() {
        let html = render(props(Some(7_200)));
        assert!(html.contains("--stepper-chars: 7"), "{html}");
    }
}
