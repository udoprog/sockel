//! StatusLabel (`style/_badges.scss`): a status whose width is the widest of
//! its states.

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::badge::PillFace;
use crate::class;
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon, Tone};

/// A [`StatusLabel`]'s classes: `status-label`, its tone and, as a pill,
/// the pill's without its dot.
pub fn status_label(tone: Tone, as_pill: bool) -> String {
    if as_pill {
        classes!(
            class::STATUS_LABEL,
            PillFace::default().tone(tone).plain(true).classes()
        )
    } else {
        classes!(class::STATUS_LABEL, tone.class())
    }
}

/// A status (`role="status"`) that does not resize when it changes: every
/// state's text shares one grid cell, the others hidden.
#[component]
pub fn StatusLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The text of every state the label can be in. All of them are laid
    /// out, so the label is as wide as the widest, and only the current one
    /// is seen.
    #[prop(into)]
    states: Signal<Vec<String>>,
    /// The index in `states` shown; none shows nothing, in the same box.
    #[prop(into, optional)]
    current: MaybeProp<usize>,
    #[prop(into, optional)] tone: Signal<Tone>,
    /// Reserves a slot for a spinner before the text.
    #[prop(into, optional)]
    spinner: Signal<bool>,
    /// Spins in the slot; the slot is there either way.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// Drawn as a [`Pill`](crate::Pill) without a dot.
    #[prop(into, optional)]
    pill: Signal<bool>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let text_of = move |(i, state): (usize, String)| {
        let hidden = move || own(current) != Some(i);
        view! {
            <span class=move || classes!(class::STATUS_TEXT, hidden().then_some(class::HIDDEN))
                aria-hidden=move || hidden().then_some("true")>
                {state}
            </span>
        }
    };
    let slot = move || {
        get(spinner).then(|| {
            view! {
                <span class=class::STATUS_SPINNER aria-hidden="true">
                    {move || get(busy).then(|| view! { <Icon glyph=Glyph::Spinner /> })}
                </span>
            }
        })
    };
    view! {
        <span class=move || classes!(status_label(get(tone), get(pill)), own(class)) role="status"
            {..custom_attribute(ATTR, text(testid))}>
            {slot}
            <span class=class::STATUS_LABELS>
                {move || get(states).into_iter().enumerate().map(text_of).collect_view()}
            </span>
        </span>
    }
}
