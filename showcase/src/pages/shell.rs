use yew::prelude::*;

use sockel_yew023::{
    AppShell, BottomNav, BottomNavItem, Button, Gap, Glyph, Icon, PickRow, SplitView, Stack,
};

use super::leptos::shell as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

#[derive(Clone, Copy, PartialEq)]
pub struct Shown {
    pub current: &'static str,
    pub waiting: u32,
    pub icons: bool,
    pub text: Text,
}

#[derive(Clone, Copy, PartialEq)]
pub struct MoreShown {
    pub current: &'static str,
    pub waiting: u32,
    pub pinned: bool,
    pub status: &'static str,
    pub buttons: bool,
    pub heading: bool,
}

/// The label of the section `current` is.
pub fn title(sections: &[(&'static str, &'static str, Glyph)], current: &str) -> &'static str {
    sections
        .iter()
        .find(|(value, ..)| *value == current)
        .map_or("", |(_, label, _)| *label)
}

pub const SECTIONS: [(&str, &str, Glyph); 4] = [
    ("boards", "Boards", Glyph::Check),
    ("sessions", "Sessions", Glyph::Ellipsis),
    ("inbox", "Inbox", Glyph::Search),
    ("settings", "Settings", Glyph::Plus),
];

const CURRENT: &[(&str, &str)] = &[
    ("Boards", "boards"),
    ("Sessions", "sessions"),
    ("Inbox", "inbox"),
    ("Settings", "settings"),
];

const WAITING: &[(&str, u32)] = &[("3", 3), ("0 (hidden, box kept)", 0), ("120 (99+)", 120)];

fn items(text: Text, icons: bool, waiting: u32) -> Vec<BottomNavItem> {
    SECTIONS
        .iter()
        .map(|&(value, label, glyph)| {
            let mut item = BottomNavItem::new(value, text.of(label));
            if icons {
                item = item.icon(html! { <Icon glyph={glyph} /> });
            }
            if value == "inbox" {
                item = item.count(waiting);
            }
            item
        })
        .collect()
}

