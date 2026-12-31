//! Composer: a message's box at the foot of a conversation, which grows
//! with its text, sends on Enter, takes attachments and keeps a draft per
//! key (`style/_composer.scss`).

use crate::testid::with_testid;
use std::rc::Rc;

use crate::l10n::id;
use crate::l10n::use_translator;
use wasm_bindgen::JsCast;
use web_sys::{File, HtmlTextAreaElement};
use yew::prelude::*;

use crate::compose::{
    Attach, Attached, ComposeKey, ComposerMessage, compose_key, composed, composer_draft, fit,
    send_chord, set_composer_draft,
};
use crate::l10n::label;
use crate::{
    Button, ButtonSize, ButtonVariant, DropZone, Glyph, Icon, Refusal, button::is_empty, class,
};

/// A composer's classes: `composer`, `busy` while sending.
pub fn composer(busy: bool) -> Classes {
    classes!(class::COMPOSER, busy.then_some(class::BUSY))
}

#[derive(Properties, PartialEq)]
pub struct ComposerProps {
    /// Told the message on Send; the composer then empties itself and its
    /// draft, unless `value` is set (then the app clears it). Nothing is sent
    /// while there is neither text nor a file.
    pub on_send: Callback<ComposerMessage>,
    /// The key its draft is kept under (a conversation's id), across
    /// unmounting and between keys; none kept while `None`. The files
    /// attached are each key's own too, while it is mounted.
    #[prop_or_default]
    pub draft_key: Option<AttrValue>,
    /// Controlled mode: the text shown, followed on every change. Edits go to
    /// `on_input`, which the app stores; Send does not clear the text, the app
    /// does (by setting `value` to `""`) once the send is confirmed, so a
    /// failed send keeps its words. Drafts per `draft_key` are then the app's.
    /// Unset, the composer keeps its own text.
    #[prop_or_default]
    pub value: Option<AttrValue>,
    /// The field's accessible name, else the catalog's.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    /// Enter sends (and Shift or Alt+Enter is a newline); on by default.
    /// Off, Enter is a newline and Ctrl or Cmd+Enter sends.
    #[prop_or(true)]
    pub enter_sends: bool,
    /// Takes files: an attach button, and files dropped on or pasted into
    /// the composer, as a [`DropZone`] takes them.
    #[prop_or_default]
    pub attachments: bool,
    /// The files taken, as for a file input's `accept`.
    #[prop_or_default]
    pub accept: AttrValue,
    /// The largest file taken, in bytes.
    #[prop_or_default]
    pub max_size: Option<u64>,
    /// A file was refused, and why.
    #[prop_or_default]
    pub on_refused: Callback<Refusal>,
    /// Told the text on each edit (a slash command's menu).
    #[prop_or_default]
    pub on_input: Callback<String>,
    /// Told each key press in the field before the composer acts on it; one
    /// whose default the app prevents is left to it (Up in an empty box).
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    /// The Send button's icon; with one, Send is that icon alone below the
    /// phone breakpoint (at every width with `send_icon_only`).
    #[prop_or_default]
    pub send_icon: Option<Html>,
    /// With `send_icon`, Send is the icon alone at every width: the label is
    /// its accessible name, and its tip unless `send_tip` is set.
    #[prop_or_default]
    pub send_icon_only: bool,
    /// Send sits flush against the field, sharing its border, with `actions`
    /// before the pair.
    #[prop_or_default]
    pub send_attached: bool,
    #[prop_or_default]
    pub send_label: Option<AttrValue>,
    /// A tooltip on Send (`data-tip`, shown by [`DataTips`](crate::DataTips)),
    /// for a hint too long for the label.
    #[prop_or_default]
    pub send_tip: Option<AttrValue>,
    /// Shows the chord that sends (Enter, or Ctrl or Cmd+Enter without
    /// `enter_sends`) as keycaps under Send (`.sockel-composer-hint`), so a
    /// placeholder need not say it.
    #[cfg(feature = "shortcuts")]
    #[prop_or_default]
    pub send_hint: bool,
    /// The hint's words after the keys, else the catalog's ("to send").
    #[cfg(feature = "shortcuts")]
    #[prop_or_default]
    pub send_hint_label: Option<AttrValue>,
    #[prop_or_default]
    pub attach_label: Option<AttrValue>,
    /// Controls before Send (a Comment or Note choice).
    #[prop_or_default]
    pub actions: Html,
    /// Sending: Send is busy and takes nothing more.
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The test id of the textarea, as `testid` is of the wrapper.
    #[prop_or_default]
    pub field_testid: Option<AttrValue>,
    /// The test id of the Send button.
    #[prop_or_default]
    pub send_testid: Option<AttrValue>,
}

