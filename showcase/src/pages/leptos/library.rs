use leptos::prelude::*;
use sockel_leptos08::{FilterField, LibraryToolbar, LibraryToolbarProps, Switch};

use super::Fields;
use crate::class;
use crate::pages::library::{Asked, PICKS, Shown};

/// A sliders glyph, as an app would supply one.
fn sliders() -> impl IntoView {
    view! {
        <svg class=class::SVG_ICON viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"
            fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"
            inner_html=r#"<path d="M2 4h7M13 4h1M2 8h2M8 8h6M2 12h8M14 12h0"/><circle cx="11" cy="4" r="1.75"/><circle cx="6" cy="8" r="1.75"/><circle cx="12" cy="12" r="1.75"/>"#>
        </svg>
    }
}

pub fn library(state: ArcRwSignal<Shown>, on_ask: Callback<Asked>) -> AnyView {
    let set = Fields::new(state);
    let labelled = set.get(|s| s.labelled);
    let filter = move |n: usize| {
        let name = format!("Filter {}", n + 1);
        let pick = set.get(move |s| PICKS[s.picked[n]]);
        let full = {
            let name = name.clone();
            Signal::derive(move || format!("{name}: {}", pick.get()))
        };
        let text = move || {
            if labelled.get() {
                pick.get().to_owned()
            } else {
                full.get()
            }
        };
        let button = view! {
            <button type="button" class=format!("{} {}", class::BUTTON, class::FILTER)
                on:click=move |_| on_ask.run(Asked::Turn(n)) aria-label=full
                title="Click to cycle options without shifting neighbouring filters">
                <span class=class::FILTER_TEXT>{text}</span>
            </button>
        };
        if labelled.get() {
            view! { <FilterField label=name>{button}</FilterField> }.into_any()
        } else {
            button.into_any()
        }
    };
    let count = set.get(|s| s.filters);
    let has_switch = set.get(|s| s.switch);
    let switched = set.get(|s| s.switched);
    let filters = move || {
        let switch = has_switch.get().then(|| {
            view! {
                <FilterField label="Lapsed">
                    <Switch class=sockel_leptos08::class::SELF_START on=switched
                        on_change=move |on| on_ask.run(Asked::Switch(on))>
                        "Only those that have lapsed, or will before long"
                    </Switch>
                </FilterField>
            }
        });
        view! {
            {(0..count.get()).map(filter).collect_view()}
            {switch}
        }
    };
    // What the toolbar is built with: with no filters it is a search alone.
    let built = set.get(|s| (s.filters > 0 || s.switch, s.autofocus));
    (move || {
        let (filtered, autofocus) = built.get();
        let mut toolbar = LibraryToolbarProps::builder()
            .value(set.get(|s| s.value.clone()))
            .label(set.get(|s| s.label.clone()))
            .testid("showcase-search")
            .on_input(move |text| on_ask.run(Asked::Search(text)))
            .autofocus(autofocus)
            .active(set.get(|s| s.active))
            .filters_icon(sliders)
            .build();
        toolbar.children = filtered.then(|| -> Children { Box::new(move || filters.into_any()) });
        LibraryToolbar(toolbar)
    })
    .into_any()
}
