//! What the clones of a handle share, and how they tell a component of a
//! change. A handle is in signals and callbacks, which Leptos has on any
//! thread, so it can be too.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use send_wrapper::SendWrapper;

/// A value its clones share, compared by identity.
pub(crate) struct Held<T> {
    cell: Arc<Mutex<T>>,
}

impl<T> Held<T> {
    pub(crate) fn new(value: T) -> Self {
        Self {
            cell: Arc::new(Mutex::new(value)),
        }
    }

    /// The value, which nothing may ask for again until this is dropped.
    pub(crate) fn lock(&self) -> MutexGuard<'_, T> {
        self.cell.lock().unwrap_or_else(PoisonError::into_inner)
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
        Arc::ptr_eq(&self.cell, &other.cell)
    }
}

impl<T> Eq for Held<T> {}

/// Tells a component that what it shows has changed, on the thread it is on.
#[derive(Clone)]
pub(crate) struct Tell {
    f: Arc<SendWrapper<Box<dyn Fn()>>>,
}

impl Tell {
    pub(crate) fn new(f: impl Fn() + 'static) -> Self {
        Self {
            f: Arc::new(SendWrapper::new(Box::new(f))),
        }
    }

    /// Whether it can tell from here: only on the component's thread.
    pub(crate) fn reaches(&self) -> bool {
        self.f.valid()
    }

    pub(crate) fn now(&self) {
        if self.reaches() {
            (self.f)();
        }
    }
}

/// What an app shares a recording in.
#[cfg(feature = "cast-player")]
pub(crate) type CastRef = Arc<crate::Cast>;
