//! Translation: how sockel's components get their words from an app's engine.
//!
//! Every word a sockel component shows or announces is a message with an id
//! (`sockel-save-bar-save`) and, for some, named arguments. An app that wants
//! them in its language provides a [`Translator`] with
//! `ContextProvider<Translator>`, wrapping any [`Translate`]. A component asks
//! it first, and says sockel's own English message when there is no translator
//! or it has no message for the id.

use std::any::Any;
use std::borrow::Cow;
use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

#[cfg(feature = "yew023")]
use yew023::html::ImplicitClone;

/// Says sockel's messages: what a translation engine implements.
///
/// It is `Send + Sync`, as a server may render on any thread.
pub trait Translate: Send + Sync {
    /// What `message` asks for in the engine's language, or `None` to leave it
    /// to sockel's own English. One without arguments may be a cached string.
    fn translate(&self, message: &Message<'_>) -> Option<Text>;
}

/// A message a component asks a [`Translate`] for.
#[derive(Clone, Copy, Debug)]
pub struct Message<'a> {
    id: &'a str,
    args: &'a Args<'a>,
}

static NO_ARGS: Args<'static> = Args::new();

impl<'a> Message<'a> {
    /// The message `id`, without arguments.
    pub fn new(id: &'a str) -> Self {
        Self { id, args: &NO_ARGS }
    }

    /// With the arguments `args`.
    #[must_use]
    pub fn with_args(mut self, args: &'a Args<'a>) -> Self {
        self.args = args;
        self
    }

    /// Its id, such as `sockel-save-bar-save`.
    pub fn id(&self) -> &'a str {
        self.id
    }

    /// Its arguments, empty for one without any.
    pub fn args(&self) -> &'a Args<'a> {
        self.args
    }
}

/// A translated text, made from a string of any kind: a `&'static str`, a
/// `String`, or a shared one, which is not copied.
#[derive(Clone)]
pub struct Text {
    repr: Repr,
}

#[derive(Clone)]
enum Repr {
    Static(&'static str),
    Owned(String),
    Shared(Arc<str>),
}

impl Text {
    /// The text.
    pub fn as_str(&self) -> &str {
        match &self.repr {
            Repr::Static(text) => text,
            Repr::Owned(text) => text,
            Repr::Shared(text) => text,
        }
    }
}

impl Deref for Text {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for Text {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Text {}

impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

impl From<&'static str> for Text {
    fn from(text: &'static str) -> Self {
        Self {
            repr: Repr::Static(text),
        }
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self {
            repr: Repr::Owned(text),
        }
    }
}

impl From<Arc<str>> for Text {
    fn from(text: Arc<str>) -> Self {
        Self {
            repr: Repr::Shared(text),
        }
    }
}

impl From<Text> for String {
    fn from(text: Text) -> Self {
        match text.repr {
            Repr::Owned(text) => text,
            _ => text.as_str().to_owned(),
        }
    }
}

impl From<Text> for Arc<str> {
    fn from(text: Text) -> Self {
        match text.repr {
            Repr::Shared(text) => text,
            _ => Arc::from(text.as_str()),
        }
    }
}

/// A [`Translate`], shared: what an app provides to sockel's components with
/// `ContextProvider<Translator>`.
///
/// Two translators are equal when they wrap equal values of the same type, so
/// components re-render when the app switches language.
#[derive(Clone)]
pub struct Translator {
    inner: Arc<dyn DynTranslate>,
}

impl Translator {
    /// Wrap `translate`.
    pub fn new<T>(translate: T) -> Self
    where
        T: Translate + PartialEq + 'static,
    {
        Self {
            inner: Arc::new(translate),
        }
    }

    /// What `message` asks for, if the translator has it.
    pub fn translate(&self, message: &Message<'_>) -> Option<Text> {
        self.inner.translate(message)
    }
}

impl PartialEq for Translator {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner) || self.inner.dyn_eq(other.inner.as_any())
    }
}

#[cfg(feature = "yew023")]
impl ImplicitClone for Translator {}

impl fmt::Debug for Translator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Translator").finish_non_exhaustive()
    }
}

