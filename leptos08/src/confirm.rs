//! Confirm, ConfirmPopover, ConfirmButton, ConfirmInline and the host for
//! promise-style confirms (`style/_confirm.scss`).

use std::cell::RefCell;
use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use web_sys::HtmlElement;

use crate::answer::{Reply, Showing};
use crate::l10n::{id, use_phrases};
use crate::local::{Local, after_render};
use crate::modal::focus;
use crate::placement::focus_lost;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::{
    ActionGroup, Answer, Button, ButtonProps, ButtonSize, ButtonVariant, Dialog, DialogDismiss,
    Dismiss, ElementRef, Glyph, Icon, Notice, Popover, PopoverAlign, Side, Tone, class,
};

fn accept_variant(danger: bool) -> ButtonVariant {
    if danger {
        ButtonVariant::Danger
    } else {
        ButtonVariant::Primary
    }
}

/// What may close a confirm: nothing while its action is running.
fn dismissal(busy: bool) -> DialogDismiss {
    if busy {
        DialogDismiss::Actions
    } else {
        DialogDismiss::Any
    }
}

/// The text a confirm says, what it affects and what went wrong.
#[derive(Clone)]
struct Said {
    explanation: Signal<String>,
    details: Option<ViewFn>,
    error: MaybeProp<String>,
}

impl Said {
    fn error(&self) -> impl IntoView + use<> {
        let error = self.error;
        move || own(error).map(|error| view! { <Notice tone=Tone::Danger>{error}</Notice> })
    }

    fn body(&self) -> impl IntoView + use<> {
        let explanation = self.explanation;
        view! {
            <div class=class::CONFIRM>
                <p class=class::CONFIRM_TEXT>{move || get(explanation)}</p>
                {self.details.clone().map(live)}
                {self.error()}
            </div>
        }
    }
}

/// The cancel and accept buttons, the accept last. The safe one takes the
/// focus, so Enter never destroys by habit.
#[derive(Clone)]
struct Pair {
    cancel_label: Signal<String>,
    accept: Signal<String>,
    icon: Option<ViewFn>,
    danger: Signal<bool>,
    busy: Signal<bool>,
    accept_disabled: Signal<bool>,
    on_cancel: Callback<()>,
    on_accept: Callback<()>,
    cancel_ref: ElementRef,
    accept_ref: ElementRef,
}

impl Pair {
    /// The button that takes the focus.
    fn safe(&self) -> ElementRef {
        let (danger, cancel, accept) = (self.danger, self.cancel_ref, self.accept_ref);
        ElementRef::reading(move || {
            let node = if get(danger) { cancel } else { accept };
            node.get().map(SendWrapper::new)
        })
    }

    fn buttons(&self) -> impl IntoView + use<> {
        let Self {
            cancel_label,
            accept,
            on_cancel,
            on_accept,
            danger,
            ..
        } = *self;
        let mut yes = ButtonProps::builder()
            .variant(Signal::derive(move || accept_variant(get(danger))))
            .busy(self.busy)
            .disabled(self.accept_disabled)
            .node_ref(self.accept_ref)
            .on_click(move |_| _ = on_accept.try_run(()))
            .testid("confirm-accept")
            .children(Box::new(move || (move || get(accept)).into_any()))
            .build();
        yes.icon = self.icon.clone();
        view! {
            <Button variant=ButtonVariant::Ghost disabled=self.busy node_ref=self.cancel_ref
                on_click=move |_| _ = on_cancel.try_run(()) testid="confirm-cancel">
                {move || get(cancel_label)}
            </Button>
            {Button(yes)}
        }
    }

    /// Cancel (`Glyph::Close`) and the accepting button (its icon, else
    /// `Glyph::Check`) joined, icons alone.
    fn joined(&self) -> impl IntoView + use<> {
        let Self {
            cancel_label,
            accept,
            on_cancel,
            on_accept,
            danger,
            busy,
            ..
        } = *self;
        let icon = self
            .icon
            .clone()
            .unwrap_or_else(|| (|| view! { <Icon glyph=Glyph::Check /> }).into());
        view! {
            <div class=class::CONFIRM_PAIR role="group">
                <Button icon=|| view! { <Icon glyph=Glyph::Close /> } disabled=busy
                    label=cancel_label title=cancel_label
                    node_ref=self.cancel_ref class=class::CONFIRM_NO
                    on_click=move |_| _ = on_cancel.try_run(()) testid="confirm-cancel" />
                <Button variant=Signal::derive(move || accept_variant(get(danger))) busy
                    disabled=self.accept_disabled icon label=accept title=accept
                    node_ref=self.accept_ref class=class::CONFIRM_YES
                    on_click=move |_| _ = on_accept.try_run(()) testid="confirm-accept" />
            </div>
        }
    }
}

