//! Where a popover goes beside its anchor, and what dismisses it.

use web_sys::{Element, Node};

/// Between the anchor and the popover, in pixels.
pub(crate) const GAP: f64 = 4.0;

/// Between the popover and the viewport's edges, in pixels.
pub(crate) const EDGE: f64 = 8.0;

/// A box in viewport coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    #[must_use]
    pub fn new(left: f64, top: f64, width: f64, height: f64) -> Self {
        Self {
            left,
            top,
            width,
            height,
        }
    }

    pub fn right(&self) -> f64 {
        self.left + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.top + self.height
    }

    /// The part of this box inside `other` (empty when they do not meet).
    pub fn clip(&self, other: Rect) -> Rect {
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        Rect {
            left,
            top,
            width: (self.right().min(other.right()) - left).max(0.0),
            height: (self.bottom().min(other.bottom()) - top).max(0.0),
        }
    }

    pub(crate) fn of(element: &Element) -> Self {
        let r = element.get_bounding_client_rect();
        Self {
            left: r.left(),
            top: r.top(),
            width: r.width(),
            height: r.height(),
        }
    }
}

/// Which side of its anchor a popover opens on; it flips to the opposite
/// side when that has more room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Side {
    #[default]
    Below,
    Above,
    /// Before the anchor (left, in a left-to-right page).
    Start,
    /// After the anchor.
    End,
}

impl Side {
    fn opposite(self) -> Self {
        match self {
            Side::Below => Side::Above,
            Side::Above => Side::Below,
            Side::Start => Side::End,
            Side::End => Side::Start,
        }
    }
}

/// How a popover lines up with its anchor along the side it opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PopoverAlign {
    /// Their start (left or top) edges together.
    #[default]
    Start,
    Center,
    End,
}

/// Where a popover goes: its corner, the side it ended up on, and the most
/// it may be along the axis it opened in before it scrolls.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Placed {
    pub left: f64,
    pub top: f64,
    pub side: Side,
    pub max_height: f64,
}

impl Placed {
    /// Its place as a popup's inline style, its `transform-origin` (what its
    /// entrance grows from) on its anchor's side.
    pub(crate) fn style(&self) -> String {
        let origin = match self.side {
            Side::Below => "top",
            Side::Above => "bottom",
            Side::Start => "right",
            Side::End => "left",
        };
        format!(
            "--popover-left: {}px; --popover-top: {}px; --popover-max-height: {}px; transform-origin: {origin};",
            self.left, self.top, self.max_height
        )
    }

    pub(crate) fn near(&self, other: &Placed) -> bool {
        self.side == other.side
            && (self.left - other.left).abs() < 0.5
            && (self.top - other.top).abs() < 0.5
            && (self.max_height - other.max_height).abs() < 0.5
    }
}

/// What a popover too tall for both sides of its anchor does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fit {
    /// It takes the side with more room and scrolls in it.
    #[default]
    Scroll,
    /// It stays on its side and slides along it, over the anchor, until it
    /// fits the viewport; it scrolls only when taller than the viewport.
    Slide,
}

/// Places a popover of `size` (width, height) beside `anchor`, inside
/// `viewport`: on `side` unless it does not fit there and the opposite
/// side has more room, aligned by `align`, and moved back inside the
/// viewport where it would leave it. Its height is capped by the room on
/// the side it took, never by moving it over the anchor.
pub fn place(
    anchor: Rect,
    size: (f64, f64),
    viewport: Rect,
    side: Side,
    align: PopoverAlign,
) -> Placed {
    place_fit(anchor, size, viewport, side, align, Fit::Scroll)
}

