//! The components' words, and sockel's catalogs of them.
//!
//! Every word a component shows or announces is a message in sockel's
//! catalogs, under the `sockel-` [`PREFIX`]: English and Swedish, in Fluent,
//! as [`SOURCES`]. Without anything else a component says its English
//! message, compiled in.
//!
//! With the `l10n` feature, components first ask the [`Translator`] the app
//! provides with `ContextProvider<Translator>`, and say the English message
//! only when there is none or it lacks the id. A translator wraps any
//! [`Translate`]: a translation engine implements it, and loads [`SOURCES`]
//! into its own catalogs. Without `l10n` the message ids are left out of the
//! build and a provided translator changes nothing.
//!
//! See the crate's [Translations](https://docs.rs/sockel-yew023#translations) for an example.
//!
//! ## Another language
//!
//! An app in a language sockel lacks translates the `sockel-*` ids in its own
//! catalog. [`ids`] lists the ids this build's features say (cargo builds
//! sockel once, with every feature any dependent turns on), and [`IDS`]
//! groups every id by the feature whose components say it.

use std::rc::Rc;

use yew::AttrValue;
use yew::prelude::*;

pub use sockel_core::l10n::{Args, Message, Source, Text, Translate, Translator, Value, ValueKind};

/// sockel's catalogs: every message its components say, in English and
/// Swedish, in Fluent. A translation engine loads them, under [`PREFIX`],
/// after the app's own catalogs, so the app's own `sockel-*` messages win.
///
/// Only text, `{ $variable }` and `{"literal"}` placeables are used.
pub const SOURCES: &[Source] = &[
    Source::new("en-US", include_str!("../locales/en-US.ftl")),
    Source::new("sv-SE", include_str!("../locales/sv-SE.ftl")),
];

/// The prefix of every id in [`SOURCES`].
pub const PREFIX: &str = "sockel-";

include!(concat!(env!("OUT_DIR"), "/feature_ids.rs"));

/// The catalog ids the components of this build's features say, sorted.
pub fn ids() -> &'static [&'static str] {
    BUILT
}

// `id!("sockel-..")`: a message of the catalog, for `Say` and `label`: its
// English message, and with `l10n` its id too, for the translator. A build
// keeps only the messages its components name, not the whole catalog. An id
// the catalog lacks fails to compile.
include!(concat!(env!("OUT_DIR"), "/id.rs"));
pub(crate) use id;

/// A message's id and its English, as `id!` names it.
#[cfg(feature = "l10n")]
#[derive(Clone, Copy)]
pub(crate) struct Id {
    pub(crate) id: &'static str,
    pub(crate) en: Msg,
}

#[cfg(feature = "l10n")]
impl Id {
    pub(crate) fn en(self) -> Msg {
        self.en
    }
}

/// A message's English: without `l10n`, there is nothing to look up.
#[cfg(not(feature = "l10n"))]
pub(crate) type Id = Msg;

#[cfg(not(feature = "l10n"))]
impl Msg {
    pub(crate) fn en(self) -> Msg {
        self
    }
}

/// A piece of an English message.
pub(crate) enum Part {
    Text(&'static str),
    Var(&'static str),
}

/// An English message, compiled in from `locales/en-US.ftl`.
#[derive(Clone, Copy)]
pub(crate) struct Msg(pub(crate) &'static [Part]);

impl Msg {
    /// The message with `args`. A variable without an argument renders as
    /// `{$name}`, as fluent does.
    pub(crate) fn render(self, args: &Args<'_>) -> String {
        use std::fmt::Write;

        let mut out = String::new();
        for part in self.0 {
            match part {
                Part::Text(text) => out.push_str(text),
                Part::Var(name) => {
                    let _ = match args.get(name) {
                        Some(value) => write!(out, "{value}"),
                        None => write!(out, "{{${name}}}"),
                    };
                }
            }
        }
        out
    }
}

/// The translator the app provides, if any; with `l10n` off, none is read.
#[hook]
pub(crate) fn use_translator() -> Option<Translator> {
    #[cfg(feature = "l10n")]
    {
        use_context::<Translator>()
    }
    #[cfg(not(feature = "l10n"))]
    {
        None
    }
}

/// Arguments from same-typed `(name, value)` pairs.
pub(crate) fn args<'a, V>(pairs: impl IntoIterator<Item = (&'a str, V)>) -> Args<'a>
where
    V: Into<Value<'a>>,
{
    pairs.into_iter().collect()
}

/// The label given on a use, else `id`'s message: how a component honours an
/// `Option<AttrValue>` label prop.
pub(crate) fn label(
    translator: &Option<Translator>,
    given: &Option<AttrValue>,
    id: Id,
) -> AttrValue {
    match given {
        Some(given) => given.clone(),
        None => AttrValue::from(translator.say(id)),
    }
}

/// The components' lookups, by [`Id`].
pub(crate) trait Say {
    fn say(&self, id: Id) -> Rc<str>;

