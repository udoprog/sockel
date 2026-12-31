//! Dialog (`style/_dialog.scss`).

use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::l10n::{id, label, use_translator};
use crate::modal::Modal;
use crate::testid::with_testid;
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
    let modal = use_mut_ref(|| None::<Modal>);

    {
        let (layer_ref, panel_ref, modal) = (layer_ref.clone(), panel_ref.clone(), modal.clone());
        let (latest, overlays) = (latest.clone(), overlays.clone());
        use_effect_with(props.open, move |&open| {
            let root = layer_ref.cast::<Element>();
            let panel = panel_ref.cast::<HtmlElement>();
            if let (true, Some(root), Some(panel)) = (open, root, panel) {
                let escape = move || {
                    if mode.borrow().allows(Dismiss::Escape) {
                        latest.borrow().emit(Dismiss::Escape);
                    }
                };
                let opened = Modal::open(
                    overlays.layer(),
                    overlays.lock_scroll(),
                    root,
                    panel,
                    escape,
                );
                *modal.borrow_mut() = Some(opened);
            }
            move || {
                let closed = modal.borrow_mut().take();
                if let Some(shown) = closed.and_then(|mut modal| modal.close()) {
                    shown.leave();
                }
            }
        });
    }

    {
        let modal = modal.clone();
        let open = props.open;
        use_effect(move || {
            let come_back = move || {
                if let Some(modal) = &*modal.borrow() {
                    modal.come_back();
                }
            };
            let timer = open.then(|| Timer::start(0, come_back));
            move || drop(timer)
        });
    }

    if !props.open {
        return Html::default();
    }

    let onfocusin = {
        let modal = modal.clone();
        Callback::from(move |e: FocusEvent| {
            if let Some(modal) = &*modal.borrow() {
                modal.focused(&e);
            }
        })
    };
    let onpointerdown = {
        let modal = modal.clone();
        Callback::from(move |e: PointerEvent| {
            if let Some(modal) = &*modal.borrow() {
                modal.press(&e);
            }
        })
    };
    let onclick = {
        let latest = latest.clone();
        let allowed = props.dismiss.allows(Dismiss::Outside);
        Callback::from(move |e: MouseEvent| {
            let clicked = modal.borrow().as_ref().is_some_and(|m| m.clicked_scrim(&e));
            if clicked && allowed {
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
