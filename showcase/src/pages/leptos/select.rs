use std::sync::atomic::{AtomicU32, Ordering};

use leptos::prelude::*;
use sockel_leptos08::{
    Button, Field, Glyph, Icon, InputGroup, Select, SelectOption, SelectProps, Stack, group_classes,
};

use super::Fields;
use crate::class;
use crate::pages::select::{Picked, Settings, Shown};

/// An id for a control of one frame.
pub fn control_id() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    format!("leptos-control-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn options(s: Settings) -> Vec<SelectOption<usize>> {
    let mut large = SelectOption::new(2, "Large").disabled(s.option_disabled);
    let mut largest = SelectOption::new(3, s.text.of("Extra large"));
    if s.descriptions {
        large = large.description(|| "Out of stock until spring");
        largest = largest.description(move || s.text.of("Made to order: two weeks"));
    }
    let options = [
        SelectOption::new(0, "Small"),
        SelectOption::new(1, "Medium").icon(|| view! { <Icon glyph=Glyph::Plus /> }),
        large,
        largest,
    ];
    let group = |i| if i < 2 { "Everyday" } else { "Special" };
    let options = options.into_iter().enumerate();
    options
        .map(|(i, option)| {
            if s.groups {
                option.group(group(i))
            } else {
                option
            }
        })
        .collect()
}

/// A Select in a Field and one joined to a button, each frame with ids of
/// its own.
pub fn select(state: ArcRwSignal<Shown>, on_pick: Callback<Picked>) -> AnyView {
    let set = Fields::new(state);
    let settings = set.get(|s| s.settings);
    let props = move || {
        SelectProps::builder()
            .options(Signal::derive(move || options(settings.get())))
            .value(set.get(|s| s.value))
            .on_change(move |value| on_pick.run(Picked::One(value)))
            .placeholder(set.get(|s| s.settings.placeholder.then(|| "Pick a size".to_owned())))
            .width(set.twin(|s| s.settings.width))
            .size(set.twin(|s| s.settings.size))
            .invalid(set.get(|s| s.settings.invalid))
            .disabled(set.get(|s| s.settings.disabled))
            .busy(set.get(|s| s.settings.busy))
            .filter_from(set.get(|s| s.settings.filter.then_some(4)))
            .multiple(set.get(|s| s.settings.multiple))
            .values(set.get(|s| s.values.clone()))
            .on_change_values(move |values| on_pick.run(Picked::Several(values)))
            .sheet(set.get(|s| s.settings.sheet))
    };
    let joined = group_classes(&[false, false]);
    let id = control_id();
    let error = set.get(|s| {
        let error = "Pick a size that is in stock.";
        s.settings.invalid.then(|| error.to_owned())
    });
    view! {
        <Stack>
            <Field id=id.clone() label=|| "Size" error reserve_error=true
                disabled=set.get(|s| s.settings.disabled) busy=set.get(|s| s.settings.busy)>
                {Select(props().id(id).build())}
            </Field>
            <InputGroup>
                {Select(props().class(joined[0].clone()).label("Size").build())}
                <Button class=joined[1].clone()>"Apply"</Button>
            </InputGroup>
            <p class=class::SAMPLE>"Changing the selection never resizes the trigger. Use the arrow keys, Home, End, PageUp, PageDown, or type-ahead to navigate, Enter or Space to pick, and Escape to close. Enable filter to search by label or group, multiple to check several options while keeping the list open, or sheet to present the list as a bottom sheet on phones."</p>
        </Stack>
    }
    .into_any()
}