/// [`place`], with `fit` deciding what a popover too tall for both sides
/// above and below its anchor does.
pub fn place_fit(
    anchor: Rect,
    size: (f64, f64),
    viewport: Rect,
    side: Side,
    align: PopoverAlign,
    fit: Fit,
) -> Placed {
    let (width, height) = size;
    let room = |side: Side| match side {
        Side::Below => viewport.bottom() - anchor.bottom() - GAP - EDGE,
        Side::Above => anchor.top - viewport.top - GAP - EDGE,
        Side::Start => anchor.left - viewport.left - GAP - EDGE,
        Side::End => viewport.right() - anchor.right() - GAP - EDGE,
    };
    let need = match side {
        Side::Below | Side::Above => height,
        Side::Start | Side::End => width,
    };
    let slides = fit == Fit::Slide
        && matches!(side, Side::Below | Side::Above)
        && need > room(side)
        && need > room(side.opposite());
    let side = if !slides && need > room(side) && room(side.opposite()) > room(side) {
        side.opposite()
    } else {
        side
    };

    // Lined up along the cross axis, then kept inside the viewport.
    let along = |start: f64, length: f64, own: f64, low: f64, high: f64| {
        let at = match align {
            PopoverAlign::Start => start,
            PopoverAlign::Center => start + (length - own) / 2.0,
            PopoverAlign::End => start + length - own,
        };
        at.min(high - EDGE - own).max(low + EDGE)
    };

    match side {
        Side::Below | Side::Above => {
            let max_height = if slides {
                (viewport.height - 2.0 * EDGE).max(0.0)
            } else {
                room(side).max(0.0)
            };
            let shown = height.min(max_height);
            let top = match (side, slides) {
                (Side::Below, false) => anchor.bottom() + GAP,
                (_, false) => anchor.top - GAP - shown,
                (Side::Below, true) => viewport.bottom() - EDGE - shown,
                (_, true) => viewport.top + EDGE,
            };
            let left = along(
                anchor.left,
                anchor.width,
                width,
                viewport.left,
                viewport.right(),
            );
            Placed {
                left,
                top,
                side,
                max_height,
            }
        }
        Side::Start | Side::End => {
            let max_height = (viewport.height - 2.0 * EDGE).max(0.0);
            let shown = height.min(max_height);
            let left = if side == Side::End {
                anchor.right() + GAP
            } else {
                anchor.left - GAP - width
            };
            let left = left
                .min(viewport.right() - EDGE - width)
                .max(viewport.left + EDGE);
            let top = along(
                anchor.top,
                anchor.height,
                shown,
                viewport.top,
                viewport.bottom(),
            );
            Placed {
                left,
                top,
                side,
                max_height,
            }
        }
    }
}

/// The room an open popover keeps its side with: content that grows past
/// its side's room scrolls there rather than flipping the popover across
/// its anchor, while the side has at least this much (or all it needs).
pub(crate) const KEEP_ROOM: f64 = 200.0;

/// The height a popover takes given the room: its content's and border's
/// where `max_height`, the room it was last given, is what cuts it, else its
/// own, which its stylesheet may cap below its content's (a list of so many
/// rows, scrolling).
pub(crate) fn natural_height(
    offset: f64,
    client: f64,
    scroll: f64,
    max_height: Option<f64>,
) -> f64 {
    match max_height {
        Some(max) if offset + 1.0 >= max => scroll + (offset - client).max(0.0),
        _ => offset,
    }
}

/// [`place_fit`] for a popover already open on `kept`: it stays on that
/// side (above or below) while the side has `KEEP_ROOM` or all it needs,
/// capped to the room there, so growing content never makes it jump.
pub(crate) fn place_kept(
    anchor: Rect,
    size: (f64, f64),
    viewport: Rect,
    side: Side,
    align: PopoverAlign,
    fit: Fit,
    kept: Option<Side>,
) -> Placed {
    let (width, height) = size;
    let room = match kept {
        Some(Side::Below) => Some(viewport.bottom() - anchor.bottom() - GAP - EDGE),
        Some(Side::Above) => Some(anchor.top - viewport.top - GAP - EDGE),
        _ => None,
    };
    match (kept, room) {
        (Some(kept), Some(room)) if room >= height.min(KEEP_ROOM) => place_fit(
            anchor,
            (width, height.min(room)),
            viewport,
            kept,
            align,
            fit,
        ),
        _ => place_fit(anchor, size, viewport, side, align, fit),
    }
}

/// Why a popover asks its owner to close it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Dismiss {
    /// A press outside it and its anchor: focus stays where the press put it.
    Outside,
    /// Escape: focus goes back to the anchor.
    Escape,
    /// The sheet's close button: focus goes back to the anchor.
    Close,
}

impl Dismiss {
    /// Whether closing for this reason hands focus back to the anchor.
    pub fn returns_focus(self) -> bool {
        self != Dismiss::Outside
    }

    /// The dismissal a key asks for.
    pub fn for_key(key: &str) -> Option<Self> {
        (key == "Escape").then_some(Dismiss::Escape)
    }

    /// The dismissal a press asks for, by whether it fell inside the anchor
    /// or the popover.
    pub fn for_press(in_anchor: bool, in_popover: bool) -> Option<Self> {
        (!in_anchor && !in_popover).then_some(Dismiss::Outside)
    }
}

