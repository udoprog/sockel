//! Where rows slide while one is moved among them (`reorder_drag.rs`,
//! `tree_slide.rs`): the places
//! an order gives them, worked out from their boxes, and the transforms that
//! take them there.

use web_sys::{Element, HtmlElement};

use crate::reorder_drag::{carried_landing, carried_rows, move_item, move_items};

/// A shift or a place, across and down.
pub(crate) type Point = (f64, f64);

/// A row's box as laid out, whatever transform it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cell {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl Cell {
    pub(crate) fn right(&self) -> f64 {
        self.left + self.width
    }

    pub(crate) fn bottom(&self) -> f64 {
        self.top + self.height
    }

    fn mirrored(self) -> Self {
        Self {
            left: -self.right(),
            ..self
        }
    }
}

/// How the rows follow each other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Flow {
    /// One under the other.
    Down,
    /// In lines that wrap between these edges.
    Wrap { left: f64, right: f64 },
}

/// The order the rows have once the one lifted from `from`, with the rows
/// `carried`, lands at `to`: each place's row by its index now.
pub(crate) fn landed(count: usize, carried: &[bool], from: usize, to: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    if carried.get(from) == Some(&true) {
        let rows: Vec<usize> = carried_rows(carried).collect();
        move_items(&mut order, &rows, carried_landing(carried, from, to));
    } else {
        move_item(&mut order, from, to);
    }
    order
}

/// How far each row (by its index now) moves when they take `order`. A row
/// without a box takes no room.
pub(crate) fn shifts(cells: &[Option<Cell>], order: &[usize], flow: Flow) -> Vec<Point> {
    let home: Vec<(usize, Cell)> = boxed(cells, 0..cells.len());
    let next: Vec<(usize, Cell)> = boxed(cells, order.iter().copied());
    let mut shifts = vec![(0.0, 0.0); cells.len()];
    let (was, now) = match flow {
        Flow::Down => (down(&home, &home), down(&home, &next)),
        Flow::Wrap { left, right } => {
            let rtl = matches!(home.as_slice(), [(_, a), (_, b), ..]
                if b.left < a.left && b.top < a.bottom() && a.top < b.bottom());
            if rtl {
                let mirror = |row: &[(usize, Cell)]| -> Vec<(usize, Cell)> {
                    row.iter().map(|(i, c)| (*i, c.mirrored())).collect()
                };
                let (home, next) = (mirror(&home), mirror(&next));
                let back = |places: Vec<Point>| -> Vec<Point> {
                    places.into_iter().map(|(x, y)| (-x, y)).collect()
                };
                (
                    back(wrapped(&home, &home, -left)),
                    back(wrapped(&home, &next, -left)),
                )
            } else {
                (wrapped(&home, &home, right), wrapped(&home, &next, right))
            }
        }
    };
    // Against the places worked out for the order now, not the real ones:
    // what the layout does beyond this (centred lines) is in both.
    for ((index, _), (x, y)) in home.iter().zip(was) {
        if let Some(shift) = shifts.get_mut(*index) {
            *shift = (-x, -y);
        }
    }
    for ((index, _), (x, y)) in next.iter().zip(now) {
        if let Some(shift) = shifts.get_mut(*index) {
            *shift = (shift.0 + x, shift.1 + y);
        }
    }
    shifts
}

fn boxed(cells: &[Option<Cell>], order: impl Iterator<Item = usize>) -> Vec<(usize, Cell)> {
    order.filter_map(|i| Some((i, (*cells.get(i)?)?))).collect()
}

/// The places of `next` one under the other, the gap after each place kept.
fn down(home: &[(usize, Cell)], next: &[(usize, Cell)]) -> Vec<Point> {
    let mut y = home.first().map_or(0.0, |(_, c)| c.top);
    let gaps = gaps(home).chain(std::iter::repeat(0.0));
    next.iter()
        .zip(gaps)
        .map(|((_, cell), gap)| {
            let at = (0.0, y);
            y += cell.height + gap;
            at
        })
        .collect()
}

