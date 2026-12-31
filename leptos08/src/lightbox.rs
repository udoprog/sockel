//! Lightbox: a full-screen viewer of a set of images, one at a time, with
//! previous and next, zoom and a pan by scrolling (`style/_lightbox.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::{KeyboardEvent, MouseEvent, PointerEvent};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::l10n::{Args, Id, id, use_phrases};
use crate::local::{after_render, hold};
use crate::modal::wrap_tab;
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::viewer::{LIGHTBOX_ZOOMS, Viewing, keep_focus, swipe_step};
use crate::{
    Button, ButtonFace, ButtonSize, ButtonVariant, ElementRef, Glyph, Icon, LightboxKey,
    backdrop_close, class, lightbox_key, use_overlay, use_overlays,
};

/// One image of a [`Lightbox`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LightboxItem {
    pub src: String,
    /// What it shows, for assistive technology.
    pub alt: String,
    /// A line under it.
    pub caption: Option<String>,
    /// The original, linked from the head (opens in a new tab).
    pub href: Option<String>,
}

impl LightboxItem {
    #[must_use]
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            alt: alt.into(),
            caption: None,
            href: None,
        }
    }

    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    #[must_use]
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }
}

/// A lightbox's classes: `lightbox`, `zoomed` while larger than the screen.
pub fn lightbox(zoomed: bool) -> String {
    classes!(class::LIGHTBOX, zoomed.then_some(class::ZOOMED))
}

fn point(e: &MouseEvent) -> (f64, f64) {
    (f64::from(e.client_x()), f64::from(e.client_y()))
}

