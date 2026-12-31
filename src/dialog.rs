//! Dialog (`style/_dialog.scss`).

use crate::testid::with_testid;
use std::cell::RefCell;
use std::rc::Rc;

use crate::l10n::id;
use crate::l10n::use_translator;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::l10n::label;
use crate::layer::Layer;
use crate::overlay::Shown;
use crate::popover::{Listener, focus_lost};
use crate::timer::Timer;
use crate::{
    ActionGroup, Button, ButtonSize, ButtonVariant, Dismiss, Glyph, Icon, SectionHead, class,
    use_overlays,
};

/// A dialog's size: its width, and whether its height is fixed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DialogSize {
    /// `--dialog-width`, as tall as its content from `--dialog-min-height`.
    #[default]
    Default,
    /// `--dialog-width-wide`.
    Wide,
    /// `--dialog-width`, and `--dialog-height-tall` whatever it holds.
    Tall,
    /// `--dialog-width-wide`, and `--dialog-height-tall` whatever it holds.
    WideTall,
}

/// What may close a dialog besides its own actions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DialogDismiss {
    /// Escape, its close button and a press on the scrim.
    #[default]
    Any,
    /// Escape and its close button, not a press on the scrim (a form a
    /// stray press should not throw away).
    NoOutside,
    /// Only its actions: no close button, and Escape does nothing.
    Actions,
}