trait DynTranslate: Send + Sync {
    fn translate(&self, message: &Message<'_>) -> Option<Text>;

    fn as_any(&self) -> &dyn Any;

    fn dyn_eq(&self, other: &dyn Any) -> bool;
}

impl<T> DynTranslate for T
where
    T: Translate + PartialEq + 'static,
{
    fn translate(&self, message: &Message<'_>) -> Option<Text> {
        Translate::translate(self, message)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn dyn_eq(&self, other: &dyn Any) -> bool {
        other.downcast_ref::<T>().is_some_and(|other| self == other)
    }
}

/// A message's arguments, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Args<'a> {
    values: Vec<(&'a str, Value<'a>)>,
}

impl<'a> Args<'a> {
    /// No arguments.
    pub const fn new() -> Self {
        Self { values: Vec::new() }
    }

    /// Set the argument `name` to `value`, replacing any earlier value.
    pub fn set(&mut self, name: &'a str, value: impl Into<Value<'a>>) -> &mut Self {
        let value = value.into();
        match self.values.iter_mut().find(|(n, _)| *n == name) {
            Some((_, old)) => *old = value,
            None => self.values.push((name, value)),
        }
        self
    }

    /// With the argument `name` set to `value`.
    pub fn with(mut self, name: &'a str, value: impl Into<Value<'a>>) -> Self {
        self.set(name, value);
        self
    }

    /// The argument `name`.
    pub fn get(&self, name: &str) -> Option<&Value<'a>> {
        self.values
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, value)| value)
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The arguments in the order they were first set.
    pub fn iter(&self) -> impl Iterator<Item = (&'a str, &Value<'a>)> {
        self.values.iter().map(|(name, value)| (*name, value))
    }
}

impl<'a, V> FromIterator<(&'a str, V)> for Args<'a>
where
    V: Into<Value<'a>>,
{
    fn from_iter<I: IntoIterator<Item = (&'a str, V)>>(iter: I) -> Self {
        let mut args = Self::new();
        for (name, value) in iter {
            args.set(name, value);
        }
        args
    }
}

/// An argument's value.
///
/// Made from a text or a number, and read as a [`ValueKind`]. Its
/// [`Display`](fmt::Display) is how sockel's English says it, and what an
/// engine falls back to for a kind it does not know.
#[derive(Clone, Debug, PartialEq)]
pub struct Value<'a> {
    inner: Inner<'a>,
}

#[derive(Clone, Debug, PartialEq)]
enum Inner<'a> {
    Str(Cow<'a, str>),
    Int(i64),
    Float(f64),
}

impl Value<'_> {
    /// What it is.
    pub fn kind(&self) -> ValueKind<'_> {
        match &self.inner {
            Inner::Str(text) => ValueKind::Str(text),
            Inner::Int(n) => ValueKind::Int(*n),
            Inner::Float(n) => ValueKind::Float(*n),
        }
    }
}

/// What a [`Value`] is.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum ValueKind<'a> {
    /// Text.
    Str(&'a str),
    /// A whole number.
    Int(i64),
    /// A number with a fraction, or a whole one too large for an `i64`.
    Float(f64),
}

impl fmt::Display for Value<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.inner {
            Inner::Str(text) => f.write_str(text),
            Inner::Int(n) => n.fmt(f),
            Inner::Float(n) => n.fmt(f),
        }
    }
}

macro_rules! int {
    ($($ty:ty),*) => {$(
        impl From<$ty> for Value<'_> {
            fn from(value: $ty) -> Self {
                Self {
                    inner: Inner::Int(i64::from(value)),
                }
            }
        }
    )*};
}

int!(i8, i16, i32, i64, u8, u16, u32);

macro_rules! wide {
    ($($ty:ty),*) => {$(
        impl From<$ty> for Value<'_> {
            #[allow(clippy::cast_precision_loss)]
            fn from(value: $ty) -> Self {
                let inner = i64::try_from(value).map_or(Inner::Float(value as f64), Inner::Int);
                Self { inner }
            }
        }
    )*};
}

