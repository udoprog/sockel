//! SaveBar and the unload guard (`style/_save-bar.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::html::Div;
use leptos::prelude::*;

use crate::l10n::{id, use_phrases};
use crate::local::hold;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::unsaved::{FocusClearance, clear_focus};
use crate::{Button, ButtonVariant, ElementRef, UnloadGuard, class};

/// Holds an [`UnloadGuard`] while `active` and no longer.
pub fn use_unload_guard(active: impl Into<Signal<bool>>) {
    let active = active.into();
    let active = Memo::new(move |_| get(active));
    Effect::new(move |_| {
        if active.try_get().unwrap_or_default() {
            hold(UnloadGuard::new());
        }
    });
}

class_options! {
    /// A [`SaveBar`]'s classes, for markup that is not one: `idle` while not
    /// `dirty`, and `sticky`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SaveBarBox {
        pub dirty: bool,
        pub sticky: bool,
    }
}

impl SaveBarBox {
    pub fn classes(&self) -> String {
        classes!(
            class::SAVE_BAR,
            (!self.dirty).then_some(class::IDLE),
            self.sticky.then_some(class::STICKY)
        )
    }
}

/// The bar of a form's unsaved changes: a note, how the last save went, and
/// discard and save. It is always in the page's flow at one height and only
/// hidden while clean, so a form never moves when its first edit lights it;
/// put it at the form's end (sticky, at the bottom of its scroll container).
#[component]
pub fn SaveBar(
    /// There is something to save; clean, the bar is hidden and keeps its room.
    #[prop(into)]
    dirty: Signal<bool>,
    /// Saving: the save button is busy and ignores clicks.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// Saving cannot be done now, besides there being nothing to save.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// The note, else the catalog's ("Unsaved changes").
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] save_label: MaybeProp<String>,
    #[prop(into, optional)] discard_label: MaybeProp<String>,
    /// How the last save went (an error, say), before the actions.
    #[prop(into, optional)]
    status: Option<ViewFn>,
    #[prop(into, optional)] on_save: Option<Callback<MouseEvent>>,
    /// Shows a discard button, which calls this.
    #[prop(into, optional)]
    on_discard: Option<Callback<MouseEvent>>,
    /// The save button submits the form the bar stands in.
    #[prop(into, optional)]
    submit: Signal<bool>,
    /// Holds an [`UnloadGuard`] while dirty; set it to false to guard
    /// elsewhere.
    #[prop(into, default = true.into())]
    guard: Signal<bool>,
    /// Stays at the bottom of its scroll container, raised over the form,
    /// and while dirty scrolls the focused field out from under itself.
    #[prop(into, optional)]
    sticky: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// Further actions, before discard and save.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    use_unload_guard(Signal::derive(move || get(guard) && get(dirty)));
    let phrases = use_phrases();
    let bar = NodeRef::<Div>::new();
    let element = ElementRef::from(bar);
    let watch = Memo::new(move |_| get(sticky) && get(dirty));
    Effect::new(move |_| {
        if watch.try_get().unwrap_or_default() {
            if let Some(bar) = element.get() {
                clear_focus(&bar);
            }
            hold(FocusClearance::new(move || element.get_untracked()));
        }
    });

    let note = phrases.label(label, id!("sockel-save-bar-unsaved"));
    let save = phrases.label(save_label, id!("sockel-save-bar-save"));
    let discard = phrases.label(discard_label, id!("sockel-save-bar-discard"));
    let discard = on_discard.map(|on_discard| {
        view! {
            <Button variant=ButtonVariant::Ghost disabled=busy on_click=on_discard>
                {move || get(discard)}
            </Button>
        }
    });
    let on_click = move |e: MouseEvent| {
        if let Some(on_save) = on_save {
            on_save.try_run(e);
        }
    };

    view! {
        <div node_ref=bar
            class=move || {
                let options = SaveBarBox::default().dirty(get(dirty)).sticky(get(sticky));
                classes!(options.classes(), own(class))
            }
            {..custom_attribute(ATTR, text(testid))}>
            <span class=class::SAVE_BAR_NOTE role="status">{move || get(note)}</span>
            <span class=class::SAVE_BAR_STATUS role="status">{status.map(live)}</span>
            <span class=class::SAVE_BAR_ACTIONS>
                {children.map(|children| children())}
                {discard}
                <Button variant=ButtonVariant::Primary submit busy disabled on_click>
                    {move || get(save)}
                </Button>
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_bar_modifiers() {
        assert_eq!(SaveBarBox::default().dirty(true).classes(), class::SAVE_BAR);
        assert_eq!(
            SaveBarBox::default().sticky(true).classes(),
            [class::SAVE_BAR, class::IDLE, class::STICKY].join(" ")
        );
    }
}
