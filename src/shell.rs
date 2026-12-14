//! AppShell and BottomNav: an app's frame, a top bar over a scrolling main,
//! and its section navigation, which is in the bar on a wide screen and a
//! tab bar at the bottom on a narrow one (`style/_shell.scss`).

use crate::testid::with_testid;
use yew::prelude::*;

use crate::l10n::{id, label, use_translator};
use crate::{
    Count, Dismiss, Glyph, Icon, MenuItem, MenuPopup, MenuWidth, PopoverAlign, Side, class,
};

#[derive(Properties, Default, PartialEq)]
pub struct AppShellProps {
    /// What begins the top bar: a back button, the title, a switcher.
    #[prop_or_default]
    pub start: Html,
    /// What ends the top bar: status, an actions menu.
    #[prop_or_default]
    pub end: Html,
    /// The section navigation, usually a [`BottomNav`]: between `start` and
    /// `end` from `$app-shell-breakpoint` up, a tab bar at the bottom below.
    #[prop_or_default]
    pub nav: Html,
    /// The page under the bar, which scrolls.
    #[prop_or_default]
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// An app shell's classes.
pub fn app_shell() -> Classes {
    classes!(class::APP_SHELL)
}

/// An app's frame, `--app-shell-height` (the window's, `100dvh`) high: a
/// top bar of `start`, `nav` and `end` over the page, which scrolls on its
/// own, so the bar and the navigation never move. Below
/// `$app-shell-breakpoint` (`phone`) of its own width, a container query,
/// the bar holds `start` and `end` alone and `nav` is a bar at the bottom.
/// One `nav` element moves by the grid alone, so nothing re-renders and its
/// focus stays where it was.
#[function_component]
pub fn AppShell(props: &AppShellProps) -> Html {
    with_testid(
        html! {
            <div class={classes!(app_shell(), props.class.clone())}>
                <div class={class::APP_SHELL_FRAME}>
                    <header class={class::APP_SHELL_BAR}>
                        <div class={class::APP_SHELL_START}>{ props.start.clone() }</div>
                        <div class={class::APP_SHELL_END}>{ props.end.clone() }</div>
                    </header>
                    <div class={class::APP_SHELL_NAV}>{ props.nav.clone() }</div>
                    <main class={classes!(class::APP_SHELL_MAIN, class::SCROLL_AREA)}>
                        { props.children.clone() }
                    </main>
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

/// One section of a [`BottomNav`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BottomNavItem {
    pub value: AttrValue,
    pub label: AttrValue,
    /// An icon the app supplies, over the label in the bottom bar and
    /// before it in the top bar.
    pub icon: Option<Html>,
    /// A link to this address, which the app's [`Navigate`](crate::Navigate)
    /// follows when it provides one; without one the section is a button.
    pub href: Option<AttrValue>,
    /// What waits in the section, a [`Count`] on it; none is hidden but
    /// keeps its box.
    pub count: Option<u32>,
    /// Stays in the bottom bar. Once one item is pinned, those that are not
    /// are behind the bottom bar's More; the top bar shows them all.
    pub pinned: bool,
}

impl BottomNavItem {
    #[must_use]
    pub fn new(value: impl Into<AttrValue>, label: impl Into<AttrValue>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            href: None,
            count: None,
            pinned: false,
        }
    }

    #[must_use]
    pub fn icon(mut self, icon: Html) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn href(mut self, href: impl Into<AttrValue>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }
}

#[derive(Properties, PartialEq)]
pub struct BottomNavProps {
    pub items: Vec<BottomNavItem>,
    /// The current section's value (`aria-current="page"`).
    #[prop_or_default]
    pub value: Option<AttrValue>,
    /// Called with a section's value when it is pressed (a link's too,
    /// before the app's [`Navigate`](crate::Navigate)).
    #[prop_or_default]
    pub on_select: Callback<AttrValue>,
    /// What the navigation is for (`aria-label` of the `nav`).
    pub label: AttrValue,
    /// The largest count shown whole, above it `max+`.
    #[prop_or(99)]
    pub max: u32,
    /// The name of More, the bottom bar's last item where some items are
    /// [`pinned`](BottomNavItem::pinned), and of the menu it opens; "More"
    /// in the app's language by default.
    #[prop_or_default]
    pub more_label: Option<AttrValue>,
    /// More's icon, [`Glyph::Ellipsis`] by default.
    #[prop_or_default]
    pub more_icon: Option<Html>,
    #[prop_or_default]
    pub class: Classes,
    /// The navigation's test id; More's is it suffixed `-more`, and its
    /// menu's `-more-menu`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl Default for BottomNavProps {
    fn default() -> Self {
        Self {
            items: Default::default(),
            value: Default::default(),
            on_select: Default::default(),
            label: Default::default(),
            max: ::yew::html::IntoPropValue::into_prop_value(99),
            more_label: Default::default(),
            more_icon: Default::default(),
            class: Default::default(),
            testid: Default::default(),
        }
    }
}

/// A bottom navigation's classes.
pub fn bottom_nav() -> Classes {
    classes!(class::BOTTOM_NAV)
}

/// What an item of the bar shows: its icon, its name and its count.
fn content(icon: Html, name: AttrValue, count: Option<u32>, max: u32) -> Html {
    html! {
        <>
            <span class={class::BOTTOM_NAV_ICON} aria-hidden="true">{ icon }</span>
            <span class={class::BOTTOM_NAV_LABEL}>{ name }</span>
            if let Some(count) = count {
                <Count class={class::BOTTOM_NAV_COUNT} value={count} {max} hide_zero=true />
            }
        </>
    }
}

/// The counts of `items` together; none where no item has one.
fn total(items: &[BottomNavItem]) -> Option<u32> {
    items
        .iter()
        .filter_map(|item| item.count)
        .reduce(u32::saturating_add)
}

#[derive(Properties, PartialEq)]
struct MoreProps {
    /// The sections behind it.
    items: Vec<BottomNavItem>,
    value: Option<AttrValue>,
    on_select: Callback<AttrValue>,
    max: u32,
    label: Option<AttrValue>,
    icon: Option<Html>,
    testid: Option<AttrValue>,
}

/// The bottom bar's last item, opening the sections not pinned to it as a
/// menu over the bar. Hidden with the bar (the shell turned wide), it is no
/// anchor any more, which closes the menu.
#[function_component]
fn More(props: &MoreProps) -> Html {
    let opener = use_node_ref();
    let open = use_state_eq(|| false);
    let name = label(
        &use_translator(),
        &props.label,
        id!("sockel-bottom-nav-more"),
    );
    let is_current = |item: &BottomNavItem| props.value.as_ref() == Some(&item.value);
    let current = props.items.iter().any(is_current).then_some("true");
    let icon = props
        .icon
        .clone()
        .unwrap_or_else(|| html! { <Icon glyph={Glyph::Ellipsis} /> });

    let onclick = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    let on_dismiss = {
        let open = open.clone();
        Callback::from(move |_: Dismiss| open.set(false))
    };
    let testid = |suffix: &str| {
        props
            .testid
            .as_ref()
            .map(|t| AttrValue::from(format!("{t}-{suffix}")))
    };

    html! {
        <>
            { with_testid(html! {
                <button ref={opener.clone()} type="button" class={class::BOTTOM_NAV_ITEM}
                    aria-current={current} aria-haspopup="menu" aria-expanded={open.to_string()}
                    {onclick}>
                    { content(icon, name.clone(), total(&props.items), props.max) }
                </button>
            }, testid("more")) }
            <MenuPopup anchor={opener} open={*open} {on_dismiss} side={Side::Above}
                align={PopoverAlign::End} width={MenuWidth::Wide} class={class::TOUCH}
                label={Some(name)} testid={testid("more-menu")}>
                { for props.items.iter().map(|item| {
                    let onclick = {
                        let on_select = props.on_select.clone();
                        let value = item.value.clone();
                        Callback::from(move |_: MouseEvent| on_select.emit(value.clone()))
                    };
                    let end = item.count.map(|count| html! {
                        <Count value={count} max={props.max} hide_zero=true />
                    });
                    html! {
                        <MenuItem key={item.value.to_string()} icon={item.icon.clone()}
                            href={item.href.clone()} current={is_current(item)} {end} {onclick}>
                            { item.label.clone() }
                        </MenuItem>
                    }
                }) }
            </MenuPopup>
        </>
    }
}

/// An app's sections: a row of links or buttons, the current one marked by
/// `aria-current` and by colour, never weight. In an [`AppShell`]'s top bar
/// they sit in a line; below its breakpoint they share the bottom bar
/// evenly, each `--touch-height` at least, icon over label, the count on
/// the icon's corner, clear of the window's safe area.
///
/// Where some items are [`pinned`](BottomNavItem::pinned), the bottom bar
/// holds those and More, which opens the others as a menu. More shows their
/// counts together, and as current when one of them is.
#[function_component]
pub fn BottomNav(props: &BottomNavProps) -> Html {
    let navigate = crate::use_navigate();
    let behind: Vec<_> = if props.items.iter().any(|item| item.pinned) {
        let unpinned = props.items.iter().filter(|item| !item.pinned);
        unpinned.cloned().collect()
    } else {
        Vec::new()
    };
    with_testid(
        html! {
            <nav class={classes!(bottom_nav(), props.class.clone())}
                aria-label={props.label.clone()}>
                <ul class={class::BOTTOM_NAV_ITEMS}>
                    { for props.items.iter().map(|item| {
                        let current = props.value.as_ref() == Some(&item.value);
                        let aria_current = current.then_some("page");
                        let onclick = {
                            let on_select = props.on_select.clone();
                            let value = item.value.clone();
                            Callback::from(move |_: MouseEvent| on_select.emit(value.clone()))
                        };
                        let content = content(
                            item.icon.clone().unwrap_or_default(),
                            item.label.clone(),
                            item.count,
                            props.max,
                        );
                        let fold = (!behind.is_empty() && !item.pinned).then_some(class::FOLD);
                        html! {
                            <li class={classes!(class::BOTTOM_NAV_ENTRY, fold)}>
                                if let Some(href) = item.href.clone() {
                                    <a class={class::BOTTOM_NAV_ITEM} href={href.clone()} aria-current={aria_current}
                                        onclick={crate::navigate::link_click(Some(onclick), Some(&href), navigate.as_ref())}>
                                        { content }
                                    </a>
                                } else {
                                    <button type="button" class={class::BOTTOM_NAV_ITEM}
                                        aria-current={aria_current} {onclick}>
                                        { content }
                                    </button>
                                }
                            </li>
                        }
                    }) }
                    if !behind.is_empty() {
                        <li class={classes!(class::BOTTOM_NAV_ENTRY, class::FOLD_WIDE)}>
                            <More items={behind} value={props.value.clone()}
                                on_select={props.on_select.clone()} max={props.max}
                                label={props.more_label.clone()} icon={props.more_icon.clone()}
                                testid={props.testid.clone()} />
                        </li>
                    }
                </ul>
            </nav>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_nav(value: Option<&str>, items: Vec<BottomNavItem>) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<BottomNav>::with_props(yew::props!(BottomNavProps {
                items: items,
                value: value.map(AttrValue::from),
                label: AttrValue::from("Sections"),
            }))
            .render(),
        )
    }

    #[test]
    fn the_current_section_is_the_page() {
        let html = render_nav(
            Some("b"),
            vec![
                BottomNavItem::new("a", "A").href("/a"),
                BottomNavItem::new("b", "B"),
            ],
        );
        let link = html.split("<a ").nth(1).and_then(|a| a.split('>').next());
        assert!(link.is_some_and(|a| !a.contains("aria-current")), "{html}");
        let button = html
            .split("<button ")
            .nth(1)
            .and_then(|b| b.split('>').next());
        assert!(
            button.is_some_and(|b| b.contains(r#"aria-current="page""#)),
            "{html}"
        );
    }

    #[test]
    fn a_count_shows_only_where_one_is_given() {
        let html = render_nav(
            None,
            vec![
                BottomNavItem::new("a", "A").count(3),
                BottomNavItem::new("b", "B"),
            ],
        );
        assert_eq!(html.matches(class::BOTTOM_NAV_COUNT).count(), 1, "{html}");
        assert!(html.contains(">3<"), "{html}");
    }

    /// The `li`s of the bar: those in both forms, those of the top bar
    /// alone, and More's.
    fn entries(html: &str) -> [Vec<&str>; 3] {
        let of = |classes: String| {
            html.split("<li class=\"")
                .skip(1)
                .filter_map(|li| li.split("</li>").next()?.strip_prefix(&classes))
                .collect()
        };
        [
            of(format!("{}\"", class::BOTTOM_NAV_ENTRY)),
            of(format!("{} {}\"", class::BOTTOM_NAV_ENTRY, class::FOLD)),
            of(format!(
                "{} {}\"",
                class::BOTTOM_NAV_ENTRY,
                class::FOLD_WIDE
            )),
        ]
    }

    #[test]
    fn unpinned_sections_are_behind_more() {
        let html = render_nav(
            Some("a"),
            vec![
                BottomNavItem::new("a", "Alpha").pinned(true),
                BottomNavItem::new("b", "Beta"),
                BottomNavItem::new("c", "Gamma").pinned(true),
                BottomNavItem::new("d", "Delta"),
            ],
        );
        let [both, wide, more] = entries(&html);
        assert!(both.len() == 2 && both[0].contains("Alpha") && both[1].contains("Gamma"));
        assert!(wide.len() == 2 && wide[0].contains("Beta") && wide[1].contains("Delta"));
        assert_eq!(more.len(), 1, "{html}");
        assert!(more[0].contains(">More<"), "{html}");
        assert!(more[0].contains(r#"aria-haspopup="menu""#), "{html}");
        assert!(!more[0].contains("aria-current"), "{html}");
        assert!(!more[0].contains(class::BOTTOM_NAV_COUNT), "{html}");
    }

    #[test]
    fn no_more_where_none_or_all_are_pinned() {
        for pinned in [false, true] {
            let items = ["a", "b"].map(|v| BottomNavItem::new(v, v).pinned(pinned));
            let html = render_nav(None, items.to_vec());
            let [both, wide, more] = entries(&html);
            assert_eq!([both.len(), wide.len(), more.len()], [2, 0, 0], "{html}");
        }
    }

    #[test]
    fn more_is_current_when_the_current_section_is_behind_it() {
        let html = render_nav(
            Some("b"),
            vec![
                BottomNavItem::new("a", "A").pinned(true),
                BottomNavItem::new("b", "B"),
            ],
        );
        let [both, wide, more] = entries(&html);
        assert!(!both[0].contains("aria-current"), "{html}");
        assert!(wide[0].contains(r#"aria-current="page""#), "{html}");
        assert!(more[0].contains(r#"aria-current="true""#), "{html}");
    }

    #[test]
    fn more_counts_what_is_behind_it() {
        let more = |counts: &[u32]| {
            let mut items = vec![BottomNavItem::new("a", "A").pinned(true).count(7)];
            items.extend(
                counts
                    .iter()
                    .enumerate()
                    .map(|(n, &count)| BottomNavItem::new(n.to_string(), "Behind").count(count)),
            );
            let html = render_nav(None, items);
            entries(&html)[2].concat()
        };
        assert!(more(&[3, 0, 2]).contains(">5<"));
        assert!(more(&[60, 60]).contains(">99+<"));
        assert!(more(&[u32::MAX, 1]).contains(">99+<"));
        let none = more(&[0, 0]);
        assert!(none.contains(class::BOTTOM_NAV_COUNT), "{none}");
        assert!(none.contains(class::HIDDEN), "{none}");
    }

    #[test]
    fn more_takes_a_name_and_an_icon() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<BottomNav>::with_props(yew::props!(BottomNavProps {
                items: vec![
                    BottomNavItem::new("a", "A").pinned(true),
                    BottomNavItem::new("b", "B"),
                ],
                label: AttrValue::from("Sections"),
                more_label: Some(AttrValue::from("The rest")),
                more_icon: Some(html! { <i id="dots" /> }),
                testid: Some(AttrValue::from("nav")),
            }))
            .render(),
        );
        let more = entries(&html)[2].concat();
        assert!(more.contains(">The rest<"), "{html}");
        assert!(more.contains(r#"id="dots""#), "{html}");
        assert!(
            more.contains(&format!("{}=\"nav-more\"", crate::testid::ATTR)),
            "{html}"
        );
    }

    #[test]
    fn a_shell_puts_its_nav_beside_the_bar_and_the_page_under_it() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<AppShell>::with_props(yew::props!(AppShellProps {
                start: html! { "Title" },
                nav: html! { "Nav" },
                children: html! { "Page" },
            }))
            .render(),
        );
        let bar = html.find(class::APP_SHELL_BAR).expect("a bar");
        let nav = html.find(class::APP_SHELL_NAV).expect("a nav");
        let main = html.find("<main").expect("a main");
        assert!(bar < nav && nav < main, "{html}");
    }
}