impl DialogDismiss {
    /// Whether this mode lets `why` close the dialog.
    pub fn allows(self, why: Dismiss) -> bool {
        match self {
            DialogDismiss::Any => true,
            DialogDismiss::NoOutside => why != Dismiss::Outside,
            DialogDismiss::Actions => false,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct DialogProps {
    pub open: bool,
    /// Asked to close it (the owner sets `open` to false).
    pub on_dismiss: Callback<Dismiss>,
    /// Its heading and accessible name.
    pub title: AttrValue,
    /// Before the title, in the accent.
    #[prop_or_default]
    pub icon: Option<Html>,
    #[prop_or_default]
    pub size: DialogSize,
    #[prop_or_default]
    pub dismiss: DialogDismiss,
    /// A body without padding that does not scroll, for content that lays
    /// itself out and scrolls its own parts.
    #[prop_or_default]
    pub flush: bool,
    /// A sheet from the bottom below the phone breakpoint; on by default.
    #[prop_or(true)]
    pub sheet: bool,
    /// The close button's accessible name, else the catalog's.
    #[prop_or_default]
    pub close_label: Option<AttrValue>,
    /// The close button's size; small by default.
    #[prop_or(ButtonSize::Small)]
    pub close_size: ButtonSize,
    /// The close button's variant; `Quiet` by default.
    #[prop_or(ButtonVariant::Quiet)]
    pub close_variant: ButtonVariant,
    /// The close button's `data-testid`.
    #[prop_or_default]
    pub close_testid: Option<AttrValue>,
    /// Tools in the head, before the close button.
    #[prop_or_default]
    pub head_actions: Html,
    /// The foot's actions at its end, the primary last.
    #[prop_or_default]
    pub actions: Html,
    /// The foot's actions at its start, apart from the rest (a Delete).
    #[prop_or_default]
    pub actions_start: Html,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// Keys pressed inside the dialog, before its own handling. A handler that
    /// calls `prevent_default()` on an Escape keeps the dialog open.
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    #[prop_or_default]
    pub children: Html,
}

impl Default for DialogProps {
    fn default() -> Self {
        Self {
            open: Default::default(),
            on_dismiss: Default::default(),
            title: Default::default(),
            icon: Default::default(),
            size: Default::default(),
            dismiss: Default::default(),
            flush: Default::default(),
            sheet: ::yew::html::IntoPropValue::into_prop_value(true),
            close_label: Default::default(),
            close_size: ::yew::html::IntoPropValue::into_prop_value(ButtonSize::Small),
            close_variant: ::yew::html::IntoPropValue::into_prop_value(ButtonVariant::Quiet),
            close_testid: Default::default(),
            head_actions: Default::default(),
            actions: Default::default(),
            actions_start: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            onkeydown: Default::default(),
            children: Default::default(),
        }
    }
}

/// A dialog's classes: `dialog`, `wide` and `tall` as its size says, and
/// `sheet` when it becomes one on a phone.
pub fn dialog(size: DialogSize, sheet: bool) -> Classes {
    let wide = matches!(size, DialogSize::Wide | DialogSize::WideTall);
    let tall = matches!(size, DialogSize::Tall | DialogSize::WideTall);
    classes!(
        class::DIALOG,
        wide.then_some(class::WIDE),
        tall.then_some(class::TALL),
        sheet.then_some(class::SHEET)
    )
}

/// What Tab reaches: not disabled, and not a roving option held at `-1`.
const FOCUSABLE: &str = "button:not(:disabled):not([tabindex='-1']), \
         input:not(:disabled):not([type=hidden]):not([tabindex='-1']), \
         select:not(:disabled):not([tabindex='-1']), textarea:not(:disabled):not([tabindex='-1']), \
         a[href]:not([tabindex='-1']), summary:not([tabindex='-1']), [tabindex]:not([tabindex='-1'])";

/// The enabled controls in `root` that Tab reaches, in order.
pub(crate) fn focusable(root: &Element) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(FOCUSABLE) else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<HtmlElement>().ok())
        .filter(|e| e.offset_parent().is_some())
        .collect()
}

/// Where Tab goes to stay in a dialog, if the browser's own move would leave it.
#[derive(Debug, PartialEq, Eq)]
enum Wrap {
    First,
    Last,
}

/// The panel itself holding the focus (a dialog with no control at open) counts
/// as before the first control, as does anything outside it.
fn wrap_target(
    shift: bool,
    at_first: bool,
    at_last: bool,
    inside: bool,
    at_root: bool,
) -> Option<Wrap> {
    let before_first = !inside || at_root;
    if shift && (at_first || before_first) {
        Some(Wrap::Last)
    } else if !shift && (at_last || before_first) {
        Some(Wrap::First)
    } else {
        None
    }
}

/// Keeps Tab inside `root`: from its last control to its first, and Shift+Tab
/// the other way; from outside it or from `root` itself, into it. A control
/// that took the key (one that indents or completes on it) keeps it.
pub(crate) fn wrap_tab(root: &Element, e: &web_sys::KeyboardEvent) {
    if e.default_prevented() {
        return;
    }
    let all = focusable(root);
    let (Some(first), Some(last)) = (all.first(), all.last()) else {
        e.prevent_default();
        return;
    };
    let active = root.owner_document().and_then(|d| d.active_element());
    let at = |el: &Element| active.as_ref().is_some_and(|a| el.is_same_node(Some(a)));
    let inside = active.as_ref().is_some_and(|a| root.contains(Some(a)));
    match wrap_target(e.shift_key(), at(first), at(last), inside, at(root)) {
        Some(Wrap::Last) => {
            e.prevent_default();
            focus(last);
        }
        Some(Wrap::First) => {
            e.prevent_default();
            focus(first);
        }
        None => {}
    }
}

fn focus(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    _ = element.focus_with_options(&options);
}

fn has(element: &Element, class: &str) -> bool {
    element.class_list().contains(class)
}

/// Everything outside `layer` it puts out of reach that was not already:
/// the page around the path from `<body>` to it, the overlays open before
/// it in its own host, and those open in any other host. Toasts stay live.
fn outside(layer: &Element) -> Vec<Element> {
    let mut out = Vec::new();
    let mut on_path = layer.clone();
    while let Some(parent) = on_path.parent_element() {
        let own_host = has(&parent, class::OVERLAY_HOST);
        let children = parent.children();
        for element in (0..children.length()).filter_map(|i| children.item(i)) {
            if element.is_same_node(Some(&on_path)) {
                if own_host {
                    break;
                }
            } else if has(&element, class::OVERLAY_HOST) {
                let overlays = element.children();
                out.extend((0..overlays.length()).filter_map(|i| overlays.item(i)));
            } else {
                out.push(element);
            }
        }
        if parent.tag_name() == "BODY" {
            break;
        }
        on_path = parent;
    }
    out.retain(|e| !e.has_attribute("inert") || Inert::holds(e));
    #[cfg(feature = "toasts")]
    out.retain(|e| !has(e, class::TOAST_HOST));
    out
}

thread_local! {
    /// What modal layers made inert, and how many hold each: one may open
    /// before another it takes over from has closed.
    static INERT: RefCell<Vec<(Element, usize)>> = const { RefCell::new(Vec::new()) };
    /// The open dialogs' layers and what had the focus before each.
    static ORIGINS: RefCell<Vec<(Element, HtmlElement)>> = const { RefCell::new(Vec::new()) };
}

/// Everything outside a modal layer, out of reach until this is dropped.
pub(crate) struct Inert(Vec<Element>);

impl Inert {
    pub(crate) fn around(layer: &Element) -> Self {
        let elements = outside(layer);
        INERT.with_borrow_mut(|held| {
            for element in &elements {
                match held.iter_mut().find(|(e, _)| e == element) {
                    Some((_, count)) => *count = count.saturating_add(1),
                    None => {
                        _ = element.set_attribute("inert", "");
                        held.push((element.clone(), 1));
                    }
                }
            }
        });
        Self(elements)
    }

