use leptos::prelude::*;
use sockel_leptos08::{
    InlineEdit, Picker, PickerOption, PropertyList, PropertyRow, Select, SelectOption, SelectWidth,
    Time, TimeStyle,
};

use super::Fields;
use crate::pages::property_list::{Asked, PRIORITIES, STATUSES, Shown};

/// `text` with its backtick spans as code.
fn code_spans(text: &str) -> impl IntoView + use<> {
    let part = |(i, part): (usize, &str)| {
        let part = part.to_owned();
        if i % 2 == 1 {
            view! { <code>{part}</code> }.into_any()
        } else {
            part.into_any()
        }
    };
    text.split('`').enumerate().map(part).collect_view()
}

pub fn property_list(state: ArcRwSignal<Shown>, on_ask: Callback<Asked>) -> AnyView {
    let set = Fields::new(state);
    let label = move |words: &'static str| set.get(move |s| s.text.of(words));
    let disabled = set.get(|s| s.disabled);
    let title = set.get(|s| s.title.clone());
    let displayed = set.get(|s| s.display);
    let display = Signal::derive(move || {
        displayed
            .get()
            .then(|| ViewFn::from(move || code_spans(&title.get())))
    });
    let on_input = move |text| {
        if set.get(|s| s.keep).get_untracked() {
            on_ask.run(Asked::Draft(text));
        }
    };
    let statuses: Vec<_> = (0..)
        .zip(STATUSES)
        .map(|(i, s)| PickerOption::new(i, s))
        .collect();
    let priorities: Vec<_> = (0..)
        .zip(PRIORITIES)
        .map(|(i, s)| SelectOption::new(i, s))
        .collect();
    view! {
        <PropertyList label="Card" boxed=set.get(|s| s.boxed)>
            <PropertyRow label=label("Title")>
                <InlineEdit value=title label="Title"
                    on_commit=move |text| on_ask.run(Asked::Title(text)) display
                    draft=set.get(|s| s.unsaved.clone()) on_input disabled
                    busy=set.get(|s| s.busy) />
            </PropertyRow>
            <PropertyRow label=label("Status")>
                <Picker options=statuses value=set.get(|s| Some(s.status))
                    on_change=move |n: usize| on_ask.run(Asked::Status(n)) label="Status"
                    fill=true disabled />
            </PropertyRow>
            <PropertyRow label=label("Priority")>
                <Select options=priorities value=set.get(|s| Some(s.priority))
                    on_change=move |n: usize| on_ask.run(Asked::Priority(n)) label="Priority"
                    width=SelectWidth::Fill disabled />
            </PropertyRow>
            <PropertyRow label=label("Owner") hint="Empty until someone takes it">
                <InlineEdit value=set.get(|s| s.owner.clone()) label="Owner" placeholder="Nobody"
                    on_commit=move |text| on_ask.run(Asked::Owner(text)) disabled />
            </PropertyRow>
            <PropertyRow label=label("Created")>
                <span><Time at=set.get(|s| s.opened - 3 * 3600) style=TimeStyle::Ago /></span>
            </PropertyRow>
            <PropertyRow label=label("Description") stacked=true>
                <InlineEdit value=set.get(|s| s.description.clone()) label="Description"
                    multiline=true on_commit=move |text| on_ask.run(Asked::Description(text))
                    disabled />
            </PropertyRow>
        </PropertyList>
    }
    .into_any()
}