/// A [`Dialog`] asking before an action: the explanation, then Cancel and the
/// accepting button pinned below. Cancel has the focus when accepting
/// destroys something. Escape, the close button and the scrim cancel, unless
/// it is busy; the owner sets `open` to false.
#[component]
pub fn Confirm(
    #[prop(into)] open: Signal<bool>,
    /// Its heading and accessible name, naming the action ("Delete list?").
    #[prop(into)]
    title: Signal<String>,
    /// What happens and what is lost.
    #[prop(into)]
    explanation: Signal<String>,
    /// A list of what it affects, below the explanation.
    #[prop(into, optional)]
    details: Option<ViewFn>,
    /// The accepting button's label.
    #[prop(into)]
    accept: Signal<String>,
    /// The cancelling button's label, else the catalog's.
    #[prop(into, optional)]
    cancel_label: MaybeProp<String>,
    /// The accepting button's icon.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Accepting destroys something: the danger button, and the focus on
    /// Cancel. Otherwise the accepting button is primary and has the focus.
    #[prop(into, default = true.into())]
    danger: Signal<bool>,
    /// Working on it: the accepting button is busy and nothing closes it.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// The accepting button is disabled until the app's condition holds
    /// (the name typed in `details`, say).
    #[prop(into, optional)]
    accept_disabled: Signal<bool>,
    /// What went wrong when accepting failed, below the explanation.
    #[prop(into, optional)]
    error: MaybeProp<String>,
    #[prop(into)] on_accept: Callback<()>,
    /// Cancel, Escape, the close button and a press on the scrim.
    #[prop(into)]
    on_cancel: Callback<()>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let said = Said {
        explanation,
        details,
        error,
    };
    let pair = Pair {
        cancel_label: use_phrases().label(cancel_label, id!("sockel-confirm-cancel")),
        accept,
        icon,
        danger,
        busy,
        accept_disabled,
        on_cancel,
        on_accept,
        cancel_ref: ElementRef::new(),
        accept_ref: ElementRef::new(),
    };
    let safe = pair.safe();
    let is_open = Memo::new(move |_| get(open));
    Effect::new(move |_| {
        let node = safe.cast::<HtmlElement>().filter(|e| e.is_connected());
        if is_open.get()
            && let Some(node) = node
        {
            // After the dialog has taken the focus itself.
            after_render(move || focus(&node));
        }
    });

    view! {
        <Dialog open on_dismiss=move |_| _ = on_cancel.try_run(()) title
            dismiss=Signal::derive(move || dismissal(get(busy))) class testid
            actions=move || pair.buttons()>
            {said.body()}
        </Dialog>
    }
}

/// A confirm popover's classes: `compact` for one as wide as what it says.
pub fn confirm_popover(compact: bool) -> String {
    classes!(class::CONFIRM_POPOVER, compact.then_some(class::COMPACT))
}

