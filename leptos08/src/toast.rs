//! Toast and ToastHost (`style/_toasts.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::l10n::{id, use_phrases};
use crate::local::hold;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::timer::Timer;
use crate::undo_key::{Holds, UndoKey};
use crate::{
    Button, ButtonProps, ButtonSize, ButtonVariant, Glyph, Icon, Tone, class, use_overlays,
};

/// How long a toast shows, in milliseconds, unless told otherwise.
pub const TOAST_MS: u32 = 8000;

/// A host's classes: `toast-host` and `raised`.
pub fn toast_host(raised: bool) -> String {
    classes!(class::TOAST_HOST, raised.then_some(class::RAISED))
}

/// Where toasts stand: fixed over the window's bottom in the overlay
/// layer, in a polite live region that is always there, so a toast
/// arriving is announced, and never put out of reach by a dialog. Fixed, it
/// takes no room in the page: a toast coming or going moves nothing.
#[component]
pub fn ToastHost(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Lifted by `--toast-tray`, the height of a tray or bar the app keeps
    /// at the bottom of the window.
    #[prop(into, optional)]
    raised: Signal<bool>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The toasts, newest last.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    use_overlays().portal(move || {
        view! {
            <div class=move || classes!(toast_host(get(raised)), own(class))
                role="region" aria-live="polite" aria-relevant="additions"
                {..custom_attribute(ATTR, text(testid))}>
                {children.map(|children| children())}
            </div>
        }
    })
}

/// A toast's classes: `toast` and its tone.
pub fn toast(tone: Tone) -> String {
    classes!(class::TOAST, tone.class())
}

/// A short-lived message after an action ("Removed 3 items" and Undo): it
/// dismisses itself after `duration`, its clock held while the pointer or
/// focus is in it. It is one box that the host lays over the window, so its
/// coming and going changes nothing beneath; its text wraps within a
/// maximum width.
#[component]
pub fn Toast(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The accent unless set.
    #[prop(into, default = Tone::Accent.into())]
    tone: Signal<Tone>,
    /// The icon, which the app supplies, before the text.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// The action's label ("Undo"); none for a toast of text alone.
    #[prop(into, optional)]
    action: MaybeProp<String>,
    /// The action was taken. Neither this nor `on_dismiss` is called twice.
    #[prop(into, optional)]
    on_action: Option<Callback<()>>,
    /// The action's icon, which the app supplies, before its label (none by
    /// default).
    #[prop(into, optional)]
    action_icon: Option<ViewFn>,
    /// The action button's `data-testid` (none by default).
    #[prop(into, optional)]
    action_testid: MaybeProp<String>,
    /// The toast went: closed or timed out. Not called after the action.
    #[prop(into, optional)]
    on_dismiss: Option<Callback<()>>,
    /// Milliseconds it shows; 0 keeps it until dismissed. The clock stops
    /// while the pointer is over it or focus is in it, and starts afresh
    /// after. Show each toast under a key of its own in a `<For>`, so a new
    /// one has its own clock.
    #[prop(into, default = TOAST_MS.into())]
    duration: Signal<u32>,
    /// Ctrl or Cmd+Z takes the action while the toast shows, unless typing
    /// in a field, whose own undo is left alone.
    #[prop(into, optional)]
    shortcut: Signal<bool>,
    /// The close button's accessible name, else the catalog's.
    #[prop(into, optional)]
    close_label: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The text.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let holds = RwSignal::new(Holds::default());
    let done = StoredValue::new(false);
    // Only the first of them is told.
    let once = move |told: Option<Callback<()>>| {
        let first = done.try_update_value(|done| !std::mem::replace(done, true));
        if let (Some(true), Some(told)) = (first, told) {
            told.try_run(());
        }
    };
    let act = move || once(on_action);
    let dismiss = move || once(on_dismiss);

    let clock = Memo::new(move |_| {
        let duration = get(duration);
        let held = holds.try_get().unwrap_or_default().held();
        (duration > 0 && !held).then_some(duration)
    });
    Effect::new(move |_| {
        if let Some(ms) = clock.try_get().flatten() {
            hold(Timer::start(ms, dismiss));
        }
    });
    let undoes = Memo::new(move |_| get(shortcut) && own(action).is_some());
    Effect::new(move |_| {
        if undoes.try_get().unwrap_or_default() {
            hold(UndoKey::new(act));
        }
    });

    let hover = move |on: bool| holds.try_update(|holds| holds.hover = on);
    let focus = move |on: bool| holds.try_update(|holds| holds.focus = on);

    let has_action = Memo::new(move |_| own(action).is_some());
    let button = move || {
        let mut button = ButtonProps::builder()
            .variant(ButtonVariant::Quiet)
            .size(ButtonSize::Small)
            .testid(action_testid)
            .on_click(move |_| act())
            .children(Box::new(move || (move || own(action)).into_any()))
            .build();
        button.icon.clone_from(&action_icon);
        view! { <span class=class::TOAST_ACTION>{Button(button)}</span> }
    };
    let close = use_phrases().label(close_label, id!("sockel-toast-dismiss"));

    view! {
        <div class=move || classes!(toast(get(tone)), own(class))
            on:mouseenter=move |_| { hover(true); }
            on:mouseleave=move |_| { hover(false); }
            on:focusin=move |_| { focus(true); }
            on:focusout=move |_| { focus(false); }
            {..custom_attribute(ATTR, text(testid))}>
            {icon.map(|icon| {
                view! { <span class=class::TOAST_ICON aria-hidden="true">{live(icon)}</span> }
            })}
            <div class=class::TOAST_BODY>{children.map(|children| children())}</div>
            {move || has_action.try_get().unwrap_or_default().then(&button)}
            <span class=class::TOAST_CLOSE>
                <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                    icon=|| view! { <Icon glyph=Glyph::Close /> }
                    label=close on_click=move |_| dismiss() />
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_is_a_modifier() {
        assert_eq!(toast(Tone::Neutral), class::TOAST);
        assert_eq!(
            toast(Tone::Danger),
            format!("{} {}", class::TOAST, class::DANGER)
        );
        assert_eq!(
            toast_host(true),
            format!("{} {}", class::TOAST_HOST, class::RAISED)
        );
    }
}
