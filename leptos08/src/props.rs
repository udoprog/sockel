//! Reading props, and the class lists built from them. Props are read with the
//! `try_` calls: the plain ones panic once the app has disposed of a signal it
//! passed.
//!
//! What renders or runs on a change reads a signal before a memo made of it:
//! the other way round, a change that leaves the memo as it was goes unseen.
//! It gets the value, too: a memo that was only tracked follows nothing yet.

use leptos::attr::custom::custom_attribute;
use leptos::html::custom;
use leptos::prelude::*;

use crate::testid::ATTR;

pub(crate) fn get<T>(signal: Signal<T>) -> T
where
    T: Clone + Default + Send + Sync + 'static,
{
    signal.try_get().unwrap_or_default()
}

/// An attribute that is there while `signal` holds.
pub(crate) fn is(signal: Signal<bool>) -> impl Fn() -> bool + Copy + Send + Sync + 'static {
    move || get(signal)
}

pub(crate) fn own<T>(prop: MaybeProp<T>) -> Option<T>
where
    T: Clone + Send + Sync + 'static,
{
    prop.try_get().flatten()
}

/// An attribute that is left out while `prop` is unset.
pub(crate) fn text(
    prop: MaybeProp<String>,
) -> impl Fn() -> Option<String> + Copy + Send + Sync + 'static {
    move || own(prop)
}

/// An ARIA state, `"true"` or `"false"`, left out while `prop` is unset.
pub(crate) fn state(
    prop: MaybeProp<bool>,
) -> impl Fn() -> Option<&'static str> + Copy + Send + Sync + 'static {
    move || own(prop).map(|on| if on { "true" } else { "false" })
}

/// An element whose tag is a prop.
pub(crate) fn tagged(
    tag: &'static str,
    class: impl Fn() -> String + Send + Sync + 'static,
    testid: MaybeProp<String>,
    children: Option<Children>,
) -> impl IntoView {
    custom(tag)
        .class(class)
        .add_any_attr(custom_attribute(ATTR, text(testid)))
        .child(children.map(|children| children()))
}

/// Something in a [`classes!`] list.
pub(crate) trait ClassPart {
    fn add(self, out: &mut String);
}

impl ClassPart for &str {
    fn add(self, out: &mut String) {
        if !self.is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(self);
        }
    }
}

impl ClassPart for String {
    fn add(self, out: &mut String) {
        self.as_str().add(out);
    }
}

impl<T: ClassPart> ClassPart for Option<T> {
    fn add(self, out: &mut String) {
        if let Some(part) = self {
            part.add(out);
        }
    }
}

/// A class list of those parts that are set.
#[allow(unused_macros)]
macro_rules! classes {
    ($($part:expr),* $(,)?) => {{
        let mut out = String::new();
        $($crate::props::ClassPart::add($part, &mut out);)*
        out
    }};
}

/// A slot's view, rendered again whenever a signal it reads changes.
pub(crate) fn live(view: ViewFn) -> impl Fn() -> AnyView + Clone + Send + 'static {
    move || view.run()
}
