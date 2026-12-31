//! LogView and LogGroup: an append-only scroll that follows its end, with a
//! jump back to the latest and groups folded to one row; the app renders
//! the rows (`style/_log-view.scss`). `log_scroll.rs` has when it follows and
//! how it keeps the reader's place.

use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::html::Div;
use leptos::prelude::*;

use crate::l10n::{Args, id, use_phrases};
use crate::local::Local;
use crate::log_scroll::LogScroll;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon, class};

/// A log view's classes: `log-view`, `following` while it keeps to the
/// end.
pub fn log_view(following: bool) -> String {
    classes!(class::LOG_VIEW, following.then_some(class::FOLLOWING))
}

/// One row of a [`LogView`] under a key ([`LOG_ROW_KEY`](crate::LOG_ROW_KEY)),
/// so the reader's place is kept while rows above it change. It takes no box
/// of its own (`display: contents`), so its children lay out as if it were not
/// there.
#[component]
pub fn LogRow(
    /// What the row shows, the same across renders (a message's id): the
    /// view keeps it in place by this while away from its end.
    #[prop(into)]
    row: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=class::LOG_VIEW_ROW data-log-row=move || get(row)>
            {children.map(|children| children())}
        </div>
    }
}

/// A scroll of rows (`role="log"`) that keeps to its end as rows come and
/// as they grow (an image loading, a group opening), until the reader
/// scrolls up, however little; then it holds still, keeping the first
/// keyed row in view where it was ([`LogRow`]), and a "Jump to latest"
/// button, counting the rows since, floats over its foot without moving
/// them. Scrolling back to the end, or the button, follows again. It fills
/// its container's height.
#[component]
pub fn LogView(
    /// How many rows it holds (or any count that grows as rows come), so
    /// the rows that come while it is away from its end are counted.
    #[prop(into)]
    count: Signal<usize>,
    /// Told when it starts or stops following its end (a scroll away, a
    /// jump back).
    #[prop(into, optional)]
    on_follow: Option<Callback<bool>>,
    /// Its accessible name.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// The jump button's words, else the catalog's.
    #[prop(into, optional)]
    jump_label: MaybeProp<String>,
    /// Announces each new row (`aria-live="polite"`); off by default, as a
    /// busy log would talk over everything.
    #[prop(into, optional)]
    live: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The rows, oldest first.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let phrases = use_phrases();
    let scroll = NodeRef::<Div>::new();
    let content = NodeRef::<Div>::new();
    let following = RwSignal::new(true);
    let unseen = RwSignal::new(0usize);
    let log = Local::<Rc<LogScroll>>::empty();

    let told = move |on: bool| {
        following.try_set(on);
        if on {
            unseen.try_set(0);
        }
        if let Some(on_follow) = on_follow {
            untrack(|| on_follow.try_run(on));
        }
    };
    Effect::new(move |_| {
        let (Some(scroll), Some(content)) =
            (scroll.try_get().flatten(), content.try_get().flatten())
        else {
            return;
        };
        log.put(Some(Rc::new(LogScroll::new(scroll.into(), &content, told))));
        on_cleanup(move || drop(log.take()));
    });
    // Rows that come while away are counted.
    Effect::new(move |before: Option<usize>| {
        let count = get(count);
        if let (Some(before), Some(log)) = (before, log.get())
            && count > before
        {
            // They may be counted before they are rendered, and before a scroll
            // up is told of.
            log.settle();
            if !log.following() {
                let came = count.saturating_sub(before);
                unseen.try_update(|unseen| *unseen = unseen.saturating_add(came));
            }
        }
        count
    });

    let to_latest = phrases.label(jump_label, id!("sockel-log-view-to-latest"));
    let words = move || match unseen.try_get().unwrap_or_default() {
        0 => get(to_latest),
        unseen => {
            let mut args = Args::new();
            args.set("count", unseen);
            phrases.say_with(id!("sockel-log-view-new"), &args)
        }
    };
    let follows = move || following.try_get().unwrap_or(true);
    let jump = move |_| {
        if let Some(log) = log.get() {
            log.jump();
        }
    };
    view! {
        <div class=move || classes!(log_view(follows()), own(class))
            {..custom_attribute(ATTR, text(testid))}>
            <div node_ref=scroll class=class::LOG_VIEW_SCROLL role="log" aria-label=text(label)
                aria-live=move || if get(live) { "polite" } else { "off" } tabindex="0">
                <div node_ref=content class=class::LOG_VIEW_ROWS>
                    {children.map(|children| children())}
                </div>
            </div>
            <div class=class::LOG_VIEW_JUMP hidden=follows>
                <Button size=ButtonSize::Small variant=ButtonVariant::Primary
                    icon=|| view! { <Icon glyph=Glyph::ChevronDown /> } on_click=jump>
                    {words}
                </Button>
            </div>
        </div>
    }
}

/// A log group's classes: `log-group`, `open` while open.
pub fn log_group(open: bool) -> String {
    classes!(class::LOG_GROUP, open.then_some(class::OPEN))
}

/// A run of rows folded to one: a head (a button, `aria-expanded`) with its
/// mark, summary and count, and its rows under it while open.
#[component]
pub fn LogGroup(
    /// Its row while folded and its head while open.
    #[prop(into)]
    summary: ViewFn,
    /// How many rows it holds, shown after the summary.
    #[prop(into, optional)]
    count: MaybeProp<usize>,
    /// Open or folded, set by the owner; its own state while `None`.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Open at first, while the owner does not set `open`.
    #[prop(optional)]
    default_open: bool,
    /// Told the new state on a toggle.
    #[prop(into, optional)]
    on_toggle: Option<Callback<bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// Its rows, rendered only while open.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let held = RwSignal::new(default_open);
    let open = Memo::new(move |_| own(open).unwrap_or_else(|| held.try_get().unwrap_or_default()));
    let is_open = move || open.try_get().unwrap_or_default();
    let click = move |_| {
        let next = !untrack(is_open);
        held.try_set(next);
        if let Some(on_toggle) = on_toggle {
            on_toggle.try_run(next);
        }
    };
    let shown = Memo::new(move |_| own(count));
    let shown = move || {
        let count = shown.try_get().flatten()?;
        Some(view! { <span class=class::LOG_GROUP_COUNT>{count}</span> })
    };
    let rows = move || {
        is_open().then(|| {
            let rows = children.as_ref().map(|children| children());
            view! { <div class=class::LOG_GROUP_ROWS>{rows}</div> }
        })
    };
    view! {
        <div class=move || classes!(log_group(is_open()), own(class))
            {..custom_attribute(ATTR, text(testid))}>
            <button type="button" class=class::LOG_GROUP_HEAD
                aria-expanded=move || is_open().to_string() on:click=click>
                <span class=class::LOG_GROUP_MARK aria-hidden="true">
                    <Icon glyph=Glyph::ChevronRight />
                </span>
                <span class=class::LOG_GROUP_SUMMARY>{live(summary)}</span>
                {shown}
            </button>
            {rows}
        </div>
    }
}
