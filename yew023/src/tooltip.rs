//! Tooltip, HoverCard and ReasonButton (`style/_tooltip.scss`).

use std::rc::Rc;

use web_sys::Element;
use yew::prelude::*;

use crate::ids::next_id;
use crate::listener::Listener;
use crate::popover::use_tip_popover;
use crate::testid::with_testid;
use crate::tips::{
    Described, HOVER_CARD_DELAY, Hover, TOOLTIP_DELAY, Tipped, position, reason_text, watch_tips,
};
use crate::{
    Button, ButtonProps, ButtonSize, ButtonVariant, Dismiss, Overlays, Placed, PopoverAlign, Side,
    class, use_overlays,
};

#[hook]
fn use_describes(anchor: NodeRef, id: AttrValue, active: bool) {
    use_effect_with((id, active), move |(id, active)| {
        let described = active
            .then(|| anchor.cast::<Element>())
            .flatten()
            .map(|element| Described::new(element, id.to_string()));
        move || drop(described)
    });
}

/// Whether a tip or card is shown for its anchor, and how to change that.
#[derive(Clone)]
struct Shows {
    open: bool,
    hover: Rc<Hover>,
}

impl Shows {
    fn hide(&self) -> Callback<Dismiss> {
        let hover = self.hover.clone();
        Callback::from(move |_| hover.now(false))
    }
}

/// The state of a tip or card: shown `open_ms` after a pointer enters and
/// hidden `close_ms` after it leaves.
#[hook]
fn use_hover(open_ms: u32, close_ms: u32) -> Shows {
    let open = use_state_eq(|| false);
    let hover = {
        let open = open.clone();
        use_memo((), move |()| {
            Hover::new(open_ms, close_ms, move |shown| open.set(shown))
        })
    };
    hover.waits(open_ms, close_ms);
    use_effect_with((), {
        let hover = hover.clone();
        move |()| move || hover.cancel()
    });
    Shows {
        open: *open,
        hover: (*hover).clone(),
    }
}

/// Shows it for `anchor`, which may mount, or be another element, after this
/// did.
#[hook]
fn use_anchor_events(anchor: NodeRef, shows: &Shows) {
    let hover = shows.hover.clone();
    let heard = use_mut_ref(|| (None::<Element>, Vec::<Listener>::new()));
    {
        let heard = heard.clone();
        use_effect_with((), move |()| {
            move || {
                heard.take();
            }
        });
    }
    use_effect(move || {
        let found = anchor.cast::<Element>();
        if heard.borrow().0 == found {
            return;
        }
        let held = found.as_ref().map(|e| hover.listen(e)).unwrap_or_default();
        heard.replace((found, held));
    });
}

