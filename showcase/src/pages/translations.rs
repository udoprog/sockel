use yew::prelude::*;

use super::reference::prose;
use crate::class;
use crate::code::CodeCard;

use sockel_yew023::{Card, Cluster, Gap, Inset, Pager, Stack, Stepper};

/// The app's setup: any engine behind sockel's `Translator`, here a
/// phrasebook loading sockel's catalogs after its own.
const SETUP: &str = r#"use phrasebook::Phrases;
use send_wrapper::SendWrapper;
use sockel_yew023::l10n::{Message, Text, Translate, Translator};

// A translator is `Send + Sync`, which phrasebook 0.4's `Phrases` is not: the
// wrapper keeps it to the page's one thread.
struct Words {
    phrases: SendWrapper<Phrases>,
}

impl PartialEq for Words {
    fn eq(&self, other: &Self) -> bool {
        *self.phrases == *other.phrases
    }
}

impl Translate for Words {
    fn translate(&self, message: &Message<'_>) -> Option<Text> {
        let args = message.args().iter();
        let args = args.map(|(name, value)| (name, value.to_string()));
        let text = self.phrases.try_msg(message.id(), &args.collect())?;
        Some(text.into())
    }
}

let phrases = SendWrapper::new(phrases);
html! {
    <ContextProvider<Translator> context={Translator::new(Words { phrases })}>
        <App />
    </ContextProvider<Translator>>
}"#;

/// How an app gives sockel its language, with components in the language
/// picked in the navigation.
#[function_component]
pub fn TranslationsPage() -> Html {
    let value = use_state(|| 3);
    let page = use_state(|| 0);
    let on_change = {
        let value = value.clone();
        Callback::from(move |next| value.set(next))
    };
    let on_page = {
        let page = page.clone();
        Callback::from(move |next| page.set(next))
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Built-in component labels—such as Close, Cancel, pager buttons, \
                   stepper controls, and screen-reader announcements—are messages in \
                   `sockel_yew023::l10n::SOURCES`: Fluent catalogs in `en-US` and `sv-SE`, with every \
                   message ID prefixed by `sockel-`. With the `l10n` feature, components ask the \
                   `Translator` supplied via `ContextProvider<Translator>`, which wraps any \
                   engine implementing `Translate`, a `Send + Sync` trait; without one, or for \
                   an ID it lacks, they say sockel's English.") }
            </p>
            <p class={class::PROSE}>
                { prose("An engine loads `SOURCES` after the app's own catalogs, so any `sockel-` \
                   message ID defined in the app's `.ftl` files takes precedence. This lets you \
                   translate Sockel into additional languages or customise individual strings; \
                   `sockel_yew023::l10n::ids()` lists the ids your build's features say. Explicit \
                   label props on a component (such as `close_label` or `less_label`) always \
                   override the translator.") }
            </p>
            <p class={class::PROSE}>
                { "Switch the Language selector in the sidebar to Svenska to see the Stepper \
                   and Pager below update immediately (the surrounding page copy belongs to \
                   the showcase and stays in English). Copy the provider setup from the Code \
                   panel below." }
            </p>
            <Card inset={Inset::Compact}>
                <Cluster gap={Gap::Loose}>
                    <Stepper value={*value} min={0} max={9} label="Copies" {on_change} />
                    <Pager page={*page} pages={12} {on_page} />
                </Cluster>
            </Card>
            <CodeCard code={SETUP} />
        </Stack>
    }
}
