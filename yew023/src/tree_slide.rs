//! What slides while a row is moved among the lists of a tree
//! (`reorder_tree.rs`). Lists nest, stretch and collapse as the app's styles
//! have it, so the places are not worked out but laid out: the row is taken
//! out of the flow and a stand-in put where it would land, what moved is
//! measured, and both are undone before anything is painted.

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::AttrValue;

use crate::class;
use crate::slide::{self, Cell, Point};

pub(crate) const LIST: &str = "data-reorder-list";
pub(crate) const ACROSS: &str = "data-reorder-across";
pub(crate) const KEY: &str = "data-reorder-key";

/// The lists of a tree and the keys of their rows.
pub(crate) type Arrangement = Vec<(AttrValue, Vec<AttrValue>)>;

/// An element that slides as one: a row, or what stands beside one of the
/// elements a list is in.
pub(crate) struct Piece {
    pub(crate) el: HtmlElement,
    /// The piece it is a child of; the root is its own.
    parent: usize,
    /// Its box as seen, slides and all, within the root.
    pub(crate) seen: Cell,
    /// Its box without slides, within its parent's content.
    rest: Cell,
    boxed: bool,
    /// The lifted row or inside it.
    lifted: bool,
    /// Held in place by what scrolls (`sticky`, `fixed`).
    stuck: bool,
    pub(crate) key: Option<AttrValue>,
}

/// One list, as a row may be moved into it.
pub(crate) struct List {
    piece: usize,
    pub(crate) id: AttrValue,
    across: bool,
    rtl: bool,
    /// Its rows, the lifted one too.
    rows: Vec<usize>,
    /// The lifted row's index, in its own list.
    pub(crate) from: Option<usize>,
    /// Where the lifted row lands before each other row and after the last,
    /// within the list's content, the row gone from its place.
    places: Vec<Point>,
}

/// A tree as it lies.
pub(crate) struct Scan {
    pub(crate) pieces: Vec<Piece>,
    pub(crate) lists: Vec<List>,
    pub(crate) row: Option<usize>,
    /// How far each piece moves within its parent once the row is gone.
    gone: Vec<Point>,
}

fn scroll(el: &Element) -> Point {
    (f64::from(el.scroll_left()), f64::from(el.scroll_top()))
}

pub(crate) fn scroll_to(el: &Element, (x, y): Point) {
    let to = web_sys::ScrollToOptions::new();
    to.set_left(x);
    to.set_top(y);
    to.set_behavior(web_sys::ScrollBehavior::Instant);
    el.scroll_to_with_scroll_to_options(&to);
}

/// `el`'s box as seen within `parent`'s content.
fn within(el: &Element, parent: &Element) -> Cell {
    let (a, b) = (
        el.get_bounding_client_rect(),
        parent.get_bounding_client_rect(),
    );
    let (x, y) = scroll(parent);
    Cell {
        left: a.left() - b.left() + x,
        top: a.top() - b.top() + y,
        width: a.width(),
        height: a.height(),
    }
}

/// How far `(x, y)` is from `cell`.
fn apart(cell: Cell, (x, y): Point) -> f64 {
    let out = |v: f64, least: f64, most: f64| (least - v).max(v - most).max(0.0);
    out(x, cell.left, cell.right()).hypot(out(y, cell.top, cell.bottom()))
}

/// The places a row may land at, the rows' boxes in order without it:
/// before each, and after the last or `start` in an empty list. A row
/// without a box takes the next one's place.
fn places(cells: &[Option<Cell>], across: bool, rtl: bool, gap: f64, start: Point) -> Vec<Point> {
    let lead = |c: &Cell| (if rtl { c.right() } else { c.left }, c.top);
    let boxed: Vec<&Cell> = cells.iter().flatten().collect();
    let end = match boxed.as_slice() {
        [] => start,
        [.., last] if across && rtl => (last.left - gap, last.top),
        [.., last] if across => (last.right() + gap, last.top),
        [.., before, last] => (lead(last).0, last.bottom() + last.top - before.bottom()),
        [last] => (lead(last).0, last.bottom() + gap),
    };
    let mut next = end;
    let mut out = vec![end];
    for cell in cells.iter().rev() {
        if let Some(cell) = cell {
            next = lead(cell);
        }
        out.push(next);
    }
    out.reverse();
    out
}

