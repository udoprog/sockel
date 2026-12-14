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
    /// How far a width may be off and still count as the same, and the items
    /// together past `inside` and still fit.
    pub(crate) slack: f64,
}

impl Room {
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
    }

    /// Which items show: every one when they all fit, else those `kept` and
    /// as many of the others from the start as fit beside them and "More".
    /// Every one too while there is another number of them than measured.
    pub(crate) fn fit(&self, kept: &[bool]) -> Vec<bool> {
        let all = vec![true; kept.len()];
        if self.items.len() != kept.len() || self.holds(&all) {
            return all;
        }
        let mut shown = kept.to_vec();
        for i in 0..shown.len() {
            let Some(item) = shown.get_mut(i).filter(|shown| !**shown) else {
                continue;
            };
            *item = true;
            if !self.holds_with_more(&shown) {
                if let Some(item) = shown.get_mut(i) {
                    *item = false;
                }
                break;
            }
        }
        shown
    }

    /// Whether the items `shown` fit, with "More" when some are not.
    pub(crate) fn holds(&self, shown: &[bool]) -> bool {
        if shown.iter().all(|shown| *shown) {
            let gaps = self.gap * shown.len().saturating_sub(1) as f64;
            self.items.iter().sum::<f64>() + gaps <= self.inside + self.slack
        } else {
            self.holds_with_more(shown)
        }
    }

    fn holds_with_more(&self, shown: &[bool]) -> bool {
        let shown = self.items.iter().zip(shown).filter(|(_, shown)| **shown);
        let items: f64 = shown.map(|(width, _)| self.gap + width).sum();
        self.more + items <= self.inside + self.slack
    }
}

/// What `measure` gives after every render, kept while it stays the same.
#[hook]
pub(crate) fn use_room(measure: impl Fn() -> Option<Room> + 'static) -> Option<Room> {
    let room = use_state(|| None::<Room>);

    {
        let room = room.clone();
        use_effect(move || {
            let measured = measure();
            let same = match (room.as_ref(), &measured) {
                (Some(old), Some(new)) => new.near(old),
                (None, None) => true,
                _ => false,
            };
            if !same {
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
    fn every_item_shows_until_that_many_are_measured() {
        assert_eq!(room(&[70.0; 2], 10.0).fit(&[false; 3]), [true; 3]);
    }
}
