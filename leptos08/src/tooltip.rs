//! Tooltip, HoverCard and ReasonButton (`style/_tooltip.scss`).

use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use send_wrapper::SendWrapper;

use crate::ids::next_id;
use crate::local::{Local, hold};
use crate::popover::use_popup;
use crate::popup::Stance;
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::tips::{
    Described, HOVER_CARD_DELAY, Hover, TOOLTIP_DELAY, Tipped, position, reason_text, watch_tips,
};
use crate::{
    Button, ButtonProps, ButtonSize, ButtonVariant, Dismiss, ElementRef, Overlays, Placed,
    PopoverAlign, Side, class, use_overlays,
};

/// Whether a tip or card shows for its anchor.
#[derive(Clone, Copy)]
struct Shows {
    open: RwSignal<bool>,
    hover: Local<Rc<Hover>>,
}

impl Shows {
    fn new(open_ms: u32, close_ms: u32) -> Self {
        let open = RwSignal::new(false);
        let hover = Local::new(|| {
            Hover::new(open_ms, close_ms, move |shown| {
                if open.try_get_untracked().is_some_and(|was| was != shown) {
                    open.try_set(shown);
                }
            })
        });
        on_cleanup(move || {
            if let Some(hover) = hover.take() {
                hover.cancel();
            }
        });
        Self { open, hover }
    }

    /// Shows it for `anchor`, which may come later or be replaced.
    fn listen(self, anchor: ElementRef) {
        Effect::new(move |_| {
            if let (Some(anchor), Some(hover)) = (anchor.get(), self.hover.get()) {
                hold(hover.listen(&anchor));
            }
        });
    }

    fn hide(self) -> Callback<Dismiss> {
        Callback::new(move |_| {
            if let Some(hover) = self.hover.get() {
                hover.now(false);
            }
        })
    }

    fn card(self, entering: bool) {
        if let Some(hover) = self.hover.get() {
            hover.card(entering);
        }
    }
}

/// `anchor` described by the element `id` while `active`.
fn describes(anchor: ElementRef, id: Signal<String>, active: Memo<bool>) {
    Effect::new(move |_| {
        if let (true, Some(anchor)) = (active.get(), anchor.get()) {
            hold(Described::new(anchor, get(id)));
        }
    });
}

/// A tooltip's classes: `tooltip`, and `placed` once it has been measured.
pub fn tooltip(placed: bool) -> String {
    classes!(class::TOOLTIP, placed.then_some(class::PLACED))
}

/// A hover card's classes: a `popover`, `hover-card`, and `placed` once
/// measured.
pub fn hover_card(placed: bool) -> String {
    classes!(
        class::POPOVER,
        class::HOVER_CARD,
        placed.then_some(class::PLACED)
    )
}

/// A short tip beside its `anchor` in the overlay layer, shown after the
/// pointer rests on it or at once on keyboard focus, hidden on a press,
/// Escape or when either leaves. The anchor is described by it
/// (`aria-describedby`). It never takes room: the page does not move.
#[component]
pub fn Tooltip(
    /// What it names or explains: a `NodeRef`, an [`ElementRef`] or an
    /// element.
    #[prop(into)]
    anchor: ElementRef,
    /// Nothing is shown while it is empty.
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, default = Side::Above.into())] side: Signal<Side>,
    /// The pointer's rest before it shows, in milliseconds; keyboard focus
    /// shows it at once.
    #[prop(default = TOOLTIP_DELAY)]
    delay: u32,
    /// The tip's id, which the anchor's `aria-describedby` names; made
    /// when not given.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let overlays = use_overlays();
    let made = StoredValue::new(next_id("tip"));
    let id =
        Signal::derive(move || own(id).unwrap_or_else(|| made.try_get_value().unwrap_or_default()));
    let node = ElementRef::new();
    let shows = Shows::new(delay, 0);
    shows.listen(anchor);
    let has_text = Memo::new(move |_| !get(text).trim().is_empty());
    let open = Signal::derive(move || shows.open.get() && has_text.get());
    let stance = move || Stance {
        side: get(side),
        align: PopoverAlign::Center,
        tip: true,
        ..Stance::default()
    };
    let placed = use_popup(open, anchor, node, stance, shows.hide()).placed;
    describes(anchor, id, has_text);

    move || {
        has_text
            .get()
            .then(|| tip_view(&overlays, node, id, text, placed, class, testid))
    }
}

fn tip_view(
    overlays: &Overlays,
    node: ElementRef,
    id: Signal<String>,
    words: Signal<String>,
    placed: Signal<Option<Placed>>,
    class: MaybeProp<String>,
    testid: MaybeProp<String>,
) -> AnyView {
    overlays.portal(move || {
        view! {
            <div node_ref=node id=move || get(id) role="tooltip"
                style=move || get(placed).map(|p| position(p.left, p.top))
                class=move || classes!(tooltip(get(placed).is_some()), own(class))
                {..custom_attribute(ATTR, text(testid))}>
                {move || get(words)}
            </div>
        }
    })
}

