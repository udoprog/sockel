//! Seam: two panes and the divider dragged between them (`style/_seam.scss`).

use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html::Div;
use leptos::prelude::*;

use crate::class;
use crate::divider::{SeamAxis, Span, along, key_share, measure};
use crate::frame::Framed;
use crate::l10n::{id, use_phrases};
use crate::local::Local;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;

/// A seam's classes; `active` while its divider is held.
pub fn seam(axis: SeamAxis, active: bool) -> String {
    classes!(
        class::SEAM,
        (axis == SeamAxis::Rows).then_some(class::ROWS),
        active.then_some(class::ACTIVE)
    )
}

/// Two panes and a divider between them: dragged (the pointer captured, one
/// change a frame), moved by the arrow keys, Home and End, and reset by a
/// double-click. The panes are laid out by a grid from `at`, each at least
/// `--seam-min` long, so neither collapses and the divider keeps its box.
#[component]
pub fn Seam(
    /// The first pane (left, or top for [`SeamAxis::Rows`]).
    #[prop(into)]
    start: ViewFn,
    #[prop(into)] end: ViewFn,
    /// The first pane's share of the room beside the divider, 0 to 1.
    #[prop(into)]
    at: Signal<f64>,
    /// Told the new share while the divider is dragged (at most once a frame)
    /// or moved by a key; the owner sets `at` to it.
    #[prop(into)]
    on_change: Callback<f64>,
    /// Told the share once a drag ends or a key moved it.
    #[prop(into, optional)]
    on_settle: Option<Callback<f64>>,
    #[prop(into, optional)] axis: Signal<SeamAxis>,
    /// The least and greatest share; each pane also keeps `--seam-min`.
    #[prop(into, default = 0.0.into())]
    min: Signal<f64>,
    #[prop(into, default = 1.0.into())] max: Signal<f64>,
    /// The share a double-click on the divider returns to.
    #[prop(into, default = 0.5.into())]
    reset: Signal<f64>,
    /// The divider's name, for assistive technology.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let label = use_phrases().label(label, id!("sockel-seam-resize"));
    let root = NodeRef::<Div>::new();
    let grip = NodeRef::<Div>::new();
    let first = NodeRef::<Div>::new();
    let last = NodeRef::<Div>::new();
    let held = RwSignal::new(false);
    let pointer = StoredValue::new(None::<i32>);
    let span = StoredValue::new(None::<Span>);
    // The share this drag last reported; none before it moved.
    let latest = StoredValue::new(None::<f64>);
    // Made at the first grab: its closure needs a browser.
    let framed = Local::<Rc<Framed>>::empty();

    let now = move || untrack(|| (get(axis), get(min), get(max)));
    let settle = move |at: f64| {
        if let Some(on_settle) = on_settle {
            on_settle.try_run(at);
        }
    };
    let measured = move || {
        let element = |node: NodeRef<Div>| node.try_get_untracked().flatten();
        let (root, grip) = (element(root)?, element(grip)?);
        let (first, last) = (element(first)?, element(last)?);
        Some(measure(&root, &grip, [&first, &last], now().0))
    };
    let jump = move |target: f64| {
        let (_, min, max) = now();
        let at = measured().unwrap_or_default().clamp(target, min, max);
        on_change.try_run(at);
        settle(at);
    };

    let grab = move |e: PointerEvent| {
        if e.button() != 0 {
            return;
        }
        e.prevent_default();
        if let Some(element) = grip.try_get_untracked().flatten() {
            _ = element.set_pointer_capture(e.pointer_id());
            _ = element.focus();
        }
        span.try_set_value(measured());
        pointer.try_set_value(Some(e.pointer_id()));
        latest.try_set_value(None);
        let frames = framed.get().unwrap_or_else(|| {
            let frames = Rc::new(Framed::new(move |at| {
                latest.try_set_value(Some(at));
                on_change.try_run(at);
            }));
            framed.put(Some(frames.clone()));
            frames
        });
        frames.reset();
        held.try_set(true);
    };
    let drag = move |e: PointerEvent| {
        if pointer.try_get_value().flatten() != Some(e.pointer_id()) {
            return;
        }
        if let (Some(span), Some(framed)) = (span.try_get_value().flatten(), framed.get()) {
            let (axis, min, max) = now();
            framed.offer(span.at(along(&e, axis), min, max));
        }
    };
    let release = move |e: PointerEvent| {
        let ours = pointer
            .try_update_value(|held| held.take_if(|id| *id == e.pointer_id()))
            .flatten();
        if ours.is_none() {
            return;
        }
        held.try_set(false);
        // The last move may still wait for its frame.
        let waiting = framed.get().and_then(|framed| framed.take());
        if let Some(at) = waiting {
            on_change.try_run(at);
        }
        if let Some(at) = waiting.or(latest.try_get_value().flatten()) {
            settle(at);
        }
    };
    let press = move |e: KeyboardEvent| {
        let target = untrack(|| key_share(&e.key(), get(axis), get(at)));
        if let Some(target) = target {
            e.prevent_default();
            jump(target);
        }
    };

    let share = move || get(at).clamp(0.0, 1.0);
    let classes = move || {
        let held = held.try_get().unwrap_or_default();
        classes!(seam(get(axis), held), own(class))
    };
    let orientation = move || match get(axis) {
        SeamAxis::Columns => "vertical",
        SeamAxis::Rows => "horizontal",
    };
    view! {
        <div node_ref=root class={classes}
            style=move || format!("--sockel-seam-at: {}", share())
            {..custom_attribute(ATTR, text(testid))}>
            <div node_ref=first class=class::SEAM_PANE>{live(start)}</div>
            <div node_ref=grip class=class::SEAM_GRIP role="separator" tabindex="0"
                aria-orientation=orientation aria-label=move || get(label)
                aria-valuemin="0" aria-valuemax="100"
                aria-valuenow=move || format!("{:.0}", share() * 100.0)
                on:pointerdown={grab} on:pointermove={drag}
                on:pointerup={release} on:pointercancel={release}
                on:keydown={press}
                on:dblclick=move |_| jump(untrack(|| get(reset)))></div>
            <div node_ref=last class=class::SEAM_PANE>{live(end)}</div>
        </div>
    }
}
