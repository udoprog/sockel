//! The room an `AppShell`'s top bar has for the sections of a `BottomNav`.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    Element, HtmlElement, MutationObserver, MutationObserverInit, NodeList, ResizeObserver,
};

use crate::class;
use crate::overflow::{Room, pixels};

/// How far a section's width may be off between two measurements.
const SLACK: f64 = 0.02;

/// Kept free in the bar, more than the widths' rounding adds up to.
const SPARE: f64 = 0.25;

/// What each item keeps in a top bar too narrow even for those that never go
/// behind More: its icon and the start of its name.
const LEAST: f64 = 64.0;

/// Styles added to elements, whose own are back when dropped: what is
/// measured in between is never painted.
struct Probe(Vec<(Element, Option<String>)>);

impl Probe {
    fn style(&mut self, element: &Element, style: &str) {
        let own = element.get_attribute("style");
        let added = match &own {
            Some(own) => format!("{own}; {style}"),
            None => style.to_owned(),
        };
        _ = element.set_attribute("style", &added);
        self.0.push((element.clone(), own));
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        for (element, own) in &self.0 {
            _ = match own {
                Some(own) => element.set_attribute("style", own),
                None => element.remove_attribute("style"),
            };
        }
    }
}

fn elements(list: &NodeList) -> Vec<Element> {
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into().ok())
        .collect()
}

fn width(element: &Element) -> f64 {
    element.get_bounding_client_rect().width()
}

/// The room in a top bar `frame` wide for its sections: the width they have
/// in the middle of it, between two sides as wide as the wider of `sides`
/// needs, and the width they have where each side takes only its own.
fn middle_and_most(frame: f64, sides: [f64; 2]) -> (f64, f64) {
    let [start, end] = sides;
    (frame - 2.0 * start.max(end), frame - start - end)
}

/// What `sides` keep once they give up `short` in all, the wider one first.
fn give([start, end]: [f64; 2], short: f64) -> [f64; 2] {
    let short = short.max(0.0);
    let wider = start.max(end);
    let rest = (short - wider).max(0.0);
    let [first, second] = [(wider - short).max(0.0), (start.min(end) - rest).max(0.0)];
    if start > end {
        [first, second]
    } else {
        [second, first]
    }
}

/// The custom properties of the shell's frame that keep room for `start` and
/// `end` (`style/_shell.scss`).
const SIDES: [&str; 2] = ["--app-shell-start-min", "--app-shell-end-min"];

/// A [`BottomNav`] in an [`AppShell`], and what its room depends on.
#[derive(Clone, PartialEq)]
pub(crate) struct Bar {
    nav: Element,
    frame: Element,
    slot: Element,
    start: Element,
    end: Element,
    list: Element,
    /// The sections' entries, then More's where there is one.
    entries: Vec<Element>,
}

impl Bar {
    pub(crate) fn of(nav: &Element) -> Option<Self> {
        let closest = |class: &str| nav.closest(&format!(".{class}")).ok().flatten();
        let frame = closest(class::APP_SHELL_FRAME)?;
        let side = |class: &str| {
            let side = frame.query_selector(&format!(":scope > * > .{class}"));
            side.ok().flatten()
        };
        let list = nav.first_element_child()?;
        Some(Self {
            nav: nav.clone(),
            slot: closest(class::APP_SHELL_NAV)?,
            start: side(class::APP_SHELL_START)?,
            end: side(class::APP_SHELL_END)?,
            entries: elements(&list.query_selector_all(":scope > li").ok()?),
            frame,
            list,
        })
    }