    fn say_with(&self, id: Id, args: &Args<'_>) -> String;
}

impl Say for Option<Translator> {
    fn say(&self, id: Id) -> Rc<str> {
        #[cfg(feature = "l10n")]
        if let Some(text) = self
            .as_ref()
            .and_then(|t| t.translate(&Message::new(id.id)))
        {
            return Rc::from(text.as_str());
        }
        Rc::from(id.en().render(&Args::new()))
    }

    fn say_with(&self, id: Id, args: &Args<'_>) -> String {
        #[cfg(feature = "l10n")]
        if let Some(text) = self
            .as_ref()
            .and_then(|t| t.translate(&Message::new(id.id).with_args(args)))
        {
            return text.into();
        }
        id.en().render(args)
    }
}

/// A translator over phrasebook and sockel's [`SOURCES`], for tests.
#[cfg(test)]
pub(crate) mod testing {
    use phrasebook::{Catalog, Lang, Phrasebook, Phrases, Source, lang};
    use send_wrapper::SendWrapper;

    use super::{Args, Message, Text, Translate, Translator, ValueKind};

    pub(crate) const SV_SE: Lang = lang!("sv-SE");

    macro_rules! source {
        ($n:literal) => {
            Source::new(lang!(super::SOURCES[$n].lang()), super::SOURCES[$n].ftl())
        };
    }

    const SOURCES: &[Source] = &[source!(0), source!(1)];

    pub(crate) static CATALOG: Catalog = Catalog::new("sockel", SOURCES).with_prefix(super::PREFIX);

    /// phrasebook's `Phrases` belongs to one thread, as each test does.
    struct Book {
        phrases: SendWrapper<Phrases>,
    }

    impl PartialEq for Book {
        fn eq(&self, other: &Self) -> bool {
            *self.phrases == *other.phrases
        }
    }

    impl Translate for Book {
        fn translate(&self, message: &Message<'_>) -> Option<Text> {
            if message.args().is_empty() {
                let text = self.phrases.try_text(message.id());
                return text.map(|text| Text::from(String::from(&*text)));
            }
            let text = self.phrases.try_msg(message.id(), &convert(message.args()));
            text.map(Text::from)
        }
    }

    pub(crate) fn convert<'a>(args: &'a Args<'_>) -> phrasebook::Args<'a> {
        let mut out = phrasebook::Args::new();
        for (name, value) in args.iter() {
            match value.kind() {
                ValueKind::Str(text) => out.set(name, text),
                ValueKind::Int(n) => out.set(name, n),
                ValueKind::Float(n) => out.set(name, n),
                _ => out.set(name, value.to_string()),
            };
        }
        out
    }

    pub(crate) fn book() -> Phrasebook {
        Phrasebook::builder()
            .language(Lang::EN_US, "English")
            .language(SV_SE, "Svenska")
            .catalog(&CATALOG)
            .build()
    }

    /// sockel in `lang`, through phrasebook.
    pub(crate) fn translator(lang: Lang) -> Translator {
        Translator::new(Book {
            phrases: SendWrapper::new(book().phrases(lang)),
        })
    }
}

#[cfg(test)]
mod tests {
    use phrasebook::{Lang, check};

    use super::testing::{CATALOG, SV_SE, book, convert};
    use super::{Args, Msg, Part};

    /// `id`'s message in the English catalog, as build.rs compiles it.
    fn message(id: &str) -> Option<&'static [Part]> {
        include!(concat!(env!("OUT_DIR"), "/english.rs"))
    }

    /// Every English message renders the same through the generated code as
    /// through phrasebook, its variables filled in.
    #[test]
    fn the_generated_english_is_the_catalog_s() {
        let phrases = book().phrases(Lang::EN_US);
        let names = [
            "page", "start", "end", "total", "pages", "name", "folder", "n", "span", "label",
            "value", "position", "count", "site", "list", "carried", "fixed", "elapsed", "group",
            "lane",
        ];
        let mut args = Args::new();
        for (n, name) in names.iter().enumerate() {
            args.set(name, n * 1000 + 7);
        }
        args.set("name", "Ada");

        let ids = check::ids(&CATALOG, Lang::EN_US);
        assert!(ids.len() > 100, "{}", ids.len());
        for id in &ids {
            let expected = phrases.msg(id, &convert(&args));
            let ours = message(id).map(|parts| Msg(parts).render(&args));
            assert_eq!(ours.as_deref(), Some(&*expected), "{id}");
            assert!(!expected.contains('{'), "{id}: {expected}");
        }
        assert!(message("sockel-nope").is_none());
    }

