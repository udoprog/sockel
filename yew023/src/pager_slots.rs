//! Which pages a pager shows, whatever renders it.

/// The fewest slots a pager can lay out: first, a gap, the current page, a
/// gap and last.
pub(crate) const MIN_SLOTS: usize = 5;

/// One numbered slot of a pager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum Slot {
    /// A page, counted from 0.
    Page(usize),
    /// A run of pages left out.
    Gap,
}

/// How many pages `total` items fill, `size` to a page; at least one.
pub fn page_count(total: usize, size: usize) -> usize {
    total.div_ceil(size.max(1)).max(1)
}

/// The numbered slots for `pages` pages with `page` current: every page when
/// they fit in `slots`, otherwise exactly `slots` entries, the first and last
/// page always among them and a gap hiding at least two pages. Because the
/// count never changes with `page`, nor does the pager's width.
pub(crate) fn pager_slots(pages: usize, page: usize, slots: usize) -> Vec<Slot> {
    let slots = slots.max(MIN_SLOTS);
    let page = page.min(pages.saturating_sub(1));

    if pages <= slots {
        return (0..pages).map(Slot::Page).collect();
    }

    let last = pages.saturating_sub(1);
    // The numbers in the middle layout, between two gaps and the edges.
    let middle = slots.saturating_sub(4);

    if page.saturating_add(3) < slots {
        (0..slots.saturating_sub(2))
            .map(Slot::Page)
            .chain([Slot::Gap, Slot::Page(last)])
            .collect()
    } else if page.saturating_add(slots).saturating_sub(3) > last {
        [Slot::Page(0), Slot::Gap]
            .into_iter()
            .chain((pages.saturating_sub(slots.saturating_sub(2))..pages).map(Slot::Page))
            .collect()
    } else {
        let start = page.saturating_sub(middle.saturating_sub(1) / 2);
        [Slot::Page(0), Slot::Gap]
            .into_iter()
            .chain((start..start.saturating_add(middle)).map(Slot::Page))
            .chain([Slot::Gap, Slot::Page(last)])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Slot::{Gap, Page};

    #[test]
    fn few_pages_are_all_shown() {
        assert_eq!(pager_slots(1, 0, 7), [Page(0)]);
        assert_eq!(pager_slots(3, 2, 7), [Page(0), Page(1), Page(2)]);
        assert_eq!(pager_slots(7, 3, 7), (0..7).map(Page).collect::<Vec<_>>());
        assert_eq!(pager_slots(0, 0, 7), []);
    }

    #[test]
    fn many_pages_gap_where_they_are_far() {
        let at = |page| pager_slots(20, page, 7);
        assert_eq!(
            at(0),
            [Page(0), Page(1), Page(2), Page(3), Page(4), Gap, Page(19)]
        );
        assert_eq!(at(3), at(0));
        assert_eq!(
            at(4),
            [Page(0), Gap, Page(3), Page(4), Page(5), Gap, Page(19)]
        );
        assert_eq!(
            at(10),
            [Page(0), Gap, Page(9), Page(10), Page(11), Gap, Page(19)]
        );
        assert_eq!(
            at(15),
            [Page(0), Gap, Page(14), Page(15), Page(16), Gap, Page(19)]
        );
        assert_eq!(
            at(16),
            [
                Page(0),
                Gap,
                Page(15),
                Page(16),
                Page(17),
                Page(18),
                Page(19)
            ]
        );
        assert_eq!(at(19), at(16));
    }

    #[test]
    fn the_slot_count_never_changes_with_the_page() {
        for slots in MIN_SLOTS..=9 {
            for pages in 1..=40 {
                let want = pages.min(slots);
                for page in 0..pages {
                    let got = pager_slots(pages, page, slots);
                    assert_eq!(got.len(), want, "{pages} pages, page {page}, {slots} slots");
                    if pages > slots {
                        assert_eq!(got[0], Page(0));
                        assert_eq!(got[got.len() - 1], Page(pages - 1));
                    }
                }
            }
        }
    }

    #[test]
    fn the_current_page_is_shown_and_pages_ascend() {
        for pages in [8, 9, 20, 100] {
            for page in 0..pages {
                let got = pager_slots(pages, page, 7);
                assert!(
                    got.contains(&Page(page)),
                    "{pages} pages, page {page}: {got:?}"
                );
                let mut hidden_ok = true;
                let mut prev: Option<usize> = None;
                let mut gap = false;
                for slot in &got {
                    match slot {
                        Gap => gap = true,
                        Page(n) => {
                            if let Some(p) = prev {
                                hidden_ok &= *n > p && (n - p == 1 || (gap && n - p >= 3));
                            }
                            prev = Some(*n);
                            gap = false;
                        }
                    }
                }
                assert!(hidden_ok, "{pages} pages, page {page}: {got:?}");
            }
        }
    }

    #[test]
    fn the_smallest_pager_still_reaches_both_ends() {
        assert_eq!(
            pager_slots(30, 0, 5),
            [Page(0), Page(1), Page(2), Gap, Page(29)]
        );
        assert_eq!(
            pager_slots(30, 15, 5),
            [Page(0), Gap, Page(15), Gap, Page(29)]
        );
        assert_eq!(
            pager_slots(30, 29, 5),
            [Page(0), Gap, Page(27), Page(28), Page(29)]
        );
        assert_eq!(pager_slots(30, 15, 2), pager_slots(30, 15, 5));
    }

    #[test]
    fn a_page_past_the_end_counts_as_the_last() {
        assert_eq!(pager_slots(20, 99, 7), pager_slots(20, 19, 7));
    }

    #[test]
    fn pages_round_up() {
        assert_eq!(page_count(0, 50), 1);
        assert_eq!(page_count(50, 50), 1);
        assert_eq!(page_count(51, 50), 2);
        assert_eq!(page_count(10, 0), 10);
    }
}