/// A full-screen viewer over a scrim: the image fitted to the screen, its
/// place in the set and its caption, previous and next (the arrow keys, a
/// swipe), zoom (`+`, `-`, `0`, a double-click), panned by scrolling once
/// zoomed, and Escape or Close to leave. The page behind holds still, and
/// overlays opened over it close first.
#[component]
pub fn Lightbox(
    #[prop(into)] items: Signal<Vec<LightboxItem>>,
    /// The image shown; closed while `None`.
    #[prop(into)]
    index: Signal<Option<usize>>,
    /// Asked to show another image (the owner sets `index`).
    #[prop(into)]
    on_index: Callback<usize>,
    /// Asked to close it (the owner sets `index` to `None`).
    #[prop(into)]
    on_dismiss: Callback<()>,
    /// Its accessible name, else the catalog's.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let overlays = use_overlays();
    let label = phrases.label(label, id!("sockel-lightbox-label"));
    let count = Memo::new(move |_| items.try_with(Vec::len).unwrap_or_default());
    let index = Memo::new(move |_| get(index).filter(|&index| index < count.get()));
    let open = Memo::new(move |_| index.get().is_some());
    let item = Memo::new(move |_| {
        let index = index.get()?;
        items.try_with(|items| items.get(index).cloned()).flatten()
    });
    let at = move || index.get().unwrap_or_default();
    let zoom = RwSignal::new(0usize);
    let zoomed = Memo::new(move |_| zoom.get() > 0);
    // The image's width as it fits the screen.
    let fitted = StoredValue::new(0.0f64);
    let (press, origin) = (
        StoredValue::new(None::<(f64, f64)>),
        StoredValue::new((0.0f64, 0.0f64)),
    );
    let (root, image) = (ElementRef::new(), ElementRef::new());

    use_overlay(open, on_dismiss);
    Effect::new(move |_| {
        let shown = root.cast::<HtmlElement>().filter(|e| e.is_connected());
        if open.get()
            && let Some(root) = shown
        {
            hold(Viewing::open(&root));
        }
    });
    // A button disabled at an end of the set or the zoom drops the focus,
    // and with it the keys.
    Effect::new(move |_| {
        _ = (index.get(), zoom.get());
        after_render(move || {
            if open.try_get_untracked() == Some(true)
                && let Some(root) = untrack(|| root.cast::<HtmlElement>())
            {
                keep_focus(&root);
            }
        });
    });
    Effect::new(move |_| {
        _ = index.get();
        zoom.set(0);
    });

    let step = move |by: isize| {
        let next = index.try_get_untracked().flatten();
        let next = next.and_then(|index| index.checked_add_signed(by));
        if let Some(next) = next.filter(|&n| Some(n) < count.try_get_untracked()) {
            on_index.try_run(next);
        }
    };
    let level = move || zoom.try_get_untracked().unwrap_or_default();
    let set_zoom = move |to: usize| {
        if level() == 0
            && let Some(image) = image.get_untracked()
        {
            fitted.set_value(f64::from(image.client_width()));
        }
        zoom.try_set(to.min(LIGHTBOX_ZOOMS.len().saturating_sub(1)));
    };
    let keydown = move |e: KeyboardEvent| {
        if e.key() == "Tab"
            && let Some(root) = root.get_untracked()
        {
            wrap_tab(&root, &e);
            return;
        }
        if e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let Some(action) = lightbox_key(&e.key(), level() > 0) else {
            return;
        };
        e.prevent_default();
        match action {
            LightboxKey::Previous => step(-1),
            LightboxKey::Next => step(1),
            LightboxKey::ZoomIn => set_zoom(level().saturating_add(1)),
            LightboxKey::ZoomOut => set_zoom(level().saturating_sub(1)),
            LightboxKey::Fit => set_zoom(0),
        }
    };
    let released = move |e: PointerEvent| {
        let pressed = press.try_update_value(Option::take).flatten();
        if let Some((x, y)) = pressed
            && level() == 0
        {
            let (to_x, to_y) = point(&e);
            if let Some(by) = swipe_step(to_x - x, to_y - y) {
                step(by);
            }
        }
    };
    let clicked = move |e: MouseEvent| {
        let on_content = e
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|t| t.closest("img, button, a").ok().flatten())
            .is_some();
        let (x, y) = origin.try_get_value().unwrap_or_default();
        let (to_x, to_y) = point(&e);
        if backdrop_close(on_content, e.detail(), (to_x - x).hypot(to_y - y)) {
            on_dismiss.try_run(());
        }
    };
    let position = move || {
        let mut args = Args::new();
        args.set("count", count.get())
            .set("position", at().saturating_add(1));
        phrases.say_with(id!("sockel-lightbox-place"), &args)
    };
    let width = move || {
        zoomed.get().then(|| {
            let times = LIGHTBOX_ZOOMS.get(zoom.get()).copied().unwrap_or(1.0);
            let fitted = fitted.try_get_value().unwrap_or_default();
            format!("inline-size: {}px", (fitted * times).round())
        })
    };
    let tool = move |glyph: Glyph,
                     id: Id,
                     on_click: Callback<MouseEvent>,
                     disabled: Signal<bool>,
                     extra: Option<&'static str>| {
        view! {
            <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                icon=move || view! { <Icon glyph /> }
                label=phrases.label(MaybeProp::default(), id)
                class=extra.map(str::to_owned) on_click disabled />
        }
    };

    let view = move || {
        let link = move || {
            item.get().and_then(|item| item.href).map(|href| {
                let face = ButtonFace::default()
                    .variant(ButtonVariant::Quiet)
                    .size(ButtonSize::Small)
                    .icon(true);
                view! {
                    <a href=href target="_blank" rel="noopener noreferrer" class=face.classes()
                        aria-label=move || phrases.say(id!("sockel-lightbox-open"))>
                        <Icon glyph=Glyph::Eye />
                    </a>
                }
            })
        };
        let zoom_out = Callback::new(move |_| set_zoom(level().saturating_sub(1)));
        let zoom_in = Callback::new(move |_| set_zoom(level().saturating_add(1)));
        let close = Callback::new(move |_| _ = on_dismiss.try_run(()));
        let fits = Signal::derive(move || !zoomed.get());
        let widest = Signal::derive(move || zoom.get().saturating_add(1) >= LIGHTBOX_ZOOMS.len());
        let first = Signal::derive(move || at() == 0);
        let last = Signal::derive(move || count.get() <= at().saturating_add(1));
        // Another image is another element, not this one loading a new source.
        let shown = move || item.get().map(|item| item.src);
        let alt = move || item.get().map(|item| item.alt);
        view! {
            <div node_ref=root class=move || {
                    let class = own(class);
                    classes!(lightbox(zoomed.get()), class)
                }
                role="dialog" aria-modal="true" tabindex="-1" aria-label=move || get(label)
                on:keydown={keydown}
                on:pointerdown=move |e| origin.set_value(point(&e))
                on:click={clicked}
                {..custom_attribute(ATTR, text(testid))}>
                <div class=class::LIGHTBOX_HEAD>
                    <span class=class::LIGHTBOX_POSITION aria-live="polite">{position}</span>
                    <span class=class::LIGHTBOX_TOOLS>
                        {tool(Glyph::Minus, id!("sockel-lightbox-zoom-out"), zoom_out, fits, None)}
                        {tool(Glyph::Plus, id!("sockel-lightbox-zoom-in"), zoom_in, widest, None)}
                        {link}
                        {tool(Glyph::Close, id!("sockel-lightbox-close"), close, false.into(), None)}
                    </span>
                </div>
                <div class=class::LIGHTBOX_STAGE
                    on:pointerdown=move |e| press.set_value(Some(point(&e)))
                    on:pointerup={released}
                    on:dblclick=move |_| set_zoom(if level() > 0 { 0 } else { 2 })>
                    <For each={shown} key=|src| src.clone() let:src>
                        <img node_ref=image class=class::LIGHTBOX_IMAGE src=src alt=alt
                            style=width draggable="false" />
                    </For>
                </div>
                <div class=class::LIGHTBOX_FOOT>
                    {tool(
                        Glyph::ChevronRight,
                        id!("sockel-lightbox-previous"),
                        Callback::new(move |_| step(-1)),
                        first,
                        Some(class::LIGHTBOX_BACK),
                    )}
                    <span class=class::LIGHTBOX_CAPTION>
                        {move || item.get().and_then(|item| item.caption)}
                    </span>
                    {tool(
                        Glyph::ChevronRight,
                        id!("sockel-lightbox-next"),
                        Callback::new(move |_| step(1)),
                        last,
                        None,
                    )}
                </div>
            </div>
        }
    };
    move || open.get().then(|| overlays.portal(view))
}
