//! What only a browser has: elements, timers and listeners, which may not
//! leave their thread. A server renders on many, so it never makes any.

use leptos::prelude::*;
use leptos::task::{spawn_local, tick};
use send_wrapper::SendWrapper;

/// A place for something of the browser's, empty on a server.
pub(crate) struct Local<T: 'static> {
    held: StoredValue<Option<SendWrapper<T>>>,
}

impl<T> Clone for Local<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Local<T> {}

impl<T> Local<T> {
    pub(crate) fn empty() -> Self {
        Self {
            held: StoredValue::new(None),
        }
    }

    /// With what `make` gives, which is not asked on a server.
    pub(crate) fn new(make: impl FnOnce() -> T) -> Self {
        let made = cfg!(target_arch = "wasm32").then(|| SendWrapper::new(make()));
        Self {
            held: StoredValue::new(made),
        }
    }

    /// Sets it, giving back what it held.
    pub(crate) fn put(self, value: Option<T>) -> Option<T> {
        if !cfg!(target_arch = "wasm32") {
            return None;
        }
        let value = value.map(SendWrapper::new);
        self.held
            .try_update_value(|held| std::mem::replace(held, value))
            .flatten()
            .map(SendWrapper::take)
    }

    pub(crate) fn take(self) -> Option<T> {
        self.put(None)
    }
}

impl<T: Clone> Local<T> {
    pub(crate) fn get(self) -> Option<T> {
        self.held
            .try_with_value(|held| held.as_ref().map(|held| (**held).clone()))
            .flatten()
    }
}

/// Keeps `guard` until the effect it is called in runs again, or its owner
/// goes.
pub(crate) fn hold<T: 'static>(guard: T) {
    let guard = SendWrapper::new(guard);
    on_cleanup(move || drop(guard));
}

/// Calls `f` once what has changed is rendered.
pub(crate) fn after_render(f: impl FnOnce() + 'static) {
    spawn_local(async move {
        tick().await;
        f();
    });
}