/// What a probe found.
struct Probe {
    /// Each piece's box within its parent's content.
    cells: Vec<Cell>,
    /// The stand-in's, within its list's.
    space: Option<Cell>,
}

impl Scan {
    /// Reads the tree in `root`, `key`'s row the lifted one, moved by `drag`
    /// besides its slide.
    pub(crate) fn of(root: &HtmlElement, key: Option<&AttrValue>, drag: Point) -> Self {
        let mut scan = Self {
            pieces: Vec::new(),
            lists: Vec::new(),
            row: None,
            gone: Vec::new(),
        };
        let origin = root.get_bounding_client_rect();
        let zero = Cell {
            left: 0.0,
            top: 0.0,
            width: origin.width(),
            height: origin.height(),
        };
        scan.pieces.push(Piece {
            el: root.clone(),
            parent: 0,
            seen: zero,
            rest: zero,
            boxed: true,
            lifted: false,
            stuck: false,
            key: None,
        });
        scan.walk(0, (origin.left(), origin.top()), key, drag);
        scan
    }

    fn walk(&mut self, parent: usize, origin: Point, key: Option<&AttrValue>, drag: Point) {
        let Some((outer, inside)) = self.pieces.get(parent).map(|p| (p.el.clone(), p.lifted))
        else {
            return;
        };
        let list = outer.get_attribute(LIST).map(|id| {
            let across = outer.has_attribute(ACROSS);
            self.lists.push(List {
                piece: parent,
                id: id.into(),
                across,
                rtl: across && slide::computed(&outer, "direction") == "rtl",
                rows: Vec::new(),
                from: None,
                places: Vec::new(),
            });
            self.lists.len().saturating_sub(1)
        });
        let children = outer.children();
        for i in 0..children.length() {
            let Some(el) = children
                .item(i)
                .and_then(|c| c.dyn_into::<HtmlElement>().ok())
                .filter(|c| !c.class_list().contains(class::VISUALLY_HIDDEN))
            else {
                continue;
            };
            let own = list
                .and_then(|_| el.get_attribute(KEY))
                .map(AttrValue::from);
            let lifted = own.is_some() && own.as_ref() == key;
            let rect = el.get_bounding_client_rect();
            let seen = Cell {
                left: rect.left() - origin.0,
                top: rect.top() - origin.1,
                width: rect.width(),
                height: rect.height(),
            };
            let mut rest = within(&el, &outer);
            let mut by = slide::parse_translate(&slide::computed(&el, "translate"));
            if lifted && el.class_list().contains(class::LIFTED) {
                by = (by.0 + drag.0, by.1 + drag.1);
            }
            rest.left -= by.0;
            rest.top -= by.1;
            let at = self.pieces.len();
            let holds = el.has_attribute(LIST)
                || el
                    .query_selector(&format!("[{LIST}]"))
                    .is_ok_and(|l| l.is_some());
            let position = slide::computed(&el, "position");
            self.pieces.push(Piece {
                parent,
                seen,
                rest,
                boxed: rect.width() > 0.0 || rect.height() > 0.0,
                lifted: inside || lifted,
                stuck: matches!(position.as_str(), "sticky" | "fixed"),
                key: own,
                el,
            });
            if let Some(list) = list.and_then(|l| self.lists.get_mut(l)) {
                if lifted {
                    list.from = Some(list.rows.len());
                }
                list.rows.push(at);
            }
            if lifted {
                self.row = Some(at);
            }
            if holds {
                self.walk(at, origin, key, drag);
            }
        }
    }