/// The ancestors of `element` whose overflow clips it.
pub(crate) fn clippers(element: &Element) -> Vec<Element> {
    let Some(window) = web_sys::window() else {
        return Vec::new();
    };
    let style = |e: &Element, property: &str| {
        window
            .get_computed_style(e)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value(property).ok())
            .unwrap_or_default()
    };
    let mut chain = Vec::new();
    let mut at = Some(element.clone());
    while let Some(e) = at {
        if e.tag_name() == "BODY" || e.tag_name() == "HTML" {
            break;
        }
        let clips = ["overflow-x", "overflow-y"]
            .iter()
            .any(|p| !matches!(style(&e, p).as_str(), "" | "visible"));
        let fixed = style(&e, "position") == "fixed";
        at = e.parent_element();
        chain.push((e, Clip { clips, fixed }));
    }
    let keep = clipping(&chain.iter().map(|(_, c)| *c).collect::<Vec<_>>());
    chain
        .into_iter()
        .enumerate()
        .filter(|(i, _)| keep.contains(i))
        .map(|(_, (e, _))| e)
        .collect()
}

/// One box from an element up through its ancestors.
#[derive(Clone, Copy)]
pub(crate) struct Clip {
    clips: bool,
    fixed: bool,
}

/// Which of `chain` (the element first, then its ancestors) clip the
/// element: those with overflow below the first fixed box, which leaves
/// the ones above it behind.
pub(crate) fn clipping(chain: &[Clip]) -> Vec<usize> {
    let mut found = Vec::new();
    for (i, c) in chain.iter().enumerate() {
        if i > 0 && c.clips {
            found.push(i);
        }
        if c.fixed {
            break;
        }
    }
    found
}

/// Whether `anchor` is out of sight: not laid out, or wholly outside one
/// of the boxes clipping it.
pub(crate) fn out_of_sight(anchor: &Element, clippers: &[Element]) -> bool {
    if anchor.get_client_rects().length() == 0 {
        return true;
    }
    let at = Rect::of(anchor);
    clippers.iter().any(|c| {
        let b = Rect::of(c);
        at.bottom() <= b.top || at.top >= b.bottom() || at.right() <= b.left || at.left >= b.right()
    })
}

/// The box a popover beside `anchor` is placed and kept inside: the
/// viewport, cut to `anchor`'s closest ancestor matching the selector
/// `within` when it has one.
pub fn placement_bounds(anchor: &Element, within: Option<&str>) -> Option<Rect> {
    let viewport = viewport()?;
    Some(
        match within.and_then(|w| anchor.closest(w).ok().flatten()) {
            Some(boxed) => viewport.clip(Rect::of(&boxed)),
            None => viewport,
        },
    )
}

pub(crate) fn viewport() -> Option<Rect> {
    let root = web_sys::window()?.document()?.document_element()?;
    Some(Rect {
        left: 0.0,
        top: 0.0,
        width: f64::from(root.client_width()),
        height: f64::from(root.client_height()),
    })
}

/// Whether a popover closing with focus nowhere hands it back to its
/// anchor: as its dismissal says (`Escape` and `Close` do, `Outside` does
/// not), else when its owner closed it only if focus or a press was ever
/// inside it, so a card that only the pointer opened and left (a hover
/// card) does not take focus to its anchor as it goes.
pub(crate) fn hands_back(dismissed: Option<bool>, inside: bool) -> bool {
    dismissed.unwrap_or(inside)
}

