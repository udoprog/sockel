//! AppShell and BottomNav: an app's frame, a top bar over a scrolling main,
//! and its section navigation, which is in the bar on a wide screen and a
//! tab bar at the bottom on a narrow one (`style/_shell.scss`).

use std::ops::Not;

use crate::testid::with_testid;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    Element, HtmlElement, MutationObserver, MutationObserverInit, NodeList, ResizeObserver,
};
use yew::prelude::*;

use crate::l10n::{id, label, use_translator};
use crate::overflow::{Room, pixels, use_room};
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
    /// Never goes behind More. Once one item is pinned, the bottom bar holds
    /// the pinned ones and More alone; the top bar shows as many of the
    /// others too as it has room for.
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
    /// The name of More, the last item where some sections are behind it, and
    /// of the menu it opens; "More" in the app's language by default.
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

/// How far a section's width may be off between two measurements.
const SLACK: f64 = 0.02;

/// Kept free in the bar, more than the widths' rounding adds up to.
const SPARE: f64 = 0.25;

/// What each item keeps in a top bar too narrow even for those that never go
/// behind More: its icon and the start of its name.
const LEAST: f64 = 64.0;

/// A `style` put on elements that have none, gone when dropped: what is
/// measured in between is never painted.
struct Probe(Vec<Element>);

impl Probe {
    fn style(&mut self, element: &Element, style: &str) {
        _ = element.set_attribute("style", style);
        self.0.push(element.clone());
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        for element in &self.0 {
            _ = element.remove_attribute("style");
        }
    }
}

fn elements(list: &NodeList) -> Vec<Element> {
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into().ok())
        .collect()
}

fn width(element: &Element) -> f64 {
    element.get_bounding_client_rect().width()
}

/// A [`BottomNav`] in an [`AppShell`], and what its room depends on.
#[derive(Clone, PartialEq)]
struct Bar {
    nav: Element,
    frame: Element,
    slot: Element,
    /// The shell's `start` and `end`.
    sides: Vec<Element>,
    list: Element,
    /// The sections' entries, then More's where there is one.
    entries: Vec<Element>,
}

impl Bar {
    fn of(nav: &Element) -> Option<Self> {
        let closest = |class: &str| nav.closest(&format!(".{class}")).ok().flatten();
        let frame = closest(class::APP_SHELL_FRAME)?;
        let sides = format!(
            ":scope > * > :is(.{}, .{})",
            class::APP_SHELL_START,
            class::APP_SHELL_END
        );
        let list = nav.first_element_child()?;
        Some(Self {
            nav: nav.clone(),
            slot: closest(class::APP_SHELL_NAV)?,
            sides: elements(&frame.query_selector_all(&sides).ok()?),
            entries: elements(&list.query_selector_all(":scope > li").ok()?),
            frame,
            list,
        })
    }

    /// What its first `count` entries, the sections, have room for; none
    /// where the navigation is not in the top bar but at the bottom.
    ///
    /// The sections stay in the middle of the bar, so each side keeps the
    /// room the wider of `start` and `end` needs: what is left of it with no
    /// width to fill, as a title there may still be cut short. Everything is
    /// measured as if no section had any room, so nothing depends on which
    /// of them show.
    fn room(&self, count: usize) -> Option<Room> {
        let window = web_sys::window()?;
        let style = |element: &Element| window.get_computed_style(element).ok().flatten();

        // `start`, `nav` and `end` side by side: the top bar.
        let columns = style(&self.frame)?
            .get_property_value("grid-template-columns")
            .ok()?;
        if columns.split_whitespace().count() != 3 {
            return None;
        }
        let gap = pixels(&style(&self.list)?, "column-gap");
        let paddings: Vec<f64> = self
            .sides
            .iter()
            .filter_map(style)
            .map(|s| pixels(&s, "padding-left") + pixels(&s, "padding-right"))
            .collect();

        let mut probe = Probe(Vec::new());
        for side in &self.sides {
            probe.style(
                side,
                "max-width: 0; padding: 0; justify-content: flex-start",
            );
        }
        probe.style(&self.list, "width: 0");
        for entry in &self.entries {
            probe.style(entry, "flex: none; width: max-content");
        }

        let side = self
            .sides
            .iter()
            .zip(paddings)
            .map(|(side, padding)| (f64::from(side.scroll_width()), padding))
            .filter(|(content, _)| *content > 0.0)
            .map(|(content, padding)| content + padding)
            .fold(0.0, f64::max);
        let beside = width(&self.slot) - width(&self.nav);
        Some(Room {
            items: self.entries.iter().take(count).map(width).collect(),
            gap,
            more: self.entries.get(count).map_or(0.0, width),
            inside: width(&self.frame) - 2.0 * side - beside - SPARE,
            slack: SLACK,
        })
    }
}

