use leptos::ev::MouseEvent;
use leptos::prelude::*;
use sockel_leptos08::{Count, Icon, LinkTabs, NavItem, NavList, SubTabs, TabItem, Tabs};

use super::{Fields, Twin};
use crate::pages::tabs::{NavShown, TabsShown, glyph, label};

fn icon(n: usize) -> impl Fn() -> AnyView + Send + Sync {
    move || view! { <Icon glyph=glyph(n).twin() /> }.into_any()
}

/// The number in `value`, a `tab-2` or an `entry-2`.
fn number(value: &str) -> Option<usize> {
    value.rsplit_once('-')?.1.parse().ok()
}

pub fn tabs(state: ArcRwSignal<TabsShown>, on_select: Callback<usize>) -> AnyView {
    let set = Fields::new(state.clone());
    let items = Signal::derive(move || {
        let s = state.get();
        let item = |n| {
            let mut item = TabItem::new(format!("tab-{n}"), label(s.text, "Tab", n))
                .disabled(s.disabled && n == 1);
            if s.links {
                item = item.href("#tabs").on_click(move |e: MouseEvent| {
                    e.prevent_default();
                    on_select.run(n);
                });
            }
            if s.icons { item.icon(icon(n)) } else { item }
        };
        (0..s.count).map(item).collect::<Vec<_>>()
    });
    let value = MaybeProp::from(set.get(|s| (s.count > 0).then(|| format!("tab-{}", s.selected))));
    let on_change = move |value: String| {
        if let Some(n) = number(&value) {
            on_select.run(n);
        }
    };
    let small = set.get(|s| s.small);
    let segmented = set.get(|s| s.segmented);
    let fill = set.get(|s| s.fill);
    let stacked = set.get(|s| s.stacked);
    let overflow = set.get(|s| s.overflow);
    let links = set.get(|s| s.links);
    (move || {
        if links.get() {
            view! { <LinkTabs tabs=items value label="Sections" small segmented fill stacked /> }
                .into_any()
        } else if small.get() {
            view! {
                <SubTabs tabs=items value label="Sections" on_change segmented fill stacked
                    overflow />
            }
            .into_any()
        } else {
            view! {
                <Tabs tabs=items value label="Sections" on_change segmented fill stacked
                    overflow />
            }
            .into_any()
        }
    })
    .into_any()
}

pub fn overflow(theme: ArcRwSignal<&'static str>, _: Callback<()>) -> AnyView {
    let value = RwSignal::new("overview".to_owned());
    let counted = |value: &str, label: &'static str, n: u32| {
        TabItem::new(value, label).content(move || view! { {label}<Count value=n /> })
    };
    let items = vec![
        TabItem::new("overview", "Overview"),
        counted("links", "Links & files", 4),
        TabItem::new("work", "Work"),
        counted("history", "History", 27),
        TabItem::new("notes", "Notes"),
        TabItem::new("settings", "Settings"),
    ];
    let label = Signal::derive(move || format!("Card, {}", theme.get()));
    view! { <Tabs tabs=items value label on_change=move |next| value.set(next) overflow=true /> }
        .into_any()
}

pub fn nav_list(state: ArcRwSignal<NavShown>, on_select: Callback<usize>) -> AnyView {
    let set = Fields::new(state.clone());
    let items = Signal::derive(move || {
        let s = state.get();
        let item = |n| {
            let mut item = NavItem::new(format!("entry-{n}"), label(s.text, "Entry", n))
                .disabled(s.disabled && n == 1);
            if s.links {
                item = item.href("#nav-list");
            }
            if s.icons { item.icon(icon(n)) } else { item }
        };
        (0..s.count).map(item).collect::<Vec<_>>()
    });
    let value = MaybeProp::from(set.get(|s| {
        let last = s.count.checked_sub(1)?;
        Some(format!("entry-{}", s.selected.min(last)))
    }));
    let select = move |value: String| {
        if let Some(n) = number(&value) {
            on_select.run(n);
        }
    };
    view! { <NavList items value label="Settings" on_select=select /> }.into_any()
}
