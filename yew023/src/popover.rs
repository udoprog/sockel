//! Popover (`style/_popover.scss`).

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::l10n::{id, label, use_translator};
use crate::modal::{first_of, focus as focus_on, wrap_tab};
use crate::placement::{Dismiss, Fit, Placed, PopoverAlign, Side};
use crate::popup::{Escape, Kept, Popup, Stance, keep_focus};
use crate::testid::with_testid;
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon, class, use_overlays};

/// Places `popover` beside `anchor` while `open`, measured before it is
/// shown, and again on scroll, resize and a change of either's size. A
/// press outside both, or Escape, asks `on_dismiss` to close it, unless an
/// overlay opened after it (a dialog from it) is still open; when it
/// closes, focus left nowhere goes back to the anchor after Escape or the
/// sheet's close, and after its owner closed it if focus or a press was
/// inside it (not after a press outside, nor for a card the pointer only
/// passed over). `None` until it is placed.
#[hook]
pub fn use_popover(
    open: bool,
    anchor: NodeRef,
    popover: NodeRef,
    side: Side,
    align: PopoverAlign,
    on_dismiss: Callback<Dismiss>,
) -> Option<Placed> {
    use_placement(
        open,
        Anchor::new(anchor, None),
        popover,
        side,
        align,
        Fit::Scroll,
        None,
        on_dismiss,
        false,
    )
    .0
}

/// `use_popover` kept inside `anchor`'s closest ancestor matching the
/// selector `within` (see [`placement_bounds`]), not the viewport alone.
#[hook]
#[allow(clippy::too_many_arguments)]
pub fn use_popover_within(
    open: bool,
    anchor: NodeRef,
    popover: NodeRef,
    side: Side,
    align: PopoverAlign,
    within: Option<AttrValue>,
    on_dismiss: Callback<Dismiss>,
) -> Option<Placed> {
    use_placement(
        open,
        Anchor::new(anchor, None),
        popover,
        side,
        align,
        Fit::Scroll,
        within,
        on_dismiss,
        false,
    )
    .0
}

/// `use_popover` for a tip: it never keeps the overlay beneath it from
/// being dismissed.
#[hook]
pub(crate) fn use_tip_popover(
    open: bool,
    anchor: NodeRef,
    popover: NodeRef,
    side: Side,
    align: PopoverAlign,
    on_dismiss: Callback<Dismiss>,
) -> Option<Placed> {
    use_placement(
        open,
        Anchor::new(anchor, None),
        popover,
        side,
        align,
        Fit::Scroll,
        None,
        on_dismiss,
        true,
    )
    .0
}

impl Escape {
    /// `f`, then Escape unless `f` took the key.
    pub(crate) fn after(&self, f: Callback<KeyboardEvent>) -> Callback<KeyboardEvent> {
        let escape = self.clone();
        Callback::from(move |e: KeyboardEvent| {
            f.emit(e.clone());
            escape.on(&e);
        })
    }
}

/// What a popover stands beside: its owner's node, or an element the owner
/// did not render (the button just pressed).
#[derive(Clone, PartialEq)]
struct Anchor {
    node: NodeRef,
    element: Option<Element>,
}

impl Anchor {
    fn new(node: NodeRef, element: Option<Element>) -> Self {
        Self { node, element }
    }

    fn element(&self) -> Option<Element> {
        self.element.clone().or_else(|| self.node.cast::<Element>())
    }
}

