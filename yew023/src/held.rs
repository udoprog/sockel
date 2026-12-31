//! What the clones of a handle share, and how they tell a component of a
//! change. Yew's components keep to one thread, so it does too.

use std::cell::{RefCell, RefMut};
use std::rc::Rc;

/// A value its clones share, compared by identity.
pub(crate) struct Held<T> {
    cell: Rc<RefCell<T>>,
}

impl<T> Held<T> {
    pub(crate) fn new(value: T) -> Self {
        Self {
            cell: Rc::new(RefCell::new(value)),
        }
    }

    /// The value, which nothing may ask for again until this is dropped.
    pub(crate) fn lock(&self) -> RefMut<'_, T> {
        self.cell.borrow_mut()
    }
}

impl<T> Clone for Held<T> {
    fn clone(&self) -> Self {
        Self {
            cell: self.cell.clone(),
        }
    }
}

impl<T: Default> Default for Held<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> PartialEq for Held<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.cell, &other.cell)
    }
}

impl<T> Eq for Held<T> {}

/// Tells a component that what it shows has changed.
#[derive(Clone)]
pub(crate) struct Tell {
    f: Rc<dyn Fn()>,
}

impl Tell {
    pub(crate) fn new(f: impl Fn() + 'static) -> Self {
        Self { f: Rc::new(f) }
    }

    /// Whether it can tell from here: always, on the one thread.
    pub(crate) fn reaches(&self) -> bool {
        true
    }

    pub(crate) fn now(&self) {
        (self.f)();
    }
}

/// What an app shares a recording in.
#[cfg(feature = "cast-player")]
pub(crate) type CastRef = Rc<crate::Cast>;
