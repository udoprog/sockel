use leptos::prelude::*;
use leptos::task::spawn_local;
use sockel_leptos08::{
    Align, Button, ButtonVariant, Cluster, Confirm, ConfirmButtonProps, ConfirmHost,
    ConfirmInlineProps, ConfirmPopover, ConfirmPopoverProps, ConfirmProps, ConfirmRequest,
    ElementRef, Glyph, Icon, Justify, Stack, ask,
};

use super::Fields;
use crate::class;
use crate::pages::confirms::{InlineDemoProps, PopoverDemoProps, Setup};

fn trash() -> ViewFn {
    (|| view! { <Icon glyph=Glyph::Close /> }).into()
}

fn affected() -> ViewFn {
    (|| {
        view! {
            <ul>
                <li>"12 items"</li>
                <li>"3 shared links"</li>
            </ul>
        }
    })
    .into()
}

/// A compact confirm's line: the name it asks about, in bold.
fn subject() -> ViewFn {
    (|| view! { <span><strong>"Quarterly report"</strong>"?"</span> }).into()
}

/// One `Confirm`, open as `open` says.
#[component]
fn ConfirmOf(set: Fields<Setup>, open: Signal<bool>, on_open: Callback<bool>) -> impl IntoView {
    let slots = set.get(|s| (s.details, s.icon));
    move || {
        let (details, icon) = slots.get();
        let close = move |()| on_open.run(false);
        let mut props = ConfirmProps::builder()
            .open(open)
            .title(set.get(Setup::title))
            .explanation(set.get(Setup::explanation))
            .accept("Delete")
            .danger(set.get(|s| s.danger))
            .busy(set.get(|s| s.busy))
            .error(set.get(Setup::failure))
            .on_accept(close)
            .on_cancel(close)
            .build();
        props.details = details.then(affected);
        props.icon = icon.then(trash);
        Confirm(props)
    }
}

/// A frame's openers: the dialog, and a promise-style question put to the host.
pub fn confirm(state: ArcRwSignal<Setup>, _: Callback<()>) -> AnyView {
    let setup = state.clone();
    let set = Fields::new(state);
    let open = RwSignal::new(false);
    let answer = RwSignal::new("not asked");
    let put = move |_| {
        let setup = setup.get_untracked();
        let mut request = ConfirmRequest::new(setup.title(), setup.explanation())
            .accept("Delete")
            .danger(setup.danger);
        if setup.details {
            request = request.details(affected());
        }
        if setup.icon {
            request = request.icon(trash());
        }
        answer.set("waiting");
        spawn_local(async move {
            let yes = ask(request).await;
            answer.try_set(if yes { "accepted" } else { "cancelled" });
        });
    };
    view! {
        <Stack>
            <Cluster>
                <Button on_click=move |_| open.set(true)>"Open the confirm"</Button>
                <Button variant=ButtonVariant::Ghost on_click=put>"ask(..).await"</Button>
            </Cluster>
            <p class=class::SAMPLE>{move || format!("Host answer: {}", answer.get())}</p>
            <ConfirmOf set open=open.into() on_open=Callback::new(move |on| open.set(on)) />
        </Stack>
    }
    .into_any()
}

/// The confirm the page's own control opens, and the host.
pub fn confirm_opened(state: ArcRwSignal<(Setup, bool)>, on_open: Callback<bool>) -> AnyView {
    let set = Fields::new(state);
    let setup = ArcRwSignal::new(set.get(|s| s.0.clone()).get_untracked());
    let following = setup.clone();
    Effect::new(move |_| following.set(set.get(|s| s.0.clone()).get()));
    view! {
        <ConfirmHost />
        <ConfirmOf set=Fields::new(setup) open=set.get(|s| s.1) on_open />
    }
    .into_any()
}

pub fn confirm_popover(state: ArcRwSignal<PopoverDemoProps>, on_open: Callback<bool>) -> AnyView {
    let set = Fields::new(state);
    let held = RwSignal::new(false);
    let asked = set.get(|s| s.open);
    let open = Signal::derive(move || asked.get() || held.get());
    let close = move |()| {
        held.set(false);
        on_open.run(false);
    };
    let kind = set.get(|s| (s.button, s.compact, s.setup.details, s.setup.icon));
    let demo = move || {
        let (button, compact, details, icon) = kind.get();
        let title = set.get(|s| s.setup.title());
        let explanation = set.get(|s| s.setup.explanation());
        let (danger, busy) = (set.get(|s| s.setup.danger), set.get(|s| s.setup.busy));
        let (side, align) = (set.twin(|s| s.side), set.twin(|s| s.align));
        if button {
            let mut props = ConfirmButtonProps::builder()
                .variant(ButtonVariant::Danger)
                .title(title)
                .explanation(explanation)
                .accept("Delete")
                .danger(danger)
                .busy(busy)
                .side(side)
                .align(align)
                .on_accept(close)
                .children(Box::new(|| "Delete".into_any()))
                .build();
            props.details = details.then(affected);
            props.accept_icon = icon.then(trash);
            return sockel_leptos08::ConfirmButton(props).into_any();
        }
        let anchor = ElementRef::new();
        let mut props = ConfirmPopoverProps::builder()
            .anchor(anchor)
            .open(open)
            .title(title)
            .explanation(if compact {
                Signal::stored("Delete".to_owned())
            } else {
                explanation
            })
            .accept(if compact { "Yes" } else { "Delete" })
            .cancel_label(compact.then(|| "No".to_owned()))
            .compact(compact)
            .danger(danger)
            .busy(busy)
            .error(set.get(|s| s.setup.failure()))
            .side(side)
            .align(align)
            .on_accept(close)
            .on_cancel(close)
            .build();
        if compact {
            props.details = details.then(subject);
            props.explanation_icon = icon.then(trash);
        } else {
            props.details = details.then(affected);
            props.icon = icon.then(trash);
        }
        view! {
            <Button node_ref=anchor variant=ButtonVariant::Danger
                expanded=Signal::derive(move || Some(open.get())) attr:aria-haspopup="dialog"
                on_click=move |_| held.set(true)>
                "Delete"
            </Button>
            {ConfirmPopover(props)}
        }
        .into_any()
    };
    view! {
        <Stack>
            <Cluster>{demo}</Cluster>
            <p class=class::SAMPLE>
                "Surrounding controls stay in place when the confirmation popover opens."
            </p>
        </Stack>
    }
    .into_any()
}

/// `true` and `false` ask and stop asking, `None` accepts.
pub fn confirm_inline(
    state: ArcRwSignal<InlineDemoProps>,
    on_event: Callback<Option<bool>>,
) -> AnyView {
    let set = Fields::new(state);
    let icon = set.get(|s| s.icon);
    let name = set.get(|s| s.label.of("Delete"));
    let inline = move || {
        let mut props = ConfirmInlineProps::builder()
            .variant(set.twin(|s| s.variant))
            .size(set.twin(|s| s.size))
            .danger(set.get(|s| s.danger))
            .disabled(set.get(|s| s.disabled))
            .busy(set.get(|s| s.busy))
            .asking(set.get(|s| Some(s.asking)))
            .on_ask(move |on| on_event.run(Some(on)))
            .on_accept(move |()| on_event.run(None))
            .children(Box::new(move || (move || name.get()).into_any()))
            .build();
        props.icon = icon.get().then(trash);
        sockel_leptos08::ConfirmInline(props)
    };
    view! {
        <div class=class::SAMPLE>
            <Cluster justify=Justify::Between align=Align::Center>
                <span>"Quarterly report"</span>
                {inline}
            </Cluster>
        </div>
    }
    .into_any()
}
