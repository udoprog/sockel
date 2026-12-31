use std::time::Duration;

use leptos::prelude::*;
use sockel_leptos08::{
    Button, ButtonFace, ButtonSize, ButtonVariant, Cluster, DataTips, Dialog, Dismiss, ElementRef,
    Glyph, HoverCard, Icon, Lightbox, LightboxItem, Popover, ReasonButton, Stack, Tooltip,
};

use super::Fields;
use crate::class;
use crate::pages::conversation::Shot;
use crate::pages::dialog::{Body, Setup};
use crate::pages::popover::{PopoverDemoProps, TALL};
use crate::pages::tooltips::{HoverCardDemoProps, Situation, TooltipDemoProps};

pub fn popover(state: ArcRwSignal<PopoverDemoProps>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let anchor = ElementRef::new();
    let open = RwSignal::new(false);
    let closed = RwSignal::new(None::<Dismiss>);
    let text = set.get(|s| s.text.of("Filters for the list"));
    let tall = set.get(|s| s.tall);
    let match_anchor = set.get(|s| s.match_anchor);
    let done = move |_| {
        open.set(false);
        closed.set(None);
    };

    view! {
        <Stack>
            <Cluster>
                <button type="button" node_ref=anchor class=ButtonFace::default().classes()
                    style=move || match_anchor.get().then_some("min-width: 20rem")
                    aria-expanded=move || open.get().to_string()
                    on:click=move |_| open.update(|open| *open = !*open)>
                    <span class=sockel_leptos08::class::BUTTON_LABEL>"Open the popover"</span>
                </button>
            </Cluster>
            <p class=class::SAMPLE>
                "Content beneath the popover stays in place as it opens, flips, or closes."
            </p>
            <span class=class::CONTROL_LABEL>
                {move || match closed.get() {
                    Some(why) => format!("Dismissed: {why:?}"),
                    None => "Dismissed: -".to_owned(),
                }}
            </span>
            <Popover anchor open
                on_dismiss=move |why| {
                    open.set(false);
                    closed.set(Some(why));
                }
                side=set.twin(|s| s.side) align=set.twin(|s| s.align) fit=set.twin(|s| s.fit)
                sheet=set.get(|s| s.sheet)
                within=set.get(|s| s.within.then(|| format!(".{}", class::FRAME)))
                flush=set.get(|s| s.flush) focus_first=set.get(|s| s.focus_first)
                match_anchor keep_focus=set.get(|s| s.keep_focus)
                title=set.get(|s| s.titled.then(|| "Filters".to_owned()))>
                <Stack>
                    {move || {
                        (!text.get().is_empty())
                            .then(|| view! { <p class=class::PROSE>{text.get()}</p> })
                    }}
                    {move || {
                        tall.get().then(|| {
                            (1..=TALL)
                                .map(|n| view! { <p class=class::PROSE>{format!("Row {n}")}</p> })
                                .collect_view()
                        })
                    }}
                    <Cluster>
                        <Button variant=ButtonVariant::Primary size=ButtonSize::Small on_click=done>
                            "Done"
                        </Button>
                    </Cluster>
                </Stack>
            </Popover>
        </Stack>
    }
    .into_any()
}