fn gaps(home: &[(usize, Cell)]) -> impl Iterator<Item = f64> + '_ {
    home.iter()
        .zip(home.iter().skip(1))
        .map(|((_, a), (_, b))| b.top - a.bottom())
}

fn same(values: impl Iterator<Item = f64>) -> bool {
    let (least, most) = values.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    most - least <= 1.0
}

/// The places of `next` in lines, left to right: as many to a line as now
/// when the tiles are equally wide, else as many as fit before `limit`.
fn wrapped(home: &[(usize, Cell)], next: &[(usize, Cell)], limit: f64) -> Vec<Point> {
    if same(home.iter().map(|(_, c)| c.width)) && same(home.iter().map(|(_, c)| c.height)) {
        return home.iter().map(|(_, c)| (c.left, c.top)).collect();
    }
    let mut lines: Vec<(f64, f64)> = Vec::new();
    let mut starts = Vec::new();
    let (mut across, mut between) = (f64::MAX, f64::MAX);
    let mut last: Option<Cell> = None;
    for (_, cell) in home {
        let wraps = last.is_none_or(|l| cell.left <= l.left);
        match (lines.last_mut(), last) {
            (Some(line), Some(last)) if !wraps => {
                across = across.min(cell.left - last.right());
                *line = (line.0.min(cell.top), line.1.max(cell.bottom()));
            }
            _ => lines.push((cell.top, cell.bottom())),
        }
        starts.push(wraps);
        last = Some(*cell);
    }
    for (a, b) in lines.iter().zip(lines.iter().skip(1)) {
        between = between.min(b.0 - a.1);
    }
    let gap = |v: f64| if v == f64::MAX { 0.0 } else { v };
    let (across, between) = (gap(across), gap(between));
    let left = home.iter().map(|(_, c)| c.left).fold(f64::MAX, f64::min);
    let even = same(home.iter().map(|(_, c)| c.width));

    let mut y = lines.first().map_or(0.0, |l| l.0);
    let (mut x, mut tall) = (left, 0.0_f64);
    let mut places = Vec::new();
    for (at, ((_, cell), (_, held))) in next.iter().zip(home).enumerate() {
        let wraps = if even {
            starts.get(at) == Some(&true)
        } else {
            x + cell.width > limit + 0.5
        };
        if at > 0 && wraps {
            y += tall + between;
            (x, tall) = (left, 0.0);
        }
        places.push((if even { held.left } else { x }, y));
        x += cell.width + across;
        tall = tall.max(cell.height);
    }
    places
}

/// How far the row lifted from `from` moves to land at each `to`.
pub(crate) fn spots(
    cells: &[Option<Cell>],
    carried: &[bool],
    from: usize,
    flow: Flow,
) -> Vec<Point> {
    let count = cells.len();
    if flow != Flow::Down {
        let home = boxed(cells, 0..count);
        let even =
            same(home.iter().map(|(_, c)| c.width)) && same(home.iter().map(|(_, c)| c.height));
        if even && home.len() == count && carried.get(from) != Some(&true) {
            let own = cells.get(from).copied().flatten();
            return home
                .iter()
                .map(|(_, c)| own.map_or((0.0, 0.0), |o| (c.left - o.left, c.top - o.top)))
                .collect();
        }
        return (0..count)
            .map(|to| {
                shifts(cells, &landed(count, carried, from, to), flow)
                    .get(from)
                    .copied()
                    .unwrap_or_default()
            })
            .collect();
    }
    // Down a list, a row further is that row's height and a gap further.
    let home = boxed(cells, 0..count);
    let gaps: Vec<f64> = gaps(&home).collect();
    let together = carried.get(from) == Some(&true);
    let goes = |i: usize| together && carried.get(i) == Some(&true);
    let mut place = (0..from)
        .filter(|i| goes(*i) && cells.get(*i).is_some_and(Option::is_some))
        .count();
    let mut y: f64 = gaps.iter().take(place).sum();
    let mut spots = vec![(0.0, y)];
    for i in (0..count).filter(|i| *i != from) {
        if let Some(cell) = cells.get(i).copied().flatten()
            && !goes(i)
        {
            y += cell.height + gaps.get(place).copied().unwrap_or_default();
            place = place.saturating_add(1);
        }
        spots.push((0.0, y));
    }
    let own = spots.get(from).map_or(0.0, |s| s.1);
    for spot in &mut spots {
        spot.1 -= own;
    }
    spots
}