/// Calls back when a [`Bar`] or what is in it changes size.
struct Watch {
    bar: Bar,
    resizes: ResizeObserver,
    changes: MutationObserver,
    _callback: Closure<dyn FnMut()>,
}

impl Watch {
    fn new(bar: Bar, changed: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::<dyn FnMut()>::new(changed);
        let function = callback.as_ref().unchecked_ref();
        let resizes = ResizeObserver::new(function).ok()?;
        resizes.observe(&bar.frame);
        // A font that loads.
        for entry in &bar.entries {
            resizes.observe(entry);
        }
        // `start` and `end` keep their boxes whatever is in them.
        let changes = MutationObserver::new(function).ok()?;
        let init = MutationObserverInit::new();
        init.set_child_list(true);
        init.set_subtree(true);
        init.set_character_data(true);
        init.set_attribute_filter(&web_sys::js_sys::Array::of1(&"class".into()));
        for side in &bar.sides {
            changes.observe_with_options(side, &init).ok()?;
        }
        Some(Self {
            bar,
            resizes,
            changes,
            _callback: callback,
        })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.resizes.disconnect();
        self.changes.disconnect();
    }
}

/// What `nav`'s `count` sections have room for in an [`AppShell`]'s top bar;
/// none at the bottom, outside a shell and until it is measured, which is
/// before the first paint. Measured again before the paint of any change.
#[hook]
fn use_bar_room(nav: &NodeRef, count: usize) -> Option<Room> {
    let again = use_force_update();
    let watch = use_mut_ref(|| None::<Watch>);

    {
        let (nav, watch) = (nav.clone(), watch.clone());
        use_effect(move || {
            let bar = nav.cast::<Element>().and_then(|nav| Bar::of(&nav));
            let mut watch = watch.borrow_mut();
            if watch.as_ref().map(|w| &w.bar) != bar.as_ref() {
                *watch = bar.and_then(|bar| Watch::new(bar, move || again.force_update()));
            }
        });
    }

    use_effect_with((), move |()| {
        move || {
            watch.borrow_mut().take();
        }
    });

    let nav = nav.clone();
    use_room(move || Bar::of(&nav.cast::<Element>()?)?.room(count))
}

fn is_shown(element: &Element) -> bool {
    let visibility = web_sys::window()
        .and_then(|w| w.get_computed_style(element).ok().flatten())
        .and_then(|s| s.get_property_value("visibility").ok());
    element.get_client_rects().length() > 0 && visibility.is_some_and(|v| v == "visible")
}

/// Gives the focus of an entry of the bar that went out of it to the last
/// one still there: More when it is a section's, else the last section.
fn move_focus(from: &Element) {
    let Ok(Some(entry)) = from.closest(&format!(".{}", class::BOTTOM_NAV_ENTRY)) else {
        return;
    };
    if is_shown(&entry) {
        return;
    }
    let Some(list) = entry.parent_element() else {
        return;
    };
    let Ok(entries) = list.query_selector_all(":scope > li") else {
        return;
    };
    let item = elements(&entries)
        .into_iter()
        .rfind(is_shown)
        .and_then(|e| e.first_element_child())
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());
    if let Some(item) = item {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        _ = item.focus_with_options(&options);
    }
}

