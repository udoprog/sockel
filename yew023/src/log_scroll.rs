//! A log's scroll: it follows its end, and away from it keeps what the reader
//! looks at in place.
//!
//! It follows by the reader's intent, not by distance alone: while a busy
//! log redraws every few frames, a scroll that starts small (a finger's
//! drag, a smooth wheel's first frame) would be pulled back to the end
//! before it got past any slop. So the first scroll up lets go, however
//! small; only coming back to the end, or [`LogScroll::jump`], takes it back
//! ([`follows`]).
//!
//! Away from its end, rows above the reader come and go (a live log dropping
//! its oldest, a group folding) and may be redrawn in place rather than moved,
//! which the browser's own scroll anchoring cannot follow. Rows marked with a
//! [`LOG_ROW_KEY`] are anchored: the first one in view and its offset are
//! remembered with every scroll, and once the rows have changed, that row is
//! put back at that offset. A log without keyed rows leaves it to the browser.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    Element, FocusOptions, HtmlElement, MutationObserver, MutationObserverInit, ResizeObserver,
    WheelEvent,
};

use crate::listener::Listener;

/// The attribute naming a row of a log across renders, which the view
/// keeps in place while away from its end. [`LogRow`](crate::LogRow) writes
/// it; any element among the rows may carry it instead.
pub const LOG_ROW_KEY: &str = "data-log-row";

/// How near its end, in pixels, a log still counts as at it: a row's
/// rounding or a trackpad's last pixels do not stop it taking the end back
/// on a scroll down.
const LOG_END_SLOP: f64 = 24.0;

/// How near its end, in pixels, a scroll up still leaves a log following:
/// a fractional scroll rounding to whole pixels, or the end clamped up by
/// rows going away below.
const AT_END: f64 = 2.0;

/// How a scroll stands: its top, its content's height and the height shown.
#[derive(Clone, Copy)]
struct Extent {
    top: f64,
    height: f64,
    client: f64,
}

impl Extent {
    fn of(scroll: &Element) -> Self {
        Self {
            top: f64::from(scroll.scroll_top()),
            height: f64::from(scroll.scroll_height()),
            client: f64::from(scroll.client_height()),
        }
    }

    /// Whether its end is no more than `slop` below what is shown.
    fn ends_within(self, slop: f64) -> bool {
        self.height - self.top - self.client <= slop
    }
}

/// Whether a log keeps (or takes back) its end after a scroll from
/// `last_top` to `now`, `following` before it: at its very end it does; a
/// scroll up lets go, however small; a scroll down keeps it while it
/// followed, and takes it back once near the end.
fn follows(following: bool, last_top: f64, now: Extent) -> bool {
    if now.ends_within(AT_END) {
        true
    } else if now.top < last_top {
        false
    } else {
        following || now.ends_within(LOG_END_SLOP)
    }
}

/// Whether a log following its end, last put at `last_top`, was scrolled up by
/// the reader since. The browser moves it up only as it becomes shorter, which
/// leaves it at its end, or as it is drawn elsewhere on the page, which takes
/// it to its top.
fn left(last_top: f64, now: Extent) -> bool {
    now.top > 0.0 && !follows(true, last_top, now)
}

/// Which of the rows, by their bottoms in order, is the first in view of a
/// scroll whose top is at `top`: one not wholly above it.
fn first_in_view(bottoms: impl IntoIterator<Item = f64>, top: f64) -> Option<usize> {
    bottoms.into_iter().position(|bottom| bottom > top)
}

/// The first keyed row in view, as the reader last saw it.
struct Seen {
    key: String,
    /// How far it was below the top of the scroll.
    offset: f64,
    /// Where the scroll was then.
    top: f64,
}