/// Where the row lifted from `from` lands while moved by `by`: the nearest of
/// its `spots`, and of equal ones the nearest to `from`. It depends on
/// nothing but `by`, so the rows that slide never change it: two rows swap
/// at one point, whatever their heights and whichever way it is passed.
pub(crate) fn nearest(spots: &[Point], from: usize, by: Point) -> usize {
    spots
        .iter()
        .enumerate()
        .map(|(to, spot)| (to, (spot.0 - by.0).hypot(spot.1 - by.1)))
        .min_by(|(a, x), (b, y)| x.total_cmp(y).then(a.abs_diff(from).cmp(&b.abs_diff(from))))
        .map_or(from, |(to, _)| to)
}

/// Every place of `spots`, the [`nearest`] first.
pub(crate) fn ranked(spots: &[Point], from: usize, by: Point) -> Vec<usize> {
    let mut all: Vec<(usize, f64)> = spots
        .iter()
        .enumerate()
        .map(|(to, spot)| (to, (spot.0 - by.0).hypot(spot.1 - by.1)))
        .collect();
    all.sort_by(|(a, x), (b, y)| x.total_cmp(y).then(a.abs_diff(from).cmp(&b.abs_diff(from))));
    all.into_iter().map(|(to, _)| to).collect()
}

/// A computed `translate`.
pub(crate) fn parse_translate(value: &str) -> Point {
    let mut parts = value
        .split_whitespace()
        .map(|p| p.trim_end_matches("px").parse::<f64>().unwrap_or_default());
    (
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
    )
}

/// The longest of a computed `transition-duration`, in milliseconds.
fn parse_duration(value: &str) -> f64 {
    value
        .split(',')
        .filter_map(|p| p.trim().trim_end_matches('s').parse::<f64>().ok())
        .fold(0.0, f64::max)
        * 1000.0
}

pub(crate) fn computed(el: &Element, name: &str) -> String {
    web_sys::window()
        .and_then(|w| w.get_computed_style(el).ok().flatten())
        .and_then(|s| s.get_property_value(name).ok())
        .unwrap_or_default()
}

pub(crate) fn pixels(el: &Element, name: &str) -> f64 {
    computed(el, name)
        .trim_end_matches("px")
        .parse()
        .unwrap_or_default()
}

/// How long `el` takes to slide, in milliseconds.
pub(crate) fn duration(el: &Element) -> u32 {
    parse_duration(&computed(el, "transition-duration")) as u32
}

/// `el`'s box without its slide, even in the middle of one; `None` without
/// a box.
pub(crate) fn cell(el: &Element, (ox, oy): Point) -> Option<Cell> {
    let rect = el.get_bounding_client_rect();
    if rect.width() <= 0.0 && rect.height() <= 0.0 {
        return None;
    }
    let (x, y) = parse_translate(&computed(el, "translate"));
    Some(Cell {
        left: rect.left() - x + ox,
        top: rect.top() - y + oy,
        width: rect.width(),
        height: rect.height(),
    })
}

fn set(el: &HtmlElement, name: &str, value: &str) {
    let style = el.style();
    if style.get_property_value(name).ok().as_deref() != Some(value) {
        let _ = style.set_property(name, value);
    }
}

/// Puts `el` at `by` from its place: sliding there, or at once.
pub(crate) fn put(el: &HtmlElement, by: Point, slides: bool) {
    set(
        el,
        "transition",
        if slides {
            "var(--reorder-slide)"
        } else {
            "none"
        },
    );
    set(el, "translate", &format!("{:.2}px {:.2}px", by.0, by.1));
}

/// Has the sliding `el` over what it passes, with the row moved inside it: a
/// slide makes it a layer of its own.
pub(crate) fn raise(el: &HtmlElement) {
    if computed(el, "position") == "static" {
        set(el, "position", "relative");
    }
    set(el, "z-index", "var(--layer-sticky)");
}

