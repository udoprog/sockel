//! The components' words.
//!
//! With the `l10n` feature they are read from the app's phrasebook (see
//! [`phrasebookcatalog01`](crate::phrasebookcatalog01)) and [`Phrases`] is
//! phrasebook 0.2's. Without it they are sockel's English messages, compiled
//! in, and neither phrasebook nor fluent is built; [`Phrases`] is then a
//! stand-in holding nothing, for the functions that take one, such as
//! [`manual_title`](crate::manual_title):
//!
//! ```
//! # #[cfg(not(feature = "l10n"))]
//! assert_eq!(&*sockel::l10n::Phrases::default().text("sockel-pager-next"), "Next page");
//! ```

#[cfg(feature = "l10n")]
pub(crate) use crate::phrasebookcatalog01::{L10N, label};
/// The handle components read their words from: phrasebook's.
#[cfg(feature = "l10n")]
pub use phrasebook02::Phrases;
#[cfg(feature = "l10n")]
pub(crate) use phrasebook02::yew023::use_phrases_with;
#[cfg(feature = "l10n")]
pub(crate) use phrasebook02::{Args, args};

#[cfg(not(feature = "l10n"))]
pub use english::Phrases;
#[cfg(not(feature = "l10n"))]
pub(crate) use english::{Args, L10N, Msg, Part, args, label, use_phrases_with};

// `id!("sockel-..")`: a message of the catalog, for `Say` and `label`. With
// `l10n` it is the id, which the app's phrasebook looks up; without, the
// English message itself, so a build keeps only the messages its components
// name, not the whole catalog. An id the catalog lacks fails to compile.
include!(concat!(env!("OUT_DIR"), "/id.rs"));
pub(crate) use id;

#[cfg(feature = "l10n")]
pub(crate) type Id = &'static str;
#[cfg(not(feature = "l10n"))]
pub(crate) type Id = Msg;

/// The components' lookups, by [`Id`].
pub(crate) trait Say {
    fn say(&self, id: Id) -> std::rc::Rc<str>;

    fn say_with(&self, id: Id, args: &Args<'_>) -> String;
}

#[cfg(feature = "l10n")]
impl Say for Phrases {
    fn say(&self, id: Id) -> std::rc::Rc<str> {
        self.text(id)
    }

    fn say_with(&self, id: Id, args: &Args<'_>) -> String {
        self.msg(id, args)
    }
}

#[cfg(not(feature = "l10n"))]
impl Say for Phrases {
    fn say(&self, id: Id) -> std::rc::Rc<str> {
        std::rc::Rc::from(id.render(&Args::new()))
    }

    fn say_with(&self, id: Id, args: &Args<'_>) -> String {
        id.render(args)
    }
}

/// The English catalog as code. Built in tests with `l10n` too, where it is
/// checked against phrasebook's rendering of the same catalog.
#[cfg(any(not(feature = "l10n"), test))]
#[cfg_attr(feature = "l10n", allow(dead_code))]
mod english {
    use std::borrow::Cow;
    use std::fmt::Write;
    use std::rc::Rc;

    use yew::AttrValue;
    use yew::functional::{Hook, HookContext};

    /// A piece of a message.
    pub(crate) enum Part {
        Text(&'static str),
        Var(&'static str),
    }

    /// `id`'s message in the English catalog.
    pub(crate) fn message(id: &str) -> Option<&'static [Part]> {
        include!(concat!(env!("OUT_DIR"), "/english.rs"))
    }

