use yew::prelude::*;

use sockel::{AppShell, BottomNav, BottomNavItem, Gap, Glyph, Icon, PickRow, SplitView, Stack};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::{Demo, Select, Text, Toggle, bind};

const SECTIONS: [(&str, &str, Glyph); 4] = [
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

    let code = snippet(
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

    let title = SECTIONS
        .iter()
        .find(|(v, ..)| *v == *current)
        .map_or("", |(_, label, _)| *label);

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
                <AppShell class={class::SHELL_BOX}
                    start={html! { <strong class={sockel::class::TRUNCATE}>{ text.of(title) }</strong> }}
                    end={html! { <button type="button" class={class::BUTTON}>{ "⋯" }</button> }}
                    nav={html! {
                        <BottomNav label="Sections" items={items(*text, *icons, *waiting)}
                            value={AttrValue::from(*current)} {on_select} />
                    }}>
                    <div class={class::SAMPLE}>{ text.of(&format!("{title} page")) }</div>
                    <div class={classes!(class::SAMPLE, class::TALL)}>{ text.of("Content scrolls beneath the top bar") }</div>
                    <div class={classes!(class::SAMPLE, class::TALL)}>{ text.of("and above the bottom navigation bar.") }</div>
                </AppShell>
            </Demo>
        </Stack>
    }
}

const OPENED: &[(&str, Option<usize>)] =
    &[("none", None), ("Item 1", Some(0)), ("Item 3", Some(2))];

const SHARES: &[(&str, f64)] = &[("0.4", 0.4), ("0.3", 0.3), ("0.6", 0.6)];

#[function_component]
pub fn SplitViewPage() -> Html {
    let open = use_state(|| Some(0usize));
    let at = use_state(|| 0.4);
    let settled = use_state(|| None::<f64>);
    let back = use_state(|| true);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<Option<usize>> label="open" options={OPENED} value={*open} on_change={bind(&open)} />
            <Select<f64> label="at" options={SHARES} value={*at} on_change={bind(&at)} />
            <Toggle label="back button" value={*back} on_change={bind(&back)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <span class={classes!(class::CONTROL_LABEL, sockel::class::NUMERIC)}>
                { settled.map_or("Not moved".to_owned(), |s| format!("Settled at {s:.2}")) }
            </span>
        </>
    };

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
                    <button type="button" class={classes!(class::BUTTON, sockel::class::SPLIT_VIEW_BACK)}
                        onclick={close}>{ "Back" }</button>
                }
                <p>{ text.of(&format!("Item {} in detail", n + 1)) }</p>
            </div>
        }
    });

    let code = snippet(
        &["let open = use_state(|| Some(0));".to_owned()],
        El::new("SplitView")
            .expr("list", "html! { <div>{ rows }</div> }")
            .expr("detail", "open.map(|n| html! { <Detail {n} /> })")
            .expr("empty", "html! { <EmptyState title=\"Nothing open\" /> }")
            .expr_if(*at != 0.4, "at", format!("{:.1}", *at))
            .expr("on_settle", "keep"),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SplitView` for master-detail views driven by your app's route or \
                   selection state. Pass the list pane in `list`, the selected item in `detail` \
                   (`Option<Html>`), and a placeholder in `empty` (shown beside the list on wide \
                   screens when `detail` is `None`). Above the tablet container breakpoint \
                   (`64rem`), both panes sit side by side on a `Seam` starting at `at` (default \
                   `0.4`, clamped by `min` and `max`, with `on_settle` to save user adjustments); \
                   below it, only the active pane is shown while both stay mounted so the list \
                   keeps its scroll offset. Give a back button `sockel::class::SPLIT_VIEW_BACK` \
                   so it appears only in single-pane mode, and give `SplitView` an explicit \
                   height. Try the controls and narrow frame below, then copy the generated Yew \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <div class={class::SPLIT_BOX}>
                    <SplitView {list} {detail} at={*at}
                        on_settle={Callback::from({ let settled = settled.clone(); move |s| settled.set(Some(s)) })}
                        empty={html! { <div class={class::SAMPLE}>{ text.of("Nothing open") }</div> }} />
                </div>
            </Demo>
        </Stack>
    }
}
