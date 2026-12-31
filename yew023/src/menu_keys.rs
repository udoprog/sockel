//! The keyboard, focus and presses of a menu's open list.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent, PointerEvent};

use crate::class;
use crate::listener::Listener;
use crate::roving::{Typeahead, menu_step, printable, typeahead};
use crate::timer::Timer;

/// What the arrow keys, Home, End and type-ahead move between.
const ITEMS: &str = ":is([role=menuitem], [role=menuitemcheckbox], [role=menuitemradio]):not(:disabled, [aria-disabled=true])";

/// What closes the menu when picked: an action, a radio or a single-select
/// listbox's option, not a check, nor an item marked `data-stay`.
const PICKS: &str = ":is([role=menuitem], [role=menuitemradio], [role=listbox]:not([aria-multiselectable=true]) [role=option]):not(:disabled, [aria-disabled=true], [data-stay])";

/// What Tab moves between in a menu that holds fields.
const TABBABLE: &str = "input:not(:disabled), textarea:not(:disabled), select:not(:disabled), button:not(:disabled), a[href], [tabindex]:not([tabindex='-1'])";

/// How long a touch is held to open a context menu, in milliseconds.
const LONG_PRESS_MS: u32 = 500;

/// How far a touch may move and still be a long press, in pixels.
const LONG_PRESS_SLOP: u32 = 10;

fn items_of(list: &Element) -> Vec<HtmlElement> {
    let Ok(found) = list.query_selector_all(ITEMS) else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
        .collect()
}

fn focused(items: &[HtmlElement]) -> Option<usize> {
    let active = web_sys::window()?.document()?.active_element()?;
    items
        .iter()
        .position(|item| AsRef::<Element>::as_ref(item) == &active)
}

/// The label an item is found by in type-ahead.
fn label_of(item: &HtmlElement) -> String {
    item.query_selector(&format!(".{}", class::MENU_ITEM_LABEL))
        .ok()
        .flatten()
        .and_then(|label| label.text_content())
        .or_else(|| item.text_content())
        .unwrap_or_default()
}