#[function_component]
pub fn AppShellPage() -> Html {
    let framework = use_framework();
    let current = use_state(|| "boards");
    let waiting = use_state(|| 3u32);
    let icons = use_state(|| true);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<&'static str> label="current" options={CURRENT} value={*current} on_change={bind(&current)} />
            <Select<u32> label="inbox count" options={WAITING} value={*waiting} on_change={bind(&waiting)} />
            <Toggle label="icons" value={*icons} on_change={bind(&icons)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let on_select = {
        let current = current.clone();
        Callback::from(move |value: AttrValue| {
            if let Some(&(_, v, _)) = SECTIONS.iter().find(|(v, ..)| *v == value.as_str()) {
                current.set(v);
            }
        })
    };

    let code = snippet_in(
        framework,
        &[
            "let items = vec![".to_owned(),
            "    BottomNavItem::new(\"boards\", \"Boards\").icon(html! { <Icon glyph={Glyph::Check} /> }),".to_owned(),
            format!("    BottomNavItem::new(\"inbox\", \"Inbox\").count({}),", *waiting),
            "];".to_owned(),
        ],
        El::new("AppShell")
            .expr("start", "html! { <strong>{ \"Title\" }</strong> }")
            .expr("end", "html! { <Button>{ \"Menu\" }</Button> }")
            .expr(
                "nav",
                format!(
                    "html! {{ <BottomNav label=\"Sections\" {{items}} value=\"{}\" {{on_select}} /> }}",
                    *current
                ),
            )
            .line("{ page }"),
    );

    let title = title(&SECTIONS, *current);

    let sample = match framework {
        Framework::Yew023 => html! {
                <AppShell class={class::SHELL_BOX}
                    start={html! { <strong class={sockel_yew023::class::TRUNCATE}>{ text.of(title) }</strong> }}
                    end={html! { <button type="button" class={class::BUTTON}>{ "⋯" }</button> }}
                    nav={html! {
                        <BottomNav label="Sections" items={items(*text, *icons, *waiting)}
                            value={AttrValue::from(*current)} {on_select} />
                    }}>
                    <div class={class::SAMPLE}>{ text.of(&format!("{title} page")) }</div>
                    <div class={classes!(class::SAMPLE, class::TALL)}>{ text.of("Content scrolls beneath the top bar") }</div>
                    <div class={classes!(class::SAMPLE, class::TALL)}>{ text.of("and above the bottom navigation bar.") }</div>
                </AppShell>
        },
        Framework::Leptos08 => {
            let state = Shown {
                current: *current,
                waiting: *waiting,
                icons: *icons,
                text: *text,
            };
            html! {
                <Island<Shown, String> {state} on_event={on_select.reform(AttrValue::from)}
                    view={leptos::shell as fn(_, _) -> _} />
            }
        }
    };
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Wrap your application in `AppShell` to get a fixed header bar (`start`, \
                   `nav`, and `end` slots) above an independently scrolling content area. Pair it \
                   with `BottomNav` in the `nav` slot: on desktop widths the links sit inside the \
                   top bar, and below the phone container breakpoint they move automatically to an \
                   evenly spaced bottom bar. Build navigation entries with `BottomNavItem::new`, \
                   optionally adding an `.icon(...)` or a badge `.count(...)` (capped at `max`, \
                   default `99`, and keeping its space even at zero). Because the active section is \
                   highlighted with colour rather than bold weight, switching sections never shifts \
                   layout. Test the controls and narrow frame below, then copy the generated Yew \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}

pub const MANY: [(&str, &str, Glyph); 11] = [
    ("home", "Home", Glyph::Home),
    ("inbox", "Inbox", Glyph::Document),
    ("boards", "Boards", Glyph::Grip),
    ("sessions", "Sessions", Glyph::Desktop),
    ("search", "Search", Glyph::Search),
    ("files", "Files", Glyph::Drive),
    ("releases", "Releases", Glyph::Download),
    ("recordings", "Recordings", Glyph::Film),
    ("drafts", "Drafts", Glyph::Pencil),
    ("archive", "Archive", Glyph::Picture),
    ("system", "System resources", Glyph::Replay),
];

pub const PINNED: [&str; 4] = ["home", "boards", "sessions", "releases"];

const MANY_CURRENT: &[(&str, &str)] = &[
    ("Boards", "boards"),
    ("Home", "home"),
    ("Inbox", "inbox"),
    ("System resources (first behind More)", "system"),
];

const STATUS: &[(&str, &str)] = &[
    ("none", ""),
    ("Live", "Live"),
    ("Reconnecting", "Reconnecting in 12 s"),
];

#[function_component]
pub fn BottomNavMorePage() -> Html {
    let framework = use_framework();
    let current = use_state(|| "boards");
    let waiting = use_state(|| 3u32);
    let pinned = use_state(|| true);
    let status = use_state(|| "");
    let buttons = use_state(|| true);
    let heading = use_state(|| false);

    let controls = html! {
        <>
            <Select<&'static str> label="current" options={MANY_CURRENT} value={*current} on_change={bind(&current)} />
            <Select<u32> label="inbox count" options={WAITING} value={*waiting} on_change={bind(&waiting)} />
            <Toggle label="four pinned" value={*pinned} on_change={bind(&pinned)} />
            <Select<&'static str> label="status" options={STATUS} value={*status} on_change={bind(&status)} />
            <Toggle label="buttons" value={*buttons} on_change={bind(&buttons)} />
            <Toggle label="title" value={*heading} on_change={bind(&heading)} />
        </>
    };

    let on_select = {
        let current = current.clone();
        Callback::from(move |value: AttrValue| {
            if let Some(&(v, ..)) = MANY.iter().find(|(v, ..)| *v == value.as_str()) {
                current.set(v);
            }
        })
    };
    let items: Vec<_> = MANY
        .iter()
        .map(|&(value, label, glyph)| {
            let item = BottomNavItem::new(value, label)
                .icon(html! { <Icon {glyph} /> })
                .pinned(*pinned && PINNED.contains(&value));
            match value {
                "inbox" => item.count(*waiting),
                "drafts" => item.count(2),
                _ => item,
            }
        })
        .collect();
    let title = title(&MANY, *current);

    let pin = if *pinned { ".pinned(true)" } else { "" };
    let code = snippet_in(
        framework,
        &[
            "let items = vec![".to_owned(),
            format!("    BottomNavItem::new(\"home\", \"Home\"){pin},"),
            format!(
                "    BottomNavItem::new(\"inbox\", \"Inbox\").count({}),",
                *waiting
            ),
            format!("    BottomNavItem::new(\"boards\", \"Boards\"){pin},"),
            "    // and the other sections".to_owned(),
            "];".to_owned(),
        ],
        El::new("AppShell")
            .expr(
                "nav",
                format!(
                    "html! {{ <BottomNav label=\"Sections\" {{items}} value=\"{}\" {{on_select}} /> }}",
                    *current
                ),
            )
            .line("{ page }"),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
                <AppShell class={class::SHELL_BOX}
                    start={html! { if *heading { <strong class={sockel_yew023::class::TRUNCATE}>{ title }</strong> } }}
                    end={html! {
                        <>
                            if !status.is_empty() { <span class={sockel_yew023::class::NOWRAP}>{ *status }</span> }
                            if *buttons {
                                <Button>{ "Share" }</Button>
                                <Button>{ "New" }</Button>
                            }
                        </>
                    }}
                    nav={html! {
                        <BottomNav label="Sections" {items} value={AttrValue::from(*current)} {on_select} />
                    }}>
                    <div class={class::SAMPLE}>{ format!("{title} page") }</div>
                </AppShell>
        },
        Framework::Leptos08 => {
            let state = MoreShown {
                current: *current,
                waiting: *waiting,
                pinned: *pinned,
                status: *status,
                buttons: *buttons,
                heading: *heading,
            };
            html! {
                <Island<MoreShown, String> {state} on_event={on_select.reform(AttrValue::from)}
                    view={leptos::more as fn(_, _) -> _} />
            }
        }
    };
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("`BottomNav` puts the sections its bar has no room for behind More, which \
                   opens them as a menu with their icons, whole names and counts. More adds up \
                   the counts behind it, and is marked current when the current section is one of \
                   them. In the top bar the sections show whole names, as many as fit beside what \
                   `start` and `end` hold, and the last ones go behind More first: drag the narrow \
                   frame wider, or give the bar a status. Mark the sections that never go there \
                   with `BottomNavItem::pinned`: where they do not fit in the middle of the bar, \
                   they move off it towards the narrower side, and where not even that is enough, \
                   their names are cut short. The bottom bar of a phone shows the pinned ones and More, or every \
                   section where none is pinned. Name More and give it an icon with `more_label` \
                   and `more_icon`.") }
            </p>
            <Demo {controls} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}