/// Where More is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    TopBar,
    BottomBar,
    /// Nothing is behind it.
    Gone,
}

#[derive(Properties, PartialEq)]
struct MoreProps {
    place: Place,
    /// The sections behind it.
    items: Vec<BottomNavItem>,
    /// Whether any section that may go behind it has a count, whose room it
    /// then keeps, so it is as wide whatever is behind it.
    counted: bool,
    value: Option<AttrValue>,
    on_select: Callback<AttrValue>,
    max: u32,
    label: Option<AttrValue>,
    icon: Option<Html>,
    testid: Option<AttrValue>,
}

/// The bar's last item, opening the sections out of it as a menu. The menu
/// closes when More goes or the navigation moves to the other bar.
#[function_component]
fn More(props: &MoreProps) -> Html {
    let opener = use_node_ref();
    // Where More was as the menu opened, which closes as soon as it is not.
    let opened = use_state_eq(|| None::<Place>);
    let open = *opened == Some(props.place);
    {
        let (opener, opened) = (opener.clone(), opened.clone());
        use_effect_with(props.place, move |place| {
            if opened.is_some() {
                opened.set(None);
                if *place == Place::Gone
                    && crate::popover::focus_lost()
                    && let Some(opener) = opener.cast::<Element>()
                {
                    move_focus(&opener);
                }
            }
        });
    }
    let bottom = props.place == Place::BottomBar;
    let count = total(&props.items).or(props.counted.then_some(0));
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
        let opened = opened.clone();
        let next = (!open).then_some(props.place);
        Callback::from(move |_: MouseEvent| opened.set(next))
    };
    let on_dismiss = {
        let opened = opened.clone();
        Callback::from(move |_: Dismiss| opened.set(None))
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
                    { content(icon, name.clone(), count, props.max) }
                </button>
            }, testid("more")) }
            <MenuPopup anchor={opener} {open} {on_dismiss}
                side={if bottom { Side::Above } else { Side::Below }}
                align={PopoverAlign::End} width={MenuWidth::Wide}
                class={classes!(bottom.then_some(class::TOUCH))}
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
/// they sit in a line, as many as fit with whole names; below its breakpoint
/// they share the bottom bar evenly, each `--touch-height` at least, icon
/// over label, the count on the icon's corner, clear of the window's safe
/// area.
///
/// The sections out of the bar are behind More, its last item, which opens
/// them as a menu. More shows their counts together, and as current when one
/// of them is. In the top bar the last sections go first, for the room that
/// `start` and `end` leave, and the [`pinned`](BottomNavItem::pinned) never:
/// where not even those fit, their names are cut short. The bottom bar holds
/// the pinned ones alone, and all of them, without More, where none is
/// pinned.
#[function_component]
pub fn BottomNav(props: &BottomNavProps) -> Html {
    let navigate = crate::use_navigate();
    let nav = use_node_ref();
    let room = use_bar_room(&nav, props.items.len());

    let pinned: Vec<bool> = props.items.iter().map(|item| item.pinned).collect();
    let all = pinned.iter().all(|pinned| *pinned);
    let folds = !all && pinned.contains(&true);
    let shown = match &room {
        Some(room) => room.fit(&pinned),
        None => vec![true; pinned.len()],
    };
    // While they fit, no rounding cuts a name, nor does any change size as
    // another goes.
    let holds = room.as_ref().is_some_and(|room| room.holds(&shown));
    let fixed = holds.then_some(class::FIXED);
    // Else they share the room there is, their names cut short.
    let style = room.as_ref().filter(|_| !holds).map(|room| {
        let items = shown.iter().filter(|shown| **shown).count();
        let items = items.saturating_add(usize::from(shown.contains(&false)));
        format!("max-width: {}px", room.inside.max(LEAST * items as f64))
    });
    let place = match &room {
        Some(_) if shown.contains(&false) => Place::TopBar,
        None if folds => Place::BottomBar,
        _ => Place::Gone,
    };
    let in_bar = match place {
        Place::BottomBar => &pinned,
        Place::TopBar | Place::Gone => &shown,
    };
    let mut unpinned = props.items.iter().filter(|item| !item.pinned);
    let counted = unpinned.any(|item| item.count.is_some());
    let behind: Vec<_> = props
        .items
        .iter()
        .zip(in_bar)
        .filter(|(_, in_bar)| !**in_bar)
        .map(|(item, _)| item.clone())
        .collect();

    use_effect_with((shown.clone(), place), |_| {
        let document = web_sys::window().and_then(|w| w.document());
        if let Some(focused) = document.and_then(|d| d.active_element()) {
            move_focus(&focused);
        }
    });

    with_testid(
        html! {
            <nav ref={nav} class={classes!(bottom_nav(), props.class.clone())} {style}
                aria-label={props.label.clone()}>
                <ul class={class::BOTTOM_NAV_ITEMS}>
                    { for props.items.iter().zip(&shown).map(|(item, shown)| {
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
                        let fold = (folds && !item.pinned).then_some(class::FOLD);
                        let fold_wide = shown.not().then_some(class::FOLD_WIDE);
                        html! {
                            <li class={classes!(class::BOTTOM_NAV_ENTRY, fold, fold_wide, fixed)}>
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
                    if !all {
                        <li class={classes!(
                            class::BOTTOM_NAV_ENTRY,
                            folds.not().then_some(class::FOLD),
                            (place != Place::TopBar).then_some(class::FOLD_WIDE),
                            fixed
                        )}>
                            <More {place} items={behind} {counted} value={props.value.clone()}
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
        let [both, ..] = entries(&html);
        assert!(both[0].contains(class::BOTTOM_NAV_COUNT), "{html}");
        assert!(!both[1].contains(class::BOTTOM_NAV_COUNT), "{html}");
        assert_eq!(html.matches(">3<").count(), 1, "{html}");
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
    fn no_more_where_all_are_pinned() {
        let items = ["a", "b"].map(|v| BottomNavItem::new(v, v).pinned(true));
        let html = render_nav(None, items.to_vec());
        let [both, wide, more] = entries(&html);
        assert_eq!([both.len(), wide.len(), more.len()], [2, 0, 0], "{html}");
        assert!(!html.contains("aria-haspopup"), "{html}");
    }

    #[test]
    fn more_is_out_of_both_bars_where_none_is_pinned_until_measured() {
        let items = ["a", "b"].map(|v| BottomNavItem::new(v, v));
        let html = render_nav(None, items.to_vec());
        let [both, wide, more] = entries(&html);
        assert_eq!([both.len(), wide.len(), more.len()], [2, 0, 0], "{html}");
        let out = format!(
            "<li class=\"{} {} {}\"",
            class::BOTTOM_NAV_ENTRY,
            class::FOLD,
            class::FOLD_WIDE
        );
        assert_eq!(html.matches(&out).count(), 1, "{html}");
        assert_eq!(html.matches("aria-haspopup").count(), 1, "{html}");
    }

    #[test]
    fn more_keeps_the_room_of_a_count_whatever_is_behind_it() {
        let more = |items: Vec<BottomNavItem>| {
            let html = futures::executor::block_on(
                yew::LocalServerRenderer::<More>::with_props(yew::props!(MoreProps {
                    place: Place::TopBar,
                    items: items,
                    counted: true,
                    value: None::<AttrValue>,
                    on_select: Callback::noop(),
                    max: 99u32,
                    label: None::<AttrValue>,
                    icon: None::<Html>,
                    testid: None::<AttrValue>,
                }))
                .render(),
            );
            assert!(html.contains(class::BOTTOM_NAV_COUNT), "{html}");
            html
        };
        assert!(more(vec![BottomNavItem::new("a", "A")]).contains(class::HIDDEN));
        assert!(more(vec![BottomNavItem::new("a", "A").count(4)]).contains(">4<"));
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
