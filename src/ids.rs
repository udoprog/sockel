//! Element ids unique within the page, for `aria-controls` and the like.

use std::sync::atomic::{AtomicUsize, Ordering};
use yew::AttrValue;

static IDS: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn next_id(kind: &str) -> AttrValue {
    AttrValue::from(format!(
        "sockel-{kind}-{}",
        IDS.fetch_add(1, Ordering::Relaxed)
    ))
}
