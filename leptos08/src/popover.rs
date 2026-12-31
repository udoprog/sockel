//! Popover (`style/_popover.scss`).

use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use web_sys::HtmlElement;

use crate::l10n::{id, use_phrases};
use crate::local::{Local, after_render};
use crate::modal::{first_of, focus as focus_on, wrap_tab};
use crate::placement::{Dismiss, Fit, Placed, PopoverAlign, Side};
use crate::popup::{Escape, Popup, Stance, keep_focus as keep_focus_in};
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{Button, ButtonSize, ButtonVariant, ElementRef, Glyph, Icon, class, use_overlays};

/// Places `popover` beside `anchor` while `open`, measured before it is
/// shown, and again on scroll, resize and a change of either's size. A
/// press outside both, or Escape, asks `on_dismiss` to close it, unless an
/// overlay opened after it (a dialog from it) is still open; when it
/// closes, focus left nowhere goes back to the anchor after Escape or the
/// sheet's close, and after its owner closed it if focus or a press was
/// inside it (not after a press outside, nor for a card the pointer only
/// passed over). `None` until it is placed.
pub fn use_popover<M>(
    open: impl Into<Signal<bool>>,
    anchor: impl Into<ElementRef>,
    popover: impl Into<ElementRef>,
    side: impl Into<Signal<Side>>,
    align: impl Into<Signal<PopoverAlign>>,
    on_dismiss: impl IntoReactiveValue<Callback<Dismiss>, M>,
) -> Signal<Option<Placed>> {
    use_popover_within(
        open,
        anchor,
        popover,
        side,
        align,
        None::<String>,
        on_dismiss,
    )
}

/// `use_popover` kept inside `anchor`'s closest ancestor matching the
/// selector `within` (see [`placement_bounds`](crate::placement_bounds)), not
/// the viewport alone.
pub fn use_popover_within<M>(
    open: impl Into<Signal<bool>>,
    anchor: impl Into<ElementRef>,
    popover: impl Into<ElementRef>,
    side: impl Into<Signal<Side>>,
    align: impl Into<Signal<PopoverAlign>>,
    within: impl Into<MaybeProp<String>>,
    on_dismiss: impl IntoReactiveValue<Callback<Dismiss>, M>,
) -> Signal<Option<Placed>> {
    let (side, align, within) = (side.into(), align.into(), within.into());
    let stance = move || Stance {
        side: get(side),
        align: get(align),
        within: own(within),
        ..Stance::default()
    };
    use_popup(
        open.into(),
        anchor.into(),
        popover.into(),
        stance,
        on_dismiss.into_reactive_value(),
    )
    .placed
}

/// A popup's place, and its Escape for the keys of its anchor and surface.
#[derive(Clone, Copy)]
pub(crate) struct Placing {
    pub(crate) placed: Signal<Option<Placed>>,
    escape: Local<Escape>,
}

impl Placing {
    pub(crate) fn escape(self, e: &KeyboardEvent) {
        if let Some(escape) = self.escape.get() {
            escape.on(e);
        }
    }
}

