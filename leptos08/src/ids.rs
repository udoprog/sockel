//! Element ids unique within the page, for `aria-controls` and the like.

use std::sync::atomic::{AtomicUsize, Ordering};

static IDS: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn next_id(kind: &str) -> String {
    format!("sockel-{kind}-{}", IDS.fetch_add(1, Ordering::Relaxed))
}