    /// What its sections, the first entries, have room for, `pinned` the ones
    /// always shown; none where the navigation is not in the top bar but at
    /// the bottom.
    ///
    /// The sections stay in the middle of the bar while the pinned ones and
    /// More fit there, each side keeping the room the wider of `start` and
    /// `end` needs. Where they do not, each side keeps only its own. What a
    /// side needs is what is left of it with no width to fill, as a title
    /// there may still be cut short. Everything is measured as if no section
    /// had any room, so nothing depends on which of them show.
    pub(crate) fn room(&self, pinned: &[bool]) -> Option<Room> {
        let window = web_sys::window()?;
        let style = |element: &Element| window.get_computed_style(element).ok().flatten();

        // `start`, `nav` and `end` side by side: the top bar.
        let columns = style(&self.frame)?
            .get_property_value("grid-template-columns")
            .ok()?;
        if columns.split_whitespace().count() != 3 {
            return None;
        }
        let gap = pixels(&style(&self.list)?, "column-gap");
        let sides = [&self.start, &self.end];
        let paddings = sides.map(|side| {
            style(side).map_or(0.0, |s| {
                pixels(&s, "padding-left") + pixels(&s, "padding-right")
            })
        });
        // A share of no width is none, which would squeeze a button as if it
        // could be cut short. Only what clips its content can.
        let shares = |element: &Element| {
            style(element).is_some_and(|s| {
                let is = |name, test: fn(&str) -> bool| {
                    s.get_property_value(name).is_ok_and(|v| test(&v))
                };
                is("max-width", |v| v.contains('%')) && is("overflow-x", |v| v == "visible")
            })
        };
        let shares: Vec<Element> = sides
            .iter()
            .filter_map(|side| side.query_selector_all("*").ok())
            .flat_map(|list| elements(&list))
            .filter(shares)
            .collect();

        let mut probe = Probe(Vec::new());
        for side in sides {
            probe.style(
                side,
                "max-width: 0; padding: 0; justify-content: flex-start",
            );
        }
        for element in &shares {
            probe.style(element, "max-width: none");
        }
        probe.style(&self.list, "width: 0");
        for entry in &self.entries {
            probe.style(entry, "flex: none; width: max-content");
        }

        let side = |side: &Element, padding: f64| match side.scroll_width() {
            0 if side.first_element_child().is_none() => 0.0,
            // Rounded, perhaps down.
            content => f64::from(content) + 0.5 + padding,
        };
        let [start, end] = paddings;
        let needs = [side(&self.start, start), side(&self.end, end)];
        let beside = width(&self.slot) - width(&self.nav) + SPARE;
        let (inside, most) = middle_and_most(width(&self.frame) - beside, needs);
        let room = Room {
            items: self.entries.iter().take(pinned.len()).map(width).collect(),
            gap,
            more: self.entries.get(pinned.len()).map_or(0.0, width),
            inside,
            most,
            slack: SLACK,
        };
        drop(probe);

        // The sections keep the least they need from sides that leave less.
        let shown = room.fit(pinned);
        let items = shown.iter().filter(|shown| **shown).count();
        let items = items.saturating_add(usize::from(shown.contains(&false)));
        let least = LEAST * items as f64;
        self.keep(give(needs, least - room.most));
        Some(Room {
            most: room.most.max(least),
            ..room
        })
    }

    /// Keeps the widths of `start` and `end` in the bar's grid.
    fn keep(&self, sides: [f64; 2]) {
        let Some(frame) = self.frame.dyn_ref::<HtmlElement>() else {
            return;
        };
        for (name, side) in SIDES.into_iter().zip(sides) {
            _ = frame.style().set_property(name, &format!("{side}px"));
        }
    }

    fn release(&self) {
        let Some(frame) = self.frame.dyn_ref::<HtmlElement>() else {
            return;
        };
        for name in SIDES {
            _ = frame.style().remove_property(name);
        }
    }
}

/// Calls back when a [`Bar`] or what is in it changes size, before the next
/// paint.
pub(crate) struct Watch {
    pub(crate) bar: Bar,
    resizes: ResizeObserver,
    changes: MutationObserver,
    _callback: Closure<dyn FnMut()>,
}

