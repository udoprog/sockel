//! Composer: a message's box at the foot of a conversation, which grows
//! with its text, sends on Enter, takes attachments and keeps a draft per
//! key (`style/_composer.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::KeyboardEvent;
use leptos::html::Textarea;
use leptos::prelude::*;
use web_sys::File;

use crate::compose::{
    Attach, Attached, ComposeKey, ComposerMessage, compose_key, composed, composer_draft, fit,
    set_composer_draft,
};
use crate::l10n::{id, use_phrases};
use crate::local::{Local, after_render};
use crate::props::{get, is, live, own, text};
use crate::testid::ATTR;
use crate::{
    Button, ButtonProps, ButtonSize, ButtonVariant, DropZone, Glyph, Icon, Refusal, class,
};

/// A composer's classes: `composer`, `busy` while sending.
pub fn composer(busy: bool) -> String {
    classes!(class::COMPOSER, busy.then_some(class::BUSY))
}

/// How the parts of a composer stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shape {
    attachments: bool,
    joined: bool,
}

/// A growing textarea (from one line to `--composer-max-height`) with Send
/// at its end: Enter sends, Shift or Alt+Enter is a newline; with
/// `attachments`, files dropped, pasted or picked are listed above it, each
/// removable, and go with the message. Its draft is kept per `draft_key`.
#[component]
pub fn Composer(
    /// Told the message on Send; the composer then empties itself and its
    /// draft, unless `value` is set (then the app clears it). Nothing is sent
    /// while there is neither text nor a file.
    #[prop(into)]
    on_send: Callback<ComposerMessage>,
    /// The key its draft is kept under (a conversation's id), across
    /// unmounting and between keys; none kept while `None`. The files
    /// attached are each key's own too, while it is mounted.
    #[prop(into, optional)]
    draft_key: MaybeProp<String>,
    /// Controlled mode: the text shown, followed on every change. Edits go to
    /// `on_input`, which the app stores; Send does not clear the text, the app
    /// does (by setting `value` to `""`) once the send is confirmed, so a
    /// failed send keeps its words. Drafts per `draft_key` are then the app's.
    /// Unset, the composer keeps its own text.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// The field's accessible name, else the catalog's.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    /// Enter sends (and Shift or Alt+Enter is a newline); on by default.
    /// Off, Enter is a newline and Ctrl or Cmd+Enter sends.
    #[prop(into, default = true.into())]
    enter_sends: Signal<bool>,
    /// Takes files: an attach button, and files dropped on or pasted into
    /// the composer, as a [`DropZone`] takes them.
    #[prop(into, optional)]
    attachments: Signal<bool>,
    /// The files taken, as for a file input's `accept`.
    #[prop(into, optional)]
    accept: Signal<String>,
    /// The largest file taken, in bytes.
    #[prop(into, optional)]
    max_size: MaybeProp<u64>,
    /// A file was refused, and why.
    #[prop(into, optional)]
    on_refused: Option<Callback<Refusal>>,
    /// Told the text on each edit (a slash command's menu).
    #[prop(into, optional)]
    on_input: Option<Callback<String>>,
    /// Told each key press in the field before the composer acts on it; one
    /// whose default the app prevents is left to it (Up in an empty box).
    #[prop(into, optional)]
    on_keydown: Option<Callback<KeyboardEvent>>,
    /// The Send button's icon; with one, Send is that icon alone below the
    /// phone breakpoint (at every width with `send_icon_only`).
    #[prop(into, optional)]
    send_icon: MaybeProp<ViewFn>,
    /// With `send_icon`, Send is the icon alone at every width: the label is
    /// its accessible name, and its tip unless `send_tip` is set.
    #[prop(into, optional)]
    send_icon_only: Signal<bool>,
    /// Send sits flush against the field, sharing its border, with `actions`
    /// before the pair.
    #[prop(into, optional)]
    send_attached: Signal<bool>,
    #[prop(into, optional)] send_label: MaybeProp<String>,
    /// A tooltip on Send (`data-tip`, shown by `DataTips`), for a hint too
    /// long for the label.
    #[prop(into, optional)]
    send_tip: MaybeProp<String>,
    /// Shows the chord that sends (Enter, or Ctrl or Cmd+Enter without
    /// `enter_sends`) as keycaps under Send (`.sockel-composer-hint`), so a
    /// placeholder need not say it. Needs the `shortcuts` feature.
    #[prop(into, optional)]
    send_hint: Signal<bool>,
    /// The hint's words after the keys, else the catalog's ("to send").
    #[prop(into, optional)]
    send_hint_label: MaybeProp<String>,
    #[prop(into, optional)] attach_label: MaybeProp<String>,
    /// Controls before Send (a Comment or Note choice).
    #[prop(into, optional)]
    actions: Option<ViewFn>,
    /// Sending: Send is busy and takes nothing more.
    #[prop(into, optional)]
    busy: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The test id of the textarea, as `testid` is of the wrapper.
    #[prop(into, optional)]
    field_testid: MaybeProp<String>,
    /// The test id of the Send button.
    #[prop(into, optional)]
    send_testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let area = NodeRef::<Textarea>::new();
    let kept = move || own(draft_key).as_deref().and_then(composer_draft);
    let own_text = RwSignal::new(untrack(kept).unwrap_or_default());
    let controlled = Memo::new(move |_| own(value).is_some());
    let is_controlled = move || controlled.try_get_untracked().unwrap_or_default();
    let words = move || own(value).unwrap_or_else(|| own_text.try_get().unwrap_or_default());

    let attached = Local::new(Attached::default);
    let names = RwSignal::new(Vec::<(Option<String>, Vec<String>)>::new());
    let change = move |action: Attach| {
        let key = match &action {
            Attach::Add(key, _) | Attach::Remove(key, _) | Attach::Clear(key) => key.clone(),
        };
        let mut all = attached.take().unwrap_or_default();
        all.change(action);
        let files = all.of(&key).iter().map(File::name).collect();
        attached.put(Some(all));
        names.try_update(|names| {
            names.retain(|(k, _)| *k != key);
            names.push((key, files));
        });
    };
    let listed = Memo::new(move |_| {
        let key = own(draft_key);
        let names = names.try_get().unwrap_or_default();
        let own = names.into_iter().find(|(k, _)| *k == key);
        own.map(|(_, files)| files).unwrap_or_default()
    });
    let listed = move || listed.try_get().unwrap_or_default();

    let refit = move || {
        after_render(move || {
            if let Some(area) = area.try_get_untracked().flatten() {
                fit(&area);
            }
        });
    };
    // Another key: its own draft.
    Effect::new(move |before: Option<(Option<String>, bool)>| {
        let now = (own(draft_key), controlled.try_get().unwrap_or_default());
        if before.is_some_and(|before| before != now) && !now.1 {
            let draft = now.0.as_deref().and_then(composer_draft);
            own_text.try_set(draft.unwrap_or_default());
        }
        now
    });
    let shape = Memo::new(move |_| Shape {
        attachments: get(attachments),
        joined: get(send_attached),
    });
    // Another shape has a new field, of the height of one line.
    Effect::new(move |_| {
        shape.try_get();
        words();
        refit();
    });

    let send = move || {
        let (key, text) = untrack(|| (own(draft_key), words()));
        let files = attached.get().unwrap_or_default().of(&key).to_vec();
        let message = ComposerMessage {
            text: composed(&text),
            files,
        };
        let blocked = untrack(|| get(busy) || get(disabled));
        if blocked || (message.text.is_empty() && message.files.is_empty()) {
            return;
        }
        if !is_controlled() {
            if let Some(key) = &key {
                set_composer_draft(key, "");
            }
            own_text.try_set(String::new());
        }
        change(Attach::Clear(key));
        on_send.try_run(message);
    };
    let input = move |e| {
        let value = event_target_value(&e);
        if let Some(area) = area.try_get_untracked().flatten() {
            fit(&area);
        }
        if !is_controlled() {
            if let Some(key) = untrack(|| own(draft_key)) {
                set_composer_draft(&key, &value);
            }
            own_text.try_set(value.clone());
        }
        if let Some(on_input) = on_input {
            on_input.try_run(value);
        }
    };
    let keydown = move |e: KeyboardEvent| {
        if let Some(on_keydown) = on_keydown {
            on_keydown.try_run(e.clone());
        }
        if e.default_prevented() {
            return;
        }
        let action = compose_key(
            &e.key(),
            enter_sends.try_get_untracked().unwrap_or(true),
            e.shift_key(),
            e.alt_key(),
            e.ctrl_key() || e.meta_key(),
            e.is_composing(),
        );
        if action == ComposeKey::Send {
            e.prevent_default();
            send();
        }
    };

    let label = phrases.label(label, id!("sockel-composer-label"));
    let field = move |joined: bool| {
        view! {
            <textarea node_ref=area
                class=classes!(
                    class::TEXTAREA,
                    class::COMPOSER_FIELD,
                    joined.then_some(class::GROUP_FIRST)
                )
                rows="1" prop:value=words aria-label=move || get(label) placeholder=text(placeholder)
                disabled=is(disabled) on:input=input on:keydown={keydown}
                {..custom_attribute(ATTR, text(field_testid))}>
                {untrack(words)}
            </textarea>
        }
    };
    let remove_label = phrases.label(MaybeProp::default(), id!("sockel-composer-remove"));
    let file = move |(at, name): (usize, String)| {
        let remove = move |_| change(Attach::Remove(untrack(|| own(draft_key)), at));
        view! {
            <li class=class::COMPOSER_FILE>
                <span class=class::COMPOSER_FILE_NAME>{name}</span>
                <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                    icon=|| view! { <Icon glyph=Glyph::Close /> }
                    label=remove_label on_click=remove />
            </li>
        }
    };
    let list = move || {
        let files = listed();
        (!files.is_empty()).then(|| {
            let files = files.into_iter().enumerate().map(file).collect_view();
            view! { <ul class=class::COMPOSER_FILES>{files}</ul> }
        })
    };

    let send_label = phrases.label(send_label, id!("sockel-composer-send-label"));
    let nothing = move || composed(&words()).is_empty() && listed().is_empty();
    let faces = Memo::new(move |_| {
        let icon = own(send_icon).is_some();
        (icon, icon && get(send_icon_only))
    });
    let send_button = move |joined: bool| {
        move || {
            let (icon, icon_only) = faces.try_get().unwrap_or_default();
            let tip = MaybeProp::derive(move || {
                own(send_tip).or_else(|| icon_only.then(|| get(send_label)))
            });
            let mut button = ButtonProps::builder()
                .variant(ButtonVariant::Primary)
                .fold(icon && !icon_only)
                .label(send_label)
                .busy(busy)
                .disabled(Signal::derive(move || get(disabled) || nothing()))
                .on_click(move |_| send())
                .tip(tip)
                .testid(send_testid)
                .class(classes!(
                    class::COMPOSER_SEND,
                    joined.then_some(class::GROUP_LAST)
                ))
                .build();
            button.icon = icon.then(|| ViewFn::from(move || own(send_icon).map(|icon| icon.run())));
            button.children = (!icon_only)
                .then(|| Box::new(move || (move || get(send_label)).into_any()) as Children);
            Button(button)
        }
    };
    let bar = {
        let actions = actions.clone();
        move |joined: bool| {
            let actions = actions.clone().map(live);
            if joined {
                let actions = actions.map(|actions| {
                    view! { <div class=class::COMPOSER_ACTIONS>{actions}</div> }
                });
                view! {
                    <div class=class::COMPOSER_BAR>
                        {actions}
                        <div class=class::COMPOSER_JOINED>{field(true)}{send_button(true)}</div>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div class=class::COMPOSER_BAR>
                        {field(false)}
                        <div class=class::COMPOSER_ACTIONS>{actions}{send_button(false)}</div>
                    </div>
                }
                .into_any()
            }
        }
    };
    #[cfg(not(feature = "shortcuts"))]
    let _ = (send_hint, send_hint_label);
    #[cfg(feature = "shortcuts")]
    let bar = {
        let words = phrases.label(send_hint_label, id!("sockel-composer-send-hint"));
        let hint = move || {
            get(send_hint).then(|| {
                let keys = move || crate::send_chord(get(enter_sends)).to_owned();
                view! {
                    <p class=class::COMPOSER_HINT>
                        <crate::Kbd keys=Signal::derive(keys) />
                        {move || format!(" {}", get(words))}
                    </p>
                }
            })
        };
        move |joined: bool| view! { {bar(joined)} {hint} }
    };

    let attach = phrases.label(attach_label, id!("sockel-composer-attach"));
    let body = move || {
        let Shape {
            attachments,
            joined,
        } = shape.try_get().unwrap_or_default();
        let bar = bar(joined);
        if !attachments {
            return bar.into_any();
        }
        let on_files = move |files| change(Attach::Add(untrack(|| own(draft_key)), files));
        let refused = move |why| {
            if let Some(on_refused) = on_refused {
                on_refused.try_run(why);
            }
        };
        view! {
            <DropZone accept max_size multiple=true paste=true paste_in_fields=true
                disabled=Signal::derive(move || get(disabled) || get(busy)) pick=attach
                on_files on_refused=refused>
                {list}
                {bar}
            </DropZone>
        }
        .into_any()
    };

    view! {
        <div class=move || classes!(composer(get(busy)), own(class))
            {..custom_attribute(ATTR, text(testid))}>
            {body}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_busy_composer_is_marked() {
        assert_eq!(composer(false), class::COMPOSER);
        assert_eq!(composer(true), [class::COMPOSER, class::BUSY].join(" "));
    }
}