    #[derive(Clone, Copy)]
    pub(crate) struct Msg(pub(crate) &'static [Part]);

    impl Msg {
        /// The message with `args`. A variable without an argument renders
        /// as `{$name}`, as fluent does.
        pub(crate) fn render(self, args: &Args<'_>) -> String {
            let mut out = String::new();
            for part in self.0 {
                match part {
                    Part::Text(text) => out.push_str(text),
                    Part::Var(name) => match args.get(name) {
                        Some(value) => out.push_str(value),
                        None => {
                            let _ = write!(out, "{{${name}}}");
                        }
                    },
                }
            }
            out
        }
    }

    /// Stands in for sockel's catalog: there is only the one.
    pub(crate) struct Catalog;

    pub(crate) static L10N: Catalog = Catalog;

    /// sockel's English messages, without the `l10n` feature.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Phrases(());

    impl Phrases {
        pub(crate) fn from_catalog(_: &'static Catalog) -> Phrases {
            Phrases(())
        }

        /// The English message `id`, or `id` if sockel has none.
        ///
        /// This looks in the whole catalog, so a build that calls it keeps
        /// every message; the components name theirs with `id!`.
        pub fn text(&self, id: &str) -> Rc<str> {
            Rc::from(self.msg(id, &Args::new()))
        }

        /// A message with arguments, or its id if there is none.
        pub(crate) fn msg(&self, id: &str, args: &Args<'_>) -> String {
            match message(id) {
                Some(parts) => Msg(parts).render(args),
                None => id.to_owned(),
            }
        }
    }

    /// The label given on a use, else `id`'s message.
    pub(crate) fn label(_: &Phrases, given: &Option<AttrValue>, id: Msg) -> AttrValue {
        match given {
            Some(given) => given.clone(),
            None => AttrValue::from(id.render(&Args::new())),
        }
    }

    /// The English messages; there is nothing to read from the context.
    pub(crate) fn use_phrases_with(_: &'static Catalog) -> impl Hook<Output = Phrases> {
        struct UsePhrases;

        impl Hook for UsePhrases {
            type Output = Phrases;

            fn run(self, _: &mut HookContext) -> Phrases {
                Phrases(())
            }
        }

        UsePhrases
    }

    /// A message's arguments, by name.
    #[derive(Default)]
    pub(crate) struct Args<'a> {
        values: Vec<(&'a str, Cow<'a, str>)>,
    }

    impl<'a> Args<'a> {
        pub(crate) fn new() -> Self {
            Args { values: Vec::new() }
        }

        /// Set the variable `name` to `value`, replacing any earlier value.
        pub(crate) fn set(&mut self, name: &'a str, value: impl Into<Value<'a>>) -> &mut Self {
            let value = value.into().0;
            match self.values.iter_mut().find(|(n, _)| *n == name) {
                Some((_, old)) => *old = value,
                None => self.values.push((name, value)),
            }
            self
        }

        fn get(&self, name: &str) -> Option<&str> {
            self.values
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, value)| &**value)
        }
    }

    /// Arguments from same-typed `(name, value)` pairs.
    pub(crate) fn args<'a, V>(pairs: impl IntoIterator<Item = (&'a str, V)>) -> Args<'a>
    where
        V: Into<Value<'a>>,
    {
        let mut args = Args::new();
        for (name, value) in pairs {
            args.set(name, value);
        }
        args
    }

    /// An argument's value, a number formatted as fluent formats it.
    pub(crate) struct Value<'a>(Cow<'a, str>);

    macro_rules! number {
        ($($ty:ty),*) => {
            $(
                impl From<$ty> for Value<'_> {
                    fn from(value: $ty) -> Self {
                        Value(Cow::Owned(value.to_string()))
                    }
                }
            )*
        };
    }

    number!(i32, i64, u32, u64, usize, f64);

    impl<'a> From<&'a str> for Value<'a> {
        fn from(value: &'a str) -> Self {
            Value(Cow::Borrowed(value))
        }
    }

    impl From<String> for Value<'_> {
        fn from(value: String) -> Self {
            Value(Cow::Owned(value))
        }
    }
}

#[cfg(test)]
#[cfg(feature = "l10n")]
mod tests {
    use phrasebook02::{Lang, Phrasebook, check};

    use super::english;
    use crate::phrasebookcatalog01::L10N;