/// A richer card beside its `anchor`, opened by hover or keyboard focus and
/// kept open while the pointer is over the card, so its content can be
/// reached. Placed and dismissed as a [`Popover`](crate::Popover) is.
#[component]
pub fn HoverCard(
    #[prop(into)] anchor: ElementRef,
    #[prop(into, optional)] side: Signal<Side>,
    #[prop(into, optional)] align: Signal<PopoverAlign>,
    /// The wait before it opens, and before it closes once the pointer
    /// is away from the anchor and the card, in milliseconds.
    #[prop(default = HOVER_CARD_DELAY)]
    delay: u32,
    /// Its accessible name.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let overlays = use_overlays();
    let id = Signal::stored(next_id("card"));
    let node = ElementRef::new();
    let shows = Shows::new(delay, delay);
    shows.listen(anchor);
    let stance = move || Stance {
        side: get(side),
        align: get(align),
        tip: true,
        ..Stance::default()
    };
    let placed = use_popup(shows.open.into(), anchor, node, stance, shows.hide()).placed;
    describes(anchor, id, Memo::new(move |_| shows.open.get()));

    let card = move || {
        let children = children.clone();
        view! {
            <div node_ref=node id=move || get(id) role="group" aria-label=text(title)
                style=move || get(placed).map(|p| p.style())
                class=move || classes!(hover_card(get(placed).is_some()), own(class))
                on:pointerenter=move |_| shows.card(true)
                on:pointerleave=move |_| shows.card(false)
                {..custom_attribute(ATTR, text(testid))}>
                <div class=class::POPOVER_BODY>{children.map(|children| children())}</div>
            </div>
        }
    };
    move || shows.open.get().then(|| overlays.portal(card.clone()))
}

/// A [`Button`] that says why it cannot act, or what it is doing, in a
/// [`Tooltip`] that shows on hover and keyboard focus. It is one button
/// whether it is available, unavailable or busy: unavailable is
/// `aria-disabled`, not `disabled`, which would take focus and hover away
/// along with the node, so the box and the focus stay.
#[component]
pub fn ReasonButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    /// Why it cannot act now: it stays focusable and the tooltip says so.
    #[prop(into, optional)]
    reason: MaybeProp<String>,
    /// Working on what it started (a spinner over the label); the tooltip
    /// says what is happening, when `working` is given.
    #[prop(into, optional)]
    busy: Signal<bool>,
    #[prop(into, optional)] working: MaybeProp<String>,
    #[prop(optional)] submit: bool,
    #[prop(into, optional)] on_click: Option<Callback<MouseEvent>>,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let anchor = ElementRef::new();
    let words = Signal::derive(move || {
        reason_text(own(reason).as_deref(), get(busy), own(working).as_deref())
    });
    let unavailable = Signal::derive(move || own(reason).is_some());
    let mut button = ButtonProps::builder()
        .class(class)
        .variant(variant)
        .size(size)
        .busy(busy)
        .unavailable(unavailable)
        .node_ref(anchor)
        .submit(submit)
        .label(label)
        .testid(testid)
        .build();
    button.icon = icon;
    button.on_click = on_click;
    button.children = children;
    view! {
        {Button(button)}
        <Tooltip anchor text=words id=next_id("reason") />
    }
}

/// Gives every element with a `data-tip` attribute a tooltip with that
/// text, from one set of listeners for the page: mount it once, anywhere.
/// The tip is placed by a stand-in for the element, so it hides when the
/// page scrolls.
#[component]
pub fn DataTips() -> impl IntoView {
    let overlays = use_overlays();
    let current = RwSignal::new(None::<SendWrapper<Tipped>>);
    let id = Signal::stored(next_id("tip"));
    let shows = Shows::new(TOOLTIP_DELAY, 0);
    let (stand_in, node) = (ElementRef::new(), ElementRef::new());
    Effect::new(move |_| {
        if let Some(hover) = shows.hover.get() {
            hold(watch_tips(&hover, move |tipped| {
                current.try_set(tipped.map(SendWrapper::new));
            }));
        }
    });

    // Read as it opens: the element may say something else each time.
    let words = Memo::new(move |_| {
        let tip = current.with(|t| t.as_ref().and_then(|t| t.tip()));
        shows
            .open
            .get()
            .then_some(tip)
            .flatten()
            .unwrap_or_default()
    });
    let open = Memo::new(move |_| !words.with(String::is_empty));
    let stance = || Stance {
        side: Side::Above,
        align: PopoverAlign::Center,
        tip: true,
        ..Stance::default()
    };
    let placed = use_popup(open.into(), stand_in, node, stance, shows.hide()).placed;
    Effect::new(move |_| {
        if let (true, Some(tipped)) = (open.get(), current.get()) {
            hold(Described::new(tipped.element.clone(), get(id)));
        }
    });

    move || {
        open.get().then(|| {
            let style = move || current.with(|t| t.as_ref().map(|t| t.style()));
            let anchor = overlays.portal(move || {
                view! { <span node_ref=stand_in class=class::TIP_ANCHOR style={style}></span> }
            });
            let tip = tip_view(
                &overlays,
                node,
                id,
                words.into(),
                placed,
                MaybeProp::default(),
                MaybeProp::default(),
            );
            (anchor, tip)
        })
    }
}