#[derive(Properties, PartialEq)]
pub struct TooltipProps {
    /// What it names or explains.
    pub anchor: NodeRef,
    /// Nothing is shown while it is empty.
    pub text: AttrValue,
    #[prop_or(Side::Above)]
    pub side: Side,
    /// The pointer's rest before it shows, in milliseconds; keyboard focus
    /// shows it at once.
    #[prop_or(TOOLTIP_DELAY)]
    pub delay: u32,
    /// The tip's id, which the anchor's `aria-describedby` names; made
    /// when not given.
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl Default for TooltipProps {
    fn default() -> Self {
        Self {
            anchor: Default::default(),
            text: Default::default(),
            side: ::yew::html::IntoPropValue::into_prop_value(Side::Above),
            delay: ::yew::html::IntoPropValue::into_prop_value(TOOLTIP_DELAY),
            id: Default::default(),
            class: Default::default(),
            testid: Default::default(),
        }
    }
}

/// A tooltip's classes: `tooltip`, and `placed` once it has been measured.
pub fn tooltip(placed: bool) -> Classes {
    classes!(class::TOOLTIP, placed.then_some(class::PLACED))
}

/// A short tip beside its `anchor` in the overlay layer, shown after the
/// pointer rests on it or at once on keyboard focus, hidden on a press,
/// Escape or when either leaves. The anchor is described by it
/// (`aria-describedby`). It never takes room: the page does not move.
#[function_component]
pub fn Tooltip(props: &TooltipProps) -> Html {
    let overlays = use_overlays();
    let id = use_state(|| props.id.clone().unwrap_or_else(|| next_id("tip")));
    let id = props.id.clone().unwrap_or_else(|| (*id).clone());
    let node = use_node_ref();
    let hover = use_hover(props.delay, 0);
    use_anchor_events(props.anchor.clone(), &hover);
    let has_text = !props.text.trim().is_empty();
    let placed = use_tip_popover(
        hover.open && has_text,
        props.anchor.clone(),
        node.clone(),
        props.side,
        PopoverAlign::Center,
        hover.hide(),
    );
    use_describes(props.anchor.clone(), id.clone(), has_text);

    if !has_text {
        return Html::default();
    }
    tip_view(
        &overlays,
        node,
        id,
        &props.text,
        placed,
        props.class.clone(),
        props.testid.clone(),
    )
}

fn tip_view(
    overlays: &Overlays,
    node: NodeRef,
    id: AttrValue,
    text: &AttrValue,
    placed: Option<Placed>,
    class: Classes,
    testid: Option<AttrValue>,
) -> Html {
    let style = placed.map(|p| position(p.left, p.top));
    overlays.portal(with_testid(
        html! {
            <div ref={node} {id} role="tooltip" {style}
                class={classes!(tooltip(placed.is_some()), class)}>
                { text.clone() }
            </div>
        },
        testid,
    ))
}

#[derive(Properties, PartialEq)]
pub struct HoverCardProps {
    pub anchor: NodeRef,
    #[prop_or_default]
    pub side: Side,
    #[prop_or_default]
    pub align: PopoverAlign,
    /// The wait before it opens, and before it closes once the pointer
    /// is away from the anchor and the card, in milliseconds.
    #[prop_or(HOVER_CARD_DELAY)]
    pub delay: u32,
    /// Its accessible name.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

impl Default for HoverCardProps {
    fn default() -> Self {
        Self {
            anchor: Default::default(),
            side: Default::default(),
            align: Default::default(),
            delay: ::yew::html::IntoPropValue::into_prop_value(HOVER_CARD_DELAY),
            title: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
}

/// A hover card's classes: a `popover`, `hover-card`, and `placed` once
/// measured.
pub fn hover_card(placed: bool) -> Classes {
    classes!(
        class::POPOVER,
        class::HOVER_CARD,
        placed.then_some(class::PLACED)
    )
}

/// A richer card beside its `anchor`, opened by hover or keyboard focus and
/// kept open while the pointer is over the card, so its content can be
/// reached. Placed and dismissed as a [`Popover`](crate::Popover) is.
#[function_component]
pub fn HoverCard(props: &HoverCardProps) -> Html {
    let overlays = use_overlays();
    let id = use_state(|| next_id("card"));
    let node = use_node_ref();
    let hover = use_hover(props.delay, props.delay);
    use_anchor_events(props.anchor.clone(), &hover);
    let placed = use_tip_popover(
        hover.open,
        props.anchor.clone(),
        node.clone(),
        props.side,
        props.align,
        hover.hide(),
    );
    use_describes(props.anchor.clone(), (*id).clone(), hover.open);

    if !hover.open {
        return Html::default();
    }
    let style = placed.map(|p| p.style());
    let (enter, leave) = (hover.hover.clone(), hover.hover.clone());
    overlays.portal(with_testid(
        html! {
            <div ref={node} id={(*id).clone()} role="group" aria-label={props.title.clone()} {style}
                class={classes!(hover_card(placed.is_some()), props.class.clone())}
                onpointerenter={Callback::from(move |_| enter.card(true))}
                onpointerleave={Callback::from(move |_| leave.card(false))}>
                <div class={class::POPOVER_BODY}>{ props.children.clone() }</div>
            </div>
        },
        props.testid.clone(),
    ))
}

#[derive(Properties, Default, PartialEq)]
pub struct ReasonButtonProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub size: ButtonSize,
    #[prop_or_default]
    pub icon: Option<Html>,
    /// Why it cannot act now: it stays focusable and the tooltip says so.
    #[prop_or_default]
    pub reason: Option<AttrValue>,
    /// Working on what it started (a spinner over the label); the tooltip
    /// says what is happening, when `working` is given.
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub working: Option<AttrValue>,
    #[prop_or_default]
    pub submit: bool,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

/// A [`Button`] that says why it cannot act, or what it is doing, in a
/// [`Tooltip`] that shows on hover and keyboard focus. It is one button
/// whether it is available, unavailable or busy: unavailable is
/// `aria-disabled`, not `disabled`, which would take focus and hover away
/// along with the node, so the box and the focus stay.
#[function_component]
pub fn ReasonButton(props: &ReasonButtonProps) -> Html {
    let anchor = use_node_ref();
    let id = use_state(|| next_id("reason"));
    let text = reason_text(
        props.reason.as_deref(),
        props.busy,
        props.working.as_deref(),
    );
    let button = ButtonProps {
        class: props.class.clone(),
        variant: props.variant,
        size: props.size,
        icon: props.icon.clone(),
        trailing: false,
        chevron: false,
        fold: false,
        fold_wide: false,
        spread: false,
        justify: false,
        labelled: false,
        wide: false,
        form: None,
        tabindex: None,
        hidden: false,
        data: Vec::new(),
        pressed: None,
        selected: false,
        link: false,
        busy: props.busy,
        busy_mark: false,
        disabled: false,
        unavailable: props.reason.is_some(),
        node_ref: anchor.clone(),
        expanded: None,
        controls: None,
        haspopup: None,
        href: None,
        submit: props.submit,
        onclick: props.onclick.clone(),
        onkeydown: Callback::noop(),
        onmouseenter: Callback::noop(),
        onmouseleave: Callback::noop(),
        onpointerdown: Callback::noop(),
        onmousedown: Callback::noop(),
        onauxclick: Callback::noop(),
        ondragenter: Callback::noop(),
        ondragover: Callback::noop(),
        ondragleave: Callback::noop(),
        ondrop: Callback::noop(),
        title: None,
        style: None,
        tip: None,
        label: props.label.clone(),
        testid: props.testid.clone(),
        label_testid: None,
        after: None,
        autofocus: false,
        role: None,
        checked: None,
        current: None,
        children: props.children.clone(),
    };
    html! {
        <>
            <Button ..button />
            <Tooltip {anchor} text={text} id={(*id).clone()} />
        </>
    }
}

/// Gives every element with a `data-tip` attribute a tooltip with that
/// text, from one set of listeners for the page: mount it once, anywhere.
/// The tip is placed by a stand-in for the element, so it hides when the
/// page scrolls.
#[function_component]
pub fn DataTips() -> Html {
    let overlays = use_overlays();
    let current = use_state_eq(|| None::<Tipped>);
    let id = use_state(|| next_id("tip"));
    let hover = use_hover(TOOLTIP_DELAY, 0);
    let (stand_in, node) = (use_node_ref(), use_node_ref());
    {
        let (current, hover) = (current.clone(), hover.hover.clone());
        use_effect_with((), move |()| {
            let held = watch_tips(&hover, move |tipped| current.set(tipped));
            move || drop(held)
        });
    }

    let text = current.as_ref().and_then(Tipped::tip).unwrap_or_default();
    let open = hover.open && !text.is_empty();
    let placed = use_tip_popover(
        open,
        stand_in.clone(),
        node.clone(),
        Side::Above,
        PopoverAlign::Center,
        hover.hide(),
    );
    let element = current.as_ref().map(|t| t.element.clone());
    use_effect_with((element, open), {
        let id = (*id).clone();
        move |(element, open)| {
            let described = element
                .clone()
                .filter(|_| *open)
                .map(|element| Described::new(element, id.to_string()));
            move || drop(described)
        }
    });

    let Some(tipped) = &*current else {
        return Html::default();
    };
    if !open {
        return Html::default();
    }
    let style = tipped.style();
    html! {
        <>
            { overlays.portal(html! { <span ref={stand_in} class={class::TIP_ANCHOR} {style}></span> }) }
            { tip_view(&overlays, node, (*id).clone(), &AttrValue::from(text), placed, Classes::new(), None) }
        </>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn render<C: BaseComponent>(props: C::Properties) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn reason(reason: Option<&'static str>, busy: bool) -> ReasonButtonProps {
        ReasonButtonProps {
            class: Classes::new(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            icon: None,
            reason: reason.map(AttrValue::Static),
            busy,
            working: Some(AttrValue::Static("Saving")),
            submit: false,
            onclick: Callback::noop(),
            label: None,
            testid: None,
            children: html! { "Save" },
        }
    }

    #[test]
    fn tooltip_and_hover_card_are_modifiers_of_placed() {
        assert_eq!(names(tooltip(false)), [class::TOOLTIP]);
        assert_eq!(names(tooltip(true)), [class::TOOLTIP, class::PLACED]);
        assert_eq!(
            names(hover_card(true)),
            [class::POPOVER, class::HOVER_CARD, class::PLACED]
        );
    }

    #[test]
    fn a_tooltip_is_a_hidden_tooltip_role_with_its_id() {
        let html = render::<Tooltip>(TooltipProps {
            anchor: NodeRef::default(),
            text: "Remove".into(),
            side: Side::Above,
            delay: TOOLTIP_DELAY,
            id: Some("tip-1".into()),
            class: Classes::new(),
            testid: None,
        });
        assert!(html.contains("role=\"tooltip\""), "{html}");
        assert!(html.contains("id=\"tip-1\""), "{html}");
        assert!(!html.contains(class::PLACED), "{html}");
        assert!(html.contains("Remove"), "{html}");
    }

    #[test]
    fn an_empty_tooltip_renders_nothing() {
        let html = render::<Tooltip>(TooltipProps {
            anchor: NodeRef::default(),
            text: "  ".into(),
            side: Side::Above,
            delay: TOOLTIP_DELAY,
            id: None,
            class: Classes::new(),
            testid: None,
        });
        assert!(!html.contains("tooltip"), "{html}");
    }

    #[test]
    fn the_reason_shows_before_what_is_happening() {
        assert_eq!(
            reason_text(Some("Pick one"), true, Some("Saving")),
            "Pick one"
        );
        assert_eq!(reason_text(None, true, Some("Saving")), "Saving");
        assert_eq!(reason_text(None, false, Some("Saving")), "");
    }

    #[test]
    fn a_reason_button_is_one_button_in_every_state() {
        let ready = render::<ReasonButton>(reason(None, false));
        let blocked = render::<ReasonButton>(reason(Some("Pick one"), false));
        let busy = render::<ReasonButton>(reason(None, true));
        for html in [&ready, &blocked, &busy] {
            assert!(html.starts_with("<button"), "{html}");
            assert!(!html.contains(" disabled"), "{html}");
        }
        assert!(!ready.contains("aria-disabled"), "{ready}");
        assert!(!ready.contains("role=\"tooltip\""), "{ready}");
        assert!(blocked.contains("aria-disabled=\"true\""), "{blocked}");
        assert!(blocked.contains("role=\"tooltip\"") && blocked.contains("Pick one"));
        assert!(busy.contains("aria-busy=\"true\"") && busy.contains("Saving"));
    }
}
