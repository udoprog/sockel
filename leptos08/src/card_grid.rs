//! CardGrid (`style/_card-grid.scss`).

use leptos::prelude::*;

use crate::class;
use crate::props::{get, own, tagged};

/// How wide a card-grid column starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum GridSize {
    /// `--card-grid-min`.
    #[default]
    Normal,
    /// `--card-grid-wide`: cards that carry a few lines of text.
    Wide,
    /// `--card-grid-narrow`: small cards, two abreast on a phone.
    Narrow,
}

/// A card grid's classes.
pub fn card_grid(size: GridSize) -> String {
    let size = match size {
        GridSize::Normal => None,
        GridSize::Wide => Some(class::WIDE),
        GridSize::Narrow => Some(class::NARROW),
    };

    classes!(class::CARD_GRID, size)
}

/// A grid of cards, as many columns as fit, each at least the size's width
/// and all sharing the row's room; a card is as tall as its row.
#[component]
pub fn CardGrid(
    #[prop(into, optional)] size: Signal<GridSize>,
    #[prop(default = "ul")] tag: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The cards.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let classes = move || classes!(card_grid(get(size)), own(class));
    tagged(tag, classes, testid, children)
}