#[hook]
#[allow(clippy::too_many_arguments)]
fn use_placement(
    open: bool,
    anchor: Anchor,
    popover: NodeRef,
    side: Side,
    align: PopoverAlign,
    fit: Fit,
    within: Option<AttrValue>,
    on_dismiss: Callback<Dismiss>,
    tip: bool,
) -> (Option<Placed>, Escape) {
    let placed = use_state_eq(|| None::<Placed>);
    let escape = use_memo((), |()| Escape::default());
    let overlays = use_overlays();
    // The latest callback, read by listeners made when it opened.
    let latest = use_mut_ref(Callback::noop);
    *latest.borrow_mut() = on_dismiss;
    let on_dismiss = latest;
    // Whether it is still open as last rendered, or gone with its owner: a
    // change of its place while open is no closing.
    let stays = use_memo((), |()| Cell::new(false));
    stays.set(open);
    {
        let stays = stays.clone();
        use_effect_with((), move |()| move || stays.set(false));
    }
    let kept = use_mut_ref(|| None::<Kept>);

    {
        let placed = placed.clone();
        let escape = (*escape).clone();
        let stance = Stance {
            side,
            align,
            fit,
            within: within.map(|w| w.to_string()),
            tip,
        };
        let deps = (open, stance, anchor.element.clone());
        use_effect_with(deps, move |(open, stance, _)| {
            let popup = open.then(|| {
                let layer = if tip {
                    overlays.tip_layer()
                } else {
                    overlays.layer()
                };
                Popup::open(
                    Rc::new(move || anchor.element()),
                    Rc::new(move || popover.cast::<Element>()),
                    stance.clone(),
                    layer,
                    escape,
                    kept.take(),
                    {
                        let placed = placed.clone();
                        move |at| placed.set(Some(at))
                    },
                    move |why| {
                        let on_dismiss = on_dismiss.borrow().clone();
                        on_dismiss.emit(why);
                    },
                )
            });
            if popup.is_none() {
                placed.set(None);
            }
            move || {
                let Some(popup) = popup else {
                    return;
                };
                if stays.get() {
                    kept.replace(Some(popup.pause()));
                } else if let Some(shown) = popup.close() {
                    shown.leave();
                }
            }
        });
    }

    (*placed, (*escape).clone())
}

/// `use_popover` with its [`Escape`], for the components' own anchors and
/// surfaces.
#[hook]
#[allow(clippy::too_many_arguments)]
pub(crate) fn use_popover_keyed(
    open: bool,
    anchor: NodeRef,
    popover: NodeRef,
    side: Side,
    align: PopoverAlign,
    within: Option<AttrValue>,
    on_dismiss: Callback<Dismiss>,
) -> (Option<Placed>, Escape) {
    use_placement(
        open,
        Anchor::new(anchor, None),
        popover,
        side,
        align,
        Fit::Scroll,
        within,
        on_dismiss,
        false,
    )
}