/// Whether focus is nowhere: on `<body>`, where it falls when the element
/// that had it goes.
pub(crate) fn focus_lost() -> bool {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    match (document.active_element(), document.body()) {
        (None, _) => true,
        (Some(active), Some(body)) => {
            AsRef::<Node>::as_ref(&active).is_same_node(Some(body.as_ref()))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: Rect = Rect {
        left: 0.0,
        top: 0.0,
        width: 800.0,
        height: 600.0,
    };

    fn anchor(left: f64, top: f64) -> Rect {
        Rect {
            left,
            top,
            width: 100.0,
            height: 30.0,
        }
    }

    #[test]
    fn a_popover_capped_by_its_stylesheet_is_placed_at_that_height() {
        // A list of 236 scrolling 460: at first, and with room to spare.
        assert_eq!(natural_height(236.0, 234.0, 460.0, None), 236.0);
        assert_eq!(natural_height(236.0, 234.0, 460.0, Some(473.0)), 236.0);
        // Cut by the room it was given.
        assert_eq!(natural_height(150.0, 148.0, 460.0, Some(150.0)), 462.0);
        assert_eq!(natural_height(150.0, 148.0, 460.0, Some(150.4)), 462.0);
    }

    #[test]
    fn a_fixed_box_escapes_the_scrollers_around_it() {
        let c = |clips, fixed| Clip { clips, fixed };
        let plain = [
            c(false, false),
            c(true, false),
            c(false, false),
            c(true, false),
        ];
        assert_eq!(clipping(&plain), [1, 3]);
        let anchor_fixed = [c(false, true), c(true, false), c(true, false)];
        assert!(clipping(&anchor_fixed).is_empty());
        let fixed_between = [
            c(false, false),
            c(true, false),
            c(false, true),
            c(true, false),
        ];
        assert_eq!(clipping(&fixed_between), [1]);
        assert!(clipping(&[c(true, false)]).is_empty());
    }

    #[test]
    fn it_opens_below_aligned_to_the_anchor() {
        let p = place(
            anchor(100.0, 100.0),
            (200.0, 150.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Start,
        );
        assert_eq!((p.left, p.top, p.side), (100.0, 134.0, Side::Below));
        assert_eq!(p.max_height, 600.0 - 130.0 - GAP - EDGE);

        let end = place(
            anchor(300.0, 100.0),
            (200.0, 150.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::End,
        );
        assert_eq!(end.left, 200.0);
        let center = place(
            anchor(300.0, 100.0),
            (200.0, 150.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Center,
        );
        assert_eq!(center.left, 250.0);
    }

    #[test]
    fn an_open_popover_keeps_its_side_as_it_grows() {
        // Opened below with room for it; grown past the room below, it
        // stays there, capped, rather than flipping above.
        let at = anchor(100.0, 300.0);
        let room = 600.0 - 330.0 - GAP - EDGE;
        let p = place_kept(
            at,
            (200.0, 280.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Start,
            Fit::Scroll,
            Some(Side::Below),
        );
        assert_eq!(p.side, Side::Below);
        assert_eq!(p.max_height, room);
        assert_eq!(p.top, 330.0 + GAP);

        // Unopened, the same size flips.
        let p = place(
            at,
            (200.0, 280.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Start,
        );
        assert_eq!(p.side, Side::Above);

        // Too little room left on its side (scrolled near the edge): flips.
        let p = place_kept(
            anchor(100.0, 500.0),
            (200.0, 280.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Start,
            Fit::Scroll,
            Some(Side::Below),
        );
        assert_eq!(p.side, Side::Above);
    }

    #[test]
    fn it_flips_only_when_the_other_side_has_more_room() {
        // Near the bottom: flips above, and ends a gap above the anchor.
        let p = place(
            anchor(100.0, 500.0),
            (200.0, 150.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Start,
        );
        assert_eq!(p.side, Side::Above);
        assert_eq!(p.top, 500.0 - GAP - 150.0);

        // Too tall for either side: stays where there is more room, capped.
        let p = place(
            anchor(100.0, 200.0),
            (200.0, 900.0),
            VIEWPORT,
            Side::Above,
            PopoverAlign::Start,
        );
        assert_eq!(p.side, Side::Below);
        assert_eq!(p.max_height, 600.0 - 230.0 - GAP - EDGE);
        assert_eq!(p.top, 230.0 + GAP);

        // Sideways: flips to the other side of the anchor.
        let p = place(
            anchor(680.0, 100.0),
            (200.0, 100.0),
            VIEWPORT,
            Side::End,
            PopoverAlign::Start,
        );
        assert_eq!(p.side, Side::Start);
        assert_eq!(p.left, 680.0 - GAP - 200.0);
    }

    #[test]
    fn sliding_keeps_its_side_and_fits_over_the_anchor() {
        let at = |top, height, side, fit| {
            place_fit(
                anchor(100.0, top),
                (200.0, height),
                VIEWPORT,
                side,
                PopoverAlign::Start,
                fit,
            )
        };
        // Too tall for either side: slid up from below to the bottom edge.
        let p = at(200.0, 500.0, Side::Below, Fit::Slide);
        assert_eq!((p.side, p.top), (Side::Below, 600.0 - EDGE - 500.0));
        assert_eq!(p.max_height, 600.0 - 2.0 * EDGE);
        // From above, down to the top edge.
        let p = at(400.0, 500.0, Side::Above, Fit::Slide);
        assert_eq!((p.side, p.top), (Side::Above, EDGE));
        // Taller than the viewport: at the edge, capped to it.
        let p = at(200.0, 900.0, Side::Below, Fit::Slide);
        assert_eq!((p.top, p.max_height), (EDGE, 600.0 - 2.0 * EDGE));
        // Fitting a side, it is placed as `place` places it.
        for (top, side) in [
            (100.0, Side::Below),
            (500.0, Side::Below),
            (300.0, Side::Above),
        ] {
            assert_eq!(
                at(top, 150.0, side, Fit::Slide),
                at(top, 150.0, side, Fit::Scroll)
            );
        }
        assert_eq!(
            at(200.0, 500.0, Side::Below, Fit::Scroll),
            place(
                anchor(100.0, 200.0),
                (200.0, 500.0),
                VIEWPORT,
                Side::Below,
                PopoverAlign::Start
            )
        );
        // Sideways, it is never slid over the anchor.
        assert_eq!(
            place_fit(
                anchor(300.0, 100.0),
                (500.0, 100.0),
                VIEWPORT,
                Side::End,
                PopoverAlign::Start,
                Fit::Slide
            ),
            place(
                anchor(300.0, 100.0),
                (500.0, 100.0),
                VIEWPORT,
                Side::End,
                PopoverAlign::Start
            )
        );
    }

    #[test]
    fn a_box_within_bounds_it_to_their_overlap() {
        let window = Rect {
            left: 500.0,
            top: -50.0,
            width: 400.0,
            height: 300.0,
        };
        assert_eq!(
            VIEWPORT.clip(window),
            Rect {
                left: 500.0,
                top: 0.0,
                width: 300.0,
                height: 250.0
            }
        );
        let apart = Rect {
            left: 900.0,
            ..window
        };
        assert_eq!(VIEWPORT.clip(apart).width, 0.0);
        // Placed inside the window, not over the page to its left.
        let p = place(
            anchor(520.0, 100.0),
            (200.0, 100.0),
            VIEWPORT.clip(window),
            Side::Below,
            PopoverAlign::End,
        );
        assert_eq!(p.left, 500.0 + EDGE);
    }

    #[test]
    fn it_is_clipped_to_the_viewport() {
        // Off the right edge: moved back in.
        let p = place(
            anchor(750.0, 100.0),
            (200.0, 100.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Start,
        );
        assert_eq!(p.left, 800.0 - EDGE - 200.0);
        // Off the left edge.
        let p = place(
            anchor(0.0, 100.0),
            (300.0, 100.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::End,
        );
        assert_eq!(p.left, EDGE);
        // Sideways, its top kept inside.
        let p = place(
            anchor(100.0, 580.0),
            (200.0, 100.0),
            VIEWPORT,
            Side::End,
            PopoverAlign::Start,
        );
        assert_eq!(p.top, 600.0 - EDGE - 100.0);
    }

    #[test]
    fn placement_holds_for_the_same_input() {
        let at = |w| {
            place(
                anchor(100.0, 100.0),
                (w, 150.0),
                VIEWPORT,
                Side::Below,
                PopoverAlign::Start,
            )
        };
        assert!(at(200.0).near(&at(200.0)));
        assert!(!at(200.0).near(&place(
            anchor(100.0, 101.0),
            (200.0, 150.0),
            VIEWPORT,
            Side::Below,
            PopoverAlign::Start
        )));
    }

    #[test]
    fn a_press_outside_dismisses_without_returning_focus() {
        assert_eq!(Dismiss::for_press(false, false), Some(Dismiss::Outside));
        assert_eq!(Dismiss::for_press(true, false), None);
        assert_eq!(Dismiss::for_press(false, true), None);
        assert!(!Dismiss::Outside.returns_focus());
    }

    #[test]
    fn closed_by_its_owner_it_hands_focus_back_only_if_it_had_it() {
        assert!(hands_back(None, true));
        assert!(!hands_back(None, false));
        assert!(hands_back(Some(true), false));
        assert!(!hands_back(Some(false), true));
    }

    #[test]
    fn escape_and_close_dismiss_and_return_focus() {
        assert_eq!(Dismiss::for_key("Escape"), Some(Dismiss::Escape));
        assert_eq!(Dismiss::for_key("Enter"), None);
        assert!(Dismiss::Escape.returns_focus());
        assert!(Dismiss::Close.returns_focus());
    }
}