/// Takes `el`'s slide off it.
pub(crate) fn clear(el: &HtmlElement) {
    let style = el.style();
    if style
        .get_property_value("z-index")
        .is_ok_and(|z| !z.is_empty())
    {
        let _ = style.remove_property("z-index");
        let _ = style.remove_property("position");
    }
    let _ = style.remove_property("translate");
    let _ = style.remove_property("transition");
    if el.get_attribute("style").is_some_and(|s| s.is_empty()) {
        let _ = el.remove_attribute("style");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows `heights` high, `gap` apart.
    fn list(heights: &[f64], gap: f64) -> Vec<Option<Cell>> {
        let mut top = 10.0;
        heights
            .iter()
            .map(|&height| {
                let cell = Cell {
                    left: 0.0,
                    top,
                    width: 100.0,
                    height,
                };
                top += height + gap;
                Some(cell)
            })
            .collect()
    }

    fn tiles(boxes: &[(f64, f64, f64, f64)]) -> Vec<Option<Cell>> {
        boxes
            .iter()
            .map(|&(left, top, width, height)| {
                Some(Cell {
                    left,
                    top,
                    width,
                    height,
                })
            })
            .collect()
    }

    fn downs(cells: &[Option<Cell>], from: usize, to: usize) -> Vec<f64> {
        shifts(cells, &landed(cells.len(), &[], from, to), Flow::Down)
            .into_iter()
            .map(|s| s.1)
            .collect()
    }

    #[test]
    fn the_rows_passed_move_by_the_lifted_rows_height_and_the_gap() {
        let cells = list(&[100.0, 20.0, 30.0, 20.0], 4.0);
        assert_eq!(downs(&cells, 0, 0), [0.0; 4]);
        assert_eq!(downs(&cells, 0, 2), [58.0, -104.0, -104.0, 0.0]);
        assert_eq!(downs(&cells, 3, 0), [24.0, 24.0, 24.0, -162.0]);
    }

    #[test]
    fn a_row_without_a_box_takes_no_room() {
        let mut cells = list(&[20.0, 20.0, 20.0], 4.0);
        cells[2] = None;
        assert_eq!(downs(&cells, 0, 2), [24.0, -24.0, 0.0]);
        let spots = spots(&cells, &[], 0, Flow::Down);
        assert_eq!(nearest(&spots, 0, (0.0, 500.0)), 1);
    }

    #[test]
    fn a_tall_row_and_a_short_one_swap_at_one_point_either_way() {
        for (heights, from, to, way) in [
            (&[100.0, 20.0][..], 0, 1, 1.0),
            (&[100.0, 20.0][..], 1, 0, -1.0),
            (&[20.0, 100.0][..], 0, 1, 1.0),
            (&[20.0, 100.0][..], 1, 0, -1.0),
        ] {
            let spots = spots(&list(heights, 4.0), &[], from, Flow::Down);
            let half = (heights[to] + 4.0) / 2.0;
            let aims: Vec<usize> = (0..=130)
                .map(|y| nearest(&spots, from, (0.0, way * f64::from(y))))
                .collect();
            let swaps = aims.windows(2).filter(|w| w[0] != w[1]).count();
            assert_eq!(swaps, 1, "{heights:?} from {from}");
            assert_eq!(nearest(&spots, from, (0.0, way * (half - 1.0))), from);
            assert_eq!(nearest(&spots, from, (0.0, way * (half + 1.0))), to);
        }
    }

    #[test]
    fn the_spots_are_where_the_lifted_row_slides() {
        let cells = list(&[100.0, 20.0, 30.0, 20.0, 50.0], 4.0);
        for carried in [vec![], vec![false, true, false, true, true]] {
            for from in [1, 3] {
                let spots = spots(&cells, &carried, from, Flow::Down);
                assert_eq!(spots.len(), 5);
                assert_eq!(spots[from], (0.0, 0.0));
                for (to, spot) in spots.iter().enumerate() {
                    let order = landed(5, &carried, from, to);
                    let slid = shifts(&cells, &order, Flow::Down)[from];
                    assert_eq!(slid, *spot, "{carried:?} {from} to {to}");
                }
            }
        }
    }

    #[test]
    fn carried_rows_gather_with_the_lifted_one() {
        let carried = [false, true, false, true, false];
        assert_eq!(landed(5, &carried, 3, 3), [0, 2, 1, 3, 4]);
        assert_eq!(landed(5, &carried, 3, 0), [1, 3, 0, 2, 4]);
        // A row that is not picked goes alone.
        assert_eq!(landed(5, &carried, 0, 1), [1, 0, 2, 3, 4]);
    }

    #[test]
    fn even_tiles_take_each_others_cells_across_lines() {
        let cells = tiles(&[
            (0.0, 0.0, 40.0, 20.0),
            (50.0, 0.0, 40.0, 20.0),
            (0.0, 30.0, 40.0, 20.0),
        ]);
        let flow = Flow::Wrap {
            left: 0.0,
            right: 90.0,
        };
        assert_eq!(
            shifts(&cells, &landed(3, &[], 0, 2), flow),
            [(0.0, 30.0), (-50.0, 0.0), (50.0, -30.0)]
        );
        let spots = spots(&cells, &[], 0, flow);
        assert_eq!(spots, [(0.0, 0.0), (50.0, 0.0), (0.0, 30.0)]);
        assert_eq!(nearest(&spots, 0, (5.0, 25.0)), 2);
    }

    #[test]
    fn tiles_of_mixed_width_wrap_where_they_no_longer_fit() {
        // 60 and 30 on the first line of 100, 50 on the second.
        let ltr = [
            (0.0, 0.0, 60.0, 20.0),
            (70.0, 0.0, 30.0, 20.0),
            (0.0, 30.0, 50.0, 20.0),
        ];
        let flow = Flow::Wrap {
            left: 0.0,
            right: 100.0,
        };
        let order = landed(3, &[], 0, 2);
        assert_eq!(
            shifts(&tiles(&ltr), &order, flow),
            [(0.0, 30.0), (-70.0, 0.0), (40.0, -30.0)]
        );
        let rtl = ltr.map(|(x, y, w, h)| (100.0 - x - w, y, w, h));
        assert_eq!(
            shifts(&tiles(&rtl), &order, flow),
            [(0.0, 30.0), (70.0, 0.0), (-40.0, -30.0)]
        );
        // As they lie, nothing moves, though the lines are centred.
        let centred = ltr.map(|(x, y, w, h)| (if y > 0.0 { x + 25.0 } else { x }, y, w, h));
        assert_eq!(shifts(&tiles(&centred), &[0, 1, 2], flow), [(0.0, 0.0); 3]);
    }

    #[test]
    fn even_columns_keep_their_lines_whatever_the_heights() {
        let cells = tiles(&[
            (0.0, 0.0, 40.0, 60.0),
            (50.0, 0.0, 40.0, 20.0),
            (0.0, 70.0, 40.0, 20.0),
            (50.0, 70.0, 40.0, 20.0),
        ]);
        let flow = Flow::Wrap {
            left: 0.0,
            right: 90.0,
        };
        assert_eq!(
            shifts(&cells, &landed(4, &[], 0, 3), flow),
            [(50.0, 30.0), (-50.0, 0.0), (50.0, -70.0), (-50.0, -40.0)]
        );
    }

    #[test]
    fn the_nearest_place_ranks_first() {
        let spots = [(0.0, 0.0), (0.0, 20.0), (0.0, 60.0)];
        assert_eq!(ranked(&spots, 0, (0.0, 45.0)), [2, 1, 0]);
        assert_eq!(ranked(&spots, 0, (0.0, 10.0)), [0, 1, 2]);
        assert_eq!(ranked(&spots, 1, (0.0, 10.0)), [1, 0, 2]);
    }

    #[test]
    fn computed_styles_are_read() {
        assert_eq!(parse_translate("none"), (0.0, 0.0));
        assert_eq!(parse_translate("12px"), (12.0, 0.0));
        assert_eq!(parse_translate("0px -3.5px"), (0.0, -3.5));
        assert_eq!(parse_duration("0.16s, 0.12s"), 160.0);
        assert_eq!(parse_duration("0s"), 0.0);
    }
}
