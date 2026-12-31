use leptos::context::Provider;
use leptos::prelude::*;
use sockel_leptos08::{Cluster, Glyph, Icon, IconButton, IconSet, Stack, icon};

use super::{Fields, Twin, joined};
use crate::class;
use crate::pages::icons::{Pick, Shown, name};

/// The set of the Yew page, its shapes as views.
fn sample_set() -> IconSet {
    let shape = |d: &'static str| {
        move || {
            view! {
                <svg viewBox="0 0 24 24" width="48" height="48" fill="currentColor"
                    aria-hidden="true">
                    <path d=d />
                </svg>
            }
        }
    };
    IconSet::default()
        .with(
            Glyph::Close,
            shape("M5 3l7 7 7-7 2 2-7 7 7 7-2 2-7-7-7 7-2-2 7-7-7-7z"),
        )
        .with(Glyph::ChevronDown, shape("M3 7h18l-9 11z"))
        .with(Glyph::ChevronUp, shape("M3 17h18L12 6z"))
        .with(Glyph::ChevronRight, shape("M7 3v18l11-9z"))
        .with(Glyph::Check, shape("M2 13l3-3 4 4 10-10 3 3-13 13z"))
        .with(Glyph::Plus, shape("M10 3h4v7h7v4h-7v7h-4v-7H3v-4h7z"))
        .with(Glyph::Minus, shape("M3 10h18v4H3z"))
        .with(
            Glyph::Spinner,
            shape("M12 2a10 10 0 1 0 10 10h-4a6 6 0 1 1-6-6z"),
        )
        .with(
            Glyph::Grip,
            shape("M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z"),
        )
        .with(
            Glyph::Ellipsis,
            shape("M2 9h6v6H2zM9 9h6v6H9zM16 9h6v6h-6z"),
        )
        .with(
            Glyph::Search,
            shape(
                "M10 2a8 8 0 1 0 5 14l6 6 2-2-6-6A8 8 0 0 0 10 2zm0 4a4 4 0 1 1 0 8 4 4 0 0 1 0-8z",
            ),
        )
        .with(
            Glyph::Eye,
            shape("M2 12l5-7h10l5 7-5 7H7zm10-4a4 4 0 1 0 0 8 4 4 0 0 0 0-8z"),
        )
        .with(
            Glyph::EyeOff,
            shape("M2 12l5-7h10l5 7-5 7H7zM4 20L20 4l1 1L5 21z"),
        )
        .with(Glyph::Copy, shape("M8 3h13v13H8zM3 8h3v13h13v-3H3z"))
        .with_named("trash", shape("M6 3h12v2h4v2H2V5h4zM5 9h14l-1 12H6z"))
        .with_named(
            "star",
            shape("M12 2l3 7 7 .7-5.3 4.8L18 22l-6-3.6L6 22l1.3-7.5L2 9.7 9 9z"),
        )
}

fn picked(pick: Pick) -> AnyView {
    match pick {
        Pick::Glyph(glyph) => view! { <Icon glyph=glyph.twin() /> }.into_any(),
        Pick::Named(name) => view! { <Icon name=name /> }.into_any(),
    }
}

fn glyphs(set: Fields<Shown>) -> impl IntoView {
    let pick = set.get(|s| s.pick);
    let size = set.get(|s| s.size);
    let disabled = set.get(|s| s.disabled);
    let style = move || (!size.get().is_empty()).then(|| size.get());
    let all = Glyph::ALL
        .iter()
        .map(|&glyph| {
            view! {
                <span class=class::OUTLINED style=style title=format!("{glyph:?}")>
                    <Icon glyph=glyph />
                </span>
            }
        })
        .collect_view();
    let call = format!(
        "icon(class, {}) → \"{}\"",
        name(sockel_yew023::Glyph::Close),
        icon(String::new(), Glyph::Close),
    );
    view! {
        <Stack>
            <code class=class::CLASS_CALL>{call}</code>
            <Cluster>{all}</Cluster>
            <div style=style>
                <Cluster>
                    <IconButton class=joined(&[class::BUTTON, class::PRIMARY]) disabled>
                        {move || picked(pick.get())}
                        <span class=class::LABEL_TEXT>{move || pick.get().label()}</span>
                    </IconButton>
                    <IconButton
                        class=joined(&[class::BUTTON, class::GHOST, sockel_leptos08::class::ICON])
                        disabled title=Signal::derive(move || pick.get().label())>
                        {move || picked(pick.get())}
                    </IconButton>
                </Cluster>
            </div>
        </Stack>
    }
}

pub fn icons(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let sample = set.get(|s| s.sample);
    // The set is a context, so what it covers is built anew.
    (move || {
        if sample.get() {
            view! { <Provider value=sample_set()>{glyphs(set)}</Provider> }.into_any()
        } else {
            glyphs(set).into_any()
        }
    })
    .into_any()
}