/// The body: some paragraphs, a popover and a dialog opened from it.
#[component]
fn Content(body: Signal<Body>) -> impl IntoView {
    let loaded = RwSignal::new(false);
    Effect::new(move |_| {
        loaded.set(false);
        if body.get() == Body::Loading {
            let show = move || _ = loaded.try_set(true);
            if let Ok(timer) = set_timeout_with_handle(show, Duration::from_millis(600)) {
                on_cleanup(move || timer.clear());
            }
        }
    });
    let paragraphs = move || match body.get() {
        Body::Empty => 0,
        Body::Short => 1,
        Body::Loading if !loaded.get() => 1,
        Body::Long | Body::Loading => 12,
    };
    let more = ElementRef::new();
    let (popover, nested) = (RwSignal::new(false), RwSignal::new(false));

    view! {
        <Stack>
            {move || {
                (1..=paragraphs())
                    .map(|n| {
                        view! {
                            <p class=class::PROSE>
                                {format!(
                                    "Paragraph {n}: what the dialog is about, long enough to wrap onto a second line in the default width.",
                                )}
                            </p>
                        }
                    })
                    .collect_view()
            }}
            <Cluster>
                <button type="button" node_ref=more
                    aria-expanded=move || popover.get().to_string()
                    class=ButtonFace::default().size(ButtonSize::Small).classes()
                    on:click=move |_| popover.update(|open| *open = !*open)>
                    <span class=sockel_leptos08::class::BUTTON_LABEL>"A popover"</span>
                </button>
                <Button size=ButtonSize::Small on_click=move |_| nested.set(true)>
                    "Another dialog"
                </Button>
            </Cluster>
            <Popover anchor=more open=popover on_dismiss=move |_| popover.set(false) title="More">
                <p class=class::PROSE>"Escape closes this first, then the dialog."</p>
            </Popover>
            <Dialog open=nested on_dismiss=move |_| nested.set(false) title="Over the first"
                actions=move || {
                    view! {
                        <Button variant=ButtonVariant::Primary on_click=move |_| nested.set(false)>
                            "Done"
                        </Button>
                    }
                }>
                <p class=class::PROSE>
                    "The dialog beneath is dimmed and out of reach until this one closes."
                </p>
            </Dialog>
        </Stack>
    }
}

/// One dialog, open as `open` says.
#[component]
fn DialogOf(set: Fields<Setup>, open: Signal<bool>, on_open: Callback<bool>) -> impl IntoView {
    let close = move |_| on_open.run(false);
    let busy = set.get(|s| s.busy);
    let slots = Memo::new(move |_| {
        let slots = |s: &Setup| (s.icon, s.head, s.actions, s.start);
        set.get(slots).get()
    });
    let body = set.get(|s| s.body);

    // What fills a slot is fixed for a dialog, so other slots are another one.
    move || {
        let (icon, head, actions, start) = slots.get();
        let actions_view = move || {
            actions.then(|| {
                view! {
                    <Button variant=ButtonVariant::Ghost disabled=busy on_click=close>"Cancel"</Button>
                    <Button variant=ButtonVariant::Primary busy on_click=close>"Save"</Button>
                }
            })
        };
        let start_view = move || {
            view! {
                <Button variant=ButtonVariant::Danger disabled=busy on_click=close>"Delete"</Button>
            }
        };
        let mut props = sockel_leptos08::DialogProps::builder()
            .open(open)
            .on_dismiss(move |_| on_open.run(false))
            .title(set.get(|s| s.title.of("Rename the list")))
            .size(set.twin(|s| s.size))
            .dismiss(set.twin(|s| s.dismiss))
            .flush(set.get(|s| s.flush))
            .sheet(set.get(|s| s.sheet))
            .close_size(set.get(|s| {
                if s.close_regular {
                    ButtonSize::Regular
                } else {
                    ButtonSize::Small
                }
            }))
            .children(std::sync::Arc::new(move || {
                view! { <Content body /> }.into_any()
            }))
            .build();
        props.icon = icon.then(|| (|| view! { <Icon glyph=Glyph::Ellipsis /> }).into());
        props.head_actions = head.then(|| {
            (|| {
                view! {
                    <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                        icon=|| view! { <Icon glyph=Glyph::Ellipsis /> } label="More" />
                }
            })
            .into()
        });
        props.actions = actions.then(|| actions_view.into());
        props.actions_start = start.then(|| start_view.into());
        Dialog(props)
    }
}

/// A frame's opener, with its own open state.
pub fn dialog(state: ArcRwSignal<Setup>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let open = RwSignal::new(false);
    view! {
        <Stack>
            <Cluster>
                <Button on_click=move |_| open.set(true)>"Open the dialog"</Button>
            </Cluster>
            <p class=class::SAMPLE>
                "Background content stays still and keeps its scrollbar space while the dialog opens and closes."
            </p>
            <DialogOf set open=open.into() on_open=Callback::new(move |on| open.set(on)) />
        </Stack>
    }
    .into_any()
}