const OPENED: &[(&str, Option<usize>)] =
    &[("none", None), ("Item 1", Some(0)), ("Item 3", Some(2))];

const SHARES: &[(&str, f64)] = &[("0.4", 0.4), ("0.3", 0.3), ("0.6", 0.6)];

/// What the split view page's controls set.
#[derive(Clone, PartialEq)]
pub struct SplitShown {
    pub open: Option<usize>,
    pub at: f64,
    pub alone: bool,
    pub back: bool,
    pub text: Text,
}

/// What the split view told.
pub enum SplitTold {
    Opened(Option<usize>),
    Settled(f64),
}

#[function_component]
pub fn SplitViewPage() -> Html {
    let framework = use_framework();
    let open = use_state(|| Some(0usize));
    let at = use_state(|| 0.4);
    let alone = use_state(|| false);
    let settled = use_state(|| None::<f64>);
    let back = use_state(|| true);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<Option<usize>> label="open" options={OPENED} value={*open} on_change={bind(&open)} />
            <Select<f64> label="at" options={SHARES} value={*at} on_change={bind(&at)} />
            <Toggle label="alone" value={*alone} on_change={bind(&alone)} />
            <Toggle label="back button" value={*back} on_change={bind(&back)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <span class={classes!(class::CONTROL_LABEL, sockel_yew023::class::NUMERIC)}>
                { settled.map_or("Not moved".to_owned(), |s| format!("Settled at {s:.2}")) }
            </span>
        </>
    };

    let (state, list, detail, empty) = match framework {
        Framework::Yew023 => (
            "let open = use_state(|| Some(0));",
            "html! { <div>{ rows }</div> }",
            "open.map(|n| html! { <Detail {n} /> })",
            "html! { <EmptyState title=\"Nothing open\" /> }",
        ),
        Framework::Leptos08 => (
            "let open = RwSignal::new(Some(0));",
            "move || view! { <div>{rows}</div> }",
            "MaybeProp::derive(move || open.get().map(|n| ViewFn::from(move || view! { <Detail n /> })))",
            "|| view! { <EmptyState title=\"Nothing open\" /> }",
        ),
    };
    let code = snippet_in(
        framework,
        &[state.to_owned()],
        El::new("SplitView")
            .expr("list", list)
            .expr("detail", detail)
            .expr_if(!*alone, "empty", empty)
            .flag("alone", *alone)
            .expr_if(*at != 0.4, "at", format!("{:.1}", *at))
            .expr("on_settle", "keep"),
    );

    let on_settle = {
        let settled = settled.clone();
        Callback::from(move |share| settled.set(Some(share)))
    };
    let sample = match framework {
        Framework::Yew023 => {
            let list = html! {
                <div>
                    { for (0..6).map(|n| {
                        let current = *open == Some(n);
                        let open = open.clone();
                        let onclick = Callback::from(move |_| open.set(Some(n)));
                        html! {
                            <PickRow name={html! { { text.of(&format!("Item {}", n + 1)) } }}
                                {current} {onclick} />
                        }
                    }) }
                </div>
            };
            let detail = open.map(|n| {
                let close = {
                    let open = open.clone();
                    Callback::from(move |_| open.set(None))
                };
                html! {
                    <div class={class::SAMPLE}>
                        if *back {
                            <button type="button" class={classes!(class::BUTTON, sockel_yew023::class::SPLIT_VIEW_BACK)}
                                onclick={close}>{ "Back" }</button>
                        }
                        <p>{ text.of(&format!("Item {} in detail", n + 1)) }</p>
                    </div>
                }
            });
            html! {
                <SplitView {list} {detail} at={*at} alone={*alone} {on_settle}
                    empty={html! { <div class={class::SAMPLE}>{ text.of("Nothing open") }</div> }} />
            }
        }
        Framework::Leptos08 => {
            let state = SplitShown {
                open: *open,
                at: *at,
                alone: *alone,
                back: *back,
                text: *text,
            };
            let open = open.clone();
            let on_event = Callback::from(move |told: SplitTold| match told {
                SplitTold::Opened(item) => open.set(item),
                SplitTold::Settled(share) => on_settle.emit(share),
            });
            html! {
                <Island<SplitShown, SplitTold> {state} {on_event}
                    view={leptos::split_view as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SplitView` for master-detail views driven by your app's route or \
                   selection state. Pass the list pane in `list`, the selected item in `detail` \
                   (`Option<Html>` in Yew, `MaybeProp<ViewFn>` in Leptos), and a placeholder in `empty` (shown beside the list on wide \
                   screens when `detail` is `None`). Above the tablet container breakpoint \
                   (`64rem`), both panes sit side by side on a `Seam` starting at `at` (default \
                   `0.4`, clamped by `min` and `max`, with `on_settle` to save user adjustments); \
                   below it, only the active pane is shown while both stay mounted so the list \
                   keeps its scroll offset. Set `alone` for a list that takes all the room, \
                   without the divider and `empty`, until a detail opens. Give a back button \
                   `class::SPLIT_VIEW_BACK` so it appears only in single-pane mode, and \
                   give `SplitView` an explicit height. Try the controls and narrow frame below, \
                   then copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <div class={class::SPLIT_BOX}>
                    { sample }
                </div>
            </Demo>
        </Stack>
    }
}
