//! IconButton (`style/_buttons.scss`).

use crate::props::{get, is, own, state, text};
use crate::testid::ATTR;
use crate::{ElementRef, class};
use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

/// The button's classes: `iconed` always, `trailing` for an icon after the label.
pub fn icon_button(classes: String, trailing: bool) -> String {
    classes!(classes, class::ICONED, trailing.then_some(class::TRAILING))
}

/// A button that leads with (or ends in) an icon, which the app supplies as
/// a child. Other events and attributes reach it as `on:` and `attr:`.
#[component]
pub fn IconButton(
    /// The icon comes after the label (`.trailing`).
    #[prop(into, optional)]
    trailing: Signal<bool>,
    /// A submit button of its form (the default is a plain button).
    #[prop(into, optional)]
    submit: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<MouseEvent>>,
    /// Opens a dialog: whether it is open now (`aria-haspopup`,
    /// `aria-expanded`).
    #[prop(into, optional)]
    dialog: MaybeProp<bool>,
    /// A toggle: whether it is on now (`aria-pressed`).
    #[prop(into, optional)]
    pressed: MaybeProp<bool>,
    /// Discloses what it controls, not a dialog: whether that is open
    /// (`aria-expanded`).
    #[prop(into, optional)]
    expanded: MaybeProp<bool>,
    #[prop(into, optional)] title: MaybeProp<String>,
    /// The accessible name, when the visible text is not the button's full
    /// name (`aria-label`).
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The button, for what opens beside it or a caller that focuses it.
    #[prop(optional)]
    node_ref: ElementRef,
    /// The icon and the label.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let open = Signal::derive(move || own(dialog).or_else(|| own(expanded)));
    view! {
        <button node_ref=node_ref
            class=move || icon_button(own(class).unwrap_or_default(), get(trailing))
            type=move || if get(submit) { "submit" } else { "button" }
            disabled=is(disabled)
            aria-haspopup=move || own(dialog).map(|_| "dialog")
            aria-expanded=state(open.into())
            aria-pressed=state(pressed)
            title=text(title)
            aria-label=text(label)
            on:click=move |e| {
                if let Some(on_click) = on_click {
                    on_click.try_run(e);
                }
            }
            {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
        </button>
    }
}
