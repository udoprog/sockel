//! The components' words, and sockel's catalog of them.
//!
//! With the `l10n` feature they are read from the app's phrasebook, which
//! adds [`CATALOG`], and [`Phrases`] is phrasebook 0.2's. Without it they are
//! sockel's English messages, compiled in, and neither phrasebook nor fluent
//! is built; [`Phrases`] is then a stand-in holding nothing, for the
//! functions that take one.
//!
//! Cargo turns `l10n` on for every dependent once any one does, so the
//! stand-in has only what phrasebook's `Phrases` also has: `Clone`, `Debug`,
//! `PartialEq`, [`Phrases::empty`] and [`Phrases::text`]. Code using just
//! those compiles with the feature on and off:
//!
//! ```
//! use sockel::l10n::Phrases;
//! use yew::prelude::*;
//!
//! let phrases = Phrases::empty();
//! let _ = html! {
//!     <ContextProvider<Phrases> context={phrases.clone()}>{ "…" }</ContextProvider<Phrases>>
//! };
//! // phrasebook's empty handle has no catalogs, and renders the id; the
//! // stand-in says sockel's English message.
//! let next = phrases.text("sockel-pager-next");
//! assert!(&*next == "sockel-pager-next" || &*next == "Next page");
//! ```
//!
//! ## Another language
//!
//! sockel ships English and Swedish. An app in another language translates
//! the `sockel-*` ids its components say in its own catalog, which it adds
//! before [`CATALOG`]. [`ids`] lists the ids this build's features say (cargo
//! builds sockel once, with every feature any dependent turns on), and
//! [`missing`] those a language lacks, for a test:
//!
//! ```
//! # #[cfg(feature = "l10n")] {
//! use phrasebook02::{Catalog, Lang, Source};
//!
//! static APP: Catalog = Catalog::new("app", &[
//!     Source::new(Lang::new("ja"), "sockel-pager-next = 次のページ\n"),
//! ]);
//!
//! let missing = sockel::l10n::missing(Lang::new("ja"), &[&APP]);
//! assert!(!missing.contains(&"sockel-pager-next"));
//! # }
//! ```
//!
//! An id missing in the app's language falls back to the phrasebook's
//! fallback language without a word. [`IDS`] groups every id by the feature
//! whose components say it.

/// The handle components read their words from: phrasebook's.
#[cfg(feature = "l10n")]
pub use phrasebook02::Phrases;
#[cfg(feature = "l10n")]
use phrasebook02::check;
#[cfg(feature = "l10n")]
pub(crate) use phrasebook02::yew023::use_phrases_with;
#[cfg(feature = "l10n")]
pub(crate) use phrasebook02::{Args, args};
#[cfg(feature = "l10n")]
use phrasebookcatalog01::{Catalog, Lang, Source};
#[cfg(feature = "l10n")]
use yew::AttrValue;

#[cfg(not(feature = "l10n"))]
pub use english::Phrases;
#[cfg(not(feature = "l10n"))]
pub(crate) use english::{Args, CATALOG, Msg, Part, args, label, use_phrases_with};

#[cfg(feature = "l10n")]
const SV_SE: Lang = Lang::new("sv-SE");

/// sockel's messages, in English and Swedish, with every id under the
/// `sockel-` prefix.
///
/// sockel's components look their words up in the `Phrases` the app provides
/// with `ContextProvider<Phrases>`, and fall back to these messages for any
/// id the app's phrasebook lacks, or when nothing is provided. A label prop
/// (`close_label`, `save_label`, ...) given on a use wins over both. An app
/// adds this catalog after its own, so its own `sockel-*` translations win:
///
/// ```
/// use phrasebook02::{Lang, Phrasebook};
/// use phrasebookcatalog01::{Catalog, Source};
///
/// const SV_SE: Lang = Lang::new("sv-SE");
///
/// static APP: Catalog = Catalog::new("app", &[
///     Source::new(Lang::EN_US, "title = Hello\n"),
///     Source::new(SV_SE, "title = Hej\n"),
/// ]);
///
/// let book = Phrasebook::builder()
///     .language(Lang::EN_US, "English")
///     .language(SV_SE, "Svenska")
///     .catalog(&APP)
///     .catalog(&sockel::l10n::CATALOG)
///     .build();
/// ```
#[cfg(feature = "l10n")]
pub static CATALOG: Catalog = Catalog::new(
    "sockel",
    &[
        Source::new(Lang::EN_US, include_str!("../locales/en-US.ftl")),
        Source::new(SV_SE, include_str!("../locales/sv-SE.ftl")),
    ],
)
.with_prefix("sockel-");