/// The dialog the page's own control opens.
pub fn dialog_opened(state: ArcRwSignal<(Setup, bool)>, on_open: Callback<bool>) -> AnyView {
    let set = Fields::new(state);
    let setup = ArcRwSignal::new(set.get(|s| s.0.clone()).get_untracked());
    let following = setup.clone();
    Effect::new(move |_| following.set(set.get(|s| s.0.clone()).get()));
    view! { <DialogOf set=Fields::new(setup) open=set.get(|s| s.1) on_open /> }.into_any()
}

pub fn tooltip(state: ArcRwSignal<TooltipDemoProps>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let words = set.get(|s| s.text.of("Remove from the list"));
    let side = set.twin(|s| s.side);
    let kind = set.get(|s| (s.attribute, s.delay));

    view! {
        <Stack>
            <Cluster>
                {move || {
                    let (attribute, delay) = kind.get();
                    if attribute {
                        view! {
                            <button type="button" class=ButtonFace::default().classes()
                                data-tip=move || words.get()>
                                <span class=sockel_leptos08::class::BUTTON_LABEL>"Remove"</span>
                            </button>
                        }
                        .into_any()
                    } else {
                        let anchor = ElementRef::new();
                        view! {
                            <Button node_ref=anchor>"Remove"</Button>
                            <Tooltip anchor text=words side delay />
                        }
                        .into_any()
                    }
                }}
            </Cluster>
            <p class=class::SAMPLE>
                "Elements below the button stay in place when the tooltip appears."
            </p>
        </Stack>
    }
    .into_any()
}

pub fn data_tips(_: ArcRwSignal<()>, _: Callback<()>) -> AnyView {
    view! { <DataTips /> }.into_any()
}

pub fn hover_card(state: ArcRwSignal<HoverCardDemoProps>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let anchor = ElementRef::new();
    let text = set.get(|s| s.text.of("Added on 3 March by the library"));
    let (side, align) = (set.twin(|s| s.side), set.twin(|s| s.align));
    let delay = set.get(|s| s.delay);

    view! {
        <Stack>
            <Cluster>
                <Button node_ref=anchor>"Hover or focus me"</Button>
                {move || {
                    view! {
                        <HoverCard anchor side align delay=delay.get() title="Details">
                            <Stack>
                                <strong>"Details"</strong>
                                {move || {
                                    (!text.get().is_empty())
                                        .then(|| view! { <p class=class::PROSE>{text.get()}</p> })
                                }}
                                <a href="#hover-card">"A link inside the card"</a>
                            </Stack>
                        </HoverCard>
                    }
                }}
            </Cluster>
            <p class=class::SAMPLE>
                "Elements below the trigger stay in place when the hover card opens."
            </p>
        </Stack>
    }
    .into_any()
}

/// What the reason button's page sets.
#[derive(Clone, PartialEq)]
pub struct Reason {
    pub situation: Situation,
    pub words: String,
    pub name: String,
    pub size: sockel_yew023::ButtonSize,
}

pub fn reason_button(state: ArcRwSignal<Reason>, on_click: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let name = set.get(|s| s.name.clone());
    view! {
        <ReasonButton size=set.twin(|s| s.size) variant=ButtonVariant::Primary
            reason=set.get(|s| (s.situation == Situation::Unavailable).then(|| s.words.clone()))
            busy=set.get(|s| s.situation == Situation::Working)
            working="Saving the draft"
            label=set.get(|s| s.name.is_empty().then(|| "Save the draft".to_owned()))
            on_click=move |_| on_click.run(())>
            {move || name.get()}
        </ReasonButton>
    }
    .into_any()
}

/// The lightbox over the page's pictures; `Some` shows another.
pub fn lightbox(
    state: ArcRwSignal<(Vec<Shot>, Option<usize>)>,
    on_index: Callback<Option<usize>>,
) -> AnyView {
    let set = Fields::new(state);
    let items = set.get(|(shots, _)| {
        let item = |shot: &Shot| {
            let mut item = LightboxItem::new(&shot.src, &shot.alt);
            item.caption.clone_from(&shot.caption);
            item.href.clone_from(&shot.href);
            item
        };
        shots.iter().map(item).collect::<Vec<_>>()
    });
    view! {
        <Lightbox items index=set.get(|s| s.1) on_index=move |index| on_index.run(Some(index))
            on_dismiss=move |()| on_index.run(None) />
    }
    .into_any()
}