impl Watch {
    pub(crate) fn new(bar: Bar, changed: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::<dyn FnMut()>::new(changed);
        let function = callback.as_ref().unchecked_ref();
        let resizes = ResizeObserver::new(function).ok()?;
        resizes.observe(&bar.frame);
        // A font that loads.
        for entry in &bar.entries {
            resizes.observe(entry);
        }
        // `start` and `end` keep their boxes whatever is in them, and so does
        // an entry whose name is cut short. The entries' classes say which of
        // them show, which nothing depends on.
        let changes = MutationObserver::new(function).ok()?;
        let init = MutationObserverInit::new();
        init.set_child_list(true);
        init.set_subtree(true);
        init.set_character_data(true);
        changes.observe_with_options(&bar.list, &init).ok()?;
        init.set_attribute_filter(&web_sys::js_sys::Array::of1(&"class".into()));
        for side in [&bar.start, &bar.end] {
            changes.observe_with_options(side, &init).ok()?;
        }
        Some(Self {
            bar,
            resizes,
            changes,
            _callback: callback,
        })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.resizes.disconnect();
        self.changes.disconnect();
        self.bar.release();
    }
}

/// Whether a [`Bar`] is to be measured.
#[derive(Default)]
pub(crate) struct Measured {
    /// Which sections it was last measured with as pinned; `None` once
    /// anything else its room depends on has changed.
    pinned: Option<Vec<bool>>,
}

impl Measured {
    pub(crate) fn changed(&mut self) {
        self.pinned = None;
    }

    /// Whether it is due with these `pinned`, and from then on is not.
    pub(crate) fn due(&mut self, pinned: &[bool]) -> bool {
        if self.pinned.as_deref() == Some(pinned) {
            return false;
        }
        self.pinned = Some(pinned.to_vec());
        true
    }
}

fn is_shown(element: &Element) -> bool {
    let visibility = web_sys::window()
        .and_then(|w| w.get_computed_style(element).ok().flatten())
        .and_then(|s| s.get_property_value("visibility").ok());
    element.get_client_rects().length() > 0 && visibility.is_some_and(|v| v == "visible")
}

/// Gives the focus of an entry of the bar that went out of it to the last
/// one still there: More when it is a section's, else the last section.
pub(crate) fn move_focus(from: &Element) {
    let Ok(Some(entry)) = from.closest(&format!(".{}", class::BOTTOM_NAV_ENTRY)) else {
        return;
    };
    if is_shown(&entry) {
        return;
    }
    let Some(list) = entry.parent_element() else {
        return;
    };
    let Ok(entries) = list.query_selector_all(":scope > li") else {
        return;
    };
    let item = elements(&entries)
        .into_iter()
        .rfind(is_shown)
        .and_then(|e| e.first_element_child())
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());
    if let Some(item) = item {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        _ = item.focus_with_options(&options);
    }
}

/// Where More is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    TopBar,
    BottomBar,
    /// Nothing is behind it.
    Gone,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_is_measured_again_only_once_something_changed() {
        let mut measured = Measured::default();
        assert!(measured.due(&[true, false]));
        assert!(!measured.due(&[true, false]));
        assert!(measured.due(&[true, true]));
        assert!(!measured.due(&[true, true]));
        measured.changed();
        assert!(measured.due(&[true, true]));
        assert!(!measured.due(&[true, true]));
    }

    #[test]
    fn the_sections_leave_the_middle_for_the_room_the_narrower_side_has() {
        assert_eq!(middle_and_most(800.0, [16.0, 148.0]), (504.0, 636.0));
        assert_eq!(middle_and_most(800.0, [148.0, 16.0]), (504.0, 636.0));
        // Equal sides: the middle is all there is.
        assert_eq!(middle_and_most(800.0, [100.0; 2]), (600.0, 600.0));
        assert_eq!(middle_and_most(800.0, [0.0; 2]), (800.0, 800.0));
    }

    #[test]
    fn the_wider_side_gives_up_what_the_sections_are_short_of() {
        assert_eq!(give([40.0, 260.0], -5.0), [40.0, 260.0]);
        assert_eq!(give([40.0, 260.0], 10.0), [40.0, 250.0]);
        assert_eq!(give([260.0, 40.0], 10.0), [250.0, 40.0]);
        assert_eq!(give([40.0, 260.0], 280.0), [20.0, 0.0]);
        assert_eq!(give([40.0, 260.0], 400.0), [0.0, 0.0]);
    }
}