    #[test]
    fn sources_are_english_then_swedish() {
        let langs: Vec<_> = super::SOURCES.iter().map(|s| s.lang()).collect();
        assert_eq!(langs, ["en-US", "sv-SE"]);
    }

    #[test]
    fn catalog() {
        check::catalog(&CATALOG).unwrap();
    }

    #[test]
    fn swedish_has_every_english_id() {
        check::parity(&CATALOG, SV_SE).unwrap();
    }

    /// Every id the components name with `id!` (which fails to compile on
    /// one the catalog lacks) is in the catalog, and every message in it is
    /// named by a feature.
    #[test]
    fn catalog_matches_the_code() {
        let asked = super::IDS.iter().flat_map(|(_, ids)| ids.iter().copied());
        check::coverage(&CATALOG, Lang::EN_US, asked, &[]).unwrap();
    }

    #[test]
    fn ids_are_grouped_by_feature() {
        let ids = |feature| {
            super::IDS
                .iter()
                .find(|(f, _)| *f == feature)
                .map(|(_, ids)| *ids)
                .unwrap()
        };
        assert!(ids("pager").contains(&"sockel-pager-next"));
        assert!(ids("overlay").contains(&"sockel-dialog-close"));
        assert!(!ids("pager").contains(&"sockel-dialog-close"));
    }
}

/// Components in the provided language, else English.
#[cfg(test)]
mod catalog_tests {
    use yew::prelude::*;

    use super::Translator;
    use super::testing::{SV_SE, translator};

    #[derive(Properties, PartialEq)]
    struct Shown {
        translator: Option<Translator>,
        children: Html,
    }

    #[function_component]
    fn Show(props: &Shown) -> Html {
        match &props.translator {
            Some(translator) => html! {
                <ContextProvider<Translator> context={translator.clone()}>
                    { props.children.clone() }
                </ContextProvider<Translator>>
            },
            None => props.children.clone(),
        }
    }

    fn render(translator: Option<Translator>, children: Html) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Show>::with_props(Shown {
                translator,
                children,
            })
            .hydratable(false)
            .render(),
        )
    }

    #[cfg(feature = "save-bar")]
    #[test]
    fn components_read_the_provided_language_else_english() {
        use crate::SaveBar;

        let bar = |label: Option<&'static str>| {
            html! { <SaveBar dirty=true guard=false label={label.map(AttrValue::from)} /> }
        };

        let en = render(None, bar(None));
        assert!(
            en.contains(">Unsaved changes<") && en.contains(">Save<"),
            "{en}"
        );
        let sv = render(Some(translator(SV_SE)), bar(None));
        #[cfg(feature = "l10n")]
        assert!(
            sv.contains(">Osparade ändringar<") && sv.contains(">Spara<"),
            "{sv}"
        );
        #[cfg(not(feature = "l10n"))]
        assert_eq!(sv, en);
        let given = render(Some(translator(SV_SE)), bar(Some("Changed")));
        assert!(given.contains(">Changed<"), "{given}");
    }

    #[cfg(feature = "pager")]
    #[test]
    fn a_numbered_page_is_named_in_the_language() {
        use crate::Pager;

        let pager = |page_label: Option<&'static str>| {
            html! {
                <Pager page={0} pages={3} on_page={Callback::noop()}
                    page_label={page_label.map(AttrValue::from)} />
            }
        };

        let en = render(None, pager(None));
        assert!(
            en.contains("aria-label=\"Page 2\"") && en.contains("aria-label=\"Next page\""),
            "{en}"
        );
        #[cfg(feature = "l10n")]
        {
            let sv = render(Some(translator(SV_SE)), pager(None));
            assert!(
                sv.contains("aria-label=\"Sida 2\"") && sv.contains("aria-label=\"Nästa sida\""),
                "{sv}"
            );
            let given = render(Some(translator(SV_SE)), pager(Some("Blad")));
            assert!(given.contains("aria-label=\"Blad 2\""), "{given}");
        }
    }

    /// A message the translator lacks is sockel's English.
    #[cfg(feature = "save-bar")]
    #[test]
    fn a_translator_without_the_id_leaves_it_english() {
        use super::{Message, Text, Translate};
        use crate::SaveBar;

        #[derive(PartialEq)]
        struct Nothing;

        impl Translate for Nothing {
            fn translate(&self, _: &Message<'_>) -> Option<Text> {
                None
            }
        }

        let bar = html! { <SaveBar dirty=true guard=false /> };
        let html = render(Some(Translator::new(Nothing)), bar.clone());
        assert_eq!(html, render(None, bar));
    }
}