    pub(crate) fn arrangement(&self) -> Arrangement {
        self.lists
            .iter()
            .map(|list| {
                let keys = list.rows.iter().filter_map(|r| self.pieces.get(*r));
                let keys = keys.map(|p| p.key.clone().unwrap_or_default()).collect();
                (list.id.clone(), keys)
            })
            .collect()
    }

    /// The list and the index of the lifted row.
    pub(crate) fn home(&self) -> Option<(AttrValue, usize)> {
        self.lists
            .iter()
            .find_map(|l| Some((l.id.clone(), l.from?)))
    }

    /// Whether moves between the lists are marked, not slid: rows side by
    /// side share their line's width, so they would change size, which no
    /// slide can show.
    pub(crate) fn marks(&self) -> bool {
        self.lists.iter().any(|l| l.across)
    }

    /// Where a piece lies now in the window, its parents' scrolling and all:
    /// with `by`, how far each piece has moved within its parent.
    fn at(&self, piece: usize, by: &[Point]) -> Point {
        let (mut x, mut y) = (0.0, 0.0);
        let mut at = piece;
        while at != 0
            && let Some(p) = self.pieces.get(at)
            && let Some(parent) = self.pieces.get(p.parent)
        {
            let (sx, sy) = scroll(&parent.el);
            let (bx, by) = by.get(at).copied().unwrap_or_default();
            x += p.rest.left - sx + bx;
            y += p.rest.top - sy + by;
            at = p.parent;
        }
        let root = self.pieces.first().map(|p| p.el.get_bounding_client_rect());
        root.map_or((x, y), |r| (x + r.left(), y + r.top()))
    }

    /// The lifted row's own place in the window.
    pub(crate) fn row_at(&self) -> Option<Point> {
        Some(self.at(self.row?, &[]))
    }

    /// The target list's own box, for scrolling it into view.
    pub(crate) fn list_at(&self, id: &str) -> Option<Cell> {
        self.slid(self.lists.iter().find(|l| l.id == id)?.piece, &[])
    }

    pub(crate) fn list_el(&self, id: &str) -> Option<Element> {
        let list = self.lists.iter().find(|l| l.id == id)?;
        Some(self.pieces.get(list.piece)?.el.clone().into())
    }

    /// `piece`'s box in the window once every piece has moved `by`.
    pub(crate) fn slid(&self, piece: usize, by: &[Point]) -> Option<Cell> {
        let (left, top) = self.at(piece, by);
        let rest = self.pieces.get(piece)?.rest;
        Some(Cell { left, top, ..rest })
    }

    /// The row at `index` of the list `id`.
    pub(crate) fn index_in(&self, id: &str, index: usize) -> Option<usize> {
        let list = self.lists.iter().find(|l| l.id == id)?;
        list.rows.get(index).copied()
    }

    pub(crate) fn row_in(&self, id: &str, index: usize) -> Option<&Element> {
        Some(self.pieces.get(self.index_in(id, index)?)?.el.as_ref())
    }

