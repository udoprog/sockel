use yew::prelude::*;

use sockel_yew023::{
    Count, Gap, Glyph, Icon, LinkTabs, NavItem, NavList, Stack, SubTabs, TabItem, Tabs, nav_list,
    tabs,
};

use super::leptos::tabs as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{COUNTS, Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const SELECTED: &[(&str, usize)] = &[("1st", 0), ("2nd", 1), ("3rd", 2)];

const GLYPHS: [Glyph; 3] = [Glyph::Plus, Glyph::Search, Glyph::Close];

#[derive(Clone, Copy, PartialEq)]
pub struct TabsShown {
    pub count: usize,
    pub text: Text,
    pub selected: usize,
    pub icons: bool,
    pub disabled: bool,
    pub small: bool,
    pub segmented: bool,
    pub fill: bool,
    pub stacked: bool,
    pub links: bool,
    pub overflow: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct NavShown {
    pub count: usize,
    pub text: Text,
    pub selected: usize,
    pub icons: bool,
    pub disabled: bool,
    pub links: bool,
}

pub fn label(text: Text, prefix: &str, n: usize) -> String {
    text.of(&format!("{prefix} {}", n + 1))
}

pub fn glyph(n: usize) -> Glyph {
    GLYPHS[n % GLYPHS.len()]
}

#[function_component]
pub fn TabsPage() -> Html {
    let framework = use_framework();
    let count = use_state(|| 3usize);
    let text = use_state(|| Text::Short);
    let selected = use_state(|| 0usize);
    let icons = use_state(|| false);
    let disabled = use_state(|| false);
    let small = use_state(|| false);
    let segmented = use_state(|| false);
    let fill = use_state(|| false);
    let stacked = use_state(|| false);
    let links = use_state(|| false);
    let overflow = use_state(|| false);

    let controls = html! {
        <>
            <Select<usize> label="Tabs" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Select<usize> label="Selected" options={SELECTED} value={*selected} on_change={bind(&selected)} />
            <Toggle label="icons" value={*icons} on_change={bind(&icons)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="small" value={*small} on_change={bind(&small)} />
            <Toggle label="segmented" value={*segmented} on_change={bind(&segmented)} />
            <Toggle label="fill" value={*fill} on_change={bind(&fill)} />
            <Toggle label="stacked" value={*stacked} on_change={bind(&stacked)} />
            <Toggle label="links" value={*links} on_change={bind(&links)} />
            <Toggle label="overflow" value={*overflow} on_change={bind(&overflow)} />
        </>
    };

    let items: Vec<TabItem> = (0..*count)
        .map(|n| {
            let mut item = TabItem::new(format!("tab-{n}"), label(*text, "Tab", n))
                .disabled(*disabled && n == 1);
            if *links {
                let selected = selected.clone();
                item = item
                    .href("#tabs")
                    .onclick(Callback::from(move |e: MouseEvent| {
                        e.prevent_default();
                        selected.set(n);
                    }));
            }
            if *icons {
                item.icon(html! { <Icon glyph={glyph(n)} /> })
            } else {
                item
            }
        })
        .collect();
    let current = (*selected).min(count.saturating_sub(1));
    let on_change = {
        let selected = selected.clone();
        Callback::from(move |value: AttrValue| {
            if let Some(n) = value
                .strip_prefix("tab-")
                .and_then(|n| n.parse::<usize>().ok())
            {
                selected.set(n);
            }
        })
    };

    let mut lets = vec!["let tabs = vec![".to_owned()];
    lets.extend((0..(*count).min(3)).map(|n| {
        let link = if *links {
            ".href(\"#tabs\").onclick(on_click)"
        } else {
            ""
        };
        let then = match (*icons, *disabled && n == 1) {
            (true, true) => {
                format!(
                    ".icon(html! {{ <Icon glyph={{Glyph::{:?}}} /> }}).disabled(true)",
                    glyph(n)
                )
            }
            (true, false) => format!(
                ".icon(html! {{ <Icon glyph={{Glyph::{:?}}} /> }})",
                glyph(n)
            ),
            (false, true) => ".disabled(true)".to_owned(),
            (false, false) => String::new(),
        };
        format!(
            "    TabItem::new(\"tab-{n}\", {:?}){link}{then},",
            label(*text, "Tab", n)
        )
    }));
    if *count > 3 {
        lets.push(format!("    // … {} more", *count - 3));
    }
    lets.push("];".to_owned());
    let el = if *links {
        El::new("LinkTabs")
            .expr("tabs", "tabs")
            .expr("value", format!("Some(\"tab-{current}\".into())"))
            .text("label", "Sections")
            .flag("small", *small)
    } else {
        El::new(if *small { "SubTabs" } else { "Tabs" })
            .expr("tabs", "tabs")
            .expr("value", format!("Some(\"tab-{current}\".into())"))
            .text("label", "Sections")
            .expr("on_change", "on_change")
            .flag("overflow", *overflow)
    };
    let code = snippet_in(
        framework,
        &lets,
        el.flag("segmented", *segmented)
            .flag("fill", *fill)
            .flag("stacked", *stacked),
    );

    let value = (*count > 0).then(|| AttrValue::from(format!("tab-{current}")));
    let sample = match framework {
        Framework::Yew023 => html! {
                if *links {
                    <LinkTabs tabs={items} {value} label="Sections" small={*small}
                        segmented={*segmented} fill={*fill} stacked={*stacked} />
                } else if *small {
                    <SubTabs tabs={items} {value} label="Sections" {on_change}
                        segmented={*segmented} fill={*fill} stacked={*stacked} overflow={*overflow} />
                } else {
                    <Tabs tabs={items} {value} label="Sections" {on_change}
                        segmented={*segmented} fill={*fill} stacked={*stacked} overflow={*overflow} />
                }
        },
        Framework::Leptos08 => {
            let state = TabsShown {
                count: *count,
                text: *text,
                selected: current,
                icons: *icons,
                disabled: *disabled,
                small: *small,
                segmented: *segmented,
                fill: *fill,
                stacked: *stacked,
                links: *links,
                overflow: *overflow,
            };
            html! {
                <Island<TabsShown, usize> {state} on_event={bind(&selected)}
                    view={leptos::tabs as fn(_, _) -> _} />
            }
        }
    };
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Tabs` to switch between views in the same context, `SubTabs` for a \
                   more compact secondary tab bar, or `LinkTabs` when each tab is a router anchor \
                   link (using `TabItem::href`). Pass your items as `Vec<TabItem>`, the active key \
                   in `value`, an accessible `label`, and `on_change` for button-based tabs. Set \
                   `segmented`, `fill`, or `stacked` to adjust presentation; overflowing tabs \
                   scroll horizontally, and keyboard users can move between tabs with the Left and \
                   Right arrow keys, Home, and End. Configure the options below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("tabs(small) → \"{}\"", tabs(*small).to_string()) }
                </code>
                { sample }
                <span class={class::CONTROL_LABEL}>{ "Focus the tab bar with Tab, then move between tabs using the arrow keys, Home, and End." }</span>
            </Demo>
            <p class={class::PROSE}>
                { prose("Set `overflow` when the tabs may not fit their container, such as a side \
                   pane or a phone. The tabs that don't fit move into a menu opened from a last \
                   \"More\" tab, measured against the container rather than the viewport, and \
                   the selected tab always stays in the row. The arrow keys still step across \
                   every tab, bringing a hidden one into the row as it is selected. Drag the \
                   corner of a frame below to see tabs move in and out.") }
            </p>
            <OverflowFrame theme={Theme::Light} />
            <OverflowFrame theme={Theme::Dark} />
        </Stack>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Light,
    Dark,
}

#[derive(Properties, PartialEq)]
struct OverflowFrameProps {
    theme: Theme,
}

/// Six tabs, two with counts, `overflow` in a narrow frame of one theme.
#[function_component]
fn OverflowFrame(props: &OverflowFrameProps) -> Html {
    let value = use_state(|| AttrValue::from("overview"));
    let (theme, scope) = match props.theme {
        Theme::Light => ("light", class::THEME_LIGHT),
        Theme::Dark => ("dark", class::THEME_DARK),
    };
    let counted = |value: &'static str, label: &'static str, n: u32| {
        TabItem::new(value, label).content(html! {
            <>{ label }<Count value={n} /></>
        })
    };
    let items = vec![
        TabItem::new("overview", "Overview"),
        counted("links", "Links & files", 4),
        TabItem::new("work", "Work"),
        counted("history", "History", 27),
        TabItem::new("notes", "Notes"),
        TabItem::new("settings", "Settings"),
    ];
    let on_change = {
        let value = value.clone();
        Callback::from(move |next: AttrValue| value.set(next))
    };
    let sample = match use_framework() {
        Framework::Yew023 => html! {
                <Tabs tabs={items} value={Some((*value).clone())} label={format!("Card, {theme}")}
                    {on_change} overflow={true} />
        },
        Framework::Leptos08 => html! {
            <Island<&'static str, ()> state={theme} on_event={Callback::noop()}
                view={leptos::overflow as fn(_, _) -> _} />
        },
    };
    html! {
        <div class={classes!(class::SCOPE, scope)}>
            <section class={classes!(class::FRAME, class::NARROW)} aria-label={format!("Overflow, {theme}")}>
                <span class={class::FRAME_LABEL}>{ format!("Overflow, {theme} (drag the corner)") }</span>
                { sample }
            </section>
        </div>
    }
}

#[function_component]
pub fn NavListPage() -> Html {
    let framework = use_framework();
    let count = use_state(|| 3usize);
    let text = use_state(|| Text::Short);
    let selected = use_state(|| 0usize);
    let icons = use_state(|| false);
    let disabled = use_state(|| false);
    let links = use_state(|| false);

    let controls = html! {
        <>
            <Select<usize> label="Entries" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Select<usize> label="Current" options={SELECTED} value={*selected} on_change={bind(&selected)} />
            <Toggle label="icons" value={*icons} on_change={bind(&icons)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="links" value={*links} on_change={bind(&links)} />
        </>
    };

    let items: Vec<NavItem> = (0..*count)
        .map(|n| {
            let mut item = NavItem::new(format!("entry-{n}"), label(*text, "Entry", n))
                .disabled(*disabled && n == 1);
            if *links {
                item = item.href("#nav-list");
            }
            if *icons {
                item = item.icon(html! { <Icon glyph={glyph(n)} /> });
            }
            item
        })
        .collect();
    let on_select = {
        let selected = selected.clone();
        Callback::from(move |value: AttrValue| {
            if let Some(n) = value
                .strip_prefix("entry-")
                .and_then(|n| n.parse::<usize>().ok())
            {
                selected.set(n);
            }
        })
    };

    let mut lets = vec!["let items = vec![".to_owned()];
    lets.extend((0..(*count).min(3)).map(|n| {
        let mut then = String::new();
        if *icons {
            then += &format!(
                ".icon(html! {{ <Icon glyph={{Glyph::{:?}}} /> }})",
                glyph(n)
            );
        }
        if *links {
            then += ".href(\"#nav-list\")";
        }
        if *disabled && n == 1 {
            then += ".disabled(true)";
        }
        format!(
            "    NavItem::new(\"entry-{n}\", {:?}){then},",
            label(*text, "Entry", n)
        )
    }));
    if *count > 3 {
        lets.push(format!("    // … {} more", *count - 3));
    }
    lets.push("];".to_owned());
    let code = snippet_in(
        framework,
        &lets,
        El::new("NavList")
            .expr("items", "items")
            .expr(
                "value",
                format!(
                    "Some(\"entry-{}\".into())",
                    (*selected).min(count.saturating_sub(1))
                ),
            )
            .text("label", "Settings")
            .expr("on_select", "on_select"),
    );

    let value =
        (*count > 0).then(|| AttrValue::from(format!("entry-{}", (*selected).min(*count - 1))));
    let sample = match framework {
        Framework::Yew023 => html! {
                <NavList {items} {value} label="Settings" {on_select} />
        },
        Framework::Leptos08 => {
            let state = NavShown {
                count: *count,
                text: *text,
                selected: *selected,
                icons: *icons,
                disabled: *disabled,
                links: *links,
            };
            html! {
                <Island<NavShown, usize> {state} on_event={bind(&selected)}
                    view={leptos::nav_list as fn(_, _) -> _} />
            }
        }
    };
    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `NavList` for sidebar or settings navigation where each entry selects \
                   a view or links to a route. Build entries with `NavItem::new` and optional \
                   `.icon(...)`, `.href(...)`, and `.disabled(...)` builders, then pass `items`, \
                   the current `value`, an accessible `label`, and `on_select`. The active entry \
                   receives `aria-current` and a tinted highlight without changing font weight, \
                   and setting `fold` collapses it for narrow sidebars. Try the controls below and \
                   copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("nav_list() → \"{}\"", nav_list().to_string()) }
                </code>
                { sample }
            </Demo>
        </Stack>
    }
}
