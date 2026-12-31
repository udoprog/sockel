//! SortHeader (`style/_table.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon, class};

/// Which way a column runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

impl SortDirection {
    /// The `aria-sort` value.
    pub fn aria(self) -> &'static str {
        match self {
            Self::Ascending => "ascending",
            Self::Descending => "descending",
        }
    }

    /// The other way.
    pub fn reverse(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

/// What a press on a heading sets: unsorted goes to `first`, `first` to the
/// other way, and that back to unsorted.
pub fn next_sort(current: Option<SortDirection>, first: SortDirection) -> Option<SortDirection> {
    match current {
        None => Some(first),
        Some(d) if d == first => Some(first.reverse()),
        Some(_) => None,
    }
}

/// A sort header's classes.
pub fn sort_header(numeric: bool) -> String {
    classes!(class::SORT_HEADER, numeric.then_some(class::NUMERIC))
}

/// A sort mark's classes: `idle` while the column is not sorted.
pub fn sort_mark(idle: bool) -> String {
    classes!(class::SORT_HEADER_MARK, idle.then_some(class::IDLE))
}

/// A sortable column heading with `aria-sort`. The mark has its box whether
/// the column is sorted or not, so sorting never changes the heading's width.
#[component]
pub fn SortHeader(
    #[prop(into)] label: Signal<String>,
    /// How the column is sorted, if it is.
    #[prop(into, optional)]
    direction: MaybeProp<SortDirection>,
    /// The way the column runs when first chosen (names from A, sizes largest first).
    #[prop(into, optional)]
    first: Signal<SortDirection>,
    /// Figures, set to the end.
    #[prop(into, optional)]
    numeric: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Called with the direction a press asks for ([`next_sort`]).
    #[prop(into, optional)]
    on_sort: Option<Callback<Option<SortDirection>>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let glyph = Signal::derive(move || {
        Some(match own(direction) {
            Some(SortDirection::Ascending) => Glyph::ChevronUp,
            _ => Glyph::ChevronDown,
        })
    });
    let click = move |_| {
        if let Some(on_sort) = on_sort {
            on_sort.try_run(untrack(|| next_sort(own(direction), get(first))));
        }
    };
    let button = move || {
        classes!(
            class::SORT_HEADER_BUTTON,
            get(numeric).then_some(class::NUMERIC)
        )
    };
    view! {
        <th class=move || classes!(sort_header(get(numeric)), own(class)) scope="col"
            role="columnheader"
            aria-sort=move || own(direction).map_or("none", SortDirection::aria)
            {..custom_attribute(ATTR, text(testid))}>
            <button type="button" class={button} disabled=is(disabled) on:click={click}>
                <span class=class::SORT_HEADER_LABEL>{move || get(label)}</span>
                <span class=move || sort_mark(own(direction).is_none()) aria-hidden="true">
                    <Icon glyph />
                </span>
            </button>
        </th>
    }
}
