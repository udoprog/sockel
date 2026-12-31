//! ErrorBox (`style/_notices.scss`).

use crate::l10n::{id, use_phrases};
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon, class};
use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

/// The classes of an error box: `error-box`, and `flanked` when an icon or
/// a dismiss button stands beside its text.
pub fn error_box(flanked: bool) -> String {
    classes!(class::ERROR_BOX, flanked.then_some(class::FLANKED))
}

/// An error with what went wrong, its cause and a way to retry, and
/// optionally an icon before it and a dismiss button after it. It is an
/// alert; a retry in progress keeps the button's box.
#[component]
pub fn ErrorBox(
    #[prop(into, optional)] title: MaybeProp<String>,
    /// The technical cause (an error's text), under the message, cut to
    /// three lines.
    #[prop(into, optional)]
    cause: MaybeProp<String>,
    /// Causes, one line each under the message and never cut, most
    /// specific last; for a chain of errors.
    #[prop(into, optional)]
    causes: Signal<Vec<String>>,
    /// Shows a retry button, which calls this.
    #[prop(into, optional_no_strip)]
    on_retry: Option<Callback<MouseEvent>>,
    /// The retry button's label, else the catalog's.
    #[prop(into, optional)]
    retry_label: MaybeProp<String>,
    /// The retry is running: its button is busy and ignores clicks.
    #[prop(into, optional)]
    retrying: Signal<bool>,
    /// Before the text, in the error's colour.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Shows a dismiss button at the end, which calls this. The box does not
    /// remove itself.
    #[prop(into, optional)]
    on_dismiss: Option<Callback<MouseEvent>>,
    /// The dismiss button's accessible name and tooltip, else the catalog's.
    #[prop(into, optional)]
    dismiss_label: MaybeProp<String>,
    /// The box's `id`, for `aria-describedby` and the like.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The message; a block such as a CodeSnippet may follow its text.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let phrases = use_phrases();
    let flanked = icon.is_some() || on_dismiss.is_some();
    let retry = on_retry.map(|on_retry| {
        let name = phrases.label(retry_label, id!("sockel-error-box-retry"));
        view! {
            <div class=class::ERROR_BOX_ACTIONS>
                <Button size=ButtonSize::Small busy=retrying on_click=on_retry>
                    {move || get(name)}
                </Button>
            </div>
        }
    });
    let causes = move || {
        Some(get(causes))
            .filter(|causes| !causes.is_empty())
            .map(|causes| {
                let causes = causes.into_iter().map(|cause| view! { <li>{cause}</li> });
                view! { <ul class=class::ERROR_BOX_CAUSES>{causes.collect_view()}</ul> }
            })
    };
    let content = view! {
        {move || own(title).map(|title| view! { <p class=class::ERROR_BOX_TITLE>{title}</p> })}
        <div class=class::ERROR_BOX_MESSAGE>{children.map(|children| children())}</div>
        {move || own(cause).map(|cause| {
            view! { <p class=class::ERROR_BOX_CAUSE title=cause.clone()>{cause.clone()}</p> }
        })}
        {causes}
        {retry}
    };
    let content = if flanked {
        let name = phrases.label(dismiss_label, id!("sockel-error-box-dismiss"));
        view! {
            {icon.map(|icon| {
                view! { <span class=class::ERROR_BOX_ICON aria-hidden="true">{live(icon)}</span> }
            })}
            <div class=class::ERROR_BOX_BODY>{content}</div>
            {on_dismiss.map(|on_dismiss| view! {
                <span class=class::ERROR_BOX_CLOSE>
                    <Button variant=ButtonVariant::Quiet
                        icon=|| view! { <Icon glyph=Glyph::Close /> }
                        label=name title=name on_click=on_dismiss />
                </span>
            })}
        }
        .into_any()
    } else {
        content.into_any()
    };
    view! {
        <div class=move || classes!(error_box(flanked), own(class)) role="alert" id=text(id) {..custom_attribute(ATTR, text(testid))}>
            {content}
        </div>
    }
}
