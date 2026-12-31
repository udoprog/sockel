//! SaveBar and the unload guard (`style/_save-bar.scss`).

use crate::l10n::id;
use crate::l10n::use_translator;
use crate::testid::with_testid;
use web_sys::Element;
use yew::prelude::*;

use crate::l10n::label;
use crate::unsaved::{FocusClearance, clear_focus};
use crate::{Button, ButtonVariant, UnloadGuard, class};

/// Holds an [`UnloadGuard`] while `active` and no longer.
#[hook]
pub fn use_unload_guard(active: bool) {
    use_effect_with(active, |&active| {
        let guard = active.then(UnloadGuard::new);
        move || drop(guard)
    });
}

#[derive(Properties, PartialEq)]
pub struct SaveBarProps {
    /// There is something to save; clean, the bar is hidden and keeps its room.
    pub dirty: bool,
    /// Saving: the save button is busy and ignores clicks.
    #[prop_or_default]
    pub busy: bool,
    /// Saving cannot be done now, besides there being nothing to save.
    #[prop_or_default]
    pub disabled: bool,
    /// The note, else the catalog's ("Unsaved changes").
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub save_label: Option<AttrValue>,
    #[prop_or_default]
    pub discard_label: Option<AttrValue>,
    /// How the last save went (an error, say), before the actions.
    #[prop_or_default]
    pub status: Html,
    #[prop_or_default]
    pub on_save: Callback<MouseEvent>,
    /// Shows a discard button, which calls this.
    #[prop_or_default]
    pub on_discard: Option<Callback<MouseEvent>>,
    /// The save button submits the form the bar stands in.
    #[prop_or_default]
    pub submit: bool,
    /// Holds an [`UnloadGuard`] while dirty; set it to false to guard
    /// elsewhere.
    #[prop_or(true)]
    pub guard: bool,
    /// Stays at the bottom of its scroll container, raised over the form,
    /// and while dirty scrolls the focused field out from under itself.
    #[prop_or_default]
    pub sticky: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// Further actions, before discard and save.
    #[prop_or_default]
    pub children: Html,
}

impl Default for SaveBarProps {
    fn default() -> Self {
        Self {
            dirty: Default::default(),
            busy: Default::default(),
            disabled: Default::default(),
            label: Default::default(),
            save_label: Default::default(),
            discard_label: Default::default(),
            status: Default::default(),
            on_save: Default::default(),
            on_discard: Default::default(),
            submit: Default::default(),
            guard: ::yew::html::IntoPropValue::into_prop_value(true),
            sticky: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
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

impl SaveBarProps {
    fn options(&self) -> SaveBarBox {
        SaveBarBox::default().dirty(self.dirty).sticky(self.sticky)
    }
}

impl SaveBarBox {
    pub fn classes(&self) -> Classes {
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
#[function_component]
pub fn SaveBar(props: &SaveBarProps) -> Html {
    use_unload_guard(props.guard && props.dirty);
    let phrases = use_translator();
    let bar = use_node_ref();
    use_effect_with(
        (props.sticky && props.dirty, bar.clone()),
        |(watch, bar)| {
            let clearance = watch.then(|| {
                if let Some(element) = bar.cast::<Element>() {
                    clear_focus(&element);
                }
                let bar = bar.clone();
                FocusClearance::new(move || bar.cast())
            });
            move || drop(clearance)
        },
    );

    with_testid(
        html! {
            <div ref={bar} class={classes!(props.options().classes(), props.class.clone())}>
                <span class={class::SAVE_BAR_NOTE} role="status">{ label(&phrases, &props.label, id!("sockel-save-bar-unsaved")) }</span>
                <span class={class::SAVE_BAR_STATUS} role="status">{ props.status.clone() }</span>
                <span class={class::SAVE_BAR_ACTIONS}>
                    { props.children.clone() }
                    if let Some(on_discard) = &props.on_discard {
                        <Button variant={ButtonVariant::Ghost} disabled={props.busy}
                            onclick={on_discard.clone()}>
                            { label(&phrases, &props.discard_label, id!("sockel-save-bar-discard")) }
                        </Button>
                    }
                    <Button variant={ButtonVariant::Primary} submit={props.submit}
                        busy={props.busy} disabled={props.disabled}
                        onclick={props.on_save.clone()}>
                        { label(&phrases, &props.save_label, id!("sockel-save-bar-save")) }
                    </Button>
                </span>
            </div>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn save_bar_modifiers() {
        assert_eq!(
            names(SaveBarBox::default().dirty(true).classes()),
            [class::SAVE_BAR]
        );
        assert_eq!(
            names(SaveBarBox::default().sticky(true).classes()),
            [class::SAVE_BAR, class::IDLE, class::STICKY]
        );
    }
}
