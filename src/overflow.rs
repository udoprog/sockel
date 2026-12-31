//! Which items of a row show when they do not all fit, the rest going
//! behind a "More" at its end: shared by [`Tabs`](crate::Tabs) and
//! [`BottomNav`](crate::BottomNav).

use yew::prelude::*;

/// How far apart two widths may be and still count as the same, so a
/// rounding never flips an item in and out of the row.
pub(crate) const SLACK: f64 = 0.5;

/// What a row measured: each item's own width, the gap between them, the
/// "More" item's width and the width inside the row. None of it may depend
/// on which items show, or the row would never settle.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Room {
    pub(crate) items: Vec<f64>,
    pub(crate) gap: f64,
    pub(crate) more: f64,
    pub(crate) inside: f64,
    /// What `inside` may grow to for the items kept alone, where not even
    /// those fit in it; `inside` itself where it never grows.
    pub(crate) most: f64,
    /// How far a width may be off and still count as the same, and the items
    /// together past `inside` and still fit.
    pub(crate) slack: f64,
}

impl Room {
    /// Whether to go on with what was measured before, not `new`.
    pub(crate) fn same(old: Option<&Room>, new: Option<&Room>) -> bool {
        match (old, new) {
            (Some(old), Some(new)) => new.near(old),
            (None, None) => true,
            _ => false,
        }
    }

    fn near(&self, other: &Room) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() <= self.slack;
        self.items.len() == other.items.len()
            && self
                .items
                .iter()
                .zip(&other.items)
                .all(|(a, b)| near(*a, *b))
            && near(self.gap, other.gap)
            && near(self.more, other.more)
            && near(self.inside, other.inside)
            && near(self.most, other.most)
    }

    /// Which items show: every one when they all fit, else those `kept` and
    /// as many of the others from the start as fit beside them and "More".
    /// Where not even those kept fit, they show alone, or every item does when
    /// that takes no more room. Every one too while there is another number of
    /// them than measured.
    pub(crate) fn fit(&self, kept: &[bool]) -> Vec<bool> {
        let all = vec![true; kept.len()];
        if self.items.len() != kept.len() || self.holds(&all) {
            return all;
        }
        if self.most > self.inside && !self.holds(kept) {
            let fewer = self.span(kept) < self.span(&all);
            return if fewer { kept.to_vec() } else { all };
        }
        let mut shown = kept.to_vec();
        for i in 0..shown.len() {
            let Some(item) = shown.get_mut(i).filter(|shown| !**shown) else {
                continue;
            };
            *item = true;
            if self.span_with_more(&shown) > self.inside + self.slack {
                if let Some(item) = shown.get_mut(i) {
                    *item = false;
                }
                break;
            }
        }
        shown
    }

    /// Whether the items `shown` fit in `inside`, with "More" when some are
    /// not shown.
    fn holds(&self, shown: &[bool]) -> bool {
        self.span(shown) <= self.inside + self.slack
    }

    /// Whether they fit in `most`.
    pub(crate) fn holds_at_most(&self, shown: &[bool]) -> bool {
        self.span(shown) <= self.most + self.slack
    }

    /// The width of the items `shown`, with "More" when some are not.
    fn span(&self, shown: &[bool]) -> f64 {
        if shown.iter().all(|shown| *shown) {
            let gaps = self.gap * shown.len().saturating_sub(1) as f64;
            self.items.iter().sum::<f64>() + gaps
        } else {
            self.span_with_more(shown)
        }
    }

    fn span_with_more(&self, shown: &[bool]) -> f64 {
        let shown = self.items.iter().zip(shown).filter(|(_, shown)| **shown);
        let items: f64 = shown.map(|(width, _)| self.gap + width).sum();
        self.more + items
    }
}

/// What `measure` gives after every render, kept while it stays the same. It is
/// given what it gave last, for when there is nothing to measure again.
#[hook]
pub(crate) fn use_room(measure: impl Fn(Option<&Room>) -> Option<Room> + 'static) -> Option<Room> {
    let room = use_state(|| None::<Room>);

    {
        let room = room.clone();
        use_effect(move || {
            let measured = measure(room.as_ref());
            if !Room::same(room.as_ref(), measured.as_ref()) {
                room.set(measured);
            }
        });
    }

    (*room).clone()
}

