//! The components' words, and sockel's catalogs of them.
//!
//! Every word a component shows or announces is a message in sockel's
//! catalogs, under the `sockel-` [`PREFIX`]: English and Swedish, in Fluent,
//! as [`SOURCES`]. Without anything else a component says its English
//! message, compiled in.
//!
//! With the `l10n` feature, components first ask the [`Translator`] the app
//! provides with [`provide_translator`], and say the English message only
//! when there is none or it lacks the id.

use leptos::prelude::*;

use crate::props::own;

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

// `id!("sockel-..")`: a message of the catalog: its English message, and with
// `l10n` its id too, for the translator. An id the catalog lacks fails to
// compile.
include!(concat!(env!("OUT_DIR"), "/id.rs"));
#[allow(unused_imports)]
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

/// Arguments from same-typed `(name, value)` pairs.
pub(crate) fn args<'a, V>(pairs: impl IntoIterator<Item = (&'a str, V)>) -> Args<'a>
where
    V: Into<Value<'a>>,
{
    pairs.into_iter().collect()
}

#[derive(Clone, Copy)]
struct Provided {
    translator: Signal<Translator, LocalStorage>,
}

/// Has the components under this one say their words through `translator`,
/// which they follow as the signals it reads change:
/// `provide_translator(move || translator_for(language.get()))`.
///
/// A [`Translator`] belongs to the thread that provides it: a component
/// rendered on another panics as it reads its words. On a server, keep each
/// render to one thread.
pub fn provide_translator(translator: impl Fn() -> Translator + 'static) {
    provide_context(Provided {
        translator: Signal::derive_local(translator),
    });
}

/// `id`'s message by `translator`, else its English.
#[cfg_attr(not(feature = "l10n"), allow(unused_variables))]
pub(crate) fn translated(translator: Option<&Translator>, id: Id, args: &Args<'_>) -> String {
    #[cfg(feature = "l10n")]
    if let Some(text) = translator.and_then(|t| t.translate(&Message::new(id.id).with_args(args))) {
        return text.into();
    }
    id.en().render(args)
}

/// The words of a component, in the provided language, else English. Reading
/// one follows the language.
#[derive(Clone, Copy)]
pub(crate) struct Phrases {
    #[cfg_attr(not(feature = "l10n"), allow(dead_code))]
    provided: Option<Provided>,
}

pub(crate) fn use_phrases() -> Phrases {
    Phrases {
        provided: use_context(),
    }
}

impl Phrases {
    pub(crate) fn say(self, id: Id) -> String {
        self.say_with(id, &Args::new())
    }

    pub(crate) fn say_with(self, id: Id, args: &Args<'_>) -> String {
        #[cfg(feature = "l10n")]
        let translator = self.provided.and_then(|p| p.translator.try_get());
        #[cfg(not(feature = "l10n"))]
        let translator = None;
        translated(translator.as_ref(), id, args)
    }

    /// The label given on a use, else `id`'s message.
    pub(crate) fn label(self, given: MaybeProp<String>, id: Id) -> Signal<String> {
        Signal::derive(move || own(given).unwrap_or_else(|| self.say(id)))
    }
}