include!(concat!(env!("OUT_DIR"), "/feature_ids.rs"));

/// The catalog ids the components of this build's features say, sorted.
pub fn ids() -> &'static [&'static str] {
    BUILT
}

/// The ids of [`ids`] that neither `catalogs` nor [`CATALOG`] define in
/// `lang`: what an app in `lang` has left to translate.
#[cfg(feature = "l10n")]
pub fn missing(lang: Lang, catalogs: &[&Catalog]) -> Vec<&'static str> {
    let defined = catalogs
        .iter()
        .copied()
        .chain([&CATALOG])
        .flat_map(|catalog| check::ids(catalog, lang))
        .collect::<std::collections::HashSet<_>>();
    BUILT
        .iter()
        .copied()
        .filter(|id| !defined.contains(*id))
        .collect()
}

/// The label given on a use, else `id`'s message from `phrases`: how a
/// component honours an `Option<AttrValue>` label prop.
#[cfg(feature = "l10n")]
pub(crate) fn label(phrases: &Phrases, given: &Option<AttrValue>, id: &str) -> AttrValue {
    match given {
        Some(given) => given.clone(),
        None => AttrValue::from(phrases.text(id)),
    }
}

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

    pub(crate) static CATALOG: Catalog = Catalog;

    /// sockel's English messages, without the `l10n` feature.
    ///
    /// Its public API is a subset of phrasebook's `Phrases`, which replaces
    /// it when anything turns `l10n` on.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Phrases(());

    /// Cheap to clone, as phrasebook's is.
    impl yew::html::ImplicitClone for Phrases {}

    impl Phrases {
        /// The handle there is: it says sockel's English messages.
        /// Phrasebook's `Phrases::empty` has no catalogs instead, and says
        /// every id as itself.
        pub fn empty() -> Phrases {
            Phrases(())
        }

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

    use super::CATALOG;
    use super::english;

    /// Every English message renders the same through the generated code as
    /// through phrasebook, its variables filled in.
    #[test]
    fn the_generated_english_is_the_catalog_s() {
        let phrases = Phrasebook::builder()
            .language(Lang::EN_US, "English")
            .catalog(&CATALOG)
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

        let ids = check::ids(&CATALOG, Lang::EN_US);
        assert!(ids.len() > 100, "{}", ids.len());
        for id in &ids {
            let expected = phrases.msg(id, &theirs);
            assert_eq!(english::Phrases::empty().msg(id, &ours), expected, "{id}");
            assert!(!expected.contains('{'), "{id}: {expected}");
        }
        assert_eq!(
            &*english::Phrases::empty().text("sockel-nope"),
            "sockel-nope"
        );
    }
}

#[cfg(test)]
#[cfg(feature = "l10n")]
mod catalog_tests {
    use phrasebook02::{Lang, Phrasebook, Phrases, check};
    use yew::prelude::*;

    use super::{CATALOG, SV_SE};
    use crate::{Pager, SaveBar};

    #[derive(Properties, PartialEq)]
    struct Shown {
        phrases: Option<Phrases>,
        label: Option<AttrValue>,
    }

