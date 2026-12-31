//! Seam: two panes and the divider dragged between them (`style/_seam.scss`).

use crate::l10n::id;
use crate::l10n::use_translator;
use crate::testid::with_testid;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::class;
use crate::divider::{SeamAxis, Span, along, key_share, measure};
use crate::frame::Framed;
use crate::l10n::label;

/// A seam's classes; `active` while its divider is held.
pub fn seam(axis: SeamAxis, active: bool) -> Classes {
    classes!(
        class::SEAM,
        (axis == SeamAxis::Rows).then_some(class::ROWS),
        active.then_some(class::ACTIVE)
    )
}

#[derive(Properties, PartialEq)]
pub struct SeamProps {
    /// The first pane (left, or top for [`SeamAxis::Rows`]).
    pub start: Html,
    pub end: Html,
    /// The first pane's share of the room beside the divider, 0 to 1.
    pub at: f64,
    /// Told the new share while the divider is dragged (at most once a frame)
    /// or moved by a key; the owner sets `at` to it.
    pub on_change: Callback<f64>,
    /// Told the share once a drag ends or a key moved it.
    #[prop_or_default]
    pub on_settle: Callback<f64>,
    #[prop_or_default]
    pub axis: SeamAxis,
    /// The least and greatest share; each pane also keeps `--seam-min`.
    #[prop_or(0.0)]
    pub min: f64,
    #[prop_or(1.0)]
    pub max: f64,
    /// The share a double-click on the divider returns to.
    #[prop_or(0.5)]
    pub reset: f64,
    /// The divider's name, for assistive technology.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl Default for SeamProps {
    fn default() -> Self {
        Self {
            start: Default::default(),
            end: Default::default(),
            at: Default::default(),
            on_change: Default::default(),
            on_settle: Default::default(),
            axis: Default::default(),
            min: ::yew::html::IntoPropValue::into_prop_value(0.0),
            max: ::yew::html::IntoPropValue::into_prop_value(1.0),
            reset: ::yew::html::IntoPropValue::into_prop_value(0.5),
            label: Default::default(),
            class: Default::default(),
            testid: Default::default(),
        }
    }
}

fn measured(root: &NodeRef, grip: &NodeRef, panes: [&NodeRef; 2], axis: SeamAxis) -> Option<Span> {
    let [start, end] = panes.map(|pane| pane.cast::<Element>());
    let (root, grip) = (root.cast()?, grip.cast()?);
    Some(measure(&root, &grip, [&start?, &end?], axis))
}

