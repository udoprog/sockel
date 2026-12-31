use leptos::prelude::*;
use sockel_leptos08::{Composer, DropZone, Glyph, Icon, Refusal};
use sockel_yew023 as y;

use super::Fields;
use crate::class;
use crate::pages::conversation::{ComposerShown, ComposerTold};
use crate::pages::drops::{Shown, Told};

pub fn drop_zone(state: ArcRwSignal<Shown>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let when = move |field: fn(&Shown) -> bool, words: &'static str| {
        set.get(move |s| field(s).then(|| words.to_owned()))
    };
    let words = set.get(|s| s.words.clone());
    let on_files = move |files: Vec<web_sys::File>| {
        on.run(Told::Taken(files.iter().map(|file| file.name()).collect()));
    };
    let on_refused = move |why| {
        on.run(Told::Refused(match why {
            Refusal::Type => y::Refusal::Type,
            _ => y::Refusal::TooLarge,
        }));
    };
    view! {
        <DropZone accept=set.get(|s| s.accept.to_owned()) max_size=set.get(|s| s.max_size)
            multiple=set.get(|s| s.multiple) paste=set.get(|s| s.paste) tall=set.get(|s| s.tall)
            pick=when(|s| s.pick, "Choose a file") busy=when(|s| s.busy, "Uploading")
            error=when(|s| s.error, "Upload failed") disabled=set.get(|s| s.disabled)
            on_files on_refused>
            <p class=class::CONTROL_LABEL>{move || words.get()}</p>
        </DropZone>
    }
    .into_any()
}

pub fn composer(state: ArcRwSignal<ComposerShown>, on: Callback<ComposerTold>) -> AnyView {
    let set = Fields::new(state);
    let icon = set.get(|s| s.icon);
    let send_icon = MaybeProp::derive(move || {
        let chevron = || ViewFn::from(|| view! { <Icon glyph=Glyph::ChevronUp /> });
        icon.get().then(chevron)
    });
    view! {
        <Composer draft_key=set.get(|s| s.key.to_owned()) placeholder="Message the team"
            attachments=set.get(|s| s.attachments) enter_sends=set.get(|s| s.enter_sends)
            busy=set.get(|s| s.busy) send_icon send_icon_only=set.get(|s| s.icon_only)
            send_attached=set.get(|s| s.attached) send_hint=set.get(|s| s.hint)
            value=set.get(|s| s.value.clone())
            on_input=move |text| on.run(ComposerTold::Input(text))
            send_tip="Send (Enter; Shift+Enter starts a new line)"
            field_testid="composer-field" send_testid="composer-send"
            on_send=move |m: sockel_leptos08::ComposerMessage| {
                on.run(ComposerTold::Sent(m.text, m.files.len()));
            } />
    }
    .into_any()
}