/// A confirm beside the element that asked, in a [`Popover`] a fixed width
/// wide: the explanation, then Cancel and the accepting button, or with
/// `compact` one line and two icons. Focus goes to Cancel when accepting
/// destroys something; Escape and a press outside cancel, and focus returns
/// to the anchor. A sheet on a phone.
#[component]
pub fn ConfirmPopover(
    /// What it opens beside, and where focus returns.
    #[prop(into, optional)]
    anchor: ElementRef,
    #[prop(into)] open: Signal<bool>,
    /// Its accessible name, and the sheet's heading on a phone.
    #[prop(into)]
    title: Signal<String>,
    #[prop(into)] explanation: Signal<String>,
    #[prop(into, optional)] details: Option<ViewFn>,
    #[prop(into)] accept: Signal<String>,
    #[prop(into, optional)] cancel_label: MaybeProp<String>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    /// As for [`Confirm`].
    #[prop(into, default = true.into())]
    danger: Signal<bool>,
    #[prop(into, optional)] busy: Signal<bool>,
    /// As for [`Confirm`].
    #[prop(into, optional)]
    accept_disabled: Signal<bool>,
    #[prop(into, optional)] error: MaybeProp<String>,
    #[prop(into, optional)] side: Signal<Side>,
    #[prop(into, optional)] align: Signal<PopoverAlign>,
    /// What it says on one line (`explanation`, then `details`, such as a
    /// name in bold) above Cancel and the accepting button joined as their
    /// icons alone, named by `cancel_label` and `accept`. As wide as what it
    /// says, up to the viewport; on a phone a sheet without a head.
    #[prop(into, optional)]
    compact: Signal<bool>,
    /// An icon before what a compact confirm says.
    #[prop(into, optional)]
    explanation_icon: Option<ViewFn>,
    #[prop(into)] on_accept: Callback<()>,
    /// Cancel, Escape and a press outside; not while busy.
    #[prop(into)]
    on_cancel: Callback<()>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let said = Said {
        explanation,
        details,
        error,
    };
    let pair = Pair {
        cancel_label: use_phrases().label(cancel_label, id!("sockel-confirm-cancel")),
        accept,
        icon,
        danger,
        busy,
        accept_disabled,
        on_cancel,
        on_accept,
        cancel_ref: ElementRef::new(),
        accept_ref: ElementRef::new(),
    };
    let focus = pair.safe();
    let on_dismiss = move |_: Dismiss| {
        if !busy.try_get_untracked().unwrap_or_default() {
            on_cancel.try_run(());
        }
    };
    let compact = Memo::new(move |_| get(compact));
    let content = move || {
        let (said, pair, icon) = (said.clone(), pair.clone(), explanation_icon.clone());
        if !compact.get() {
            return view! {
                {said.body()}
                <ActionGroup end=true>{pair.buttons()}</ActionGroup>
            }
            .into_any();
        }
        view! {
            <div class=class::CONFIRM>
                <p class=classes!(class::CONFIRM_TEXT, class::CONFIRM_LINE)>
                    {icon.map(live)}
                    <span>{move || get(explanation)}</span>
                    {said.details.clone().map(live)}
                </p>
                {said.error()}
                {pair.joined()}
            </div>
        }
        .into_any()
    };
    let class = Signal::derive(move || {
        let class = own(class);
        classes!(confirm_popover(compact.get()), class)
    });

    view! {
        <Popover anchor open on_dismiss side align title
            head=Signal::derive(move || !compact.get()) trap=true focus class testid>
            {content.clone()}
        </Popover>
    }
}

/// A [`Button`] that asks in a [`ConfirmPopover`] beside it before it acts:
/// the button keeps its box whether the popover is open or not.
#[component]
pub fn ConfirmButton(
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    /// Working on the confirmed action: the button is busy.
    #[prop(into, optional)]
    busy: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] explanation: Signal<String>,
    #[prop(into, optional)] details: Option<ViewFn>,
    #[prop(into)] accept: Signal<String>,
    #[prop(into, optional)] cancel_label: MaybeProp<String>,
    #[prop(into, optional)] accept_icon: Option<ViewFn>,
    #[prop(into, default = true.into())] danger: Signal<bool>,
    /// As for [`Confirm`]: its popover's accepting button.
    #[prop(into, optional)]
    accept_disabled: Signal<bool>,
    #[prop(into, optional)] side: Signal<Side>,
    #[prop(into, optional)] align: Signal<PopoverAlign>,
    #[prop(into)] on_accept: Callback<()>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The button's label.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let anchor = ElementRef::new();
    let mut button = ButtonProps::builder()
        .variant(variant)
        .size(size)
        .busy(busy)
        .disabled(disabled)
        .node_ref(anchor)
        .expanded(Signal::derive(move || Some(open.get())))
        .class(class)
        .testid(testid)
        .on_click(move |_| _ = open.try_set(true))
        .build();
    button.icon = icon;
    button.children = children;
    let mut asks = ConfirmPopoverProps::builder()
        .anchor(anchor)
        .open(open)
        .title(title)
        .explanation(explanation)
        .accept(accept)
        .cancel_label(cancel_label)
        .danger(danger)
        .accept_disabled(accept_disabled)
        .side(side)
        .align(align)
        .on_accept(move |()| {
            open.try_set(false);
            on_accept.try_run(());
        })
        .on_cancel(move |()| _ = open.try_set(false))
        .build();
    asks.details = details;
    asks.icon = accept_icon;
    view! {
        {Button(button).add_any_attr(leptos::attr::aria_haspopup("dialog"))}
        {ConfirmPopover(asks)}
    }
}