impl Seen {
    /// How far to scroll for the row, now `offset` below the top, to be back
    /// where the reader has it: where it was, less what they scrolled since. A
    /// scroll up to the very end is the browser's, as the log became shorter,
    /// and so is one to the very top, as it was drawn elsewhere on the page.
    fn moved(&self, offset: f64, now: Extent) -> f64 {
        let shortened = now.top < self.top && now.ends_within(AT_END);
        let scrolled = if shortened || now.top <= 0.0 {
            0.0
        } else {
            now.top - self.top
        };
        offset - (self.offset - scrolled)
    }
}

/// A row's top and bottom: its own box's, or what it holds when it has
/// none (`display: contents`).
fn row_span(row: &Element) -> Option<(f64, f64)> {
    if row.get_client_rects().length() > 0 {
        let rect = row.get_bounding_client_rect();
        return Some((rect.top(), rect.bottom()));
    }
    let first = row.first_element_child()?.get_bounding_client_rect();
    let last = row.last_element_child()?.get_bounding_client_rect();
    Some((first.top(), last.bottom()))
}

fn rows(scroll: &Element) -> Vec<Element> {
    let Ok(rows) = scroll.query_selector_all(&format!("[{LOG_ROW_KEY}]")) else {
        return Vec::new();
    };
    (0..rows.length())
        .filter_map(|at| rows.item(at)?.dyn_into::<Element>().ok())
        .collect()
}

struct Place {
    scroll: HtmlElement,
    following: Cell<bool>,
    /// Where the scroll was last put or heard to be.
    last_top: Cell<f64>,
    /// While away from the end.
    seen: RefCell<Option<Seen>>,
    told: Box<dyn Fn(bool)>,
}

impl Place {
    fn follow(&self, on: bool) {
        let before = self.following.replace(on);
        self.look();
        if before != on {
            (self.told)(on);
        }
    }

    fn to_end(&self) {
        self.scroll.set_scroll_top(self.scroll.scroll_height());
        self.last_top.set(f64::from(self.scroll.scroll_top()));
    }

    fn scrolled(&self) {
        let now = Extent::of(&self.scroll);
        let last_top = self.last_top.replace(now.top);
        self.follow(follows(self.following.get(), last_top, now));
    }

    /// Whether the reader scrolled up from the end it follows, told or not.
    fn left(&self) -> bool {
        self.following.get() && left(self.last_top.get(), Extent::of(&self.scroll))
    }

    /// Remembers what the reader sees, while away from the end.
    fn look(&self) {
        let seen = (!self.following.get()).then(|| self.first_row()).flatten();
        // The browser would move the scroll as well, which cannot be told from
        // the reader's own scrolling.
        let style = self.scroll.style();
        _ = match &seen {
            Some(_) => style.set_property("overflow-anchor", "none"),
            None => style.remove_property("overflow-anchor").map(drop),
        };
        self.seen.replace(seen);
    }

    fn first_row(&self) -> Option<Seen> {
        let top = self.scroll.get_bounding_client_rect().top();
        let rows = rows(&self.scroll);
        let bottoms = rows
            .iter()
            .map(|row| row_span(row).map_or(f64::MIN, |(_, bottom)| bottom));
        let row = rows.get(first_in_view(bottoms, top)?)?;
        let (row_top, _) = row_span(row)?;
        Some(Seen {
            key: row.get_attribute(LOG_ROW_KEY)?,
            offset: row_top - top,
            top: f64::from(self.scroll.scroll_top()),
        })
    }

    fn put_back(&self) {
        let Some(seen) = self.seen.take() else {
            return;
        };
        let row = rows(&self.scroll)
            .into_iter()
            .find(|row| row.get_attribute(LOG_ROW_KEY).as_deref() == Some(seen.key.as_str()));
        if let Some((row_top, _)) = row.as_ref().and_then(row_span) {
            let offset = row_top - self.scroll.get_bounding_client_rect().top();
            let moved = seen.moved(offset, Extent::of(&self.scroll)).round() as i32;
            if moved != 0 {
                let top = self.scroll.scroll_top().saturating_add(moved);
                self.scroll.set_scroll_top(top);
                self.last_top.set(f64::from(self.scroll.scroll_top()));
            }
        }
    }

