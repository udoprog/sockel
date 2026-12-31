//! Lightbox: a full-screen viewer of a set of images, one at a time, with
//! previous and next, zoom and a pan by scrolling (`style/_lightbox.scss`).

use crate::testid::with_testid;
use std::cell::Cell;
use std::rc::Rc;

use crate::l10n::Args;
use crate::l10n::Say;
use crate::l10n::use_translator;
use crate::l10n::{Id, id};
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::l10n::label;
use crate::modal::wrap_tab;
use crate::timer::Timer;
use crate::viewer::{LIGHTBOX_ZOOMS, Viewing, keep_focus, swipe_step};
use crate::{
    Button, ButtonFace, ButtonSize, ButtonVariant, Glyph, Icon, LightboxKey, backdrop_close, class,
    lightbox_key, use_overlay, use_overlays,
};

/// One image of a [`Lightbox`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LightboxItem {
    pub src: AttrValue,
    /// What it shows, for assistive technology.
    pub alt: AttrValue,
    /// A line under it.
    pub caption: Option<AttrValue>,
    /// The original, linked from the head (opens in a new tab).
    pub href: Option<AttrValue>,
}

impl LightboxItem {
    #[must_use]
    pub fn new(src: impl Into<AttrValue>, alt: impl Into<AttrValue>) -> Self {
        Self {
            src: src.into(),
            alt: alt.into(),
            caption: None,
            href: None,
        }
    }

    #[must_use]
    pub fn caption(mut self, caption: impl Into<AttrValue>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    #[must_use]
    pub fn href(mut self, href: impl Into<AttrValue>) -> Self {
        self.href = Some(href.into());
        self
    }
}

/// A lightbox's classes: `lightbox`, `zoomed` while larger than the screen.
pub fn lightbox(zoomed: bool) -> Classes {
    classes!(class::LIGHTBOX, zoomed.then_some(class::ZOOMED))
}

#[derive(Properties, Default, PartialEq)]
pub struct LightboxProps {
    pub items: Vec<LightboxItem>,
    /// The image shown; closed while `None`.
    pub index: Option<usize>,
    /// Asked to show another image (the owner sets `index`).
    pub on_index: Callback<usize>,
    /// Asked to close it (the owner sets `index` to `None`).
    pub on_dismiss: Callback<()>,
    /// Its accessible name, else the catalog's.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A full-screen viewer over a scrim: the image fitted to the screen, its
/// place in the set and its caption, previous and next (the arrow keys, a
/// swipe), zoom (`+`, `-`, `0`, a double-click), panned by scrolling once
/// zoomed, and Escape or Close to leave. The page behind holds still, and
/// overlays opened over it close first.
#[function_component]
pub fn Lightbox(props: &LightboxProps) -> Html {
    let phrases = use_translator();
    let overlays = use_overlays();
    let open = props.index.is_some_and(|i| i < props.items.len());
    let zoom = use_state(|| 0usize);
    let fitted = use_memo((), |()| Rc::new(Cell::new(0.0f64)));
    let press = use_memo((), |()| Rc::new(Cell::new(None::<(f64, f64)>)));
    let origin = use_memo((), |()| Rc::new(Cell::new((0.0f64, 0.0f64))));
    let root = use_node_ref();
    let image = use_node_ref();

    use_overlay(open, props.on_dismiss.clone());
    {
        let root = root.clone();
        use_effect_with(open, move |&open| {
            let root = open.then(|| root.cast::<HtmlElement>()).flatten();
            let viewing = root.map(|root| Viewing::open(&root));
            move || drop(viewing)
        });
    }
    // A button disabled at an end of the set or the zoom drops the focus,
    // and with it the keys.
    {
        let root = root.clone();
        use_effect_with((props.index, *zoom), move |_| {
            let timer = Timer::start(0, move || {
                if let Some(root) = root.cast::<HtmlElement>() {
                    keep_focus(&root);
                }
            });
            move || drop(timer)
        });
    }
    {
        let zoom = zoom.clone();
        use_effect_with(props.index, move |_| zoom.set(0));
    }

    if !open {
        return Html::default();
    }
    let index = props.index.unwrap_or_default();
    let Some(item) = props.items.get(index).cloned() else {
        return Html::default();
    };
    let count = props.items.len();
    let zoomed = *zoom > 0;

    let step = {
        let on_index = props.on_index.clone();
        move |by: isize| {
            if let Some(next) = index.checked_add_signed(by).filter(|&next| next < count) {
                on_index.emit(next);
            }
        }
    };
    let set_zoom = {
        let (zoom, fitted, image) = (zoom.clone(), fitted.clone(), image.clone());
        Callback::from(move |to: usize| {
            if *zoom == 0
                && let Some(img) = image.cast::<Element>()
            {
                fitted.set(f64::from(img.client_width()));
            }
            zoom.set(to.min(LIGHTBOX_ZOOMS.len().saturating_sub(1)));
        })
    };

    let onkeydown = {
        let (step, set_zoom, at) = (step.clone(), set_zoom.clone(), *zoom);
        let root = root.clone();
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Tab"
                && let Some(root) = root.cast::<Element>()
            {
                wrap_tab(&root, &e);
                return;
            }
            if e.ctrl_key() || e.meta_key() || e.alt_key() {
                return;
            }
            let Some(action) = lightbox_key(&e.key(), at > 0) else {
                return;
            };
            e.prevent_default();
            match action {
                LightboxKey::Previous => step(-1),
                LightboxKey::Next => step(1),
                LightboxKey::ZoomIn => set_zoom.emit(at.saturating_add(1)),
                LightboxKey::ZoomOut => set_zoom.emit(at.saturating_sub(1)),
                LightboxKey::Fit => set_zoom.emit(0),
            }
        })
    };
    let onpointerdown = {
        let press = press.clone();
        Callback::from(move |e: PointerEvent| {
            press.set(Some((f64::from(e.client_x()), f64::from(e.client_y()))));
        })
    };
    let onpointerup = {
        let (press, step) = (press.clone(), step.clone());
        Callback::from(move |e: PointerEvent| {
            if let Some((x, y)) = press.take()
                && !zoomed
                && let Some(by) =
                    swipe_step(f64::from(e.client_x()) - x, f64::from(e.client_y()) - y)
            {
                step(by);
            }
        })
    };
    let onpointerdown_root = {
        let origin = origin.clone();
        Callback::from(move |e: PointerEvent| {
            origin.set((f64::from(e.client_x()), f64::from(e.client_y())));
        })
    };
    let onclick_root = {
        let (origin, on_dismiss) = (origin.clone(), props.on_dismiss.clone());
        Callback::from(move |e: MouseEvent| {
            let on_content = e
                .target_dyn_into::<Element>()
                .and_then(|t| t.closest("img, button, a").ok().flatten())
                .is_some();
            let (x, y) = origin.get();
            let travel = (f64::from(e.client_x()) - x).hypot(f64::from(e.client_y()) - y);
            if backdrop_close(on_content, e.detail(), travel) {
                on_dismiss.emit(());
            }
        })
    };
    let ondblclick = {
        let set_zoom = set_zoom.clone();
        Callback::from(move |_: MouseEvent| set_zoom.emit(if zoomed { 0 } else { 2 }))
    };
    let close = {
        let on_dismiss = props.on_dismiss.clone();
        Callback::from(move |_: MouseEvent| on_dismiss.emit(()))
    };
    let previous = {
        let step = step.clone();
        Callback::from(move |_: MouseEvent| step(-1))
    };
    let next = Callback::from(move |_: MouseEvent| step(1));
    let zoom_in = {
        let (set_zoom, at) = (set_zoom.clone(), *zoom);
        Callback::from(move |_: MouseEvent| set_zoom.emit(at.saturating_add(1)))
    };
    let zoom_out = {
        let at = *zoom;
        Callback::from(move |_: MouseEvent| set_zoom.emit(at.saturating_sub(1)))
    };