impl Default for ComposerProps {
    fn default() -> Self {
        Self {
            on_send: Default::default(),
            draft_key: Default::default(),
            value: Default::default(),
            label: Default::default(),
            placeholder: Default::default(),
            enter_sends: ::yew::html::IntoPropValue::into_prop_value(true),
            attachments: Default::default(),
            accept: Default::default(),
            max_size: Default::default(),
            on_refused: Default::default(),
            on_input: Default::default(),
            onkeydown: Default::default(),
            send_icon: Default::default(),
            send_icon_only: Default::default(),
            send_attached: Default::default(),
            send_label: Default::default(),
            send_tip: Default::default(),
            #[cfg(feature = "shortcuts")]
            send_hint: Default::default(),
            #[cfg(feature = "shortcuts")]
            send_hint_label: Default::default(),
            attach_label: Default::default(),
            actions: Default::default(),
            busy: Default::default(),
            disabled: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            field_testid: Default::default(),
            send_testid: Default::default(),
        }
    }
}

impl Reducible for Attached {
    type Action = Attach;

    fn reduce(self: Rc<Self>, action: Attach) -> Rc<Self> {
        let mut next = (*self).clone();
        next.change(action);
        Rc::new(next)
    }
}

/// A growing textarea (from one line to `--composer-max-height`) with Send
/// at its end: Enter sends, Shift or Alt+Enter is a newline; with
/// `attachments`, files dropped, pasted or picked are listed above it, each
/// removable, and go with the message. Its draft is kept per `draft_key`.
#[function_component]
pub fn Composer(props: &ComposerProps) -> Html {
    let phrases = use_translator();
    let key = props.draft_key.clone();
    let own = use_state(|| key.as_deref().and_then(composer_draft).unwrap_or_default());
    let controlled = props.value.is_some();
    let text = props
        .value
        .as_ref()
        .map_or_else(|| (*own).clone(), |v| v.to_string());
    let attached = use_reducer(Attached::default);
    let files = attached.of(&key).to_vec();
    let area = use_node_ref();

    // Another key: its own draft.
    {
        let (own, area) = (own.clone(), area.clone());
        use_effect_with((key.clone(), controlled), move |(key, controlled)| {
            let draft = key.as_deref().and_then(composer_draft).unwrap_or_default();
            if !controlled && *own != draft {
                own.set(draft);
            }
            if let Some(area) = area.cast::<HtmlTextAreaElement>() {
                fit(&area);
            }
        });
    }
    {
        let area = area.clone();
        use_effect_with(text.clone(), move |_| {
            if let Some(area) = area.cast::<HtmlTextAreaElement>() {
                fit(&area);
            }
        });
    }

    let send = {
        let (own, files, key) = (own.clone(), files.clone(), key.clone());
        let attached = attached.dispatcher();
        let text = text.clone();
        let (on_send, blocked) = (props.on_send.clone(), props.busy || props.disabled);
        Callback::from(move |()| {
            let message = ComposerMessage {
                text: composed(&text),
                files: files.clone(),
            };
            if blocked || (message.text.is_empty() && message.files.is_empty()) {
                return;
            }
            if !controlled {
                if let Some(key) = &key {
                    set_composer_draft(key, "");
                }
                own.set(String::new());
            }
            attached.dispatch(Attach::Clear(key.clone()));
            on_send.emit(message);
        })
    };
    let oninput = {
        let (own, key, on_input) = (own.clone(), key.clone(), props.on_input.clone());
        Callback::from(move |e: InputEvent| {
            let Some(area) = e
                .target()
                .and_then(|t| t.dyn_into::<HtmlTextAreaElement>().ok())
            else {
                return;
            };
            let value = area.value();
            fit(&area);
            if !controlled {
                if let Some(key) = &key {
                    set_composer_draft(key, &value);
                }
                own.set(value.clone());
            }
            on_input.emit(value);
        })
    };
    let onkeydown = {
        let (send, onkeydown, enter_sends) =
            (send.clone(), props.onkeydown.clone(), props.enter_sends);
        Callback::from(move |e: KeyboardEvent| {
            onkeydown.emit(e.clone());
            if e.default_prevented() {
                return;
            }
            let action = compose_key(
                &e.key(),
                enter_sends,
                e.shift_key(),
                e.alt_key(),
                e.ctrl_key() || e.meta_key(),
                e.is_composing(),
            );
            if action == ComposeKey::Send {
                e.prevent_default();
                send.emit(());
            }
        })
    };
    let on_files = {
        let (attached, key) = (attached.dispatcher(), key.clone());
        Callback::from(move |taken: Vec<File>| attached.dispatch(Attach::Add(key.clone(), taken)))
    };
    let onclick = Callback::from(move |_: MouseEvent| send.emit(()));

    let field = with_testid(
        html! {
            <textarea ref={area} class={classes!(class::TEXTAREA, class::COMPOSER_FIELD,
                    props.send_attached.then_some(class::GROUP_FIRST))}
                rows="1" value={text.clone()}
                aria-label={label(&phrases, &props.label, id!("sockel-composer-label"))}
                placeholder={props.placeholder.clone()} disabled={props.disabled}
                {oninput} {onkeydown} />
        },
        props.field_testid.clone(),
    );
    let list = (!files.is_empty()).then(|| {
        html! {
            <ul class={class::COMPOSER_FILES}>
                { for files.iter().enumerate().map(|(i, file)| {
                    let remove = {
                        let (attached, key) = (attached.dispatcher(), key.clone());
                        Callback::from(move |_: MouseEvent| {
                            attached.dispatch(Attach::Remove(key.clone(), i));
                        })
                    };
                    html! {
                        <li class={class::COMPOSER_FILE}>
                            <span class={class::COMPOSER_FILE_NAME}>{ file.name() }</span>
                            <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}
                                icon={html! { <Icon glyph={Glyph::Close} /> }}
                                label={label(&phrases, &None, id!("sockel-composer-remove"))}
                                onclick={remove} />
                        </li>
                    }
                }) }
            </ul>
        }
    });
    let empty = composed(&text).is_empty() && files.is_empty();
    let send_label = label(
        &phrases,
        &props.send_label,
        id!("sockel-composer-send-label"),
    );
    let icon_only = props.send_icon_only && props.send_icon.is_some();
    let send_tip = props
        .send_tip
        .clone()
        .or_else(|| icon_only.then(|| send_label.clone()));
    let send_button = html! {
        <Button variant={ButtonVariant::Primary} icon={props.send_icon.clone()}
            fold={props.send_icon.is_some() && !icon_only} label={send_label.clone()}
            busy={props.busy} disabled={props.disabled || empty} {onclick}
            tip={send_tip} testid={props.send_testid.clone()}
            class={classes!(class::COMPOSER_SEND, props.send_attached.then_some(class::GROUP_LAST))}>
            { for (!icon_only).then(|| send_label.clone()) }
        </Button>
    };
    let bar = if props.send_attached {
        html! {
            <div class={class::COMPOSER_BAR}>
                if !is_empty(&props.actions) {
                    <div class={class::COMPOSER_ACTIONS}>{ props.actions.clone() }</div>
                }
                <div class={class::COMPOSER_JOINED}>
                    { field }
                    { send_button }
                </div>
            </div>
        }
    } else {
        html! {
            <div class={class::COMPOSER_BAR}>
                { field }
                <div class={class::COMPOSER_ACTIONS}>
                    { props.actions.clone() }
                    { send_button }
                </div>
            </div>
        }
    };

    #[cfg(feature = "shortcuts")]
    let bar = if props.send_hint {
        html! {
            <>
                { bar }
                <p class={class::COMPOSER_HINT}>
                    <crate::Kbd keys={send_chord(props.enter_sends)} />
                    { " " }
                    { label(&phrases, &props.send_hint_label, id!("sockel-composer-send-hint")) }
                </p>
            </>
        }
    } else {
        bar
    };

    let body = if props.attachments {
        html! {
            <DropZone accept={props.accept.clone()} max_size={props.max_size} multiple=true
                paste=true paste_in_fields=true disabled={props.disabled || props.busy}
                pick={Some(label(&phrases, &props.attach_label, id!("sockel-composer-attach")))}
                {on_files} on_refused={props.on_refused.clone()}>
                { for list }
                { bar }
            </DropZone>
        }
    } else {
        bar
    };

    with_testid(
        html! {
            <div class={classes!(composer(props.busy), props.class.clone())}>
                { body }
            </div>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_from_its_draft() {
        #[function_component]
        fn Shown() -> Html {
            html! { <Composer draft_key="kept" on_send={Callback::noop()} class={class::SMALL} /> }
        }
        set_composer_draft("kept", "half a thought");
        let html = futures::executor::block_on(yew::LocalServerRenderer::<Shown>::new().render());
        assert!(html.contains("half a thought"), "{html}");
        assert!(
            html.contains(&format!("{} {}", class::COMPOSER, class::SMALL)),
            "{html}"
        );
    }

    fn render(props: ComposerProps) -> String {
        #[function_component]
        fn Shown(props: &ComposerProps) -> Html {
            let props = ComposerProps {
                value: props.value.clone(),
                draft_key: props.draft_key.clone(),
                send_tip: props.send_tip.clone(),
                send_icon: props.send_icon.clone(),
                send_icon_only: props.send_icon_only,
                send_attached: props.send_attached,
                actions: props.actions.clone(),
                field_testid: props.field_testid.clone(),
                send_testid: props.send_testid.clone(),
                enter_sends: props.enter_sends,
                #[cfg(feature = "shortcuts")]
                send_hint: props.send_hint,
                ..Default::default()
            };
            html! { <Composer ..props /> }
        }
        futures::executor::block_on(yew::LocalServerRenderer::<Shown>::with_props(props).render())
    }

    #[cfg(feature = "shortcuts")]
    #[test]
    fn the_send_hint_shows_the_chord_that_sends() {
        let html = render(ComposerProps::default());
        assert!(!html.contains(class::COMPOSER_HINT), "{html}");
        let html = render(ComposerProps {
            send_hint: true,
            ..Default::default()
        });
        assert!(html.contains(class::COMPOSER_HINT), "{html}");
        assert!(html.contains(">Enter<"), "{html}");
        assert!(!html.contains(">Ctrl<"), "{html}");
        let html = render(ComposerProps {
            send_hint: true,
            enter_sends: false,
            ..Default::default()
        });
        assert!(html.contains(">Ctrl<"), "{html}");
        assert!(html.contains("to send"), "{html}");
    }

    #[test]
    fn a_value_is_the_text_shown_over_a_draft() {
        set_composer_draft("ctl", "old draft");
        let html = render(ComposerProps {
            value: Some("from the app".into()),
            draft_key: Some("ctl".into()),
            ..Default::default()
        });
        assert!(html.contains("from the app"), "{html}");
        assert!(!html.contains("old draft"), "{html}");
    }

    #[test]
    fn test_ids_and_tip_are_there_only_when_given() {
        let html = render(ComposerProps::default());
        assert!(!html.contains("data-testid"), "{html}");
        assert!(!html.contains("data-tip"), "{html}");
        let html = render(ComposerProps {
            field_testid: Some("box".into()),
            send_testid: Some("go".into()),
            send_tip: Some("Send (Enter)".into()),
            ..Default::default()
        });
        assert!(html.contains("data-testid=\"box\""), "{html}");
        assert!(html.contains("data-testid=\"go\""), "{html}");
        assert!(html.contains("data-tip=\"Send (Enter)\""), "{html}");
    }

    #[test]
    fn send_is_the_icon_alone_and_attached_only_when_asked() {
        let icon = || Some(html! { <span>{ "i" }</span> });
        let plain = render(ComposerProps {
            send_icon: icon(),
            ..Default::default()
        });
        assert!(plain.contains(">Send<"), "{plain}");
        assert!(!plain.contains(class::GROUP_FIRST), "{plain}");
        assert!(!plain.contains(class::COMPOSER_JOINED), "{plain}");
        let only = render(ComposerProps {
            send_icon: icon(),
            send_icon_only: true,
            ..Default::default()
        });
        assert!(!only.contains(">Send<"), "{only}");
        assert!(only.contains("aria-label=\"Send\""), "{only}");
        assert!(only.contains("data-tip=\"Send\""), "{only}");
        assert!(only.contains(class::ICON), "{only}");
        let bare = render(ComposerProps {
            send_icon_only: true,
            ..Default::default()
        });
        assert!(bare.contains(">Send<"), "{bare}");
        let attached = render(ComposerProps {
            send_attached: true,
            ..Default::default()
        });
        assert!(attached.contains(class::COMPOSER_JOINED), "{attached}");
        assert!(attached.contains(class::GROUP_FIRST), "{attached}");
        assert!(attached.contains(class::GROUP_LAST), "{attached}");
    }

    #[test]
    fn an_attached_send_has_an_actions_box_only_for_actions() {
        let attached = |actions: Html| {
            render(ComposerProps {
                send_attached: true,
                actions,
                ..Default::default()
            })
        };
        let html = attached(Html::default());
        assert!(!html.contains(class::COMPOSER_ACTIONS), "{html}");
        let html = attached(html! { <b>{ "a" }</b> });
        assert!(html.contains(class::COMPOSER_ACTIONS), "{html}");
    }
}