wide!(u64, usize, isize);

impl From<f32> for Value<'_> {
    fn from(value: f32) -> Self {
        Self {
            inner: Inner::Float(f64::from(value)),
        }
    }
}

impl From<f64> for Value<'_> {
    fn from(value: f64) -> Self {
        Self {
            inner: Inner::Float(value),
        }
    }
}

impl<'a> From<&'a str> for Value<'a> {
    fn from(value: &'a str) -> Self {
        Self {
            inner: Inner::Str(Cow::Borrowed(value)),
        }
    }
}

impl<'a> From<&'a String> for Value<'a> {
    fn from(value: &'a String) -> Self {
        Self {
            inner: Inner::Str(Cow::Borrowed(value)),
        }
    }
}

impl From<String> for Value<'_> {
    fn from(value: String) -> Self {
        Self {
            inner: Inner::Str(Cow::Owned(value)),
        }
    }
}

impl<'a> From<Cow<'a, str>> for Value<'a> {
    fn from(value: Cow<'a, str>) -> Self {
        Self {
            inner: Inner::Str(value),
        }
    }
}

/// A catalog in Fluent: its language tag and source, as data for an engine
/// to load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    lang: &'static str,
    ftl: &'static str,
}

impl Source {
    /// The catalog in `lang` (a BCP 47 tag such as `sv-SE`) with the Fluent
    /// source `ftl`.
    pub const fn new(lang: &'static str, ftl: &'static str) -> Self {
        Self { lang, ftl }
    }

    /// The language tag.
    pub const fn lang(&self) -> &'static str {
        self.lang
    }

    /// The Fluent source.
    pub const fn ftl(&self) -> &'static str {
        self.ftl
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(PartialEq)]
    struct Fixed(&'static str);

    impl Translate for Fixed {
        fn translate(&self, message: &Message<'_>) -> Option<Text> {
            let n = message.args().get("n").map(ToString::to_string);
            (message.id() == "a").then(|| format!("{}{}", self.0, n.unwrap_or_default()).into())
        }
    }

    #[test]
    fn what_a_component_holds_crosses_threads() {
        fn crosses<T: Send + Sync>() {}

        crosses::<Translator>();
        crosses::<Text>();
        crosses::<Args<'static>>();
    }

    #[test]
    fn a_translator_says_what_it_has() {
        let t = Translator::new(Fixed("A"));
        assert_eq!(
            t.translate(&Message::new("a").with_args(&Args::new().with("n", 3)))
                .as_deref(),
            Some("A3")
        );
        assert_eq!(t.translate(&Message::new("a")).as_deref(), Some("A"));
        assert_eq!(t.translate(&Message::new("b")), None);
    }

    #[test]
    fn translators_are_equal_by_type_and_value() {
        assert_eq!(Translator::new(Fixed("A")), Translator::new(Fixed("A")));
        assert_ne!(Translator::new(Fixed("A")), Translator::new(Fixed("B")));

        #[derive(PartialEq)]
        struct Other;

        impl Translate for Other {
            fn translate(&self, _: &Message<'_>) -> Option<Text> {
                None
            }
        }

        assert_ne!(Translator::new(Fixed("A")), Translator::new(Other));
    }

    #[test]
    fn arguments_replace_and_keep_their_order() {
        let mut args = Args::new();
        args.set("a", "x").set("b", 2).set("a", u64::MAX);
        let all: Vec<_> = args.iter().map(|(n, v)| (n, v.to_string())).collect();
        assert_eq!(
            all,
            [("a", (u64::MAX as f64).to_string()), ("b", "2".into())]
        );
        assert_eq!(args.get("b").map(Value::kind), Some(ValueKind::Int(2)));
    }

    #[test]
    fn a_shared_text_is_not_copied() {
        let shared: Arc<str> = Arc::from("a");
        let back: Arc<str> = Text::from(shared.clone()).into();
        assert!(Arc::ptr_eq(&shared, &back));
        assert_eq!(Text::from("a"), Text::from(String::from("a")));
        assert_eq!(String::from(Text::from("a")), "a");
    }
}