    #[function_component]
    fn Show(props: &Shown) -> Html {
        let bar = html! { <SaveBar dirty=true guard=false label={props.label.clone()} /> };
        match &props.phrases {
            Some(phrases) => html! {
                <ContextProvider<Phrases> context={phrases.clone()}>{ bar }</ContextProvider<Phrases>>
            },
            None => bar,
        }
    }

    fn render(phrases: Option<Phrases>, label: Option<&'static str>) -> String {
        let label = label.map(AttrValue::from);
        futures::executor::block_on(
            yew::LocalServerRenderer::<Show>::with_props(Shown { phrases, label })
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn components_read_the_provided_language_else_english() {
        let book = Phrasebook::builder()
            .language(Lang::EN_US, "English")
            .language(SV_SE, "Svenska")
            .catalog(&CATALOG)
            .build();

        let en = render(None, None);
        assert!(
            en.contains(">Unsaved changes<") && en.contains(">Save<"),
            "{en}"
        );
        let sv = render(Some(book.phrases(SV_SE)), None);
        assert!(
            sv.contains(">Osparade ändringar<") && sv.contains(">Spara<"),
            "{sv}"
        );
        let given = render(Some(book.phrases(SV_SE)), Some("Changed"));
        assert!(
            given.contains(">Changed<") && given.contains(">Spara<"),
            "{given}"
        );
    }

    #[derive(Properties, PartialEq)]
    struct Paged {
        phrases: Option<Phrases>,
        page_label: Option<AttrValue>,
    }

    #[function_component]
    fn ShowPager(props: &Paged) -> Html {
        let pager = html! {
            <Pager page={0} pages={3} on_page={Callback::noop()}
                page_label={props.page_label.clone()} />
        };
        match &props.phrases {
            Some(phrases) => html! {
                <ContextProvider<Phrases> context={phrases.clone()}>{ pager }</ContextProvider<Phrases>>
            },
            None => pager,
        }
    }

    #[test]
    fn a_numbered_page_is_named_in_the_language() {
        let render = |phrases, page_label: Option<&'static str>| {
            let page_label = page_label.map(AttrValue::from);
            futures::executor::block_on(
                yew::LocalServerRenderer::<ShowPager>::with_props(Paged {
                    phrases,
                    page_label,
                })
                .hydratable(false)
                .render(),
            )
        };
        let book = Phrasebook::builder()
            .language(Lang::EN_US, "English")
            .language(SV_SE, "Svenska")
            .catalog(&CATALOG)
            .build();

        let en = render(None, None);
        assert!(
            en.contains("aria-label=\"Page 2\"") && en.contains("aria-label=\"Next page\""),
            "{en}"
        );
        let sv = render(Some(book.phrases(SV_SE)), None);
        assert!(
            sv.contains("aria-label=\"Sida 2\"") && sv.contains("aria-label=\"Nästa sida\""),
            "{sv}"
        );
        let given = render(Some(book.phrases(SV_SE)), Some("Blad"));
        assert!(given.contains("aria-label=\"Blad 2\""), "{given}");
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

    #[cfg(all(feature = "pager", feature = "save-bar"))]
    #[test]
    fn missing_lists_what_a_language_lacks() {
        use phrasebookcatalog01::{Catalog, Lang, Source};

        static APP: Catalog = Catalog::new(
            "app",
            &[Source::new(
                Lang::new("ja"),
                "sockel-pager-next = 次のページ\n",
            )],
        );

        assert!(super::missing(SV_SE, &[]).is_empty());
        let ja = super::missing(Lang::new("ja"), &[&APP]);
        assert!(!ja.contains(&"sockel-pager-next"), "{ja:?}");
        assert!(ja.contains(&"sockel-pager-previous"), "{ja:?}");
        assert!(ja.contains(&"sockel-save-bar-save"), "{ja:?}");
        assert_eq!(ja.len() + 1, super::ids().len());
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
        let phrases = super::Phrases::empty();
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
            crate::manual_title(&super::Phrases::empty(), Some(&manual), "nope", "kick"),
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
