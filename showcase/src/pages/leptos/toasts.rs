use leptos::prelude::*;
use sockel_leptos08::{Button, Glyph, Icon, SaveBar, SaveBarProps, Toast, ToastHost, ToastProps};

use super::Fields;
use crate::controls::Text;
use crate::pages::toasts::{Bar, BarTold, Shown, Told};

/// The props the toast in the page and the live one share.
fn props(set: Fields<Shown>, on: Callback<Told>) -> ToastProps {
    let words = set.get(|s| s.text.of("Removed 3 items"));
    let mut props = ToastProps::builder()
        .tone(set.twin(|s| s.tone))
        .action(set.get(|s| s.action.then(|| "Undo".to_owned())))
        .on_action(move |()| on.run(Told::Undone))
        .on_dismiss(move |()| on.run(Told::Dismissed))
        .children(Box::new(move || (move || words.get()).into_any()))
        .build();
    if set.get(|s| s.icon).get() {
        props.icon = Some((|| view! { <Icon glyph=Glyph::Check /> }).into());
    }
    props
}

pub fn toast(state: ArcRwSignal<Shown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let toast = move || {
        let mut props = props(set, on);
        props.duration = 0.into();
        Toast(props)
    };
    view! { {toast} }.into_any()
}

pub fn live(state: ArcRwSignal<Shown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let live = set.get(|s| s.live);
    let toast = move || {
        let mut props = props(set, on);
        props.duration = set.get(|s| s.duration);
        props.shortcut = set.get(|s| s.shortcut);
        Toast(props)
    };
    view! {
        <Show when=move || live.get()>
            <ToastHost raised=set.get(|s| s.raised)>{toast}</ToastHost>
        </Show>
    }
    .into_any()
}

pub fn save_bar(state: ArcRwSignal<Bar>, on: Callback<BarTold>) -> AnyView {
    let set = Fields::new(state);
    let (discard, status) = (set.get(|s| s.discard), set.get(|s| s.status));
    let label = set.get(|s| (s.text != Text::Short).then(|| s.text.of("Unsaved changes")));
    let bar = move || {
        let mut props = SaveBarProps::builder()
            .dirty(set.get(|s| s.dirty))
            .busy(set.get(|s| s.busy))
            .disabled(set.get(|s| s.disabled))
            .sticky(set.get(|s| s.sticky))
            .label(label)
            .status(move || status.get().of("Could not save: offline"))
            .on_save(move |_| on.run(BarTold::Saved))
            .children(Box::new(|| view! { <Button>"Preview"</Button> }.into_any()))
            .build();
        if discard.get() {
            props.on_discard = Some(Callback::new(move |_| on.run(BarTold::Discarded)));
        }
        SaveBar(props)
    };
    view! { {bar} }.into_any()
}