    fn holds(element: &Element) -> bool {
        INERT.with_borrow(|held| held.iter().any(|(e, _)| e == element))
    }
}

impl Drop for Inert {
    fn drop(&mut self) {
        INERT.with_borrow_mut(|held| {
            for element in &self.0 {
                if let Some((_, count)) = held.iter_mut().find(|(e, _)| e == element) {
                    *count = count.saturating_sub(1);
                }
            }
            held.retain(|(element, count)| {
                if *count == 0 {
                    _ = element.remove_attribute("inert");
                }
                *count > 0
            });
        });
    }
}

/// What had the focus before the dialog this one takes over from, whose
/// layer is gone and with it the focus.
fn handed_on() -> Option<HtmlElement> {
    ORIGINS.with_borrow(|open| {
        open.iter()
            .rev()
            .find(|(layer, _)| !layer.is_connected())
            .map(|(_, before)| before.clone())
    })
}

/// Whether `e` comes from an element outside the dialog's layer (an app's
/// own popup rendered elsewhere, which closes alone); not when nothing has
/// the focus.
fn from_elsewhere(layer: &NodeRef, e: &web_sys::KeyboardEvent) -> bool {
    let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
        return false;
    };
    let nowhere = matches!(target.tag_name().as_str(), "BODY" | "HTML");
    !nowhere && layer.get().is_some_and(|l| !l.contains(Some(&target)))
}

