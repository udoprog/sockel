use leptos::prelude::*;
use sockel_leptos08::{
    AppShell, BottomNav, BottomNavItem, Button, Icon, PickRow, SplitView, class as sockel,
};

use super::{Fields, Twin};
use crate::class;
use crate::pages::shell::{MANY, MoreShown, PINNED, SECTIONS, Shown, SplitShown, SplitTold, title};

pub fn shell(state: ArcRwSignal<Shown>, on_select: Callback<String>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text);
    let heading = set.get(|s| title(&SECTIONS, s.current));
    let (icons, waiting) = (set.get(|s| s.icons), set.get(|s| s.waiting));
    let items = Signal::derive(move || {
        let (text, icons, waiting) = (text.get(), icons.get(), waiting.get());
        let item = |&(value, label, glyph): &(&'static str, &'static str, _)| {
            let mut item = BottomNavItem::new(value, text.of(label));
            if icons {
                item = item.icon(move || view! { <Icon glyph=Twin::twin(glyph) /> });
            }
            if value == "inbox" {
                item.count(waiting)
            } else {
                item
            }
        };
        SECTIONS.iter().map(item).collect::<Vec<_>>()
    });
    let value = set.get(|s| s.current.to_owned());
    let nav = move || view! { <BottomNav label="Sections" items value on_select /> };
    let start = move || {
        view! { <strong class=sockel::TRUNCATE>{move || text.get().of(heading.get())}</strong> }
    };
    let end = || view! { <button type="button" class=class::BUTTON>"⋯"</button> };
    let page = move || text.get().of(&format!("{} page", heading.get()));
    let tall = format!("{} {}", class::SAMPLE, class::TALL);
    view! {
        <AppShell class=class::SHELL_BOX start end nav>
            <div class=class::SAMPLE>{page}</div>
            <div class=tall.clone()>
                {move || text.get().of("Content scrolls beneath the top bar")}
            </div>
            <div class=tall.clone()>
                {move || text.get().of("and above the bottom navigation bar.")}
            </div>
        </AppShell>
    }
    .into_any()
}

pub fn more(state: ArcRwSignal<MoreShown>, on_select: Callback<String>) -> AnyView {
    let set = Fields::new(state);
    let (waiting, pinned) = (set.get(|s| s.waiting), set.get(|s| s.pinned));
    let items = Signal::derive(move || {
        let (waiting, pinned) = (waiting.get(), pinned.get());
        let item = |&(value, label, glyph): &(&'static str, &'static str, _)| {
            let item = BottomNavItem::new(value, label)
                .icon(move || view! { <Icon glyph=Twin::twin(glyph) /> })
                .pinned(pinned && PINNED.contains(&value));
            match value {
                "inbox" => item.count(waiting),
                "drafts" => item.count(2),
                _ => item,
            }
        };
        MANY.iter().map(item).collect::<Vec<_>>()
    });
    let title = set.get(|s| title(&MANY, s.current));
    let (heading, status) = (set.get(|s| s.heading), set.get(|s| s.status));
    let buttons = set.get(|s| s.buttons);
    let start = move || {
        let title = move || title.get();
        heading
            .get()
            .then(|| view! { <strong class=sockel::TRUNCATE>{title}</strong> })
    };
    let end = move || {
        view! {
            {move || (!status.get().is_empty()).then(|| view! {
                <span class=sockel::NOWRAP>{move || status.get()}</span>
            })}
            {move || buttons.get().then(|| view! { <Button>"Share"</Button><Button>"New"</Button> })}
        }
    };
    let value = set.get(|s| s.current.to_owned());
    let nav = move || view! { <BottomNav label="Sections" items value on_select /> };
    view! {
        <AppShell class=class::SHELL_BOX start end nav>
            <div class=class::SAMPLE>{move || format!("{} page", title.get())}</div>
        </AppShell>
    }
    .into_any()
}

pub fn split_view(state: ArcRwSignal<SplitShown>, on: Callback<SplitTold>) -> AnyView {
    let set = Fields::new(state);
    let (text, back) = (set.get(|s| s.text), set.get(|s| s.back));
    let list = move || {
        let row = |n: usize| {
            let name = move || text.get().of(&format!("Item {}", n + 1));
            view! {
                <PickRow name current=set.get(move |s| s.open == Some(n))
                    on_click=move |_| on.run(SplitTold::Opened(Some(n))) />
            }
        };
        view! { <div>{(0..6).map(row).collect_view()}</div> }
    };
    let opened = move |n: usize| {
        let close = move |_| on.run(SplitTold::Opened(None));
        let button = format!("{} {}", class::BUTTON, sockel::SPLIT_VIEW_BACK);
        view! {
            <div class=class::SAMPLE>
                {move || back.get().then(|| view! {
                    <button type="button" class=button.clone() on:click=close>"Back"</button>
                })}
                <p>{move || text.get().of(&format!("Item {} in detail", n + 1))}</p>
            </div>
        }
    };
    let open = set.get(|s| s.open);
    let detail = MaybeProp::derive(move || open.get().map(|n| ViewFn::from(move || opened(n))));
    let empty = move || {
        view! { <div class=class::SAMPLE>{move || text.get().of("Nothing open")}</div> }
    };
    view! {
        <SplitView list detail empty at=set.get(|s| s.at) alone=set.get(|s| s.alone)
            on_settle=move |share| on.run(SplitTold::Settled(share)) />
    }
    .into_any()
}
