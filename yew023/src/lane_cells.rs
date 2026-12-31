//! The lists of grouped lanes, by the ids an app gives its lanes and groups.

use crate::{ReorderSpot, ReorderTreeMove, Str};

/// The list of a group's rows in a lane, which no other pair of ids shares.
pub(crate) fn cell_id(group: &str, lane: &str) -> String {
    format!("{}:{group}:{lane}", group.len())
}

#[derive(Default)]
pub(crate) struct Cells {
    lanes: Vec<Str>,
    groups: Vec<Str>,
    /// Each list, and the lane and group it is of.
    pub(crate) grid: Vec<(Str, usize, usize)>,
}

impl Cells {
    pub(crate) fn of(lanes: Vec<Str>, groups: Vec<Str>) -> Self {
        let grid = lanes.iter().enumerate().flat_map(|(l, lane)| {
            let list = move |(g, group): (usize, &Str)| (cell_id(group, lane).into(), l, g);
            groups.iter().enumerate().map(list)
        });
        Self {
            grid: grid.collect(),
            lanes,
            groups,
        }
    }

    /// `spot` by lane and group; as it is in a list nested in a row.
    fn spot(&self, spot: &ReorderSpot) -> ReorderSpot {
        let cell = self.grid.iter().find(|(id, ..)| *id == spot.list);
        let cell = cell.and_then(|(_, l, g)| self.lanes.get(*l).zip(self.groups.get(*g)));
        match cell {
            Some((lane, group)) => ReorderSpot::new(lane.clone(), spot.index).group(group.clone()),
            None => spot.clone(),
        }
    }

    pub(crate) fn named(&self, m: &ReorderTreeMove) -> ReorderTreeMove {
        ReorderTreeMove::new(self.spot(&m.from), self.spot(&m.to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn todo_and_done() -> Cells {
        Cells::of(
            vec!["todo".into(), "done".into()],
            vec!["one".into(), "two".into()],
        )
    }

    #[test]
    fn a_move_names_the_lane_and_the_group_at_both_ends() {
        let spot = |group, lane, at| ReorderSpot::new(cell_id(group, lane), at);
        let m = ReorderTreeMove::new(spot("one", "todo", 2), spot("two", "done", 0));
        assert_eq!(
            todo_and_done().named(&m),
            ReorderTreeMove::new(
                ReorderSpot::new("todo", 2).group("one"),
                ReorderSpot::new("done", 0).group("two"),
            )
        );
    }

    #[test]
    fn a_nested_list_keeps_its_id_in_a_move_and_has_no_group() {
        let cells = todo_and_done();
        let cell = ReorderSpot::new(cell_id("one", "todo"), 2);
        let named = ReorderSpot::new("todo", 2).group("one");
        // Its id may be a lane's too.
        for id in ["box", "todo"] {
            let inner = |at| ReorderSpot::new(id, at);
            let is = |from: &ReorderSpot, to: &ReorderSpot| {
                cells.named(&ReorderTreeMove::new(from.clone(), to.clone()))
            };
            assert_eq!(
                is(&cell, &inner(1)),
                ReorderTreeMove::new(named.clone(), inner(1))
            );
            assert_eq!(
                is(&inner(0), &inner(1)),
                ReorderTreeMove::new(inner(0), inner(1))
            );
            assert_eq!(
                is(&inner(0), &cell),
                ReorderTreeMove::new(inner(0), named.clone())
            );
        }
    }

    #[test]
    fn no_two_cells_share_a_list() {
        assert_ne!(cell_id("a:b", "c"), cell_id("a", "b:c"));
    }
}