/// A modal box over a scrim in the overlay layer, while `open`: its head
/// (icon, title, close), a body that scrolls, and a foot of actions pinned
/// below it. The page behind is out of reach and does not scroll or move;
/// Tab stays inside; Escape and a press on the scrim close the innermost
/// overlay only, as `dismiss` allows; focus returns where it was. An Escape
/// whose default its content prevented (a field that handled the key) does
/// not close it.
#[function_component]
pub fn Dialog(props: &DialogProps) -> Html {
    let phrases = use_translator();
    let layer_ref = use_node_ref();
    let panel_ref = use_node_ref();
    let overlays = use_overlays();
    let latest = use_mut_ref(Callback::noop);
    *latest.borrow_mut() = props.on_dismiss.clone();
    let mode = use_mut_ref(DialogDismiss::default);
    *mode.borrow_mut() = props.dismiss;
    // Its place on the stack while open, and whether a press began on the scrim.
    let layer = use_mut_ref(|| None::<Rc<Layer>>);
    let pressed = use_mut_ref(|| false);

    {
        let (layer_ref, panel_ref, layer) = (layer_ref.clone(), panel_ref.clone(), layer.clone());
        let (latest, mode, overlays) = (latest.clone(), mode.clone(), overlays.clone());
        use_effect_with(props.open, move |&open| {
            let mut held = None;
            let mut kept = None;
            let mut before = None;
            let mut origin = None;
            let mut lock = None;
            let mut shown = None;

            if open {
                let top = Rc::new(overlays.layer());
                *layer.borrow_mut() = Some(top.clone());
                lock = Some(overlays.lock_scroll());
                let document = web_sys::window().and_then(|w| w.document());
                before = document
                    .as_ref()
                    .and_then(|d| d.active_element())
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok());
                if focus_lost()
                    && let Some(handed) = handed_on()
                {
                    before = Some(handed);
                }

                if let Some(root) = layer_ref.cast::<Element>() {
                    if let Some(before) = &before {
                        ORIGINS.with_borrow_mut(|open| open.push((root.clone(), before.clone())));
                    }
                    origin = Some(root.clone());
                    shown = Shown::of(root.clone());
                    kept = Some(Inert::around(&root));
                }
                if let Some(panel) = panel_ref.cast::<HtmlElement>() {
                    let first = panel
                        .query_selector("[autofocus], [data-autofocus]")
                        .ok()
                        .flatten()
                        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
                        .or_else(|| {
                            panel
                                .query_selector(&format!(".{}", class::DIALOG_BODY))
                                .ok()
                                .flatten()
                                .and_then(|body| focusable(&body).into_iter().next())
                        });
                    focus(first.as_ref().unwrap_or(&panel));
                }

                if let Some(document) = document {
                    let root = layer_ref.clone();
                    let keyed = move |e: web_sys::Event| {
                        if !top.is_top() {
                            return;
                        }
                        let e = e.unchecked_ref::<web_sys::KeyboardEvent>();
                        // An input method's own keys.
                        if e.is_composing() {
                            return;
                        }
                        match e.key().as_str() {
                            "Escape" => {
                                if !e.default_prevented()
                                    && !from_elsewhere(&root, e)
                                    && mode.borrow().allows(Dismiss::Escape)
                                {
                                    latest.borrow().emit(Dismiss::Escape);
                                }
                            }
                            "Tab" => {
                                if let Some(panel) = panel_ref.cast::<Element>() {
                                    wrap_tab(&panel, e);
                                }
                            }
                            _ => {}
                        }
                    };
                    held = Some(Listener::active(document.into(), "keydown", false, keyed));
                }
            }

            move || {
                drop(held);
                *layer.borrow_mut() = None;
                drop(kept);
                if let Some(origin) = origin {
                    ORIGINS.with_borrow_mut(|open| open.retain(|(layer, _)| *layer != origin));
                }
                drop(lock);
                let within = layer_ref.cast::<Element>().is_some_and(|root| {
                    root.owner_document()
                        .and_then(|d| d.active_element())
                        .is_some_and(|a| root.contains(Some(&a)))
                });
                if let Some(before) = before.filter(|b| b.is_connected())
                    && (within || focus_lost())
                {
                    focus(&before);
                }
                if let Some(shown) = shown {
                    shown.leave();
                }
            }
        });
    }

    // While it is the topmost overlay, focus that fell to the page (what had
    // it was removed or disabled) comes back to the last control in it that
    // had it, else to the box.
    let last = use_mut_ref(|| None::<HtmlElement>);
    {
        let (panel_ref, layer, last) = (panel_ref.clone(), layer.clone(), last.clone());
        let open = props.open;
        use_effect(move || {
            let come_back = move || {
                let top = layer.borrow().as_ref().is_some_and(|l| l.is_top());
                let Some(panel) = panel_ref.cast::<HtmlElement>() else {
                    return;
                };
                if !top || !focus_lost() {
                    return;
                }
                let back = last.borrow().clone().filter(|l| {
                    l.is_connected()
                        && l.offset_parent().is_some()
                        && !l.matches(":disabled").unwrap_or(true)
                });
                focus(back.as_ref().unwrap_or(&panel));
            };
            let timer = open.then(|| Timer::start(0, come_back));
            move || drop(timer)
        });
    }

    if !props.open {
        return Html::default();
    }

    let onfocusin = {
        let panel_ref = panel_ref.clone();
        Callback::from(move |e: FocusEvent| {
            let Some(panel) = panel_ref.cast::<Element>() else {
                return;
            };
            let target = e.target_dyn_into::<HtmlElement>();
            if let Some(target) =
                target.filter(|t| !t.is_same_node(Some(&panel)) && panel.contains(Some(t)))
            {
                *last.borrow_mut() = Some(target);
            }
        })
    };

    let on_scrim = |layer_ref: &NodeRef, target: Option<web_sys::EventTarget>| {
        let target = target.and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        layer_ref
            .get()
            .is_some_and(|l| l.is_same_node(target.as_ref()))
    };
    let onpointerdown = {
        let (layer_ref, layer, pressed) = (layer_ref.clone(), layer.clone(), pressed.clone());
        Callback::from(move |e: PointerEvent| {
            let top = layer.borrow().as_ref().is_some_and(|l| l.is_top());
            *pressed.borrow_mut() = top && on_scrim(&layer_ref, e.target());
        })
    };
    let onclick = {
        let (layer_ref, latest) = (layer_ref.clone(), latest.clone());
        let allowed = props.dismiss.allows(Dismiss::Outside);
        Callback::from(move |e: MouseEvent| {
            // Pressed and let go on the scrim, so a drag out of a field does not close it.
            if pressed.replace(false) && allowed && on_scrim(&layer_ref, e.target()) {
                latest.borrow().emit(Dismiss::Outside);
            }
        })
    };

    let close = props.dismiss.allows(Dismiss::Close).then(|| {
        let onclick = props.on_dismiss.reform(|_: MouseEvent| Dismiss::Close);
        html! {
            <Button variant={props.close_variant} size={props.close_size}
                icon={html! { <Icon glyph={Glyph::Close} /> }}
                label={label(&phrases, &props.close_label, id!("sockel-dialog-close"))} testid={props.close_testid.clone()} {onclick} />
        }
    });
    let foot =
        (props.actions != Html::default() || props.actions_start != Html::default()).then(|| {
            html! {
                <div class={class::DIALOG_FOOT}>
                    if props.actions_start != Html::default() {
                        <ActionGroup>{ props.actions_start.clone() }</ActionGroup>
                    }
                    <ActionGroup end=true>{ props.actions.clone() }</ActionGroup>
                </div>
            }
        });

    overlays.portal(html! {
        <div ref={layer_ref}
            class={classes!(class::DIALOG_LAYER, props.sheet.then_some(class::SHEET))}
            {onpointerdown} {onclick}>
            { with_testid(html! { <div ref={panel_ref}
                class={classes!(dialog(props.size, props.sheet), props.class.clone())}
                role="dialog" aria-modal="true" aria-label={props.title.clone()} tabindex="-1" {onfocusin} onkeydown={props.onkeydown.clone()}>
                <SectionHead class={class::DIALOG_HEAD} title={html! { props.title.clone() }}
                    icon={props.icon.clone()}>
                    { props.head_actions.clone() }
                    { for close }
                </SectionHead>
                <div class={classes!(class::DIALOG_BODY, props.flush.then_some(class::FLUSH))}>
                    { props.children.clone() }
                </div>
                // One child either way, or the body would be rebuilt.
                { foot.unwrap_or_default() }
            </div> }, props.testid.clone()) }
        </div>
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn every_focusable_clause_skips_a_roving_tabindex() {
        assert!(
            FOCUSABLE.split(", ").all(|c| c.contains("[tabindex='-1']")),
            "{FOCUSABLE}"
        );
    }

    #[test]
    fn focusable_reaches_a_summary() {
        assert!(FOCUSABLE.contains("summary:not([tabindex='-1'])"));
    }

    #[test]
    fn the_panel_itself_is_before_the_first_control() {
        // (shift, at_first, at_last, inside, at_root)
        assert_eq!(
            wrap_target(true, false, false, true, true),
            Some(Wrap::Last)
        );
        assert_eq!(
            wrap_target(false, false, false, true, true),
            Some(Wrap::First)
        );
        assert_eq!(
            wrap_target(true, false, false, false, false),
            Some(Wrap::Last)
        );
        assert_eq!(
            wrap_target(false, false, true, true, false),
            Some(Wrap::First)
        );
        assert_eq!(
            wrap_target(true, true, false, true, false),
            Some(Wrap::Last)
        );
        assert_eq!(wrap_target(true, false, false, true, false), None);
        assert_eq!(wrap_target(false, false, false, true, false), None);
    }

    #[test]
    fn size_and_sheet_are_modifiers() {
        assert_eq!(names(dialog(DialogSize::Default, false)), [class::DIALOG]);
        assert_eq!(
            names(dialog(DialogSize::Wide, false)),
            [class::DIALOG, class::WIDE]
        );
        assert_eq!(
            names(dialog(DialogSize::Tall, true)),
            [class::DIALOG, class::TALL, class::SHEET]
        );
        assert_eq!(
            names(dialog(DialogSize::WideTall, false)),
            [class::DIALOG, class::WIDE, class::TALL]
        );
    }

    #[test]
    fn dismiss_modes_allow_what_they_say() {
        use Dismiss::*;
        let all = [Outside, Escape, Close];
        assert!(all.iter().all(|&w| DialogDismiss::Any.allows(w)));
        assert_eq!(
            all.map(|w| DialogDismiss::NoOutside.allows(w)),
            [false, true, true]
        );
        assert!(!all.iter().any(|&w| DialogDismiss::Actions.allows(w)));
    }

    fn render(open: bool, dismiss: DialogDismiss, actions: Html) -> String {
        render_flush(open, dismiss, actions, false)
    }

    fn render_flush(open: bool, dismiss: DialogDismiss, actions: Html, flush: bool) -> String {
        let props = DialogProps {
            open,
            on_dismiss: Callback::noop(),
            title: "Rename".into(),
            icon: None,
            size: DialogSize::Default,
            dismiss,
            flush,
            sheet: true,
            close_label: None,
            close_size: if flush {
                ButtonSize::Regular
            } else {
                ButtonSize::Small
            },
            close_variant: ButtonVariant::Quiet,
            close_testid: Some("close".into()),
            head_actions: html! { <button>{ "Import" }</button> },
            actions,
            actions_start: Html::default(),
            class: Classes::new(),
            testid: None,
            onkeydown: Callback::noop(),
            children: html! { "Body" },
        };
        futures::executor::block_on(
            yew::LocalServerRenderer::<Dialog>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn it_renders_only_while_open_as_a_modal() {
        assert_eq!(render(false, DialogDismiss::Any, Html::default()), "");
        let html = render(true, DialogDismiss::Any, html! { "Save" });
        assert!(html.contains("role=\"dialog\""), "{html}");
        assert!(html.contains("aria-modal=\"true\""), "{html}");
        assert!(html.contains("aria-label=\"Rename\""), "{html}");
        assert!(html.contains("aria-label=\"Close\""), "{html}");
        assert!(html.contains(class::DIALOG_FOOT), "{html}");
        assert!(html.contains(class::DIALOG_LAYER), "{html}");
        assert!(
            html.contains(&format!("{}=\"close\"", crate::testid::ATTR)),
            "{html}"
        );
        let head = html.find("Import").expect("head action");
        assert!(head < html.find("aria-label=\"Close\"").unwrap(), "{html}");
    }

    #[test]
    fn a_flush_body_and_the_close_size_are_modifiers() {
        let body = format!("class=\"{} {}\"", class::DIALOG_BODY, class::FLUSH);
        let html = render_flush(true, DialogDismiss::Any, Html::default(), true);
        assert!(html.contains(&body), "{html}");
        assert!(!html.contains(class::SMALL), "{html}");
        let html = render(true, DialogDismiss::Any, Html::default());
        assert!(!html.contains(&body), "{html}");
        assert!(html.contains(class::SMALL), "{html}");
    }

    #[test]
    fn the_close_variant_is_quiet_unless_set() {
        let html = render(true, DialogDismiss::Any, Html::default());
        assert!(html.contains(class::QUIET), "{html}");
    }

    #[test]
    fn only_actions_close_it_without_a_close_button_or_foot_when_none() {
        let html = render(true, DialogDismiss::Actions, Html::default());
        assert!(!html.contains("aria-label=\"Close\""), "{html}");
        assert!(!html.contains(class::DIALOG_FOOT), "{html}");
    }
}
