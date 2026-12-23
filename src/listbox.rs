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
use crate::roving::{self, Typeahead, typeahead};
use crate::timer::Timer;

/// How far PageUp and PageDown move.
pub(crate) const LISTBOX_PAGE: usize = 10;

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

/// The id of option `index` of the list whose ids start with `base`.
pub fn option_id(base: &str, index: usize) -> String {
    format!("{base}-option-{index}")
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

/// `rows` (an option's index and its group) in runs of one group (`None`:
/// those of no group), in order.
pub(crate) fn group_runs<'a>(
    rows: impl IntoIterator<Item = (usize, Option<&'a AttrValue>)>,
) -> Vec<(Option<&'a AttrValue>, Vec<usize>)> {
    let mut runs: Vec<(Option<&AttrValue>, Vec<usize>)> = Vec::new();
    for (i, group) in rows {
        match runs.last_mut() {
            Some((g, run)) if *g == group => run.push(i),
            _ => runs.push((group, vec![i])),
        }
    }
    runs
}

/// The id of the heading of run `n` of the list whose ids start with `base`.
pub(crate) fn heading_id(base: &str, n: usize) -> String {
    format!("{base}-group-{n}")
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

/// A combobox face's accessible name: its `label` and what it shows.
pub(crate) fn face_label(label: Option<&AttrValue>, value: Option<&str>) -> Option<AttrValue> {
    let label = label?;
    Some(match value {
        Some(value) => format!("{label}: {value}").into(),
        None => label.clone(),
    })
}

/// What a key did to an open list, as [`Listbox::key`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ListKey {
    /// The active option moved (or the key was taken and nothing moved).
    Moved,
    /// Pick this option.
    Pick(usize),
    /// Not a key for the list.
    Ignored,
}

/// The active option of a list and the letters typed to find one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listbox {
    active: Option<usize>,
    typed: Typeahead,
    scroll: bool,
}

impl Listbox {
    pub fn active(&self) -> Option<usize> {
        self.active
    }

    /// Make `index` active, as a pointer over it does (no scrolling).
    /// Whether it changed.
    pub fn hover(&mut self, index: usize) -> bool {
        let changed = self.active != Some(index);
        self.active = Some(index);
        changed
    }

    /// Make `index` active and scroll to it.
    pub fn set(&mut self, index: Option<usize>) {
        self.active = index;
        self.scroll = true;
    }

    /// Move `step` places among `pickable`, stopping at either end; from
    /// none, to the first (or the last, stepping back).
    pub fn step(&mut self, pickable: &[usize], step: isize) {
        let next = roving::clamped(self.position(pickable), pickable.len(), step);
        self.set(next.and_then(|i| pickable.get(i).copied()));
    }

    /// Move `step` places among `pickable` as in a grid: a step past either
    /// end stays put.
    pub(crate) fn step_within(&mut self, pickable: &[usize], step: isize) {
        let next = roving::within(self.position(pickable), pickable.len(), step);
        self.set(next.and_then(|i| pickable.get(i).copied()));
    }

    /// Make the first (or `last`) of `pickable` active.
    pub fn go_to_end(&mut self, pickable: &[usize], last: bool) {
        self.active = None;
        self.step(pickable, if last { -1 } else { 1 });
    }

    /// Keep the active option one of `pickable`, else the first of them.
    pub fn settle(&mut self, pickable: &[usize]) {
        if !self.active.is_some_and(|a| pickable.contains(&a)) {
            self.go_to_end(pickable, false);
        }
    }

    /// Type `c` at `now` (ms) and move to the next of `pickable` whose
    /// label (`labels[i]`, by index in the whole list) starts with what was
    /// typed, as a [`crate::Menu`]'s type-ahead does. A Space only
    /// continues a search.
    pub fn typeahead(&mut self, pickable: &[usize], labels: &[&str], c: char, now: f64) {
        let position = self.position(pickable);
        let Some(query) = self.typed.push(c, now) else {
            return;
        };
        let names: Vec<String> = pickable
            .iter()
            .map(|&i| labels.get(i).copied().unwrap_or_default().to_owned())
            .collect();
        if let Some(&found) = typeahead(&names, position, query).and_then(|i| pickable.get(i)) {
            self.set(Some(found));
        }
    }

    /// Read `key` (`alt` held) at `now` (ms) on an open list. Typing is the
    /// caller's, by [`Listbox::typeahead`] or a filter: Space is
    /// [`ListKey::Ignored`] while a type-ahead search is under way.
    pub fn key(&mut self, key: &str, alt: bool, pickable: &[usize], now: f64) -> ListKey {
        let page = LISTBOX_PAGE as isize;
        match key {
            "ArrowDown" => self.step(pickable, 1),
            "ArrowUp" if alt => return self.active.map_or(ListKey::Moved, ListKey::Pick),
            "ArrowUp" => self.step(pickable, -1),
            "PageDown" => self.step(pickable, page),
            "PageUp" => self.step(pickable, page.saturating_neg()),
            "Home" | "End" => self.go_to_end(pickable, key == "End"),
            " " if self.typed.typing(now) => return ListKey::Ignored,
            "Enter" | " " => return self.active.map_or(ListKey::Moved, ListKey::Pick),
            _ => return ListKey::Ignored,
        }
        ListKey::Moved
    }