/// A length in pixels as computed style gives it, `0.0` for anything else.
pub(crate) fn pixels(style: &web_sys::CssStyleDeclaration, name: &str) -> f64 {
    style
        .get_property_value(name)
        .ok()
        .and_then(|v| v.strip_suffix("px").and_then(|v| v.trim().parse().ok()))
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(items: &[f64], inside: f64) -> Room {
        Room {
            items: items.to_vec(),
            gap: 4.0,
            more: 60.0,
            inside,
            most: inside,
            slack: SLACK,
        }
    }

    /// The items shown, those at `kept` always.
    fn shown(items: &[f64], inside: f64, kept: &[usize]) -> Vec<usize> {
        let kept: Vec<bool> = (0..items.len()).map(|i| kept.contains(&i)).collect();
        room(items, inside)
            .fit(&kept)
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.then_some(i))
            .collect()
    }

    #[test]
    fn fit_shows_every_item_that_fits_and_keeps_the_selected() {
        // A detail view with five tabs, 419px with their gaps.
        let tabs = [80.0, 110.0, 60.0, 90.0, 63.0];
        assert_eq!(shown(&tabs, 419.0, &[4]), [0, 1, 2, 3, 4]);
        // A phone's 358px: the first three beside the "More" tab.
        assert_eq!(shown(&tabs, 358.0, &[0]), [0, 1, 2]);
        // The last selected displaces the third.
        assert_eq!(shown(&tabs, 358.0, &[4]), [0, 1, 4]);
        // The row stops at the first that does not fit, keeping its order.
        assert_eq!(shown(&[80.0, 300.0, 20.0], 200.0, &[0]), [0]);
        // Too narrow for anything but the selected one.
        assert_eq!(shown(&tabs, 50.0, &[3]), [3]);
        assert_eq!(shown(&tabs, 50.0, &[]), Vec::<usize>::new());
        // Half a pixel of rounding still fits.
        assert_eq!(shown(&tabs, 418.6, &[]), [0, 1, 2, 3, 4]);
        assert!(room(&[], 0.0).fit(&[]).is_empty());
    }

    #[test]
    fn fit_keeps_several_and_folds_the_others_from_the_end() {
        let sections = [70.0; 6];
        // All six with their gaps are 440px.
        assert_eq!(shown(&sections, 440.0, &[0, 4]), [0, 1, 2, 3, 4, 5]);
        assert_eq!(shown(&sections, 439.0, &[0, 4]), [0, 1, 2, 3, 4]);
        assert_eq!(shown(&sections, 360.0, &[0, 4]), [0, 1, 2, 4]);
        assert_eq!(shown(&sections, 210.0, &[0, 4]), [0, 4]);
        assert_eq!(shown(&sections, 100.0, &[0, 4]), [0, 4]);
        // Without any kept, "More" alone.
        assert_eq!(shown(&sections, 100.0, &[]), Vec::<usize>::new());
    }

    #[test]
    fn a_row_holds_its_items_and_more_where_some_are_out_of_it() {
        let row = room(&[70.0; 3], 208.0);
        assert!(!row.holds(&[true, true, true]));
        assert!(row.holds(&[true, true, false]));
        assert!(!room(&[70.0; 3], 207.0).holds(&[true, true, false]));
    }

    #[test]
    fn items_kept_that_do_not_fit_may_grow_to_the_most_there_is() {
        let grows = |items: &[f64], inside| Room {
            most: 300.0,
            ..room(items, inside)
        };
        // Two kept and "More" are 208px.
        let kept = [true, false, false, true];
        let row = grows(&[70.0; 4], 208.0);
        assert!(row.holds(&kept) && row.holds_at_most(&kept));
        // The room they grow to lets no other item back in.
        let row = grows(&[70.0; 4], 207.0);
        assert_eq!(row.fit(&kept), kept);
        assert!(!row.holds(&kept) && row.holds_at_most(&kept));
        let row = Room { most: 207.0, ..row };
        assert!(!row.holds_at_most(&kept));
        // The one item "More" would stand for is narrower than it.
        let row = grows(&[70.0, 70.0, 40.0], 180.0);
        assert_eq!(row.fit(&[true, true, false]), [true; 3]);
    }

    #[test]
    fn every_item_shows_until_that_many_are_measured() {
        assert_eq!(room(&[70.0; 2], 10.0).fit(&[false; 3]), [true; 3]);
    }
}
