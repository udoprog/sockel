//! A reference to an element of any kind.

use leptos::html::ElementType;
use leptos::prelude::*;
use leptos::tachys::html::node_ref::NodeRefContainer;
use send_wrapper::SendWrapper;
use wasm_bindgen::JsCast;
use web_sys::Element;

type Held = Option<SendWrapper<Element>>;

/// A reference to an element whatever its tag, such as what a `Popover`
/// opens beside: made with [`ElementRef::new`] and given as `node_ref` to an
/// element or a component that takes one, or made from a `NodeRef` or an
/// element.
#[derive(Clone, Copy, Debug, Default)]
pub struct ElementRef {
    kind: Kind,
}

#[derive(Clone, Copy, Debug, Default)]
enum Kind {
    #[default]
    Nothing,
    Filled(RwSignal<Held>),
    Read(Signal<Held>),
}

impl ElementRef {
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: Kind::Filled(RwSignal::new(None)),
        }
    }

    /// The element `read` gives, telling only of another one.
    pub(crate) fn reading(read: impl Fn() -> Held + Send + Sync + 'static) -> Self {
        let element = Memo::new_with_compare(
            move |_| read(),
            |before, now| before.map(Option::as_deref) != now.map(Option::as_deref),
        );
        Self {
            kind: Kind::Read(element.into()),
        }
    }

    /// The element once it is there, followed by what reads it.
    pub fn get(self) -> Option<Element> {
        let held = match self.kind {
            Kind::Nothing => None,
            Kind::Filled(held) => held.try_get().flatten(),
            Kind::Read(held) => held.try_get().flatten(),
        };
        held.map(SendWrapper::take)
    }

    /// The element once it is there, without following it.
    pub fn get_untracked(self) -> Option<Element> {
        untrack(|| self.get())
    }

    /// The element as a `T`, such as `web_sys::HtmlElement`.
    pub fn cast<T: JsCast>(self) -> Option<T> {
        self.get()?.dyn_into().ok()
    }
}

impl<E> From<NodeRef<E>> for ElementRef
where
    E: ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    fn from(node: NodeRef<E>) -> Self {
        Self::reading(move || {
            let element = node.try_get().flatten()?;
            Some(SendWrapper::new(element.unchecked_into()))
        })
    }
}

impl From<Element> for ElementRef {
    fn from(element: Element) -> Self {
        Self {
            kind: Kind::Read(Signal::stored(Some(SendWrapper::new(element)))),
        }
    }
}

impl From<Signal<Option<SendWrapper<Element>>>> for ElementRef {
    fn from(element: Signal<Option<SendWrapper<Element>>>) -> Self {
        Self {
            kind: Kind::Read(element),
        }
    }
}

impl<E: ElementType> NodeRefContainer<E> for ElementRef {
    fn load(self, element: &Element) {
        if let Kind::Filled(held) = self.kind
            && self.get_untracked().as_ref() != Some(element)
        {
            held.try_set(Some(SendWrapper::new(element.clone())));
        }
    }
}