/// Two panes and a divider between them: dragged (the pointer captured, one
/// change a frame), moved by the arrow keys, Home and End, and reset by a
/// double-click. The panes are laid out by a grid from `at`, each at least
/// `--seam-min` long, so neither collapses and the divider keeps its box.
#[function_component]
pub fn Seam(props: &SeamProps) -> Html {
    let phrases = use_translator();
    let root = use_node_ref();
    let grip = use_node_ref();
    let start = use_node_ref();
    let end = use_node_ref();
    let held = use_state_eq(|| false);
    let pointer = use_mut_ref(|| None::<i32>);
    let span = use_mut_ref(|| None::<Span>);
    // The share this drag last reported; none before it moved.
    let latest = use_mut_ref(|| None::<f64>);

    let on_change = use_mut_ref(Callback::<f64>::noop);
    *on_change.borrow_mut() = props.on_change.clone();
    // Made at the first grab: its closure needs a browser.
    let framed = use_mut_ref(|| None::<Framed>);

    let (axis, min, max) = (props.axis, props.min, props.max);

    let onpointerdown = {
        let (root, grip, start, end) = (root.clone(), grip.clone(), start.clone(), end.clone());
        let (pointer, span, held, framed) =
            (pointer.clone(), span.clone(), held.clone(), framed.clone());
        let (on_change, latest) = (on_change.clone(), latest.clone());
        Callback::from(move |e: PointerEvent| {
            if e.button() != 0 {
                return;
            }
            e.prevent_default();
            if let Some(element) = grip.cast::<HtmlElement>() {
                _ = element.set_pointer_capture(e.pointer_id());
                _ = element.focus();
            }
            *span.borrow_mut() = measured(&root, &grip, [&start, &end], axis);
            *pointer.borrow_mut() = Some(e.pointer_id());
            *latest.borrow_mut() = None;
            let mut framed = framed.borrow_mut();
            let framed = framed.get_or_insert_with(|| {
                let (on_change, latest) = (on_change.clone(), latest.clone());
                Framed::new(move |at| {
                    *latest.borrow_mut() = Some(at);
                    on_change.borrow().emit(at);
                })
            });
            framed.reset();
            held.set(true);
        })
    };

    let onpointermove = {
        let (pointer, span, framed) = (pointer.clone(), span.clone(), framed.clone());
        Callback::from(move |e: PointerEvent| {
            if *pointer.borrow() != Some(e.pointer_id()) {
                return;
            }
            if let (Some(span), Some(framed)) = (*span.borrow(), framed.borrow().as_ref()) {
                framed.offer(span.at(along(&e, axis), min, max));
            }
        })
    };

    let release = {
        let (pointer, held, latest) = (pointer.clone(), held.clone(), latest.clone());
        let (on_change, on_settle) = (props.on_change.clone(), props.on_settle.clone());
        Callback::from(move |e: PointerEvent| {
            let ours = pointer
                .borrow_mut()
                .take_if(|id| *id == e.pointer_id())
                .is_some();
            if !ours {
                return;
            }
            held.set(false);
            // The last move may still wait for its frame.
            let waiting = framed.borrow().as_ref().and_then(Framed::take);
            if let Some(at) = waiting {
                on_change.emit(at);
            }
            let last = waiting.or(*latest.borrow());
            if let Some(at) = last {
                on_settle.emit(at);
            }
        })
    };

    let onkeydown = {
        let (root, grip, start, end) = (root.clone(), grip.clone(), start.clone(), end.clone());
        let (on_change, on_settle) = (props.on_change.clone(), props.on_settle.clone());
        let at = props.at;
        Callback::from(move |e: KeyboardEvent| {
            let Some(target) = key_share(&e.key(), axis, at) else {
                return;
            };
            e.prevent_default();
            let span = measured(&root, &grip, [&start, &end], axis).unwrap_or_default();
            let at = span.clamp(target, min, max);
            on_change.emit(at);
            on_settle.emit(at);
        })
    };

    let ondblclick = {
        let (root, grip, start, end) = (root.clone(), grip.clone(), start.clone(), end.clone());
        let (on_change, on_settle) = (props.on_change.clone(), props.on_settle.clone());
        let reset = props.reset;
        Callback::from(move |_: MouseEvent| {
            let span = measured(&root, &grip, [&start, &end], axis).unwrap_or_default();
            let at = span.clamp(reset, min, max);
            on_change.emit(at);
            on_settle.emit(at);
        })
    };

    let orientation = match axis {
        SeamAxis::Columns => "vertical",
        SeamAxis::Rows => "horizontal",
    };
    let at = props.at.clamp(0.0, 1.0);

    with_testid(
        html! {
            <div ref={root} class={classes!(seam(axis, *held), props.class.clone())}
                style={format!("--sockel-seam-at: {at}")}>
                <div ref={start} class={class::SEAM_PANE}>{ props.start.clone() }</div>
                <div ref={grip} class={class::SEAM_GRIP} role="separator" tabindex="0"
                    aria-orientation={orientation} aria-label={label(&phrases, &props.label, id!("sockel-seam-resize"))}
                    aria-valuemin="0" aria-valuemax="100"
                    aria-valuenow={format!("{:.0}", at * 100.0)}
                    {onpointerdown} {onpointermove}
                    onpointerup={release.clone()} onpointercancel={release}
                    {onkeydown} {ondblclick} />
                <div ref={end} class={class::SEAM_PANE}>{ props.end.clone() }</div>
            </div>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn a_seam_takes_its_axis_and_active_modifiers() {
        assert_eq!(names(seam(SeamAxis::Columns, false)), [class::SEAM]);
        assert_eq!(
            names(seam(SeamAxis::Rows, true)),
            [class::SEAM, class::ROWS, class::ACTIVE]
        );
    }
}
