//! Spinner (`style/_skeleton.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::props::{own, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon};

/// A spinning glyph in the icon box (`--glyph-size`, `1em`): inline, in the
/// colour of the text around it, and the same box whatever icon set the app
/// provides.
#[component]
pub fn Spinner(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What is happening ("Saving"): the spinner is then a status for a
    /// screen reader, and decoration without it.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span class=move || classes!(class::SPINNER, own(class))
            role=move || own(label).map(|_| "status")
            aria-label=text(label)
            aria-hidden=move || own(label).is_none().then_some("true")
            {..custom_attribute(ATTR, text(testid))}>
            <Icon glyph=Glyph::Spinner />
        </span>
    }
}
