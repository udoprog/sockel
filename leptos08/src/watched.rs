//! Follows a closure as an effect that renders it does, for tests: they run
//! as a server, which has no effects.

use std::sync::{Arc, PoisonError, RwLock, RwLockWriteGuard, Weak};

use leptos::reactive::graph::{
    AnySource, AnySubscriber, ReactiveNode, Source, Subscriber, WithObserver,
};

#[derive(Default)]
struct Node {
    dirty: bool,
    sources: Vec<AnySource>,
}

#[derive(Default)]
struct Watching {
    node: RwLock<Node>,
}

impl Watching {
    fn lock(&self) -> RwLockWriteGuard<'_, Node> {
        self.node.write().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ReactiveNode for Watching {
    fn mark_dirty(&self) {
        self.lock().dirty = true;
    }

    fn mark_check(&self) {}

    fn mark_subscribers_check(&self) {}

    fn update_if_necessary(&self) -> bool {
        if std::mem::take(&mut self.lock().dirty) {
            return true;
        }
        let sources = self.lock().sources.clone();
        sources.iter().any(ReactiveNode::update_if_necessary)
    }
}

impl Subscriber for Watching {
    fn add_source(&self, source: AnySource) {
        self.lock().sources.push(source);
    }

    fn clear_sources(&self, subscriber: &AnySubscriber) {
        let sources = std::mem::take(&mut self.lock().sources);
        for source in sources {
            source.remove_subscriber(subscriber);
        }
    }
}

/// A closure and what it gave when it last ran.
pub(crate) struct Watched<F, T> {
    watching: Arc<Watching>,
    read: F,
    shown: T,
}

impl<F, T> Watched<F, T>
where
    F: Fn() -> T,
{
    pub(crate) fn new(read: F) -> Self {
        let watching = Arc::<Watching>::default();
        let shown = subscriber(&watching).with_observer(&read);
        Self {
            watching,
            read,
            shown,
        }
    }

    /// What it shows after a change: what it gave before, unless it hears of
    /// the change.
    pub(crate) fn shown(&mut self) -> &T {
        let subscriber = subscriber(&self.watching);
        if subscriber.with_observer(|| subscriber.update_if_necessary()) {
            subscriber.clear_sources(&subscriber);
            self.shown = subscriber.with_observer(&self.read);
        }
        &self.shown
    }
}

fn subscriber(watching: &Arc<Watching>) -> AnySubscriber {
    let weak: Weak<dyn Subscriber + Send + Sync> = Arc::downgrade(watching) as _;
    AnySubscriber(Arc::as_ptr(watching) as usize, weak)
}
