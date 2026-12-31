//! An executor for tests which render, as on a server: tested beside an app
//! for the browser, Leptos spawns their effects.

use std::pin::Pin;

use any_spawner::{CustomExecutor, Executor};

/// Runs no effects.
struct Idle;

impl CustomExecutor for Idle {
    fn spawn(&self, _: Pin<Box<dyn Future<Output = ()> + Send>>) {}
    fn spawn_local(&self, _: Pin<Box<dyn Future<Output = ()>>>) {}
    fn poll_local(&self) {}
}

pub(crate) fn init() {
    // Fails when an earlier test has set it.
    let _ = Executor::init_custom_executor(Idle);
}
