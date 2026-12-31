use leptos::prelude::*;
use sockel_leptos08::{
    Button, ColorOption, ColorSelect, ColorSelectProps, Field, InputGroup, Stack, group_classes,
};

use super::Fields;
use super::select::control_id;
use crate::class;
use crate::pages::color_select::{LAST, PALETTE, Settings, Shown};

fn palette(s: Settings) -> Vec<ColorOption> {
    if !s.palette {
        return Vec::new();
    }
    let palette = PALETTE.iter();
    let palette = palette.map(|&(value, label)| ColorOption::new(value, label));
    palette
        .chain([ColorOption::new(LAST.0, s.text.of(LAST.1))])
        .collect()
}

/// A ColorSelect in a Field and one joined to a button, each frame with ids
/// of its own.
pub fn color_select(state: ArcRwSignal<Shown>, on_change: Callback<String>) -> AnyView {
    let set = Fields::new(state);
    let words = |on: bool, words: &str| on.then(|| words.to_owned());
    let props = move || {
        ColorSelectProps::builder()
            .options(set.get(|s| palette(s.settings)))
            .value(set.get(|s| s.value.clone()))
            .on_change(on_change)
            .placeholder(set.get(move |s| words(s.settings.placeholder, "Pick a colour")))
            .custom(set.get(move |s| words(s.settings.custom, "Custom")))
            .columns(set.get(|s| s.settings.columns))
            .width(set.twin(|s| s.settings.width))
            .size(set.twin(|s| s.settings.size))
            .invalid(set.get(|s| s.settings.invalid))
            .disabled(set.get(|s| s.settings.disabled))
            .busy(set.get(|s| s.settings.busy))
    };
    let error = set.get(move |s| words(s.settings.invalid, "Pick a colour from the palette."));
    let joined = group_classes(&[false, false]);
    let id = control_id();
    view! {
        <Stack>
            <Field id=id.clone() label=|| "Colour" error reserve_error=true
                disabled=set.get(|s| s.settings.disabled) busy=set.get(|s| s.settings.busy)>
                {ColorSelect(props().id(id).build())}
            </Field>
            <InputGroup>
                {ColorSelect(props().class(joined[0].clone()).label("Colour").build())}
                <Button class=joined[1].clone()>"Apply"</Button>
            </InputGroup>
            <p class=class::SAMPLE>"Pick any colour: the trigger keeps its width across selections. Use the arrow keys to move around the swatch grid, Enter or Space to select, Escape to close, and Tab to reach the custom colour input."</p>
        </Stack>
    }
    .into_any()
}
