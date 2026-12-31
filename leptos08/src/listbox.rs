//! Listbox: the keyboard side of a list of options that never take focus
//! (`style/_listbox.scss`).
//!
//! What has focus (a [`crate::Select`]'s face, a search field) names the
//! active option with `aria-activedescendant`. Options are known by their
//! index in the caller's list; the caller says which can be moved to, in
//! order (`pickable`: those shown and not disabled), renders each with
//! [`option_id`] and [`listbox_option`], and scrolls the active one into
//! view when [`Listbox::take_scroll`] says it moved by keyboard.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;

use crate::class;
use crate::input::{InputSize, size_class};
pub use crate::listbox_keys::{ListKey, Listbox, option_id};
pub(crate) use crate::listbox_keys::{face_label, group_runs, heading_id, summarize};
use crate::local::{Local, after_render};
use crate::timer::Timer;

/// Forgets a click to `swallow` once a key is let go: the click a browser
/// makes of a key whose press was taken comes with its release or not at
/// all, and the next one is a real one.
pub(crate) fn use_released(
    swallow: StoredValue<bool>,
) -> impl Fn(KeyboardEvent) + Copy + Send + Sync + 'static {
    let timer = Local::new(|| Rc::new(RefCell::new(None::<Timer>)));
    move |_| {
        if let Some(timer) = timer.get() {
            *timer.borrow_mut() = Timer::start(0, move || {
                swallow.try_set_value(false);
            });
        }
    }
}

/// Scrolls the active option of the list whose ids start with `base` into
/// view whenever it moved by keyboard while `open`.
pub(crate) fn use_scroll(state: RwSignal<Listbox>, base: Signal<String>, open: Signal<bool>) {
    Effect::new(move |_| {
        state.track();
        if open.get() {
            after_render(move || {
                let base = base.try_get_untracked().unwrap_or_default();
                state.try_update_untracked(|state| state.scroll_active(&base));
            });
        }
    });
}

/// The open list's classes: `listbox`, and `placed` once placed.
pub fn listbox(placed: bool) -> String {
    classes!(class::LISTBOX, placed.then_some(class::PLACED))
}

/// [`listbox`] at its field's size: `small` or `touch`.
pub(crate) fn listbox_sized(placed: bool, size: InputSize) -> String {
    classes!(listbox(placed), size_class(size))
}

/// An option's classes: `listbox-option`, `active` under the keyboard or
/// pointer. Selected and disabled are its `aria-selected` and
/// `aria-disabled`.
pub fn listbox_option(active: bool) -> String {
    classes!(class::LISTBOX_OPTION, active.then_some(class::ACTIVE))
}

/// Run `n`'s options under its heading, or by themselves without a group.
pub(crate) fn listbox_group(
    base: &str,
    n: usize,
    group: Option<String>,
    options: Vec<AnyView>,
) -> AnyView {
    let Some(group) = group else {
        return options.into_any();
    };
    let heading = heading_id(base, n);
    let labelledby = heading.clone();
    view! {
        <div class=class::LISTBOX_GROUP role="group" aria-labelledby=labelledby>
            <div id=heading class=class::LISTBOX_GROUP_NAME role="presentation">{group}</div>
            {options}
        </div>
    }
    .into_any()
}
