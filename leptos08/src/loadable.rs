//! Loadable (`style/_skeleton.scss`).

use crate::l10n::{id, use_phrases};
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::timer::Timer;
use crate::{EmptyState, ErrorBox, Skeleton, SkeletonShape, class};
use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::html::Div;
use leptos::prelude::*;

/// What a [`Loadable`]'s data is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoadState {
    /// Loading, or loading again: the placeholder shows.
    #[default]
    Loading,
    Ready,
    /// Loaded, and there is nothing: shown after `empty_delay`.
    Empty,
    Error,
}

/// What a [`Loadable`] shows: the empty state waits for its delay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Placeholder,
    Ready,
    Empty,
    Error,
}

fn phase(state: LoadState, waited: bool) -> Phase {
    match state {
        LoadState::Loading => Phase::Placeholder,
        LoadState::Empty if !waited => Phase::Placeholder,
        LoadState::Empty => Phase::Empty,
        LoadState::Ready => Phase::Ready,
        LoadState::Error => Phase::Error,
    }
}

/// One box for content that loads: a placeholder while loading, the content
/// when ready, an empty state or an error. While it loads again the box is
/// at least as high as when it last settled, and at least `rows` rows high
/// the first time, so the page below does not move. `aria-busy` and a status
/// for a screen reader show while it loads.
#[component]
pub fn Loadable(
    #[prop(into, optional)] state: Signal<LoadState>,
    /// Rows the box is at least as high as while it loads, and how many the
    /// default placeholder has.
    #[prop(into, default = 3.into())]
    rows: Signal<usize>,
    /// Replaces the placeholder (rows of [`Skeleton`]).
    #[prop(into, optional)]
    placeholder: Option<ViewFn>,
    /// What a screen reader hears while it loads, else the catalog's.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Replaces the default empty state.
    #[prop(into, optional)]
    empty: Option<ViewFn>,
    /// The default empty state's title, else the catalog's.
    #[prop(into, optional)]
    empty_title: MaybeProp<String>,
    /// Milliseconds the empty state waits, so it never flashes before data.
    #[prop(default = 250)]
    empty_delay: u32,
    /// The error's message, else the catalog's.
    #[prop(into, optional)]
    error: MaybeProp<String>,
    #[prop(into, optional)] error_cause: MaybeProp<String>,
    /// Shows the error's retry button.
    #[prop(into, optional)]
    on_retry: Option<Callback<MouseEvent>>,
    #[prop(into, optional)] retrying: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The loaded content.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let phrases = use_phrases();
    let root = NodeRef::<Div>::new();

    let waited = RwSignal::new(false);
    let timer = StoredValue::new_local(None::<Timer>);
    Effect::new(move |_| {
        let empty = get(state) == LoadState::Empty;
        waited.try_set(false);
        let started = (empty && empty_delay > 0)
            .then(|| {
                Timer::start(empty_delay, move || {
                    waited.try_set(true);
                })
            })
            .flatten();
        timer.try_set_value(started);
    });

    // The phase, and how high the box last stood settled: measured as it
    // starts to load again, while it still holds what it showed.
    let shown = Memo::new(move |before: Option<&(Phase, i32)>| {
        let state = get(state);
        let phase = phase(
            state,
            empty_delay == 0 || waited.try_get().unwrap_or_default(),
        );
        let kept = match before {
            Some((Phase::Placeholder, kept)) => *kept,
            Some(_) if phase == Phase::Placeholder => root
                .try_get_untracked()
                .flatten()
                .map_or(0, |root| root.offset_height()),
            Some((_, kept)) => *kept,
            None => 0,
        };
        (phase, kept)
    });
    let phase = Memo::new(move |_| shown.get().0);
    let busy = move || phase.get() == Phase::Placeholder;
    let style = move || {
        busy().then(|| {
            format!(
                "--loadable-rows: {}; --loadable-kept: {}px",
                get(rows),
                shown.get().1
            )
        })
    };
    let loading = phrases.label(label, id!("sockel-loadable-loading"));
    let empty_title = phrases.label(empty_title, id!("sockel-loadable-empty"));
    let message = phrases.label(error, id!("sockel-loadable-error"));
    let content = move || match phase.get() {
        Phase::Placeholder => match &placeholder {
            Some(placeholder) => placeholder.run(),
            None => {
                let count = Signal::derive(move || get(rows).max(1));
                view! { <Skeleton shape=SkeletonShape::Row count /> }.into_any()
            }
        },
        Phase::Ready => children.as_ref().map(|children| children()).into_any(),
        Phase::Empty => match &empty {
            Some(empty) => empty.run(),
            None => view! { <EmptyState title=empty_title /> }.into_any(),
        },
        Phase::Error => view! {
            <ErrorBox cause=error_cause on_retry=on_retry retrying=retrying>
                {move || get(message)}
            </ErrorBox>
        }
        .into_any(),
    };
    view! {
        <div node_ref=root class=move || classes!(class::LOADABLE, own(class)) style=style
            aria-busy=move || busy().then_some("true") {..custom_attribute(ATTR, text(testid))}>
            <span class=class::VISUALLY_HIDDEN role="status">
                {move || busy().then(|| get(loading))}
            </span>
            {content}
        </div>
    }
}