/// `popover` as a popup while `open`, however `stance` changes meanwhile.
pub(crate) fn use_popup(
    open: Signal<bool>,
    anchor: ElementRef,
    popover: ElementRef,
    stance: impl Fn() -> Stance + Send + Sync + 'static,
    on_dismiss: Callback<Dismiss>,
) -> Placing {
    let placed = RwSignal::new(None::<Placed>);
    let escape = Local::new(Escape::default);
    let popup = Local::<Popup>::empty();
    let overlays = SendWrapper::new(use_overlays());
    let open = Memo::new(move |_| get(open));
    let stance = Memo::new(move |_| stance());

    let close = move || {
        if let Some(shown) = popup.take().and_then(Popup::close) {
            after_render(move || shown.leave());
        }
    };
    Effect::new(move |_| {
        if !open.get() {
            close();
            if placed.try_get_untracked().flatten().is_some() {
                placed.try_set(None);
            }
            return;
        }
        // One of an earlier opening is no longer in the document.
        let surface = popover.get().filter(|e| e.is_connected());
        _ = anchor.get();
        let stance = stance.get();
        let (Some(_), Some(escape)) = (surface, escape.get()) else {
            return;
        };
        let kept = popup.take().map(Popup::pause);
        let layer = if stance.tip {
            overlays.tip_layer()
        } else {
            overlays.layer()
        };
        popup.put(Some(Popup::open(
            Rc::new(move || anchor.get_untracked()),
            Rc::new(move || popover.get_untracked()),
            stance,
            layer,
            escape,
            kept,
            move |at| {
                placed.try_set(Some(at));
            },
            move |why| {
                on_dismiss.try_run(why);
            },
        )));
    });
    on_cleanup(close);

    Placing {
        placed: placed.into(),
        escape,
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
    pub fn classes(&self) -> String {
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
#[component]
pub fn Popover(
    /// What it opens beside, and where focus returns when it closes: a
    /// `NodeRef`, an [`ElementRef`] or an element.
    #[prop(into, optional)]
    anchor: ElementRef,
    #[prop(into)] open: Signal<bool>,
    /// Asked to close it (the owner sets `open` to false).
    #[prop(into)]
    on_dismiss: Callback<Dismiss>,
    #[prop(into, optional)] side: Signal<Side>,
    #[prop(into, optional)] align: Signal<PopoverAlign>,
    /// Too tall for both sides above and below its anchor: scroll on the
    /// roomier side (the default) or slide over the anchor to fit.
    #[prop(into, optional)]
    fit: Signal<Fit>,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it (a window of the app's), not the viewport alone.
    #[prop(into, optional)]
    within: MaybeProp<String>,
    /// A sheet from the bottom below the phone breakpoint, over a scrim
    /// (`.sockel-sheet`); on by default.
    #[prop(into, default = true.into())]
    sheet: Signal<bool>,
    /// The sheet's head, its title and close button; on by default.
    #[prop(into, default = true.into())]
    head: Signal<bool>,
    /// Tab stays inside it, as in a dialog: for one that asks for an
    /// answer, such as a confirm.
    #[prop(into, optional)]
    trap: Signal<bool>,
    /// A body without padding, for content that lays out its own edges, such
    /// as a list running to the surface's.
    #[prop(into, optional)]
    flush: Signal<bool>,
    /// At least as wide as its anchor (its width as
    /// `--popover-anchor-width`), as a field's list under it; off by default.
    /// A sheet stays the screen's width.
    #[prop(into, optional)]
    match_anchor: Signal<bool>,
    /// A press inside it, other than on a control (a field, button, link or
    /// anything focusable), keeps focus where it is: a search field that
    /// keeps the keyboard while its results are clicked; off by default.
    #[prop(into, optional)]
    keep_focus: Signal<bool>,
    /// Its accessible name, and the sheet's heading.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// The sheet's close button's accessible name, else the catalog's.
    #[prop(into, optional)]
    close_label: MaybeProp<String>,
    /// Takes focus once it is placed (it is hidden until then), such as the
    /// safe button of a confirm.
    #[prop(into, optional)]
    focus: Option<ElementRef>,
    /// Without `focus`, focus moves once it is placed to an `[autofocus]` or
    /// `[data-autofocus]` element, else its first control, else the surface,
    /// as in a `Dialog`: for a popover of fields or choices opened from the
    /// keyboard.
    #[prop(into, optional)]
    focus_first: Signal<bool>,
    /// Told once it has been placed and is shown, for an owner that scrolls
    /// its content to a row only then (before, it has no height bound to
    /// scroll in): a list opened at the current choice.
    #[prop(into, optional)]
    on_placed: Option<Callback<()>>,
    /// Its ARIA role: `tooltip` for a description shown on hover or focus,
    /// which takes no focus and is no dialog.
    #[prop(default = "dialog")]
    role: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The pointer entering and leaving the surface, for an owner that keeps
    /// it open while the pointer is over it (a card opened on hover): the
    /// surface is in the overlay layer, so the owner's own `pointerleave`
    /// fires as the pointer moves onto it.
    #[prop(into, optional)]
    on_pointerenter: Option<Callback<PointerEvent>>,
    #[prop(into, optional)] on_pointerleave: Option<Callback<PointerEvent>>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let close_label = use_phrases().label(close_label, id!("sockel-popover-close"));
    let overlays = use_overlays();
    let open = Memo::new(move |_| get(open));
    let node = ElementRef::new();
    let stance = move || Stance {
        side: get(side),
        align: get(align),
        fit: get(fit),
        within: own(within),
        tip: false,
    };
    let placing = use_popup(open.into(), anchor, node, stance, on_dismiss);
    let placed = placing.placed;
    let shown = Memo::new(move |_| get(placed).is_some());

    Effect::new(move |_| {
        if !shown.get() {
            return;
        }
        // It cannot take the focus while it is hidden.
        after_render(move || {
            if let Some(on_placed) = on_placed {
                on_placed.try_run(());
            }
            let first = focus_first.try_get_untracked().unwrap_or_default();
            let target = match focus {
                Some(focus) => untrack(|| focus.cast::<HtmlElement>()),
                None if first => untrack(|| node.cast::<HtmlElement>())
                    .map(|surface| first_of(&surface, class::POPOVER_BODY)),
                None => None,
            };
            if let Some(target) = target {
                focus_on(&target);
            }
        });
    });

    let surface = move || {
        let children = children.clone();
        let classes = move || {
            let surface = PopoverSurface::default()
                .sheet(get(sheet))
                .match_anchor(get(match_anchor))
                .placed(shown.get());
            classes!(surface.classes(), own(class))
        };
        let style = move || {
            let width = get(match_anchor)
                .then(|| anchor.cast::<HtmlElement>())
                .flatten()
                .map(|anchor| format!("--popover-anchor-width: {}px;", anchor.offset_width()));
            match (get(placed).map(|p| p.style()), width) {
                (Some(style), Some(width)) => Some(format!("{style} {width}")),
                (style, width) => style.or(width),
            }
        };
        let headed = Memo::new(move |_| get(sheet) && get(head) && own(title).is_some());
        let head = move || {
            headed.get().then(|| {
                view! {
                    <div class=class::POPOVER_HEAD>
                        <span class=class::POPOVER_TITLE>{text(title)}</span>
                        <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                            icon=|| view! { <Icon glyph=Glyph::Close /> }
                            label=close_label
                            on_click=move |_| {
                                on_dismiss.try_run(Dismiss::Close);
                            } />
                    </div>
                }
            })
        };
        let keydown = move |e: KeyboardEvent| {
            if trap.try_get_untracked().unwrap_or_default()
                && e.key() == "Tab"
                && let Some(root) = node.get_untracked()
            {
                wrap_tab(&root, &e);
            }
            placing.escape(&e);
        };
        view! {
            {move || {
                get(sheet).then(|| {
                    view! { <div class=class::POPOVER_SCRIM aria-hidden="true"></div> }
                })
            }}
            <div node_ref=node class={classes} role=role aria-label=text(title) style={style}
                tabindex=move || get(focus_first).then_some("-1")
                on:keydown={keydown}
                on:mousedown=move |e| {
                    if keep_focus.try_get_untracked().unwrap_or_default() {
                        keep_focus_in(node.get_untracked().as_ref(), &e);
                    }
                }
                on:pointerenter=move |e| {
                    if let Some(entered) = on_pointerenter {
                        entered.try_run(e);
                    }
                }
                on:pointerleave=move |e| {
                    if let Some(left) = on_pointerleave {
                        left.try_run(e);
                    }
                }
                {..custom_attribute(ATTR, text(testid))}>
                {head}
                <div class=move || {
                    classes!(class::POPOVER_BODY, get(flush).then_some(class::FLUSH))
                }>{children.map(|children| children())}</div>
            </div>
        }
    };
    move || open.get().then(|| overlays.portal(surface.clone()))
}
