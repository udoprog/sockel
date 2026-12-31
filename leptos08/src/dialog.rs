//! Dialog (`style/_dialog.scss`).

use std::cell::RefCell;
use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, MutationObserver, MutationObserverInit};

use crate::l10n::{id, use_phrases};
use crate::local::{Local, after_render};
use crate::modal::Modal;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::timer::Timer;
use crate::{
    ActionGroup, Button, ButtonSize, ButtonVariant, Dismiss, ElementRef, Glyph, Icon, SectionHead,
    SectionHeadProps, class, use_overlays,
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

/// A dialog's classes: `dialog`, `wide` and `tall` as its size says, and
/// `sheet` when it becomes one on a phone.
pub fn dialog(size: DialogSize, sheet: bool) -> String {
    let wide = matches!(size, DialogSize::Wide | DialogSize::WideTall);
    let tall = matches!(size, DialogSize::Tall | DialogSize::WideTall);
    classes!(
        class::DIALOG,
        wide.then_some(class::WIDE),
        tall.then_some(class::TALL),
        sheet.then_some(class::SHEET)
    )
}

type Slot = Rc<RefCell<Option<Modal>>>;

/// Brings the focus back into a dialog when a change in it dropped it, or an
/// overlay above it closed with nowhere to return it to.
struct Changes {
    observer: MutationObserver,
    _changed: Closure<dyn Fn()>,
}

impl Changes {
    fn new(root: &Element, panel: &HtmlElement, slot: Slot) -> Option<Self> {
        let timer = Rc::new(RefCell::new(None::<Timer>));
        let changed = Closure::<dyn Fn()>::new(move || {
            let slot = slot.clone();
            *timer.borrow_mut() = Timer::start(0, move || {
                if let Some(modal) = &*slot.borrow() {
                    modal.come_back();
                }
            });
        });
        let observer = MutationObserver::new(changed.as_ref().unchecked_ref()).ok()?;
        let what = MutationObserverInit::new();
        what.set_child_list(true);
        what.set_subtree(true);
        what.set_attributes(true);
        observer.observe_with_options(panel, &what).ok()?;
        // Where the overlays above it come and go.
        if let Some(host) = root.parent_element() {
            let what = MutationObserverInit::new();
            what.set_child_list(true);
            observer.observe_with_options(&host, &what).ok()?;
        }
        Some(Self {
            observer,
            _changed: changed,
        })
    }
}

impl Drop for Changes {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// A modal box over a scrim in the overlay layer, while `open`: its head
/// (icon, title, close), a body that scrolls, and a foot of actions pinned
/// below it. The page behind is out of reach and does not scroll or move;
/// Tab stays inside; Escape and a press on the scrim close the innermost
/// overlay only, as `dismiss` allows; focus returns where it was. An Escape
/// whose default its content prevented (a field that handled the key) does
/// not close it.
#[component]
pub fn Dialog(
    #[prop(into)] open: Signal<bool>,
    /// Asked to close it (the owner sets `open` to false).
    #[prop(into)]
    on_dismiss: Callback<Dismiss>,
    /// Its heading and accessible name.
    #[prop(into)]
    title: Signal<String>,
    /// Before the title, in the accent.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    #[prop(into, optional)] size: Signal<DialogSize>,
    #[prop(into, optional)] dismiss: Signal<DialogDismiss>,
    /// A body without padding that does not scroll, for content that lays
    /// itself out and scrolls its own parts.
    #[prop(into, optional)]
    flush: Signal<bool>,
    /// A sheet from the bottom below the phone breakpoint; on by default.
    #[prop(into, default = true.into())]
    sheet: Signal<bool>,
    /// The close button's accessible name, else the catalog's.
    #[prop(into, optional)]
    close_label: MaybeProp<String>,
    /// The close button's size; small by default.
    #[prop(into, default = ButtonSize::Small.into())]
    close_size: Signal<ButtonSize>,
    /// The close button's variant; `Quiet` by default.
    #[prop(into, default = ButtonVariant::Quiet.into())]
    close_variant: Signal<ButtonVariant>,
    /// The close button's `data-testid`.
    #[prop(into, optional)]
    close_testid: MaybeProp<String>,
    /// Tools in the head, before the close button.
    #[prop(into, optional)]
    head_actions: Option<ViewFn>,
    /// The foot's actions at its end, the primary last.
    #[prop(into, optional)]
    actions: Option<ViewFn>,
    /// The foot's actions at its start, apart from the rest (a Delete).
    #[prop(into, optional)]
    actions_start: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// Keys pressed inside the dialog, before its own handling. A handler that
    /// calls `prevent_default()` on an Escape keeps the dialog open.
    #[prop(into, optional)]
    on_keydown: Option<Callback<KeyboardEvent>>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let close_label = use_phrases().label(close_label, id!("sockel-dialog-close"));
    let overlays = use_overlays();
    let open = Memo::new(move |_| get(open));
    let (layer, panel) = (ElementRef::new(), ElementRef::new());
    let slot = Local::new(Slot::default);
    let changes = Local::<Changes>::empty();
    let allows = move |why| dismiss.try_get_untracked().unwrap_or_default().allows(why);

    let close = move || {
        changes.take();
        let modal = slot.get().and_then(|slot| slot.borrow_mut().take());
        if let Some(shown) = modal.and_then(|mut modal| modal.close()) {
            after_render(move || shown.leave());
        }
    };
    let held = SendWrapper::new(overlays.clone());
    Effect::new(move |_| {
        if !open.get() {
            close();
            return;
        }
        let root = layer.get().filter(|root| root.is_connected());
        let (Some(root), Some(box_), Some(slot)) = (root, panel.cast::<HtmlElement>(), slot.get())
        else {
            return;
        };
        if slot.borrow().is_some() {
            return;
        }
        changes.put(Changes::new(&root, &box_, slot.clone()));
        let modal = Modal::open(held.layer(), held.lock_scroll(), root, box_, move || {
            if allows(Dismiss::Escape) {
                on_dismiss.try_run(Dismiss::Escape);
            }
        });
        *slot.borrow_mut() = Some(modal);
    });
    on_cleanup(close);

    let with_modal = move |f: &dyn Fn(&Modal) -> bool| {
        slot.get()
            .is_some_and(|slot| slot.borrow().as_ref().is_some_and(f))
    };
    let view = move || {
        let (head_actions, icon, children) = (head_actions.clone(), icon.clone(), children.clone());
        let (actions, actions_start) = (actions.clone(), actions_start.clone());
        let closes = Memo::new(move |_| get(dismiss).allows(Dismiss::Close));
        let foot = (actions.is_some() || actions_start.is_some()).then(|| {
            view! {
                <div class=class::DIALOG_FOOT>
                    {actions_start.map(|start| view! { <ActionGroup>{live(start)}</ActionGroup> })}
                    <ActionGroup end=true>{actions.map(live)}</ActionGroup>
                </div>
            }
        });
        let close = move || {
            closes.get().then(|| {
                view! {
                    <Button variant=close_variant size=close_size
                        icon=|| view! { <Icon glyph=Glyph::Close /> }
                        label=close_label testid=close_testid
                        on_click=move |_| {
                            on_dismiss.try_run(Dismiss::Close);
                        } />
                }
            })
        };
        let mut head = SectionHeadProps::builder()
            .class(class::DIALOG_HEAD)
            .title(move || get(title))
            .children(Box::new(move || {
                view! {
                    {head_actions.map(live)}
                    {close}
                }
                .into_any()
            }))
            .build();
        head.icon = icon;
        let head = SectionHead(head);
        view! {
            <div node_ref=layer
                class=move || classes!(class::DIALOG_LAYER, get(sheet).then_some(class::SHEET))
                on:pointerdown=move |e| {
                    with_modal(&|modal| {
                        modal.press(&e);
                        true
                    });
                }
                on:click=move |e| {
                    if with_modal(&|modal| modal.clicked_scrim(&e)) && allows(Dismiss::Outside) {
                        on_dismiss.try_run(Dismiss::Outside);
                    }
                }>
                <div node_ref=panel
                    class=move || classes!(dialog(get(size), get(sheet)), own(class))
                    role="dialog" aria-modal="true" aria-label=move || get(title) tabindex="-1"
                    on:focusin=move |e| {
                        with_modal(&|modal| {
                            modal.focused(&e);
                            true
                        });
                    }
                    on:keydown=move |e| {
                        if let Some(on_keydown) = on_keydown {
                            on_keydown.try_run(e);
                        }
                    }
                    {..custom_attribute(ATTR, text(testid))}>
                    {head}
                    <div class=move || {
                        classes!(class::DIALOG_BODY, get(flush).then_some(class::FLUSH))
                    }>{children.map(|children| children())}</div>
                    {foot}
                </div>
            </div>
        }
    };
    move || open.get().then(|| overlays.portal(view.clone()))
}