    /// Lays the tree out with the lifted row out of its place and, with
    /// `to`, a stand-in before that row of that list, and puts it back.
    fn probe(&self, to: Option<(usize, usize)>) -> Option<Probe> {
        let row = self.pieces.get(self.row?)?;
        let root = self.pieces.first()?.el.clone();
        let mut scrolls = Vec::new();
        let mut note = |el: &Element| scrolls.push((el.clone(), scroll(el)));
        for piece in &self.pieces {
            if piece.el.scroll_left() != 0 || piece.el.scroll_top() != 0 {
                note(&piece.el);
            }
        }
        let mut outer = root.parent_element();
        while let Some(el) = outer {
            note(&el);
            outer = el.parent_element();
        }

        let style = row.el.get_attribute("style");
        let space = to.and_then(|(list, before)| {
            let list = self.lists.get(list)?;
            let into = &self.pieces.get(list.piece)?.el;
            let space = row.el.clone_node().ok()?.dyn_into::<HtmlElement>().ok()?;
            for name in ["id", KEY, "data-testid", "style", "tabindex"] {
                let _ = space.remove_attribute(name);
            }
            let height = format!("{}px", row.rest.height);
            for (name, value) in [
                ("box-sizing", "border-box"),
                ("height", &height),
                ("min-height", &height),
                ("transform", "none"),
                ("transition", "none"),
                ("visibility", "hidden"),
            ] {
                let _ = space.style().set_property(name, value);
            }
            let others = list.rows.iter().filter(|r| Some(**r) != self.row);
            let next = others.copied().nth(before).and_then(|r| self.pieces.get(r));
            into.insert_before(&space, next.map(|p| p.el.as_ref()))
                .ok()?;
            if list.across && slide::computed(&space, "flex-basis") == "auto" {
                let width = format!("{}px", row.rest.width);
                let _ = space.style().set_property("width", &width);
            }
            Some((space, into.clone()))
        });
        for (name, value) in [
            ("box-sizing", "border-box"),
            ("width", &*format!("{}px", row.rest.width)),
            ("height", &*format!("{}px", row.rest.height)),
            ("position", "absolute"),
        ] {
            let _ = row.el.style().set_property(name, value);
        }

        let cells = self
            .pieces
            .iter()
            .map(|p| match self.pieces.get(p.parent) {
                Some(parent) if !p.lifted => within(&p.el, &parent.el),
                _ => p.rest,
            })
            .collect();
        let cell = space.as_ref().map(|(space, into)| within(space, into));

        if let Some((space, _)) = &space {
            space.remove();
        }
        let _ = match style {
            Some(style) => row.el.set_attribute("style", &style),
            None => row.el.remove_attribute("style"),
        };
        // What became shorter for a moment has scrolled.
        for (el, at) in scrolls {
            if scroll(&el) != at {
                scroll_to(&el, at);
            }
        }
        Some(Probe { cells, space: cell })
    }

    /// How far each piece moved within its parent in `cells`.
    fn moved(&self, cells: &[Cell]) -> Vec<Point> {
        self.pieces
            .iter()
            .zip(cells)
            .map(|(p, now)| {
                let was = self
                    .pieces
                    .get(p.parent)
                    .map(|parent| within(&p.el, &parent.el));
                match was {
                    Some(was) if p.boxed && !p.lifted && !p.stuck => {
                        let by = (now.left - was.left, now.top - was.top);
                        if by.0.hypot(by.1) < 0.5 {
                            (0.0, 0.0)
                        } else {
                            by
                        }
                    }
                    _ => (0.0, 0.0),
                }
            })
            .collect()
    }

    /// Finds where the lifted row may land in each list.
    pub(crate) fn find_places(&mut self) {
        let Some(probe) = self.probe(None) else {
            return;
        };
        self.gone = self.moved(&probe.cells);
        for list in &mut self.lists {
            let Some(own) = self.pieces.get(list.piece) else {
                continue;
            };
            let cells: Vec<Option<Cell>> = list
                .rows
                .iter()
                .filter(|r| Some(**r) != self.row)
                .map(|r| {
                    let (p, by) = (self.pieces.get(*r)?, self.gone.get(*r)?);
                    p.boxed.then_some(Cell {
                        left: p.rest.left + by.0,
                        top: p.rest.top + by.1,
                        ..p.rest
                    })
                })
                .collect();
            let gap = if list.across { "column-gap" } else { "row-gap" };
            let edge = |side: &str| {
                slide::pixels(&own.el, &format!("padding-{side}"))
                    + slide::pixels(&own.el, &format!("border-{side}-width"))
            };
            let side = if list.rtl {
                own.rest.width - edge("right")
            } else {
                edge("left")
            };
            let gap = slide::pixels(&own.el, gap);
            list.places = places(&cells, list.across, list.rtl, gap, (side, edge("top")));
        }
    }

