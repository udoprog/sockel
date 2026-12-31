use leptos::prelude::*;
use sockel_leptos08::{
    Button, Field, Gap, InputGroup, InputSize, NativeSelect, Picker, PickerOption, PickerVariant,
    SearchField, SearchOption, SearchSelect, SecretInput, Select, SelectOption, Stack, Stepper,
    TextInput, Textarea, field_describedby, group_classes,
};
use sockel_yew023 as y;

use super::select::control_id;
use super::{Fields, Twin};
use crate::class;
use crate::pages::inputs::{
    GroupSettings, SEARCH_PLACEHOLDER, SearchSettings, Shown, TextSettings,
};
use crate::pages::steppers::{SecretShown, SecretTold};

pub fn text(state: ArcRwSignal<Shown<TextSettings>>, on_input: Callback<String>) -> AnyView {
    let set = Fields::new(state);
    let value = set.get(|s| s.value.clone());
    let kind = set.twin(|s| s.settings.kind);
    let size = set.twin(|s| s.settings.size);
    let invalid = set.get(|s| s.settings.invalid);
    let disabled = set.get(|s| s.settings.disabled);
    let readonly = set.get(|s| s.settings.readonly);
    let busy = set.get(|s| s.settings.busy);
    let placeholder = set.get(|s| s.settings.placeholder.then(|| "Type here".to_owned()));
    let unit = set.get(|s| s.settings.unit.of("ms"));
    let error = set.get(|s| {
        let error = || "Use at least three letters".to_owned();
        s.settings.invalid.then(error)
    });
    let select_id = control_id();
    let select = {
        let id = select_id.clone();
        view! {
            <select id=id.clone()
                class=move || {
                    NativeSelect::default().size(size.get()).invalid(invalid.get()).fill(false).classes()
                }
                disabled=move || disabled.get()
                aria-invalid=move || invalid.get().then_some("true")
                aria-describedby=move || field_describedby(&id, false, invalid.get())>
                <option>"Milliseconds"</option>
                <option>"Seconds"</option>
                <option>"Minutes"</option>
            </select>
        }
    };
    view! {
        <Field id=control_id() label=|| "Name" error reserve_error=true disabled busy>
            <TextInput value on_input kind size placeholder invalid disabled readonly busy />
        </Field>
        <Field id=control_id() label=|| "Delay" error reserve_error=true disabled busy>
            <TextInput value on_input size unit=move || unit.get() inputmode="numeric" maxlength=6
                placeholder invalid disabled readonly busy />
        </Field>
        <Field id=select_id label=|| "Unit" error reserve_error=true disabled busy>
            {select}
        </Field>
        <Field id=control_id() label=|| "Notes" error reserve_error=true disabled busy>
            <Textarea value on_input size placeholder invalid disabled readonly busy />
        </Field>
    }
    .into_any()
}

/// Quiet fields, each under the plain text it lines up with.
pub fn quiet(_: ArcRwSignal<()>, _: Callback<()>) -> AnyView {
    let name = RwSignal::new("Ada Lovelace".to_owned());
    let unit = RwSignal::new("170".to_owned());
    let empty = RwSignal::new(String::new());
    let hinted = RwSignal::new(String::new());
    let wrong = RwSignal::new("Nobody".to_owned());
    let notes = RwSignal::new("Wrote the first program.".to_owned());
    let kept = RwSignal::new("none yet".to_owned());
    let set = |to: RwSignal<String>| move |text: String| to.set(text);
    view! {
        <div data-testid="quiet-fields">
            <Stack gap=Gap::Snug>
                <div data-testid="quiet-plain">{name}</div>
                <TextInput quiet=true label="Name" value=name on_input=set(name)
                    testid="quiet-input" />
                <TextInput quiet=true label="Height" unit=|| "cm" value=unit on_input=set(unit)
                    testid="quiet-unit" />
                <TextInput quiet=true label="Alias" value=empty on_input=set(empty)
                    testid="quiet-empty" />
                <TextInput quiet=true label="Title" placeholder="Title" value=hinted
                    on_input=set(hinted) testid="quiet-placeholder" />
                <TextInput quiet=true label="Friend" invalid=true value=wrong on_input=set(wrong)
                    testid="quiet-invalid" />
                <div data-testid="quiet-plain-notes">{notes}</div>
                <Textarea quiet=true grow=true enter_commits=true rows=1 label="Notes" value=notes
                    on_input=set(notes) on_change=set(kept) testid="quiet-area" />
                <Textarea quiet=true rows=2 label="Notes, two lines" value=notes
                    on_input=set(notes) testid="quiet-rows" />
                <Textarea grow=true rows=1 label="Notes, framed" value=notes on_input=set(notes)
                    testid="grow-area" />
                <p class=class::CONTROL_LABEL data-testid="quiet-kept">
                    {move || format!("Kept: {}", kept.get())}
                </p>
            </Stack>
        </div>
    }
    .into_any()
}