#[derive(Properties, PartialEq)]
pub struct PopoverProps {
    /// What it opens beside, and where focus returns when it closes.
    #[prop_or_default]
    pub anchor: NodeRef,
    /// An element in place of `anchor`'s, for one its owner did not render
    /// (the button just pressed, a menu's button).
    #[prop_or_default]
    pub anchor_element: Option<Element>,
    pub open: bool,
    /// Asked to close it (the owner sets `open` to false).
    pub on_dismiss: Callback<Dismiss>,
    #[prop_or_default]
    pub side: Side,
    #[prop_or_default]
    pub align: PopoverAlign,
    /// Too tall for both sides above and below its anchor: scroll on the
    /// roomier side (the default) or slide over the anchor to fit.
    #[prop_or_default]
    pub fit: Fit,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it (a window of the app's), not the viewport alone.
    #[prop_or_default]
    pub within: Option<AttrValue>,
    /// A sheet from the bottom below the phone breakpoint, over a scrim
    /// (`.sockel-sheet`); on by default.
    #[prop_or(true)]
    pub sheet: bool,
    /// The sheet's head, its title and close button; on by default.
    #[prop_or(true)]
    pub head: bool,
    /// Tab stays inside it, as in a dialog: for one that asks for an
    /// answer, such as a confirm.
    #[prop_or_default]
    pub trap: bool,
    /// A body without padding (`sockel_yew023::class::FLUSH`), for content that
    /// lays out its own edges, such as a list running to the surface's.
    #[prop_or_default]
    pub flush: bool,
    /// At least as wide as its anchor (`sockel_yew023::class::MATCH_ANCHOR`, the
    /// anchor's width as `--popover-anchor-width`), as a field's list under
    /// it; off by default. A sheet stays the screen's width.
    #[prop_or_default]
    pub match_anchor: bool,
    /// A press inside it, other than on a control (a field, button, link or
    /// anything focusable), keeps focus where it is: a search field that
    /// keeps the keyboard while its results are clicked; off by default.
    #[prop_or_default]
    pub keep_focus: bool,
    /// Its accessible name, and the sheet's heading.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// The sheet's close button's accessible name, else the catalog's.
    #[prop_or_default]
    pub close_label: Option<AttrValue>,
    /// Takes focus once it is placed (it is hidden until then), such as the
    /// safe button of a confirm.
    #[prop_or_default]
    pub focus: Option<NodeRef>,
    /// Without [`PopoverProps::focus`], focus moves once it is placed to an
    /// `[autofocus]` or `[data-autofocus]` element, else its first control,
    /// else the surface, as in a `Dialog`: for a popover of fields or
    /// choices opened from the keyboard.
    #[prop_or_default]
    pub focus_first: bool,
    /// Emitted once it has been placed and is shown, for an owner that
    /// scrolls its content to a row only then (before, it has no height
    /// bound to scroll in): a list opened at the current choice.
    #[prop_or_default]
    pub on_placed: Option<Callback<()>>,
    /// Its ARIA role, `dialog` by default: `tooltip` for a description shown
    /// on hover or focus, which takes no focus and is no dialog.
    #[prop_or(AttrValue::Static("dialog"))]
    pub role: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The pointer entering and leaving the surface, for an owner that keeps
    /// it open while the pointer is over it (a card opened on hover): the
    /// surface is in the overlay layer, so the owner's own `pointerleave`
    /// fires as the pointer moves onto it.
    #[prop_or_default]
    pub onpointerenter: Option<Callback<PointerEvent>>,
    #[prop_or_default]
    pub onpointerleave: Option<Callback<PointerEvent>>,
    #[prop_or_default]
    pub children: Html,
}

impl Default for PopoverProps {
    fn default() -> Self {
        Self {
            anchor: Default::default(),
            anchor_element: Default::default(),
            open: Default::default(),
            on_dismiss: Default::default(),
            side: Default::default(),
            align: Default::default(),
            fit: Default::default(),
            within: Default::default(),
            sheet: ::yew::html::IntoPropValue::into_prop_value(true),
            head: ::yew::html::IntoPropValue::into_prop_value(true),
            trap: Default::default(),
            flush: Default::default(),
            match_anchor: Default::default(),
            keep_focus: Default::default(),
            title: Default::default(),
            close_label: Default::default(),
            focus: Default::default(),
            focus_first: Default::default(),
            on_placed: Default::default(),
            role: ::yew::html::IntoPropValue::into_prop_value(AttrValue::Static("dialog")),
            class: Default::default(),
            testid: Default::default(),
            onpointerenter: Default::default(),
            onpointerleave: Default::default(),
            children: Default::default(),
        }
    }
}

class_options! {
    /// A popover's surface, for markup of one's own:
    /// `PopoverSurface::default().placed(placed).classes()`. `popover`,
    /// `sheet` when it becomes one on a phone, `match-anchor` when as wide as
    /// its anchor, and `placed` once it has been measured and placed (it is
    /// hidden until then).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct PopoverSurface {
        pub sheet: bool,
        pub match_anchor: bool,
        pub placed: bool,
    }
}

impl PopoverSurface {
    pub fn classes(&self) -> Classes {
        classes!(
            class::POPOVER,
            self.sheet.then_some(class::SHEET),
            self.match_anchor.then_some(class::MATCH_ANCHOR),
            self.placed.then_some(class::PLACED)
        )
    }
}