/// The classes of the wrapper, and of a part that is `away`.
pub fn confirm_inline(part: &'static str, away: bool) -> String {
    classes!(part, away.then_some(class::AWAY))
}

/// A button that asks in place: it is replaced by No and Yes in the same
/// box. Both are always laid out in one grid cell and the one not shown is
/// hidden (`visibility`), so the box is as wide as the wider of the two and
/// as high as the button whether it asks or not, and a row it stands in
/// never moves. No takes the focus; Escape and No go back, and focus
/// returns to the button.
#[component]
pub fn ConfirmInline(
    /// The button's variant and size, kept by the No and Yes buttons.
    #[prop(into, optional)]
    variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Working on the confirmed action: Yes is busy and No is disabled.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// Whether it is asking, when the owner holds that state; otherwise it
    /// holds it itself.
    #[prop(into, optional)]
    asking: MaybeProp<bool>,
    /// Asked to start or stop asking.
    #[prop(into, optional)]
    on_ask: Option<Callback<bool>>,
    /// The group's accessible name while asking, else the catalog's.
    #[prop(into, optional)]
    question: MaybeProp<String>,
    #[prop(into, optional)] no_label: MaybeProp<String>,
    #[prop(into, optional)] yes_label: MaybeProp<String>,
    /// Yes is the danger button; otherwise primary.
    #[prop(into, default = true.into())]
    danger: Signal<bool>,
    #[prop(into)] on_accept: Callback<()>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The button's label.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let phrases = use_phrases();
    let question = phrases.label(question, id!("sockel-confirm-inline-question"));
    let no_label = phrases.label(no_label, id!("sockel-confirm-inline-no"));
    let yes_label = phrases.label(yes_label, id!("sockel-confirm-inline-yes"));
    let held = RwSignal::new(false);
    let asking = Memo::new(move |_| own(asking).unwrap_or_else(|| held.get()));
    let set = move |value: bool| {
        held.try_set(value);
        if let Some(on_ask) = on_ask {
            on_ask.try_run(value);
        }
    };
    let (idle, group, no) = (ElementRef::new(), ElementRef::new(), ElementRef::new());

    Effect::new(move |before: Option<bool>| {
        let asking = asking.get();
        // What it focuses is hidden until the change is rendered.
        after_render(move || {
            let to = |node: ElementRef| {
                if let Some(node) = untrack(|| node.cast::<HtmlElement>()) {
                    focus(&node);
                }
            };
            if asking {
                to(no);
            } else if before == Some(true) {
                let active = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.active_element());
                let inside = group
                    .get_untracked()
                    .zip(active)
                    .is_some_and(|(group, active)| group.contains(Some(&active)));
                if inside || focus_lost() {
                    to(idle);
                }
            }
        });
        asking
    });

    let press = move |value: bool| {
        move |e: MouseEvent| {
            e.stop_propagation();
            set(value);
        }
    };
    let keydown = move |e: KeyboardEvent| {
        if asking.try_get_untracked().unwrap_or_default() && e.key() == "Escape" {
            e.stop_propagation();
            if !busy.try_get_untracked().unwrap_or_default() {
                set(false);
            }
        }
    };
    let mut button = ButtonProps::builder()
        .variant(variant)
        .size(size)
        .disabled(disabled)
        .node_ref(idle)
        .class(Signal::derive(move || {
            confirm_inline(class::CONFIRM_IDLE, asking.get())
        }))
        .on_click(press(true))
        .build();
    button.icon = icon;
    button.children = children;

    view! {
        <span class=move || classes!(class::CONFIRM_INLINE, own(class)) on:keydown={keydown}
            {..custom_attribute(ATTR, text(testid))}>
            {Button(button)}
            <span node_ref=group role="group" aria-label=move || get(question)
                class=move || confirm_inline(class::CONFIRM_ASK, !asking.get())>
                <Button size variant=ButtonVariant::Ghost disabled=busy node_ref=no
                    on_click=press(false) testid="confirm-cancel">
                    {move || get(no_label)}
                </Button>
                <Button size variant=Signal::derive(move || accept_variant(get(danger))) busy
                    on_click=move |e: MouseEvent| {
                        e.stop_propagation();
                        set(false);
                        on_accept.try_run(());
                    }
                    testid="confirm-accept">
                    {move || get(yes_label)}
                </Button>
            </span>
        </span>
    }
}

