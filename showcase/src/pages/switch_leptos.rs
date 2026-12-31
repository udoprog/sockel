//! The Switch page's component in Leptos.

use leptos::prelude::*;
use sockel_leptos08::Switch;

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct State {
    pub on: bool,
    pub busy: bool,
    pub disabled: bool,
    pub invalid: bool,
    pub tip: Option<&'static str>,
    pub text: String,
}

pub fn view(state: ArcRwSignal<State>, on_change: Callback<bool>) -> AnyView {
    let state = RwSignal::from(state);
    let get = move |field: fn(&State) -> bool| Signal::derive(move || state.with(field));
    let text = Memo::new(move |_| state.with(|s| s.text.clone()));
    let empty = Memo::new(move |_| text.with(String::is_empty));
    let tip = Signal::derive(move || state.with(|s| s.tip.map(str::to_owned)));
    let (on, busy) = (get(|s| s.on), get(|s| s.busy));
    let (disabled, invalid) = (get(|s| s.disabled), get(|s| s.invalid));

    // Without a text there is no label, so the switch is another one then.
    (move || {
        if empty.get() {
            view! { <Switch on busy disabled invalid tip on_change label="Notifications" /> }
                .into_any()
        } else {
            view! {
                <Switch on busy disabled invalid tip on_change>{move || text.get()}</Switch>
            }
            .into_any()
        }
    })
    .into_any()
}
