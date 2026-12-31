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

use yew::prelude::*;

use crate::class;
use crate::input::{InputSize, size_class};
pub use crate::listbox_keys::{ListKey, Listbox, option_id};
pub(crate) use crate::listbox_keys::{face_label, group_runs, heading_id, scroll_to, summarize};
use crate::timer::Timer;

/// Forgets a click to `swallow` once a key is let go: the click a browser
/// makes of a key whose press was taken comes with its release or not at
/// all, and the next one is a real one.
#[hook]
pub(crate) fn use_released(swallow: &Rc<RefCell<bool>>) -> Callback<KeyboardEvent> {
    let timer = use_mut_ref(|| None::<Timer>);
    let swallow = swallow.clone();
    Callback::from(move |_: KeyboardEvent| {
        let swallow = swallow.clone();
        *timer.borrow_mut() = Timer::start(0, move || *swallow.borrow_mut() = false);
    })
}

/// The open list's classes: `listbox`, and `placed` once placed.
pub fn listbox(placed: bool) -> Classes {
    classes!(class::LISTBOX, placed.then_some(class::PLACED))
}

/// [`listbox`] at its field's size: `small` or `touch`.
pub(crate) fn listbox_sized(placed: bool, size: InputSize) -> Classes {
    classes!(listbox(placed), size_class(size))
}

/// An option's classes: `listbox-option`, `active` under the keyboard or
/// pointer. Selected and disabled are its `aria-selected` and
/// `aria-disabled`.
pub fn listbox_option(active: bool) -> Classes {
    classes!(class::LISTBOX_OPTION, active.then_some(class::ACTIVE))
}

/// Run `n`'s options under its heading, or by themselves without a group.
pub(crate) fn listbox_group(
    base: &str,
    n: usize,
    group: Option<&AttrValue>,
    options: Vec<Html>,
) -> Html {
    let Some(group) = group else {
        return html! { <>{ for options }</> };
    };
    let heading = heading_id(base, n);
    html! {
        <div class={class::LISTBOX_GROUP} role="group" aria-labelledby={heading.clone()}>
            <div id={heading} class={class::LISTBOX_GROUP_NAME} role="presentation">
                { group.clone() }
            </div>
            { for options }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn active_and_placed_are_modifiers() {
        assert_eq!(names(listbox(false)), [class::LISTBOX]);
        assert_eq!(names(listbox(true)), [class::LISTBOX, class::PLACED]);
        assert_eq!(
            names(listbox_sized(false, InputSize::Regular)),
            [class::LISTBOX]
        );
        assert_eq!(
            names(listbox_sized(true, InputSize::Small)),
            [class::LISTBOX, class::PLACED, class::SMALL]
        );
        assert_eq!(
            names(listbox_sized(false, InputSize::Touch)),
            [class::LISTBOX, class::TOUCH]
        );
        assert_eq!(names(listbox_option(false)), [class::LISTBOX_OPTION]);
        assert_eq!(
            names(listbox_option(true)),
            [class::LISTBOX_OPTION, class::ACTIVE]
        );
        assert_eq!(option_id("sockel-select-3", 2), "sockel-select-3-option-2");
    }
}
