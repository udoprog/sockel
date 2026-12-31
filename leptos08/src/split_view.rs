//! SplitView: a list and the detail opened from it, side by side on a
//! [`Seam`], one at a time when narrow (`style/_split-view.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{Seam, SeamProps, class};

/// A split view's classes; `open` while a detail is.
pub fn split_view(open: bool) -> String {
    classes!(class::SPLIT_VIEW, open.then_some(class::OPEN))
}

/// A list and its detail, side by side on a [`Seam`] when there is room and
/// one at a time when there is not.
///
/// The app's route says what is open. A [`class::SPLIT_VIEW_BACK`] element
/// in the detail shows only while the panes are one at a time. Both panes
/// stay mounted, so the list keeps its scroll, also with `alone`, which gives
/// the list all the room until a detail opens. Give the split view a height.
#[component]
pub fn SplitView(
    /// The list, the first pane.
    #[prop(into)]
    list: ViewFn,
    /// What is open, from the app's route; `None` when nothing is.
    #[prop(into, optional)]
    detail: MaybeProp<ViewFn>,
    /// What the detail pane shows beside the list while nothing is open
    /// (wide only: narrow, the list shows alone).
    #[prop(into, optional)]
    empty: Option<ViewFn>,
    /// Whether the list takes all the room while nothing is open, at any
    /// width, without the divider and `empty`.
    #[prop(into, optional)]
    alone: Signal<bool>,
    /// The list's share of the room beside the divider, 0 to 1, where it
    /// starts and whenever this changes; a drag moves it from there.
    #[prop(into, default = 0.4.into())]
    at: Signal<f64>,
    /// Told the share once a drag (or a key) has moved the divider, for an
    /// app to keep.
    #[prop(into, optional)]
    on_settle: Option<Callback<f64>>,
    /// The least and greatest share; each pane also keeps `--seam-min`.
    #[prop(into, default = 0.2.into())]
    min: Signal<f64>,
    #[prop(into, default = 0.8.into())] max: Signal<f64>,
    /// The divider's name, for assistive technology.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let share = RwSignal::new(untrack(|| get(at)));
    Effect::new(move |before: Option<f64>| {
        let at = get(at);
        if before.is_some_and(|before| before != at) {
            share.try_set(at);
        }
        at
    });

    let end = move || match own(detail) {
        Some(detail) => Some(detail.run()),
        None => empty.as_ref().map(ViewFn::run),
    };
    let mut seam = SeamProps::builder()
        .start(list)
        .end(end)
        .at(share)
        .on_change(move |at| {
            share.try_set(at);
        })
        .min(min)
        .max(max)
        .label(label)
        .class(class::SPLIT_VIEW_SEAM)
        .build();
    seam.on_settle = on_settle;

    let classes = move || {
        let open = own(detail).is_some();
        let alone = get(alone) && !open;
        classes!(split_view(open), alone.then_some(class::ALONE), own(class))
    };
    view! {
        <div class={classes} {..custom_attribute(ATTR, text(testid))}>{Seam(seam)}</div>
    }
}
