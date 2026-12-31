//! Notice (`style/_notices.scss`).

use crate::l10n::{id, use_phrases};
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon, Tone, class};
use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

/// A notice's classes: `notice` and its tone.
pub fn notice(tone: Tone) -> String {
    classes!(class::NOTICE, tone.class())
}

/// An inline message: an optional icon, the text, an optional action and
/// close button. One line high at least, so closing the button's room is
/// not a change of height; closing the notice itself collapses its space.
/// A warning or an error (or any with `alert`) is announced as an alert, the
/// others as a status.
#[component]
pub fn Notice(
    /// The accent unless set.
    #[prop(into, default = Tone::Accent.into())]
    tone: Signal<Tone>,
    /// The icon, which the app supplies, before the text.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Shows a close button, which calls this. The notice does not remove
    /// itself: the app stops rendering it.
    #[prop(into, optional)]
    on_dismiss: Option<Callback<MouseEvent>>,
    /// The close button's accessible name, else the catalog's.
    #[prop(into, optional)]
    close_label: MaybeProp<String>,
    /// An action (a link or a button) after the text.
    #[prop(into, optional)]
    action: Option<ViewFn>,
    /// The element's id, for `aria-describedby` and the like.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// Announce it as an alert whatever its tone (a failure drawn in the
    /// accent); a warning or an error always is.
    #[prop(into, optional)]
    alert: Signal<bool>,
    /// Announce it as a status though its tone is a warning or an error (a
    /// caution that does not stop anything). Over `alert`.
    #[prop(into, optional)]
    status: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The text.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let role = move || match get(tone) {
        _ if get(status) => "status",
        Tone::Warning | Tone::Danger => "alert",
        _ if get(alert) => "alert",
        _ => "status",
    };
    let close = use_phrases().label(close_label, id!("sockel-notice-dismiss"));
    let dismiss = on_dismiss.map(|on_dismiss| {
        view! {
            <span class=class::NOTICE_CLOSE>
                <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                    icon=|| view! { <Icon glyph=Glyph::Close /> }
                    label=close tip=close on_click=on_dismiss />
            </span>
        }
    });
    view! {
        <div class=move || classes!(notice(get(tone)), own(class)) role=role id=text(id) {..custom_attribute(ATTR, text(testid))}>
            {icon.map(|icon| view! { <span class=class::NOTICE_ICON>{live(icon)}</span> })}
            <div class=class::NOTICE_BODY>{children.map(|children| children())}</div>
            {action.map(|action| view! { <span class=class::NOTICE_ACTION>{live(action)}</span> })}
            {dismiss}
        </div>
    }
}