/// The item Left or Right goes to among the focused item's `[role=group]`,
/// wrapping: a row of items, such as radios.
fn across(key: &str) -> Option<HtmlElement> {
    let active = web_sys::window()?.document()?.active_element()?;
    let group = active.closest("[role=group]").ok()??;
    let found = group.query_selector_all(ITEMS).ok()?;
    let items: Vec<HtmlElement> = (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
        .collect();
    let at = items
        .iter()
        .position(|item| AsRef::<Element>::as_ref(item) == &active)?;
    let to = if key == "ArrowLeft" {
        at.checked_sub(1).unwrap_or(items.len().saturating_sub(1))
    } else {
        at.checked_add(1)
            .filter(|&to| to < items.len())
            .unwrap_or(0)
    };
    (to != at).then(|| items.get(to).cloned()).flatten()
}

/// Focuses `element` where the page stands.
pub(crate) fn focus_quietly(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    _ = element.focus_with_options(&options);
}

fn is_field(e: &Element) -> bool {
    e.matches("input, textarea, select").unwrap_or(false)
}

/// Whether Tab (Shift+Tab with `back`) has another of the list's own
/// controls to go to: only in a list that holds fields.
fn tabs_within(list: &Element, back: bool) -> bool {
    if !list
        .query_selector("input, textarea, select")
        .is_ok_and(|f| f.is_some())
    {
        return false;
    }
    let Ok(found) = list.query_selector_all(TABBABLE) else {
        return false;
    };
    let shown: Vec<Element> = (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<Element>().ok())
        .filter(|e| {
            let r = e.get_bounding_client_rect();
            r.width() > 0.0 || r.height() > 0.0
        })
        .collect();
    let active = web_sys::window().and_then(|w| w.document()?.active_element());
    let Some(at) = active.and_then(|a| shown.iter().position(|e| *e == a)) else {
        return false;
    };
    if back {
        at > 0
    } else {
        at.saturating_add(1) < shown.len()
    }
}

/// Whether focus is in `list`, or nowhere.
pub(crate) fn focus_in(list: &Element) -> bool {
    let active = web_sys::window().and_then(|w| w.document()?.active_element());
    crate::placement::focus_lost() || active.is_some_and(|a| list.contains(Some(a.as_ref())))
}

/// The keyboard of an open menu's list: arrows, Home, End, type-ahead;
/// Tab closes it and moves on from its opener, unless it moves between the
/// list's own fields and buttons. A focused field keeps its keys. Escape is
/// the popover layer's.
#[derive(Default)]
pub(crate) struct MenuKeys {
    typed: RefCell<Typeahead>,
}

impl MenuKeys {
    /// Handles a key pressed in `list`. Whether it leaves the menu: focus
    /// goes back to the opener, from which the browser's Tab then moves on.
    pub(crate) fn press(&self, list: &Element, e: &KeyboardEvent) -> bool {
        if e.key() == "Tab" {
            return !tabs_within(list, e.shift_key());
        }
        let target = e.target().and_then(|t| t.dyn_into::<Element>().ok());
        if target.is_some_and(|t| is_field(&t)) {
            return false;
        }
        if matches!(e.key().as_str(), "ArrowLeft" | "ArrowRight") {
            if let Some(item) = across(&e.key()) {
                e.prevent_default();
                _ = item.focus();
                if item.has_attribute("data-stay")
                    && item.get_attribute("role").as_deref() == Some("menuitemradio")
                {
                    item.click();
                }
            }
            return false;
        }
        let items = items_of(list);
        let at = focused(&items);
        let next = match menu_step(&e.key(), at, items.len()) {
            Some(next) => Some(next),
            None => {
                let Some(c) = printable(e) else {
                    return false;
                };
                let mut typed = self.typed.borrow_mut();
                // Space activates the item unless a search is under way.
                let Some(query) = typed.push(c, e.time_stamp()) else {
                    drop(typed);
                    // A button does so itself, a link does not.
                    if let Some(link) = at
                        .and_then(|i| items.get(i))
                        .filter(|item| item.tag_name() == "A")
                    {
                        e.prevent_default();
                        link.click();
                    }
                    return false;
                };
                let labels: Vec<_> = items.iter().map(label_of).collect();
                typeahead(&labels, at, query)
            }
        };
        e.prevent_default();
        if let Some(item) = next.and_then(|i| items.get(i)) {
            _ = item.focus();
        }
        false
    }
}

/// Focuses the list's checked radio, else its first item, else (a menu
/// holding only fields) its first control.
pub(crate) fn focus_first(list: &Element) {
    let items = items_of(list);
    let checked = items.iter().find(|i| {
        i.get_attribute("role").as_deref() == Some("menuitemradio")
            && i.get_attribute("aria-checked").as_deref() == Some("true")
    });
    let control = || {
        list.query_selector(TABBABLE)
            .ok()??
            .dyn_into::<HtmlElement>()
            .ok()
    };
    if let Some(item) = checked
        .cloned()
        .or_else(|| items.first().cloned())
        .or_else(control)
    {
        _ = item.focus();
    }
}

/// Whether a click in the list picks something that closes the menu.
pub(crate) fn picks(e: &web_sys::Event) -> bool {
    e.target()
        .and_then(|t| t.dyn_into::<Element>().ok())
        .and_then(|t| t.closest(PICKS).ok().flatten())
        .is_some()
}

/// Where a context menu opens: a point in viewport coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point(pub(crate) i32, pub(crate) i32);

impl Point {
    pub(crate) fn style(self) -> String {
        format!("--menu-x: {}px; --menu-y: {}px;", self.0, self.1)
    }
}

/// A touch being held, which opens a context menu once it is long enough.
#[derive(Default)]
pub(crate) struct LongPress {
    held: RefCell<Option<(Timer, Point)>>,
}

impl LongPress {
    /// Calls `open` with where `e` pressed, once it has been held.
    pub(crate) fn start(&self, e: &PointerEvent, open: impl FnOnce(Point) + 'static) {
        if e.pointer_type() == "touch" {
            let at = Point(e.client_x(), e.client_y());
            let timer = Timer::start(LONG_PRESS_MS, move || open(at));
            *self.held.borrow_mut() = timer.map(|timer| (timer, at));
        }
    }

    pub(crate) fn is_held(&self) -> bool {
        self.held.borrow().is_some()
    }

    pub(crate) fn cancel(&self) {
        self.held.borrow_mut().take();
    }

    /// Cancels it when `e` has moved too far.
    pub(crate) fn moved(&self, e: &PointerEvent) {
        let moved = self.held.borrow().as_ref().is_some_and(|(_, Point(x, y))| {
            e.client_x().abs_diff(*x) > LONG_PRESS_SLOP
                || e.client_y().abs_diff(*y) > LONG_PRESS_SLOP
        });
        if moved {
            self.cancel();
        }
    }
}

/// The press that closed a context menu, until the next press or key. The
/// press comes before its `contextmenu` event, which by then finds the menu
/// closed.
pub(crate) struct ClosingPress {
    latest: Rc<Cell<bool>>,
    _listeners: Vec<Listener>,
}

impl ClosingPress {
    pub(crate) fn new() -> Self {
        let latest = Rc::new(Cell::new(true));
        let document = web_sys::window().and_then(|w| w.document());
        let listeners = document.into_iter().flat_map(|document| {
            ["pointerdown", "keydown"].map(|kind| {
                let latest = latest.clone();
                Listener::new(document.clone().into(), kind, true, move |_| {
                    latest.set(false);
                })
            })
        });
        Self {
            _listeners: listeners.collect(),
            latest,
        }
    }

    /// Whether nothing was pressed since.
    pub(crate) fn is_latest(&self) -> bool {
        self.latest.get()
    }
}

/// Whether a right-click is the context menu's own, not the browser's: a
/// second one, with the menu open or just closed by its press, reaches the
/// browser's. A touch's long press is always its own.
pub(crate) fn takes_right_click(
    disabled: bool,
    open: bool,
    closed_by_press: bool,
    touch: bool,
) -> bool {
    !disabled && (touch || !(open || closed_by_press))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disabled_row_neither_moves_nor_closes() {
        assert!(ITEMS.contains("[aria-disabled=true]"));
        assert!(PICKS.contains("[aria-disabled=true]"));
    }

    #[test]
    fn an_item_marked_stay_moves_but_does_not_close() {
        assert!(PICKS.contains("[data-stay]"));
        assert!(!ITEMS.contains("data-stay"));
    }

    #[test]
    fn tab_reaches_every_control_of_a_field_menu() {
        for part in [
            "input:not(:disabled)",
            "textarea",
            "select",
            "button:not(:disabled)",
            "a[href]",
        ] {
            assert!(TABBABLE.contains(part), "{part}");
        }
    }

    #[test]
    fn a_second_right_click_is_the_browsers() {
        assert!(takes_right_click(false, false, false, false));
        assert!(!takes_right_click(false, true, false, false));
        assert!(!takes_right_click(false, false, true, false));
        // A touch's `contextmenu` can follow the long press that opened it.
        assert!(takes_right_click(false, true, false, true));
        assert!(takes_right_click(false, false, true, true));
        assert!(!takes_right_click(true, false, false, true));
    }
}
