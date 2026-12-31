//! The icons of sockel's own chrome (`style/_icons.scss`): those the ported
//! components draw.

use leptos::prelude::*;

use crate::class;

/// The spinner in its fixed `--glyph-size` box.
#[component]
pub(crate) fn Spinner() -> impl IntoView {
    view! {
        <span class=[class::GLYPH, class::SPIN].join(" ") aria-hidden="true">
            <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
                <path d="M8 2a6 6 0 1 0 6 6" />
            </svg>
        </span>
    }
}