/// A surface beside its anchor in the overlay layer, while `open`: placed
/// before it is seen, flipped and kept inside the viewport, following its
/// anchor; dismissed by a press outside or Escape; a sheet on a phone.
#[function_component]
pub fn Popover(props: &PopoverProps) -> Html {
    let phrases = use_translator();
    let node = use_node_ref();
    let overlays = use_overlays();
    let anchor = Anchor::new(props.anchor.clone(), props.anchor_element.clone());
    let (placed, escape) = use_placement(
        props.open,
        anchor.clone(),
        node.clone(),
        props.side,
        props.align,
        props.fit,
        props.within.clone(),
        props.on_dismiss.clone(),
        false,
    );
    {
        let (focus, first, node) = (props.focus.clone(), props.focus_first, node.clone());
        let on_placed = props.on_placed.clone();
        use_effect_with(placed.is_some(), move |&placed| {
            if !placed {
                return;
            }
            if let Some(on_placed) = &on_placed {
                on_placed.emit(());
            }
            let target = match focus {
                Some(focus) => focus.cast::<HtmlElement>(),
                None if first => node
                    .cast::<HtmlElement>()
                    .map(|surface| first_of(&surface, class::POPOVER_BODY)),
                None => None,
            };
            if let Some(target) = target {
                focus_on(&target);
            }
        });
    }

    if !props.open {
        return Html::default();
    }

    let mut style = placed.map(|p| p.style());
    if props.match_anchor
        && let Some(anchor) = anchor
            .element()
            .and_then(|a| a.dyn_into::<HtmlElement>().ok())
    {
        let width = format!("--popover-anchor-width: {}px;", anchor.offset_width());
        style = Some(match style {
            Some(style) => format!("{style} {width}"),
            None => width,
        });
    }
    let onmousedown = props.keep_focus.then(|| {
        let node = node.clone();
        Callback::from(move |e: MouseEvent| {
            keep_focus(node.cast::<Element>().as_ref(), &e);
        })
    });
    let onkeydown = {
        let (node, trap) = (node.clone(), props.trap);
        Callback::from(move |e: KeyboardEvent| {
            if trap
                && e.key() == "Tab"
                && let Some(root) = node.cast::<Element>()
            {
                wrap_tab(&root, &e);
            }
            escape.on(&e);
        })
    };
    let head = (props.sheet && props.head && props.title.is_some()).then(|| {
        let close = props.on_dismiss.reform(|_: MouseEvent| Dismiss::Close);
        html! {
            <div class={class::POPOVER_HEAD}>
                <span class={class::POPOVER_TITLE}>{ props.title.clone() }</span>
                <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}
                    icon={html! { <Icon glyph={Glyph::Close} /> }}
                    label={label(&phrases, &props.close_label, id!("sockel-popover-close"))} onclick={close} />
            </div>
        }
    });

    overlays.portal(html! {
        <>
            if props.sheet {
                <div class={class::POPOVER_SCRIM} aria-hidden="true"></div>
            }
            { with_testid(html! { <div ref={node}
                class={classes!(
                    PopoverSurface::default().sheet(props.sheet).match_anchor(props.match_anchor).placed(placed.is_some()).classes(),
                    props.class.clone()
                )}
                role={props.role.clone()} aria-label={props.title.clone()} {style} {onkeydown} {onmousedown}
                tabindex={props.focus_first.then_some("-1")}
                onpointerenter={props.onpointerenter.clone()}
                onpointerleave={props.onpointerleave.clone()}>
                { for head }
                <div class={classes!(class::POPOVER_BODY, props.flush.then_some(class::FLUSH))}>
                    { props.children.clone() }
                </div>
            </div> }, props.testid.clone()) }
        </>
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn sheet_and_placed_are_modifiers() {
        let of = |sheet, match_anchor, placed| {
            names(
                PopoverSurface::default()
                    .sheet(sheet)
                    .match_anchor(match_anchor)
                    .placed(placed)
                    .classes(),
            )
        };
        assert_eq!(of(false, false, false), [class::POPOVER]);
        assert_eq!(of(true, false, false), [class::POPOVER, class::SHEET]);
        assert_eq!(of(false, false, true), [class::POPOVER, class::PLACED]);
        assert_eq!(
            of(false, true, false),
            [class::POPOVER, class::MATCH_ANCHOR]
        );
    }

    fn render_with(open: bool, sheet: bool, head: bool, title: Option<&'static str>) -> String {
        render_props(open, sheet, head, title, false)
    }

    fn render_props(
        open: bool,
        sheet: bool,
        head: bool,
        title: Option<&'static str>,
        flush: bool,
    ) -> String {
        let props = PopoverProps {
            anchor: NodeRef::default(),
            anchor_element: None,
            open,
            on_dismiss: Callback::noop(),
            side: Side::Below,
            align: PopoverAlign::Start,
            fit: Fit::Scroll,
            within: None,
            sheet,
            head,
            trap: false,
            flush,
            match_anchor: false,
            keep_focus: false,
            title: title.map(AttrValue::Static),
            close_label: None,
            focus: None,
            focus_first: false,
            on_placed: None,
            role: AttrValue::Static("dialog"),
            class: Classes::new(),
            testid: None,
            onpointerenter: None,
            onpointerleave: None,
            children: html! { "Body" },
        };
        futures::executor::block_on(
            yew::LocalServerRenderer::<Popover>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn render(open: bool, sheet: bool, title: Option<&'static str>) -> String {
        render_with(open, sheet, true, title)
    }

    #[test]
    fn it_renders_only_while_open_and_hidden_until_placed() {
        assert_eq!(render(false, true, None), "");
        let html = render(true, true, Some("Filters"));
        assert!(
            html.contains(&format!("\"{} {}\"", class::POPOVER, class::SHEET)),
            "{html}"
        );
        assert!(!html.contains(class::PLACED), "{html}");
        assert!(html.contains(class::POPOVER_SCRIM), "{html}");
        assert!(html.contains(class::POPOVER_HEAD), "{html}");
        assert!(html.contains("aria-label=\"Filters\""), "{html}");
        assert!(html.contains("aria-label=\"Close\""), "{html}");
    }

    #[test]
    fn it_opens_without_an_anchor_ref() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<Popover>::with_props(yew::props!(PopoverProps {
                open: true,
                on_dismiss: Callback::noop(),
            }))
            .hydratable(false)
            .render(),
        );
        assert!(html.contains("role=\"dialog\""), "{html}");
    }

    #[test]
    fn focus_first_makes_the_surface_focusable() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<Popover>::with_props(yew::props!(PopoverProps {
                anchor: NodeRef::default(),
                open: true,
                on_dismiss: Callback::noop(),
                focus_first: true,
            }))
            .hydratable(false)
            .render(),
        );
        assert!(html.contains("tabindex=\"-1\""), "{html}");
        assert!(!render(true, true, None).contains("tabindex"));
    }

    #[test]
    fn without_a_sheet_there_is_no_scrim_or_head() {
        let html = render(true, false, Some("Filters"));
        assert!(!html.contains(class::POPOVER_SCRIM), "{html}");
        assert!(!html.contains(class::POPOVER_HEAD), "{html}");
        assert!(html.contains(">Body</div>"), "{html}");
    }

    #[test]
    fn the_sheets_head_and_its_close_come_before_the_body_in_tab_order() {
        let html = render(true, true, Some("Filters"));
        let (head, body) = (
            html.find(class::POPOVER_HEAD),
            html.find(class::POPOVER_BODY),
        );
        assert!(head.is_some() && head < body, "{html}");
    }

    #[test]
    fn a_sheet_without_its_head_keeps_its_scrim_and_name() {
        let html = render_with(true, true, false, Some("Filters"));
        assert!(!html.contains(class::POPOVER_HEAD), "{html}");
        assert!(html.contains(class::POPOVER_SCRIM), "{html}");
        assert!(html.contains("aria-label=\"Filters\""), "{html}");
    }

    #[test]
    fn match_anchor_and_keep_focus_are_off_by_default() {
        let html = render(true, false, None);
        assert!(!html.contains(class::MATCH_ANCHOR), "{html}");
        assert!(!html.contains("--popover-anchor-width"), "{html}");
        assert!(crate::popup::KEEPS_PRESS.contains("input"));
    }

    #[test]
    fn a_flush_body_is_a_modifier() {
        let flush = format!("class=\"{} {}\"", class::POPOVER_BODY, class::FLUSH);
        assert!(render_props(true, false, true, None, true).contains(&flush));
        let plain = render_props(true, false, true, None, false);
        assert!(
            plain.contains(&format!("class=\"{}\"", class::POPOVER_BODY)),
            "{plain}"
        );
    }
}