    let mut args = Args::new();
    args.set("position", index.saturating_add(1))
        .set("count", count);
    let position = phrases.say_with(id!("sockel-lightbox-place"), &args);
    let width = zoomed.then(|| {
        format!(
            "inline-size: {}px",
            (fitted.get() * LIGHTBOX_ZOOMS.get(*zoom).copied().unwrap_or(1.0)).round()
        )
    });
    let tool = |glyph: Glyph,
                id: Id,
                onclick: Callback<MouseEvent>,
                disabled: bool,
                extra: Option<&'static str>| {
        html! {
            <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}
                icon={html! { <Icon {glyph} /> }} label={phrases.say(id).to_string()}
                class={classes!(extra)} {onclick} {disabled} />
        }
    };

    overlays.portal(with_testid(html! {
        <div ref={root} class={classes!(lightbox(zoomed), props.class.clone())}
            role="dialog" aria-modal="true" tabindex="-1"
            aria-label={label(&phrases, &props.label, id!("sockel-lightbox-label"))} {onkeydown}
            onpointerdown={onpointerdown_root} onclick={onclick_root}>
            <div class={class::LIGHTBOX_HEAD}>
                <span class={class::LIGHTBOX_POSITION} aria-live="polite">{ position }</span>
                <span class={class::LIGHTBOX_TOOLS}>
                    { tool(Glyph::Minus, id!("sockel-lightbox-zoom-out"), zoom_out, !zoomed, None) }
                    { tool(Glyph::Plus, id!("sockel-lightbox-zoom-in"), zoom_in, zoom.saturating_add(1) >= LIGHTBOX_ZOOMS.len(), None) }
                    if let Some(href) = item.href.clone() {
                        <a {href} target="_blank" rel="noopener noreferrer"
                            class={ButtonFace::default().variant(ButtonVariant::Quiet).size(ButtonSize::Small).icon(true).classes()}
                            aria-label={phrases.say(id!("sockel-lightbox-open")).to_string()}>
                            <Icon glyph={Glyph::Eye} />
                        </a>
                    }
                    { tool(Glyph::Close, id!("sockel-lightbox-close"), close, false, None) }
                </span>
            </div>
            <div class={class::LIGHTBOX_STAGE} {onpointerdown} {onpointerup} {ondblclick}>
                <img ref={image} key={item.src.to_string()} class={class::LIGHTBOX_IMAGE}
                    src={item.src.clone()} alt={item.alt.clone()} style={width} draggable="false" />
            </div>
            <div class={class::LIGHTBOX_FOOT}>
                { tool(Glyph::ChevronRight, id!("sockel-lightbox-previous"), previous, index == 0, Some(class::LIGHTBOX_BACK)) }
                <span class={class::LIGHTBOX_CAPTION}>{ for item.caption.clone() }</span>
                { tool(Glyph::ChevronRight, id!("sockel-lightbox-next"), next, index.saturating_add(1) >= count, None) }
            </div>
        </div>
    }, props.testid.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoomed_is_a_modifier() {
        let names = |c: Classes| c.into_iter().map(|c| c.to_string()).collect::<Vec<_>>();
        assert_eq!(names(lightbox(false)), [class::LIGHTBOX]);
        assert_eq!(names(lightbox(true)), [class::LIGHTBOX, class::ZOOMED]);
    }
}
