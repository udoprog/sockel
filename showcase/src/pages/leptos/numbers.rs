use leptos::prelude::*;
use sockel_leptos08::{
    Cluster, Gap, Justify, QuantityField, Stack, Stepper, byte_sizes, durations,
};

use super::Fields;
use crate::class;
use crate::pages::quantities::{Amount, Told as AmountTold, Units};
use crate::pages::steppers::{Shown, Told};

pub fn stepper(state: ArcRwSignal<Shown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    view! {
        <Stepper value=set.get(|s| s.value) on_change=move |n| on.run(Told::Changed(n))
            on_commit=move |_| on.run(Told::Settled)
            min=0 max=set.get(|s| s.max) step=set.get(|s| s.step) snap=set.get(|s| s.snap)
            decimals=set.get(|s| s.decimals) label="Copies" size=set.twin(|s| s.size)
            invalid=set.get(|s| s.invalid) disabled=set.get(|s| s.disabled)
            busy=set.get(|s| s.busy) live=set.get(|s| s.live) strict=set.get(|s| s.strict)
            unit=set.get(|s| s.unit.then(|| "cm".to_owned())) fill=set.get(|s| s.fill)
            faint=set.get(|s| s.faint) text=set.get(|s| s.text.clone())
            chars=set.get(|s| s.chars) />
    }
    .into_any()
}

/// Quiet steppers, each under the plain number it lines up with.
pub fn quiet_steppers(_: ArcRwSignal<()>, _: Callback<()>) -> AnyView {
    let value = RwSignal::new(12_i64);
    let bound = RwSignal::new(0_i64);
    let reach = RwSignal::new(30_i64);
    let wrong = RwSignal::new(7_i64);
    let empty = RwSignal::new(None::<i64>);
    let row = |name: &'static str, number: AnyView| {
        view! {
            <Cluster nowrap=true justify=Justify::Between>
                <span data-testid=format!("{name}-name")>{name}</span>
                {number}
            </Cluster>
        }
    };
    let plain = view! {
        <span class=sockel_leptos08::class::NUMERIC data-testid="quiet-plain">{value}</span>
    };
    let strength = view! {
        <Stepper quiet=true label="Strength" min=0 max=100 value on_change=move |n| value.set(n)
            testid="quiet-number" />
    };
    let wounds = view! {
        <Stepper quiet=true label="Wounds" min=0 max=9 value=bound on_change=move |n| bound.set(n)
            testid="quiet-bound" />
    };
    let reach = view! {
        <Stepper quiet=true label="Reach" unit="ft" min=0 max=100 step=5 value=reach
            on_change=move |n| reach.set(n) testid="quiet-unit" />
    };
    let armour = view! {
        <Stepper quiet=true label="Armour" invalid=true min=0 max=100 value=wrong
            on_change=move |n| wrong.set(n) testid="quiet-invalid" />
    };
    let luck = view! {
        <Stepper quiet=true label="Luck" min=0 max=100
            value=Signal::derive(move || empty.get().unwrap_or_default())
            mixed=Signal::derive(move || empty.get().is_none())
            on_change=move |n| empty.set(Some(n)) on_empty=move |()| empty.set(None)
            testid="quiet-empty" />
    };
    view! {
        <div data-testid="quiet-steppers" class=class::WIDTH_MEDIUM>
            <Stack gap=Gap::Snug>
                {row("Plain", plain.into_any())}
                {row("Strength", strength.into_any())}
                {row("Wounds", wounds.into_any())}
                {row("Reach", reach.into_any())}
                {row("Armour", armour.into_any())}
                {row("Luck", luck.into_any())}
            </Stack>
        </div>
    }
    .into_any()
}

pub fn quantity(state: ArcRwSignal<Amount>, on: Callback<AmountTold>) -> AnyView {
    let set = Fields::new(state);
    let units = set.get(|s| match s.units {
        Units::Durations => durations(),
        Units::Bytes => byte_sizes(),
    });
    view! {
        <QuantityField value=set.get(|s| s.value)
            on_change=move |value| on.run(AmountTold::Changed(value))
            on_commit=move |_| on.run(AmountTold::Settled)
            units min=0 max=set.get(|s| s.max) label="Keep for"
            off_label=set.get(|s| s.off.then(|| "Off".to_owned())) size=set.twin(|s| s.size)
            invalid=set.get(|s| s.invalid) disabled=set.get(|s| s.disabled) testid="quantity" />
    }
    .into_any()
}
