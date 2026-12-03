use yew::prelude::*;

use super::reference::prose;
use crate::class;
use crate::code::CodeCard;

use sockel::{Card, Cluster, Gap, Inset, Pager, Stack, Stepper};

/// The app's setup: a phrasebook with sockel's catalog after its own.
const SETUP: &str = r#"use phrasebook::{Catalog, Lang, Phrasebook, Phrases, Source, browser};

const SV_SE: Lang = Lang::new("sv-SE");

static APP: Catalog = Catalog::new("app", &[
    Source::new(Lang::EN_US, include_str!("../locales/en-US.ftl")),
    Source::new(SV_SE, include_str!("../locales/sv-SE.ftl")),
]);

let book = Phrasebook::builder()
    .language(Lang::EN_US, "English")
    .language(SV_SE, "Svenska")
    .catalog(&APP)
    .catalog(&sockel::l10n::CATALOG)
    .build();
let phrases = use_state(|| browser::initial(&book));

html! {
    <ContextProvider<Phrases> context={(*phrases).clone()}>
        <App />
    </ContextProvider<Phrases>>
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
                   stepper controls, and screen-reader announcements—live in \
                   `sockel::l10n::CATALOG`. This `phrasebook-catalog` 0.1 catalog \
                   ships with `en-US` and `sv-SE` translations, with every message ID prefixed \
                   by `sockel-`. Components read strings from the `phrasebook` 0.2 `Phrases` \
                   context supplied via `ContextProvider<Phrases>`; if no provider or catalog \
                   is present, Sockel falls back to English and logs a single warning.") }
            </p>
            <p class={class::PROSE}>
                { prose("Register `CATALOG` after your app's own catalog so any `sockel-` message \
                   ID defined in your `.ftl` files takes precedence. This lets you translate \
                   Sockel into additional languages or customise individual strings, and you \
                   can list what a language still lacks with `sockel::l10n::missing(lang, &[&APP])`, \
                   which checks the ids your build's features say. Explicit \
                   label props on a component (such as `close_label` or `less_label`) always \
                   override the catalog.") }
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