/// Every text-like field in one column at a size, as wide as `--field-width`
/// (the Stepper keeps its own).
pub fn column(state: ArcRwSignal<(&'static str, y::InputSize)>, _: Callback<()>) -> AnyView {
    let (name, size) = state.get_untracked();
    let size = size.twin();
    let text = RwSignal::new("Longsword".to_owned());
    let picked = RwSignal::new(Some(0_usize));
    let count = RwSignal::new(3_i64);
    let names = || {
        ["Longsword", "Shortbow", "Quarterstaff"]
            .into_iter()
            .enumerate()
    };
    let on_pick = move |at: usize| picked.set(Some(at));
    let variant = match size {
        InputSize::Small => Some(PickerVariant::Small),
        InputSize::Touch => None,
        _ => Some(PickerVariant::Field),
    };
    let searched: Vec<_> = names().map(|(i, n)| SearchOption::new(i, n)).collect();
    let selected: Vec<_> = names().map(|(i, n)| SelectOption::new(i, n)).collect();
    let picker = variant.map(|variant| {
        let options: Vec<_> = names().map(|(i, n)| PickerOption::new(i, n)).collect();
        view! { <Picker label="Picker" variant value=picked on_change=on_pick options /> }
    });
    view! {
        <Stack gap=Gap::Tight>
            <span class=class::CONTROL_LABEL>{name}</span>
            <TextInput label="Input" value=text on_input=move |next| text.set(next) size />
            <SearchSelect label="SearchSelect" chevron=true size value=picked on_change=on_pick
                options=searched />
            <Select label="Select" size value=picked on_change=on_pick options=selected />
            {picker}
            <Stepper label="Stepper" size value=count on_change=move |n| count.set(n) min=0
                max=99 />
        </Stack>
    }
    .into_any()
}

pub fn search(state: ArcRwSignal<Shown<SearchSettings>>, on_input: Callback<String>) -> AnyView {
    let set = Fields::new(state);
    let value = set.get(|s| s.value.clone());
    let label = set.get(|s| s.settings.label.of("Search"));
    let size = set.twin(|s| s.settings.size);
    let invalid = set.get(|s| s.settings.invalid);
    let disabled = set.get(|s| s.settings.disabled);
    let busy = set.get(|s| s.settings.busy);
    let placeholder = set.get(|s| {
        let placeholder = || SEARCH_PLACEHOLDER.to_owned();
        s.settings.placeholder.then(placeholder)
    });
    let escape_clears = set.get(|s| s.settings.escape_clears);
    (move || {
        let escape_clears = escape_clears.get();
        view! {
            <SearchField value on_input label size invalid disabled busy placeholder
                escape_clears />
        }
    })
    .into_any()
}

pub fn group(state: ArcRwSignal<Shown<GroupSettings>>, on_input: Callback<String>) -> AnyView {
    let set = Fields::new(state);
    let value = set.get(|s| s.value.clone());
    let size = set.twin(|s| s.settings.size);
    let button_size = set.twin(|s| s.settings.button_size());
    let invalid = set.get(|s| s.settings.invalid);
    let disabled = set.get(|s| s.settings.disabled);
    let label = set.get(|s| s.settings.label);
    let buttons = set.get(|s| s.settings.buttons);
    let members = set.get(|s| s.settings.members());
    let class = move |at: usize| {
        Signal::derive(move || {
            let classes = group_classes(&members.get());
            classes.into_iter().nth(at).unwrap_or_default()
        })
    };
    let buttons = move || {
        let button = |n: usize| {
            view! {
                <Button size=button_size disabled class=class(n)>
                    {move || label.get().of(&format!("Go {n}"))}
                </Button>
            }
        };
        (1..=buttons.get()).map(button).collect_view()
    };
    view! {
        <InputGroup>
            <TextInput value on_input size invalid disabled label="Address" placeholder="Address"
                class=class(0) />
            {buttons}
        </InputGroup>
    }
    .into_any()
}

pub fn secret(state: ArcRwSignal<SecretShown>, on: Callback<SecretTold>) -> AnyView {
    let set = Fields::new(state);
    let value = set.get(|s| s.value.clone());
    let size = set.twin(|s| s.size);
    let invalid = set.get(|s| s.invalid);
    let disabled = set.get(|s| s.disabled);
    let busy = set.get(|s| s.busy);
    let titles = set.get(|s| s.titles);
    let commit = set.get(|s| s.commit);
    (move || {
        let commit = commit.get();
        view! {
            <SecretInput value on_input=move |text| on.run(SecretTold::Input(text))
                on_copy=move |_| on.run(SecretTold::Copied) label="API key"
                placeholder="Paste a key" size invalid disabled busy commit titles />
        }
    })
    .into_any()
}