    /// Where the lifted row aims with its corner at `corner` and the pointer
    /// at `at`: a list by its id and an index there without the row, of those
    /// that `allows` takes. It depends on nothing that slides, so no aim
    /// undoes itself.
    pub(crate) fn aim(
        &self,
        corner: Point,
        at: Point,
        allows: impl Fn(&AttrValue, usize) -> bool,
    ) -> Option<(AttrValue, usize)> {
        let marks = self.marks();
        let width = self.pieces.get(self.row?)?.rest.width;
        // Lists close up as the row leaves, so the row's top is held against
        // where they are then; marked ones stay, under the pointer.
        let (point, by) = if marks {
            (at, &[][..])
        } else {
            ((at.0, corner.1), self.gone.as_slice())
        };
        let mut near: Vec<(f64, usize, &List)> = self
            .lists
            .iter()
            .enumerate()
            .filter_map(|(i, list)| {
                let piece = self
                    .pieces
                    .get(list.piece)
                    .filter(|p| !p.lifted && p.boxed)?;
                let (left, top) = self.at(list.piece, by);
                let cell = Cell {
                    left,
                    top,
                    ..piece.rest
                };
                Some((apart(cell, point), i, list))
            })
            .collect();
        // The innermost of those it is in.
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));

        let ranked = |list: &List| -> Vec<usize> {
            if marks && list.from.is_none() {
                let middles: Vec<f64> = list
                    .rows
                    .iter()
                    .map(|r| match self.slid(*r, &[]) {
                        Some(c) if c.width > 0.0 || c.height > 0.0 => {
                            if list.across {
                                c.left + c.width / 2.0
                            } else {
                                c.top + c.height / 2.0
                            }
                        }
                        _ => f64::NAN,
                    })
                    .collect();
                let slot = crate::reorder::slot_at(&middles, if list.across { at.0 } else { at.1 });
                let mut all: Vec<usize> = (0..=list.rows.len()).collect();
                all.sort_by_key(|i| i.abs_diff(slot));
                return all;
            }
            let (x, y) = self.at(list.piece, &self.gone);
            let (sx, sy) = self
                .pieces
                .get(list.piece)
                .map_or((0.0, 0.0), |p| scroll(&p.el));
            let lead = if list.rtl { corner.0 + width } else { corner.0 };
            let here = (
                if list.across { lead - x + sx } else { 0.0 },
                corner.1 - y + sy,
            );
            let spots: Vec<Point> = list
                .places
                .iter()
                .map(|p| (if list.across { p.0 } else { 0.0 }, p.1))
                .collect();
            slide::ranked(&spots, list.from.unwrap_or_default(), here)
        };
        let under = near
            .iter()
            .take_while(|n| n.0 <= 0.0)
            .find_map(|(_, _, list)| {
                let first = *ranked(list).first()?;
                allows(&list.id, first).then(|| (list.id.clone(), first))
            });
        under.or_else(|| {
            near.iter().find_map(|(_, _, list)| {
                let to = ranked(list).into_iter().find(|to| allows(&list.id, *to))?;
                Some((list.id.clone(), to))
            })
        })
    }

    /// How far each piece slides, within its parent, for the lifted row to
    /// land at `to` of the list `id`; `alone`: the row only.
    pub(crate) fn shifts(&self, id: &str, to: usize, alone: bool) -> Option<Vec<Point>> {
        let list = self.lists.iter().position(|l| l.id == id)?;
        let into = self.lists.get(list)?.piece;
        let probe = self.probe(Some((list, to)))?;
        let space = probe.space?;
        let after = self.moved(&probe.cells);
        let (sx, sy) = scroll(&self.pieces.get(into)?.el);
        let (x, y) = self.at(into, &after);
        let mut shifts = if alone {
            vec![(0.0, 0.0); self.pieces.len()]
        } else {
            after
        };
        let row = self.row?;
        let own = self.at(row, &shifts);
        *shifts.get_mut(row)? = (x - sx + space.left - own.0, y - sy + space.top - own.1);
        Some(shifts)
    }

    /// How far each piece is, within its parent, from where `was` had it:
    /// the same element, else the row of the same key.
    pub(crate) fn since(&self, was: &Self) -> Vec<Point> {
        let mut whole: Vec<Point> = Vec::new();
        let mut out = Vec::new();
        // Parents come first.
        let root = self.at(0, &[]);
        for (i, piece) in self.pieces.iter().enumerate() {
            let outer = whole.get(piece.parent).copied().unwrap_or_default();
            let old = was
                .pieces
                .get(i)
                .filter(|o| o.el == piece.el)
                .or_else(|| was.pieces.iter().find(|o| o.el == piece.el))
                .or_else(|| {
                    let key = piece.key.as_ref()?;
                    was.pieces.iter().find(|o| o.key.as_ref() == Some(key))
                })
                .filter(|o| o.boxed && piece.boxed && !piece.stuck && i != 0);
            let by = old.map_or(outer, |old| {
                let (x, y) = self.at(i, &[]);
                (old.seen.left - x + root.0, old.seen.top - y + root.1)
            });
            let own = (by.0 - outer.0, by.1 - outer.1);
            whole.push(by);
            out.push(if own.0.hypot(own.1) < 0.5 {
                (0.0, 0.0)
            } else {
                own
            });
        }
        out
    }

    /// The pieces around the lifted row, the root left out.
    pub(crate) fn around(&self, row: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut at = row;
        while let Some(p) = self.pieces.get(at).filter(|p| p.parent != 0) {
            at = p.parent;
            out.push(at);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(left: f64, top: f64, width: f64, height: f64) -> Option<Cell> {
        Some(Cell {
            left,
            top,
            width,
            height,
        })
    }

    #[test]
    fn a_row_lands_before_each_row_and_after_the_last() {
        let rows = [cell(0.0, 4.0, 90.0, 20.0), cell(0.0, 30.0, 90.0, 40.0)];
        assert_eq!(
            places(&rows, false, false, 0.0, (0.0, 4.0)),
            [(0.0, 4.0), (0.0, 30.0), (0.0, 76.0)]
        );
        assert_eq!(places(&[], false, false, 6.0, (8.0, 4.0)), [(8.0, 4.0)]);
        assert_eq!(
            places(&rows[..1], false, false, 6.0, (0.0, 4.0)),
            [(0.0, 4.0), (0.0, 30.0)]
        );
    }

    #[test]
    fn a_row_without_a_box_takes_the_next_ones_place() {
        let rows = [None, cell(0.0, 4.0, 90.0, 20.0), None];
        assert_eq!(
            places(&rows, false, false, 6.0, (0.0, 4.0)),
            [(0.0, 4.0), (0.0, 4.0), (0.0, 30.0), (0.0, 30.0)]
        );
    }

    #[test]
    fn rows_side_by_side_are_held_against_their_leading_edges() {
        let rows = [cell(0.0, 0.0, 40.0, 20.0), cell(50.0, 0.0, 30.0, 20.0)];
        assert_eq!(
            places(&rows, true, false, 10.0, (0.0, 0.0)),
            [(0.0, 0.0), (50.0, 0.0), (90.0, 0.0)]
        );
        let rows = [cell(60.0, 0.0, 40.0, 20.0), cell(20.0, 0.0, 30.0, 20.0)];
        assert_eq!(
            places(&rows, true, true, 10.0, (100.0, 0.0)),
            [(100.0, 0.0), (50.0, 0.0), (10.0, 0.0)]
        );
    }

    #[test]
    fn a_point_is_as_far_from_a_list_as_from_its_nearest_edge() {
        let list = Cell {
            left: 10.0,
            top: 10.0,
            width: 20.0,
            height: 20.0,
        };
        assert_eq!(apart(list, (15.0, 30.0)), 0.0);
        assert_eq!(apart(list, (15.0, 4.0)), 6.0);
        assert_eq!(apart(list, (33.0, 34.0)), 5.0);
    }
}