    /// Every English message renders the same through the generated code as
    /// through phrasebook, its variables filled in.
    #[test]
    fn the_generated_english_is_the_catalog_s() {
        let phrases = Phrasebook::builder()
            .language(Lang::EN_US, "English")
            .catalog(&L10N)
            .build()
            .phrases(Lang::EN_US);
        let names = [
            "page", "start", "end", "total", "pages", "name", "folder", "n", "span", "label",
            "value", "position", "count", "site", "list", "carried", "fixed",
        ];
        let mut ours = english::Args::new();
        let mut theirs = phrasebook02::Args::new();
        for (n, name) in names.iter().enumerate() {
            ours.set(name, n * 1000 + 7);
            theirs.set(name, n * 1000 + 7);
        }
        ours.set("name", "Ada");
        theirs.set("name", "Ada");

        let ids = check::ids(&L10N, Lang::EN_US);
        assert!(ids.len() > 100, "{}", ids.len());
        for id in &ids {
            let expected = phrases.msg(id, &theirs);
            assert_eq!(english::Phrases::default().msg(id, &ours), expected, "{id}");
            assert!(!expected.contains('{'), "{id}: {expected}");
        }
        assert_eq!(
            &*english::Phrases::default().text("sockel-nope"),
            "sockel-nope"
        );
    }
}

/// Without `l10n`, the components still say their English words.
#[cfg(test)]
#[cfg(not(feature = "l10n"))]
mod english_tests {
    use yew::prelude::*;

    fn render<C>(props: C::Properties) -> String
    where
        C: BaseComponent,
    {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn messages_and_their_arguments_are_the_catalog_s() {
        let phrases = super::Phrases::default();
        assert_eq!(&*phrases.text("sockel-save-bar-save"), "Save");
        assert_eq!(
            &*phrases.text("sockel-manual-not-found-before"),
            "There is no such page in the manual. Start from "
        );
        let args = super::args([("start", 1), ("end", 20), ("total", 300)]);
        assert_eq!(
            phrases.msg("sockel-pager-counts-shown", &args),
            "1–20 of 300"
        );
        let mut args = super::Args::new();
        args.set("page", "Guide");
        assert_eq!(
            phrases.msg("sockel-manual-title", &args),
            "Guide · {$site} manual"
        );
        assert_eq!(&*phrases.text("sockel-nope"), "sockel-nope");
    }

    #[cfg(feature = "manual")]
    #[test]
    fn the_manual_is_in_english() {
        let manual =
            trug_manual::Manual::from_json(r##"{"prefix": "#/", "pages": [], "navigation": []}"##)
                .unwrap();
        let html = render::<crate::Manual>(yew::props!(crate::ManualProps {
            manual: std::rc::Rc::new(manual.clone()),
            route: "nope"
        }));
        assert!(html.contains("aria-label=\"The manual\""), "{html}");
        assert!(html.contains(">Page not found</h1>"), "{html}");
        assert!(html.contains(">its contents</a>"), "{html}");
        assert_eq!(
            crate::manual_title(&super::Phrases::default(), Some(&manual), "nope", "kick"),
            "Not found · kick manual"
        );
    }

    #[cfg(feature = "pager")]
    #[test]
    fn the_pager_is_in_english() {
        let html = render::<crate::Pager>(yew::props!(crate::PagerProps {
            page: 0,
            pages: 3,
            on_page: Callback::noop()
        }));
        assert!(html.contains("aria-label=\"Page 2\""), "{html}");
        assert!(html.contains("aria-label=\"Next page\""), "{html}");
    }

    #[cfg(feature = "save-bar")]
    #[test]
    fn the_save_bar_is_in_english() {
        let html = render::<crate::SaveBar>(yew::props!(crate::SaveBarProps {
            dirty: true,
            guard: false
        }));
        assert!(
            html.contains(">Unsaved changes<") && html.contains(">Save<"),
            "{html}"
        );
    }
}