    fn settle(&self) {
        // Hidden, nothing in it has a place.
        if self.scroll.client_height() == 0 {
            return;
        }
        if self.left() {
            // The scroll is told of only with the next frame, and would be
            // undone before.
            self.scrolled();
        } else if self.following.get() {
            self.to_end();
        } else {
            self.put_back();
            self.look();
        }
    }
}

/// Keeps the scroll of a log where the reader has it, or at its end, until
/// dropped.
///
/// Dropping it from inside `told` is not allowed.
pub(crate) struct LogScroll {
    place: Rc<Place>,
    resized: Option<ResizeObserver>,
    changed: Option<MutationObserver>,
    _settle: Closure<dyn FnMut()>,
    _heard: [Listener; 2],
}

impl LogScroll {
    /// `scroll` holds `content`, which holds the rows. `told` hears when it
    /// starts and stops following its end, which it does at first.
    pub(crate) fn new(
        scroll: HtmlElement,
        content: &Element,
        told: impl Fn(bool) + 'static,
    ) -> Self {
        let place = Rc::new(Place {
            scroll,
            following: Cell::new(true),
            last_top: Cell::new(0.0),
            seen: RefCell::new(None),
            told: Box::new(told),
        });
        place.to_end();

        let settle = Closure::<dyn FnMut()>::new({
            let place = place.clone();
            move || place.settle()
        });
        let callback = settle.as_ref().unchecked_ref();
        // Rows growing by themselves (an image loading) and the scroll
        // shrinking (an on-screen keyboard).
        let resized = ResizeObserver::new(callback).ok();
        if let Some(observer) = &resized {
            observer.observe(content);
            observer.observe(&place.scroll);
        }
        // Rows changed are settled before they are painted.
        let changed = MutationObserver::new(callback).ok();
        if let Some(observer) = &changed {
            let what = MutationObserverInit::new();
            what.set_child_list(true);
            what.set_subtree(true);
            what.set_character_data(true);
            _ = observer.observe_with_options(content, &what);
        }

        // Heard on the scroll itself: a log drawn outside the app's root never
        // gets a delegated `onscroll`.
        let scrolled = {
            let place = place.clone();
            move |_| place.scrolled()
        };
        // A wheel turned up lets go before the scroll it starts is drawn, so
        // an update in between does not cancel it.
        let wheeled = {
            let place = place.clone();
            move |event: web_sys::Event| {
                let up = event
                    .dyn_ref::<WheelEvent>()
                    .is_some_and(|event| event.delta_y() < 0.0 && !event.ctrl_key());
                if up && place.following.get() && place.scroll.scroll_top() > 0 {
                    place.follow(false);
                }
            }
        };
        let heard = [
            Listener::new(place.scroll.clone().into(), "scroll", false, scrolled),
            Listener::new(place.scroll.clone().into(), "wheel", false, wheeled),
        ];
        Self {
            place,
            resized,
            changed,
            _settle: settle,
            _heard: heard,
        }
    }

    pub(crate) fn following(&self) -> bool {
        self.place.following.get()
    }

    /// Goes to the end while following it, else puts the reader's row back.
    pub(crate) fn settle(&self) {
        self.place.settle();
    }

    /// Follows the end again and takes the focus, which the button that asks
    /// for it loses as it goes.
    pub(crate) fn jump(&self) {
        self.place.follow(true);
        self.place.to_end();
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        _ = self.place.scroll.focus_with_options(&options);
    }
}