    /// Whether the active option moved by keyboard since the last call, so
    /// it should be scrolled into view.
    pub fn take_scroll(&mut self) -> bool {
        std::mem::take(&mut self.scroll)
    }

    /// Scrolls the active option of the list whose ids start with `base`
    /// into view when it moved by keyboard since the last call
    /// ([`Listbox::take_scroll`]); for a caller's `rendered`.
    pub fn scroll_active(&mut self, base: &str) {
        if self.take_scroll()
            && let Some(active) = self.active
        {
            crate::select::scroll_to(&option_id(base, active));
        }
    }

    fn position(&self, pickable: &[usize]) -> Option<usize> {
        self.active
            .and_then(|active| pickable.iter().position(|&i| i == active))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Options 0 to 5 with 2 disabled.
    const PICKABLE: [usize; 5] = [0, 1, 3, 4, 5];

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

    #[test]
    fn steps_over_what_cannot_be_picked_and_stops_at_the_ends() {
        let mut list = Listbox::default();
        list.step(&PICKABLE, 1);
        assert_eq!(list.active(), Some(0));
        list.step(&PICKABLE, -1);
        assert_eq!(list.active(), Some(0));
        list.step(&PICKABLE, 2);
        assert_eq!(list.active(), Some(3));
        list.step(&PICKABLE, 10);
        assert_eq!(list.active(), Some(5));
        assert!(list.take_scroll());
        assert!(!list.take_scroll());
        // Nothing moved since: no scroll, nothing asked of the page.
        list.scroll_active("sockel-select-1");
        list.step(&PICKABLE, -1);
        assert_eq!(list.active(), Some(4));
        let mut none = Listbox::default();
        none.step(&PICKABLE, -1);
        assert_eq!(none.active(), Some(5));
    }

    #[test]
    fn keys_move_and_pick() {
        let mut list = Listbox::default();
        assert_eq!(list.key("End", false, &PICKABLE, 0.0), ListKey::Moved);
        assert_eq!(list.active(), Some(5));
        assert_eq!(list.key("Home", false, &PICKABLE, 0.0), ListKey::Moved);
        assert_eq!(list.key("ArrowDown", false, &PICKABLE, 0.0), ListKey::Moved);
        assert_eq!(list.key("ArrowDown", false, &PICKABLE, 0.0), ListKey::Moved);
        assert_eq!(list.active(), Some(3));
        assert_eq!(list.key("PageUp", false, &PICKABLE, 0.0), ListKey::Moved);
        assert_eq!(list.active(), Some(0));
        assert_eq!(list.key("Enter", false, &PICKABLE, 0.0), ListKey::Pick(0));
        assert_eq!(list.key(" ", false, &PICKABLE, 0.0), ListKey::Pick(0));
        assert_eq!(list.key("ArrowUp", true, &PICKABLE, 0.0), ListKey::Pick(0));
        assert_eq!(list.key("x", false, &PICKABLE, 0.0), ListKey::Ignored);
        assert_eq!(
            Listbox::default().key("Enter", false, &[], 0.0),
            ListKey::Moved
        );
    }

    #[test]
    fn typeahead_skips_disabled_options_and_resets_after_a_pause() {
        let labels = ["Apple", "Banana", "Blueberry", "Cherry", "Bramble", "Date"];
        let mut list = Listbox::default();
        list.typeahead(&PICKABLE, &labels, 'b', 0.0);
        assert_eq!(list.active(), Some(1));
        // Blueberry (2) is disabled: the next B is Bramble.
        list.typeahead(&PICKABLE, &labels, 'b', 100.0);
        assert_eq!(list.active(), Some(4));
        list.typeahead(&PICKABLE, &labels, 'd', 2000.0);
        assert_eq!(list.active(), Some(5));
        list.typeahead(&PICKABLE, &labels, 'z', 3000.0);
        assert_eq!(list.active(), Some(5));
    }

    #[test]
    fn space_continues_a_search_and_picks_otherwise() {
        let labels = ["New Delhi", "Newark", "New York", "Oslo"];
        let pickable = [0, 1, 2, 3];
        let mut list = Listbox::default();
        for (n, c) in "new y".chars().enumerate() {
            let now = n as f64 * 100.0;
            if list.key(&c.to_string(), false, &pickable, now) == ListKey::Ignored {
                list.typeahead(&pickable, &labels, c, now);
            }
        }
        assert_eq!(list.active(), Some(2));
        assert_eq!(list.key(" ", false, &pickable, 450.0), ListKey::Ignored);
        assert_eq!(list.key(" ", false, &pickable, 2000.0), ListKey::Pick(2));
    }

    #[test]
    fn the_face_is_named_by_its_label_and_value() {
        let label = AttrValue::Static("City");
        assert_eq!(face_label(None, Some("Oslo")), None);
        assert_eq!(face_label(Some(&label), None).as_deref(), Some("City"));
        assert_eq!(
            face_label(Some(&label), Some("Oslo")).as_deref(),
            Some("City: Oslo")
        );
    }

    #[test]
    fn settles_on_the_first_when_the_active_is_filtered_out() {
        let mut list = Listbox::default();
        list.set(Some(4));
        list.settle(&[1, 4]);
        assert_eq!(list.active(), Some(4));
        list.settle(&[1, 3]);
        assert_eq!(list.active(), Some(1));
        list.settle(&[]);
        assert_eq!(list.active(), None);
    }
}