/// A question put to the [`ConfirmHost`]: what a [`Confirm`] shows.
#[derive(Clone)]
#[non_exhaustive]
pub struct ConfirmRequest {
    pub title: String,
    pub explanation: String,
    pub details: Option<ViewFn>,
    /// The accepting button's label, else the catalog's ("Confirm").
    pub accept: Option<String>,
    /// The cancelling button's label, else the catalog's.
    pub cancel_label: Option<String>,
    pub icon: Option<ViewFn>,
    pub danger: bool,
}

impl ConfirmRequest {
    /// A destructive question, with the catalog's labels.
    #[must_use]
    pub fn new(title: impl Into<String>, explanation: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            explanation: explanation.into(),
            details: None,
            accept: None,
            cancel_label: None,
            icon: None,
            danger: true,
        }
    }

    /// Markup under the explanation, such as what will be lost.
    #[must_use]
    pub fn details(mut self, details: impl Into<ViewFn>) -> Self {
        self.details = Some(details.into());
        self
    }

    /// The accepting button's label in place of the catalog's.
    #[must_use]
    pub fn accept(mut self, accept: impl Into<String>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    /// The cancelling button's label in place of the catalog's.
    #[must_use]
    pub fn cancel_label(mut self, cancel_label: impl Into<String>) -> Self {
        self.cancel_label = Some(cancel_label.into());
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Whether accepting destroys something; a new request does.
    #[must_use]
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }
}

type Ask = Rc<dyn Fn(ConfirmRequest, Reply)>;

thread_local! {
    static HOST: RefCell<Option<Ask>> = const { RefCell::new(None) };
}

/// Puts `request` to the [`ConfirmHost`] and resolves with the answer, so
/// any code can `if ask(request).await { .. }`. Without a host (none is
/// mounted), it is `false` at once.
pub fn ask(request: ConfirmRequest) -> Answer {
    let reply = Reply::default();
    match HOST.with_borrow(Clone::clone) {
        Some(host) => host(request, reply.clone()),
        None => reply.send(false),
    }
    Answer::to(reply)
}

/// Shows the questions [`ask`] puts, one at a time in a [`Confirm`]: render
/// it once, near the root of the app. A question put while another shows
/// replaces it, the first answered `false`.
#[component]
pub fn ConfirmHost() -> impl IntoView {
    let phrases = use_phrases();
    let shown = RwSignal::new(None::<ConfirmRequest>);
    let showing = Local::new(|| Rc::new(RefCell::new(Showing::default())));

    Effect::new(move |_| {
        let Some(showing) = showing.get() else {
            return;
        };
        HOST.set(Some(Rc::new(move |request, reply| {
            showing.borrow_mut().replace(reply);
            shown.try_set(Some(request));
        })));
    });
    let resolve = move |value: bool| {
        if let Some(showing) = showing.get() {
            showing.borrow_mut().resolve(value);
        }
    };
    on_cleanup(move || {
        if cfg!(target_arch = "wasm32") {
            HOST.set(None);
            resolve(false);
        }
    });
    let answer = move |value: bool| {
        move |()| {
            resolve(value);
            shown.try_set(None);
        }
    };

    // Each question is a dialog of its own: one asked as another is answered
    // takes the focus anew.
    move || {
        shown.get().map(|request| {
            let accept = phrases.label(request.accept.into(), id!("sockel-confirm-accept"));
            let mut props = ConfirmProps::builder()
                .open(true)
                .title(request.title)
                .explanation(request.explanation)
                .accept(accept)
                .cancel_label(request.cancel_label)
                .danger(request.danger)
                .on_accept(answer(true))
                .on_cancel(answer(false))
                .testid("confirm-dialog")
                .build();
            props.details = request.details;
            props.icon = request.icon;
            Confirm(props)
        })
    }
}