impl Drop for LogScroll {
    fn drop(&mut self) {
        if let Some(observer) = &self.resized {
            observer.disconnect();
        }
        if let Some(observer) = &self.changed {
            observer.disconnect();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(top: f64, height: f64, client: f64) -> Extent {
        Extent {
            top,
            height,
            client,
        }
    }

    #[test]
    fn near_the_end_counts_as_at_it() {
        assert!(at(976.0, 1000.0, 0.0).ends_within(LOG_END_SLOP));
        assert!(at(500.0, 1000.0, 500.0).ends_within(LOG_END_SLOP));
        assert!(!at(400.0, 1000.0, 500.0).ends_within(LOG_END_SLOP));
    }

    #[test]
    fn the_end_follows() {
        assert!(follows(false, 400.0, at(500.0, 1000.0, 500.0)));
        assert!(follows(false, 400.0, at(499.0, 1000.0, 499.0)));
        // Clamped up by rows going away below: still at the end.
        assert!(follows(true, 600.0, at(500.0, 1000.0, 500.0)));
    }

    #[test]
    fn any_scroll_up_lets_go() {
        assert!(!follows(true, 500.0, at(497.0, 1000.0, 500.0)));
        assert!(!follows(true, 900.0, at(899.0, 2000.0, 500.0)));
        // Within the slop, but going up: it lets go all the same.
        assert!(!follows(true, 490.0, at(480.0, 1000.0, 500.0)));
    }

    #[test]
    fn a_scroll_up_is_seen_before_it_is_told_of() {
        // Rows came below since.
        assert!(left(500.0, at(100.0, 1200.0, 500.0)));
        assert!(left(500.0, at(497.0, 1200.0, 500.0)));
        // Only rows came, or the log was shown less tall.
        assert!(!left(500.0, at(500.0, 1200.0, 500.0)));
        assert!(!left(500.0, at(500.0, 1000.0, 300.0)));
        // Clamped up by rows going away, and drawn elsewhere.
        assert!(!left(500.0, at(300.0, 800.0, 500.0)));
        assert!(!left(500.0, at(0.0, 1200.0, 500.0)));
    }

    #[test]
    fn scrolling_down() {
        // Following, rows above growing: it keeps following.
        assert!(follows(true, 500.0, at(600.0, 1500.0, 500.0)));
        // Away, a scroll down short of the end does not take it back...
        assert!(!follows(false, 300.0, at(400.0, 1000.0, 500.0)));
        // ...until it comes within the slop of it.
        assert!(follows(false, 400.0, at(490.0, 1000.0, 500.0)));
    }

    #[test]
    fn the_first_row_not_above_the_top_is_in_view() {
        assert_eq!(first_in_view([90.0, 100.0, 140.0], 100.0), Some(2));
        assert_eq!(first_in_view([90.0, 101.0, 140.0], 100.0), Some(1));
        assert_eq!(first_in_view([f64::MIN, 150.0], 100.0), Some(1));
        assert_eq!(first_in_view([10.0, 20.0], 100.0), None);
    }

    #[test]
    fn a_row_moved_by_those_above_it_is_put_back() {
        let seen = Seen {
            key: "m-7".into(),
            offset: -10.0,
            top: 400.0,
        };
        assert_eq!(seen.moved(-10.0, at(400.0, 2000.0, 500.0)), 0.0);
        // 60 of rows went from above it, or came.
        assert_eq!(seen.moved(-70.0, at(400.0, 1940.0, 500.0)), -60.0);
        assert_eq!(seen.moved(50.0, at(400.0, 2060.0, 500.0)), 60.0);
    }

    #[test]
    fn what_the_reader_scrolled_since_is_kept() {
        let seen = Seen {
            key: "m-7".into(),
            offset: -10.0,
            top: 400.0,
        };
        // Up by 100, with nothing changed and with 60 gone from above.
        assert_eq!(seen.moved(90.0, at(300.0, 2000.0, 500.0)), 0.0);
        assert_eq!(seen.moved(30.0, at(300.0, 1940.0, 500.0)), -60.0);
        // The log became too short to stay at 400: no scroll of the reader's.
        assert_eq!(seen.moved(-50.0, at(300.0, 800.0, 500.0)), -40.0);
        // Drawn elsewhere, it is at its top.
        assert_eq!(seen.moved(390.0, at(0.0, 2000.0, 500.0)), 400.0);
    }
}
