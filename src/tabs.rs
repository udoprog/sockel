//! Tabs, SubTabs and LinkTabs (`style/_tabs.scss`).

use crate::class;
use crate::roving::{self, Arrows};
use crate::testid::with_testid;
use web_sys::wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

/// One tab of [`Tabs`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TabItem {
    pub value: AttrValue,
    pub label: AttrValue,
    /// An icon the app supplies, before the label; hidden on a phone.
    pub icon: Option<Html>,
    pub disabled: bool,
    /// Extra classes on the tab.
    pub class: Classes,
    /// The tab's `data-testid`.
    pub testid: Option<AttrValue>,
    /// A tip (`data-tip`) that also names the tab (`aria-label`): for a tab
    /// whose label is an icon.
    pub tip: Option<AttrValue>,
    /// Markup for the label where text is not enough (a flag, a mark); the
    /// `label` is then the tab's accessible name. Not hidden on a phone.
    pub content: Option<Html>,
    /// Markup right after the tab, in the tab list: a control that belongs
    /// to the tab (a remove cross), not itself a tab.
    pub after: Option<Html>,
    /// Below the phone breakpoint, `after` shows only while its tab is
    /// selected (a remove cross for the open tab alone).
    pub after_selected_only: bool,
    /// The tab's content is refused (`aria-invalid`), and the tab shows it
    /// in `--danger`.
    pub invalid: bool,
    /// The address a [`LinkTabs`] tab links to, which the app's
    /// [`Navigate`](crate::Navigate) follows when it provides one.
    pub href: Option<AttrValue>,
    /// Called on a click of a [`LinkTabs`] tab, before the browser or the
    /// app's [`Navigate`](crate::Navigate) follows it; preventing the
    /// default keeps it where it is.
    pub onclick: Option<Callback<MouseEvent>>,
}

impl TabItem {
    #[must_use]
    pub fn new(value: impl Into<AttrValue>, label: impl Into<AttrValue>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            class: Classes::new(),
            testid: None,
            tip: None,
            content: None,
            after: None,
            after_selected_only: false,
            invalid: false,
            href: None,
            onclick: None,
        }
    }

    #[must_use]
    pub fn icon(mut self, icon: Html) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<Classes>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<AttrValue>) -> Self {
        self.testid = Some(testid.into());
        self
    }

    #[must_use]
    pub fn tip(mut self, tip: impl Into<AttrValue>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    #[must_use]
    pub fn content(mut self, content: Html) -> Self {
        self.content = Some(content);
        self
    }

    #[must_use]
    pub fn after(mut self, after: Html) -> Self {
        self.after = Some(after);
        self
    }

    #[must_use]
    pub fn after_selected_only(mut self, only: bool) -> Self {
        self.after_selected_only = only;
        self
    }

    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    #[must_use]
    pub fn href(mut self, href: impl Into<AttrValue>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn onclick(mut self, onclick: Callback<MouseEvent>) -> Self {
        self.onclick = Some(onclick);
        self
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct TabsProps {
    #[prop_or_default]
    pub class: Classes,
    pub tabs: Vec<TabItem>,
    /// The selected tab's value; none selected when it matches no tab.
    #[prop_or_default]
    pub value: Option<AttrValue>,
    /// Called with the newly selected value, by click or arrow key.
    pub on_change: Callback<AttrValue>,
    /// What the tabs switch between (`aria-label` of the tablist).
    pub label: AttrValue,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// Segmented: the tabs sit on a sunken track and the selected one is its
    /// thumb, instead of an underline; the look Choice has.
    #[prop_or_default]
    pub segmented: bool,
    /// The list spans its container and the tabs share its width equally.
    #[prop_or_default]
    pub fill: bool,
    /// Stacked, a bar: each tab's icon over its one-line label, every tab the
    /// same width and the bar spanning its container (`STACKED`).
    #[prop_or_default]
    pub stacked: bool,
    /// The list spans its container, and the tabs past its width move into
    /// a menu opened from a last "More" tab, the selected tab always kept in
    /// the row; the arrows still step across every tab. A hidden tab's
    /// `after` goes with it. Needs the `menu` feature; with `fill` or
    /// `stacked`, which share the width out, it does nothing.
    #[prop_or_default]
    pub overflow: bool,
}

/// The props of [`LinkTabs`].
#[derive(Properties, Default, PartialEq)]
pub struct LinkTabsProps {
    #[prop_or_default]
    pub class: Classes,
    /// The tabs, each with its `href`.
    pub tabs: Vec<TabItem>,
    /// The current tab's value (`aria-current="page"`).
    #[prop_or_default]
    pub value: Option<AttrValue>,
    /// Where the tabs lead (`aria-label` of the `nav`).
    pub label: AttrValue,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub segmented: bool,
    #[prop_or_default]
    pub fill: bool,
    /// Stacked, as for [`TabsProps`].
    #[prop_or_default]
    pub stacked: bool,
    /// At the small control height, as [`SubTabs`].
    #[prop_or_default]
    pub small: bool,
}

/// A tab list's classes: `tabs`, and `small` for the smaller variant.
pub fn tabs(small: bool) -> Classes {
    classes!(class::TABS, small.then_some(class::SMALL))
}

fn list(
    small: bool,
    segmented: bool,
    fill: bool,
    stacked: bool,
    overflow: bool,
    class: &Classes,
) -> Classes {
    classes!(
        tabs(small),
        segmented.then_some(class::SEGMENTED),
        fill.then_some(class::FILL),
        stacked.then_some(class::STACKED),
        overflow.then_some(class::OVERFLOW),
        class.clone()
    )
}

fn face(tab: &TabItem, stacked: bool) -> Html {
    let stacked = stacked.then_some(class::STACKED);
    html! {
        <>
            { for tab.icon.clone().map(|icon| html! {
                <span class={classes!(class::TAB_ICON, stacked)} aria-hidden="true">{ icon }</span>
            }) }
            <span class={classes!(class::TAB_LABEL, stacked)}>
                { match &tab.content {
                    Some(content) => content.clone(),
                    None => html! { { tab.label.clone() } },
                } }
            </span>
        </>
    }
}

/// The markup after a tab: bare, or when `after_selected_only` in a
/// `tab-after` span that a phone hides unless the tab is `selected`.
fn after(tab: &TabItem, selected: bool) -> Html {
    match (&tab.after, tab.after_selected_only) {
        (Some(after), true) => html! {
            <span class={class::TAB_AFTER} data-selected={selected.to_string()}>{ after.clone() }</span>
        },
        (after, _) => after.clone().unwrap_or_default(),
    }
}

fn name(tab: &TabItem) -> Option<AttrValue> {
    tab.tip
        .clone()
        .or_else(|| tab.content.as_ref().map(|_| tab.label.clone()))
}

fn disabled(tabs: &[TabItem]) -> Vec<bool> {
    tabs.iter().map(|t| t.disabled).collect()
}

fn selected(tabs: &[TabItem], value: Option<&AttrValue>) -> Option<usize> {
    tabs.iter().position(|t| Some(&t.value) == value)
}

/// Where to set a scroll offset `scroll` of a bar `view` wide so that the
/// span from `start` to `end` (in the bar's content) shows, or none when it
/// already does. A span wider than the bar shows its start.
fn reveal(start: f64, end: f64, scroll: f64, view: f64) -> Option<f64> {
    if start < scroll || end - start > view {
        Some(start)
    } else if end > scroll + view {
        Some(end - view)
    } else {
        None
    }
}

/// Scrolls the list's own bar, never the page, to the selected tab (marked by
/// `selector`) when it first draws and whenever `selected` changes.
#[hook]
fn use_reveal_selected(selected: Option<usize>, selector: &'static str) -> NodeRef {
    let list = use_node_ref();

    {
        let list = list.clone();

        use_effect_with(selected, move |selected| {
            if selected.is_some()
                && let Some(list) = list.cast::<web_sys::Element>()
                && let Ok(Some(tab)) = list.query_selector(selector)
            {
                let bar = list.get_bounding_client_rect();
                let rect = tab.get_bounding_client_rect();
                let scroll = f64::from(list.scroll_left());
                let start = rect.left() - bar.left() - f64::from(list.client_left()) + scroll;
                let view = f64::from(list.client_width());

                if let Some(to) = reveal(start, start + rect.width(), scroll, view) {
                    list.set_scroll_left(to.round() as i32);
                }
            }
        });
    }

    list
}

const SELECTED_TAB: &str = "[role=tab][aria-selected=true]";

/// How far apart two widths may be and still count as the same, so a
/// rounding never flips a tab in and out of the row.
const SLACK: f64 = 0.5;

/// What an overflowing list measured: each tab's own width, the gap
/// between them, the "More" tab's width and the width inside the list.
#[derive(Clone, Debug, Default, PartialEq)]
struct Room {
    tabs: Vec<f64>,
    gap: f64,
    more: f64,
    inside: f64,
}

impl Room {
    fn near(&self, other: &Room) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() < SLACK;
        self.tabs.len() == other.tabs.len()
            && self.tabs.iter().zip(&other.tabs).all(|(a, b)| near(*a, *b))
            && near(self.gap, other.gap)
            && near(self.more, other.more)
            && near(self.inside, other.inside)
    }
}

/// Which tabs show in the row: every one when they all fit `inside`, else
/// the selected one and as many from the start as fit beside it and the
/// "More" tab, `more` wide.
fn fit(widths: &[f64], gap: f64, more: f64, inside: f64, selected: Option<usize>) -> Vec<bool> {
    let gaps = gap * widths.len().saturating_sub(1) as f64;
    if widths.iter().sum::<f64>() + gaps <= inside + SLACK {
        return vec![true; widths.len()];
    }
    let mut shown = vec![false; widths.len()];
    let mut used = more;
    if let Some(width) = selected.and_then(|s| widths.get(s)) {
        used += gap + width;
    }
    for (i, width) in widths.iter().enumerate() {
        if Some(i) == selected {
            continue;
        }
        if used + gap + width > inside + SLACK {
            break;
        }
        used += gap + width;
        if let Some(shown) = shown.get_mut(i) {
            *shown = true;
        }
    }
    if let Some(shown) = selected.and_then(|s| shown.get_mut(s)) {
        *shown = true;
    }
    shown
}

/// A length in pixels as computed style gives it, `0.0` for anything else.
fn pixels(style: &web_sys::CssStyleDeclaration, name: &str) -> f64 {
    style
        .get_property_value(name)
        .ok()
        .and_then(|v| v.strip_suffix("px").and_then(|v| v.trim().parse().ok()))
        .unwrap_or(0.0)
}

fn measure(list: &Element) -> Option<Room> {
    let style = web_sys::window()?.get_computed_style(list).ok()??;
    let width = |node: web_sys::Node| {
        node.dyn_into::<Element>()
            .map_or(0.0, |e| e.get_bounding_client_rect().width())
    };
    let tabs = list.query_selector_all(":scope > [role=tab]").ok()?;
    let more = list
        .query_selector(&format!(":scope > .{}", class::TAB_MORE))
        .ok()
        .flatten()
        .map_or(0.0, |e| width(e.into()));
    let edges = [
        "padding-left",
        "padding-right",
        "border-left-width",
        "border-right-width",
    ];
    Some(Room {
        tabs: (0..tabs.length())
            .filter_map(|i| tabs.item(i))
            .map(width)
            .collect(),
        gap: pixels(&style, "column-gap"),
        more,
        inside: list.get_bounding_client_rect().width()
            - edges.iter().map(|e| pixels(&style, e)).sum::<f64>(),
    })
}

/// For an overflowing list (`on`), which of `count` tabs show in the row,
/// measured after every render and on every resize; all of them until the
/// first measurement, which comes before the first paint.
#[hook]
fn use_overflow(on: bool, list: &NodeRef, count: usize, selected: Option<usize>) -> Vec<bool> {
    let room = use_state(|| None::<Room>);
    let unobserved = use_node_ref();
    crate::size::use_width(if on { list } else { &unobserved });

    {
        let room = room.clone();
        let list = list.clone();
        use_effect(move || {
            if on
                && let Some(measured) = list.cast::<Element>().and_then(|l| measure(&l))
                && !room.as_ref().is_some_and(|r| r.near(&measured))
            {
                room.set(Some(measured));
            }
        });
    }

    match room.as_ref() {
        Some(room) if on && room.tabs.len() == count => {
            fit(&room.tabs, room.gap, room.more, room.inside, selected)
        }
        _ => vec![true; count],
    }
}

/// Gives focus to the selected tab once it is `pending`'s: a tab chosen by
/// key or from the menu while out of the row, so not focusable when chosen.
#[hook]
fn use_focus_chosen(
    list: &NodeRef,
    value: Option<AttrValue>,
) -> std::rc::Rc<std::cell::RefCell<Option<AttrValue>>> {
    let pending = use_mut_ref(|| None::<AttrValue>);

    {
        let (list, pending) = (list.clone(), pending.clone());
        use_effect_with(value, move |value| {
            let chosen = pending.borrow_mut().take();
            if chosen.is_some()
                && chosen == *value
                && let Some(tab) = list
                    .cast::<Element>()
                    .and_then(|l| l.query_selector(SELECTED_TAB).ok().flatten())
                    .and_then(|t| t.dyn_into::<HtmlElement>().ok())
            {
                _ = tab.focus();
            }
        });
    }

    pending
}

#[hook]
fn use_tab_list(props: &TabsProps, small: bool) -> Html {
    let selected = selected(&props.tabs, props.value.as_ref());
    let list_ref = use_reveal_selected(selected, SELECTED_TAB);
    let overflow = props.overflow && cfg!(feature = "menu") && !props.fill && !props.stacked;
    let shown = use_overflow(overflow, &list_ref, props.tabs.len(), selected);
    let pending = use_focus_chosen(&list_ref, props.value.clone());

    let off = disabled(&props.tabs);
    let stop = roving::stop(&off, selected);

    let choose = {
        let on_change = props.on_change.clone();
        Callback::from(move |value: AttrValue| {
            if overflow {
                *pending.borrow_mut() = Some(value.clone());
            }
            on_change.emit(value);
        })
    };

    let onkeydown = {
        let choose = choose.clone();
        let tabs = props.tabs.clone();
        Callback::from(move |e: KeyboardEvent| {
            let off = disabled(&tabs);
            if let Some(tab) = roving::keydown(&e, "tablist", "tab", &off, stop, Arrows::Horizontal)
                .and_then(|next| tabs.get(next))
            {
                choose.emit(tab.value.clone());
            }
        })
    };

    with_testid(
        html! {
            <div ref={list_ref} role="tablist" class={list(small, props.segmented, props.fill, props.stacked, overflow, &props.class)}
                aria-label={props.label.clone()}
                {onkeydown}>
                { for props.tabs.iter().enumerate().map(|(i, tab)| {
                    let selected = props.value.as_ref() == Some(&tab.value);
                    let shown = shown.get(i).copied().unwrap_or(true);
                    let onclick = {
                        let on_change = props.on_change.clone();
                        let value = tab.value.clone();
                        Callback::from(move |_: MouseEvent| on_change.emit(value.clone()))
                    };
                    html! {
                        <>
                        { with_testid(html! { <button type="button" role="tab" class={classes!(class::TAB, props.stacked.then_some(class::STACKED), tab.invalid.then_some(class::INVALID), (!shown).then_some(class::OVERFLOWED), tab.class.clone())}
                            aria-selected={selected.to_string()}
                            aria-invalid={tab.invalid.then_some("true")}
                            aria-label={name(tab)}
                            data-tip={tab.tip.clone()}
                            data-value={tab.value.clone()}
                            tabindex={if stop == Some(i) && shown { "0" } else { "-1" }}
                            disabled={tab.disabled}
                            {onclick}>
                            { face(tab, props.stacked) }
                        </button> }, tab.testid.clone()) }
                        if shown {
                            { after(tab, selected) }
                        }
                        </>
                    }
                }) }
                if overflow {
                    { more(&props.tabs, &shown, choose, props.testid.as_ref()) }
                }
            </div>
        },
        props.testid.clone(),
    )
}

/// The "More" tab and its menu of the tabs out of the row; itself out of
/// the row, but measured, while every tab fits.
#[cfg(feature = "menu")]
fn more(
    tabs: &[TabItem],
    shown: &[bool],
    on_pick: Callback<AttrValue>,
    testid: Option<&AttrValue>,
) -> Html {
    let hidden: Vec<TabItem> = tabs
        .iter()
        .zip(shown)
        .filter(|(_, shown)| !**shown)
        .map(|(tab, _)| tab.clone())
        .collect();
    html! {
        <More {hidden} {on_pick} testid={testid.cloned()} />
    }
}

#[cfg(not(feature = "menu"))]
fn more(_: &[TabItem], _: &[bool], _: Callback<AttrValue>, _: Option<&AttrValue>) -> Html {
    Html::default()
}

#[cfg(feature = "menu")]
#[derive(Properties, PartialEq)]
struct MoreProps {
    hidden: Vec<TabItem>,
    on_pick: Callback<AttrValue>,
    testid: Option<AttrValue>,
}

#[cfg(feature = "menu")]
#[function_component]
fn More(props: &MoreProps) -> Html {
    use crate::l10n::{Say, id, use_translator};
    use crate::{Dismiss, Glyph, Icon, MenuItem, MenuPopup, PopoverAlign};

    let opener = use_node_ref();
    let open = use_state_eq(|| false);
    let phrases = use_translator();
    let label = AttrValue::from(phrases.say(id!("sockel-tabs-more-label")));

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
                <button ref={opener.clone()} type="button"
                    class={classes!(class::TAB, class::TAB_MORE, props.hidden.is_empty().then_some(class::OVERFLOWED))}
                    aria-haspopup="menu" aria-expanded={open.to_string()} aria-label={label.clone()}
                    tabindex="-1" {onclick}>
                    <span class={class::TAB_LABEL}>
                        { phrases.say(id!("sockel-tabs-more")) }
                        <Icon glyph={Glyph::ChevronDown} />
                    </span>
                </button>
            }, testid("more")) }
            <MenuPopup anchor={opener} open={*open} {on_dismiss} align={PopoverAlign::End}
                label={Some(label)} testid={testid("more-menu")}>
                { for props.hidden.iter().map(|tab| {
                    let onclick = {
                        let on_pick = props.on_pick.clone();
                        let value = tab.value.clone();
                        Callback::from(move |_: MouseEvent| on_pick.emit(value.clone()))
                    };
                    html! {
                        <MenuItem icon={tab.icon.clone()} disabled={tab.disabled}
                            aria_label={name(tab)} {onclick}>
                            { match &tab.content {
                                Some(content) => content.clone(),
                                None => html! { { tab.label.clone() } },
                            } }
                        </MenuItem>
                    }
                }) }
            </MenuPopup>
        </>
    }
}

/// A row of tabs (`role="tablist"`): the selected one marked by its colour
/// and an underline drawn inside its box, so none changes size when selected.
/// One tab stop; Left, Right, Home and End select and focus a tab. Tabs past
/// the width scroll sideways, none is hidden, unless
/// [`overflow`](TabsProps::overflow) moves them into a menu.
#[function_component]
pub fn Tabs(props: &TabsProps) -> Html {
    use_tab_list(props, false)
}

/// [`Tabs`] at the small control height, for tabs inside a panel.
#[function_component]
pub fn SubTabs(props: &TabsProps) -> Html {
    use_tab_list(props, true)
}

/// Tabs that are links to pages, drawn as [`Tabs`]: a `nav` of links, the
/// current one `aria-current="page"`. Each link is a tab stop of its own and
/// the arrows are the page's, as for any links. A disabled tab has no
/// `href` (`aria-disabled`).
#[function_component]
pub fn LinkTabs(props: &LinkTabsProps) -> Html {
    let navigate = crate::use_navigate();
    let list_ref = use_reveal_selected(
        selected(&props.tabs, props.value.as_ref()),
        "[aria-current=page]",
    );
    with_testid(
        html! {
            <nav ref={list_ref} class={list(props.small, props.segmented, props.fill, props.stacked, false, &props.class)}
                aria-label={props.label.clone()}>
                { for props.tabs.iter().map(|tab| {
                    let current = props.value.as_ref() == Some(&tab.value);
                    let href = tab.href.clone().filter(|_| !tab.disabled);
                    let onclick = crate::navigate::link_click(
                        tab.onclick.clone().filter(|_| !tab.disabled),
                        href.as_ref(),
                        navigate.as_ref(),
                    );
                    html! {
                        <>
                        { with_testid(html! { <a class={classes!(class::TAB, props.stacked.then_some(class::STACKED), tab.invalid.then_some(class::INVALID), tab.class.clone())}
                            {href}
                            aria-current={current.then_some("page")}
                            aria-disabled={tab.disabled.then_some("true")}
                            aria-invalid={tab.invalid.then_some("true")}
                            aria-label={name(tab)}
                            data-tip={tab.tip.clone()}
                            data-value={tab.value.clone()}
                            {onclick}>
                            { face(tab, props.stacked) }
                        </a> }, tab.testid.clone()) }
                        { after(tab, current) }
                        </>
                    }
                }) }
            </nav>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn items() -> Vec<TabItem> {
        ["a", "b", "c"]
            .iter()
            .map(|v| TabItem::new(*v, v.to_uppercase()))
            .collect()
    }

    fn props(value: Option<&str>, tabs: Vec<TabItem>) -> TabsProps {
        yew::props!(TabsProps {
            tabs: tabs,
            value: value.map(AttrValue::from),
            on_change: Callback::noop(),
            label: "Sections"
        })
    }

    fn html_of<C: BaseComponent<Properties = TabsProps>>(p: TabsProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(p)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn reveal_scrolls_only_as_far_as_the_span_needs() {
        // Already in view.
        assert_eq!(reveal(10.0, 50.0, 0.0, 100.0), None);
        // Past the end: its end meets the bar's.
        assert_eq!(reveal(593.0, 637.0, 0.0, 292.0), Some(345.0));
        // Before the start: its start meets the bar's.
        assert_eq!(reveal(20.0, 60.0, 100.0, 100.0), Some(20.0));
        // Wider than the bar: its start shows.
        assert_eq!(reveal(50.0, 250.0, 0.0, 100.0), Some(50.0));
    }

    fn shown(widths: &[f64], inside: f64, selected: Option<usize>) -> Vec<usize> {
        fit(widths, 4.0, 60.0, inside, selected)
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.then_some(i))
            .collect()
    }

    #[test]
    fn fit_shows_every_tab_that_fits_and_keeps_the_selected() {
        // Kanban's card detail: five tabs, 419px with their gaps.
        let tabs = [80.0, 110.0, 60.0, 90.0, 63.0];
        assert_eq!(shown(&tabs, 419.0, Some(4)), [0, 1, 2, 3, 4]);
        // A phone's 358px: the first three beside the "More" tab.
        assert_eq!(shown(&tabs, 358.0, Some(0)), [0, 1, 2]);
        // The last selected displaces the third.
        assert_eq!(shown(&tabs, 358.0, Some(4)), [0, 1, 4]);
        // The row stops at the first that does not fit, keeping its order.
        assert_eq!(shown(&[80.0, 300.0, 20.0], 200.0, Some(0)), [0]);
        // Too narrow for anything but the selected one.
        assert_eq!(shown(&tabs, 50.0, Some(3)), [3]);
        assert_eq!(shown(&tabs, 50.0, None), Vec::<usize>::new());
        // Half a pixel of rounding still fits.
        assert_eq!(shown(&tabs, 418.6, None), [0, 1, 2, 3, 4]);
        assert!(fit(&[], 4.0, 60.0, 0.0, None).is_empty());
    }

    #[cfg(feature = "menu")]
    #[test]
    fn overflow_is_a_class_and_shows_every_tab_until_measured() {
        let mut p = props(Some("b"), items());
        p.overflow = true;
        p.testid = Some("sections".into());
        let html = html_of::<Tabs>(p);
        assert!(html.contains(class::OVERFLOW), "{html}");
        // Only the "More" tab is out of the row, and it is no tab.
        assert_eq!(html.matches(class::OVERFLOWED).count(), 1, "{html}");
        assert!(
            html.find(class::TAB_MORE) > html.rfind("role=\"tab\""),
            "{html}"
        );
        assert_eq!(html.matches("role=\"tab\"").count(), 3, "{html}");
        assert!(html.contains("aria-label=\"More tabs\""), "{html}");
        assert!(
            html.contains(&format!("{}=\"sections-more\"", crate::testid::ATTR)),
            "{html}"
        );
        assert_eq!(html.matches("tabindex=\"0\"").count(), 1, "{html}");

        // Off by default, and with the width shared out.
        assert!(!html_of::<Tabs>(props(Some("b"), items())).contains(class::OVERFLOW));
        let mut p = props(Some("b"), items());
        p.overflow = true;
        p.fill = true;
        let html = html_of::<Tabs>(p);
        assert!(!html.contains(class::OVERFLOW), "{html}");
        assert!(!html.contains(class::TAB_MORE), "{html}");
    }

    #[test]
    fn each_modifier_is_its_class() {
        assert_eq!(names(tabs(false)), [class::TABS]);
        assert_eq!(names(tabs(true)), [class::TABS, class::SMALL]);
    }

    #[test]
    fn sub_tabs_are_the_small_variant() {
        let html = html_of::<SubTabs>(props(Some("a"), items()));
        assert!(html.contains(class::SMALL), "{html}");
        let html = html_of::<Tabs>(props(Some("a"), items()));
        assert!(!html.contains(class::SMALL), "{html}");
    }

    fn step(off: &[bool], from: usize, key: &str) -> Option<usize> {
        roving::step(off, Some(from), key, Arrows::Horizontal)
    }

    #[test]
    fn arrows_home_and_end_move_and_wrap() {
        let off = disabled(&items());
        assert_eq!(step(&off, 0, "ArrowRight"), Some(1));
        assert_eq!(step(&off, 2, "ArrowRight"), Some(0));
        assert_eq!(step(&off, 0, "ArrowLeft"), Some(2));
        assert_eq!(step(&off, 1, "Home"), Some(0));
        assert_eq!(step(&off, 0, "End"), Some(2));
        assert_eq!(step(&off, 0, "Tab"), None);
        // Up and Down are the page's.
        assert_eq!(step(&off, 0, "ArrowDown"), None);
        assert_eq!(step(&off, 1, "ArrowUp"), None);
    }

    #[test]
    fn arrows_skip_a_disabled_tab() {
        let mut t = items();
        t[1] = t[1].clone().disabled(true);
        assert_eq!(step(&disabled(&t), 0, "ArrowRight"), Some(2));
        t[0] = t[0].clone().disabled(true);
        assert_eq!(step(&disabled(&t), 2, "Home"), Some(2));
    }

    #[test]
    fn the_selected_tab_alone_is_selected_and_the_tab_stop() {
        let html = html_of::<Tabs>(props(Some("b"), items()));
        assert_eq!(html.matches("aria-selected=\"true\"").count(), 1, "{html}");
        assert_eq!(html.matches("aria-selected=\"false\"").count(), 2, "{html}");
        assert_eq!(html.matches("tabindex=\"0\"").count(), 1, "{html}");
        assert!(html.find("tabindex=\"0\"") > html.find("aria-selected=\"false\""));
        assert!(html.contains("role=\"tablist\""), "{html}");
    }

    #[test]
    fn a_tab_takes_a_testid_tip_class_and_markup_after() {
        let t = vec![
            TabItem::new("a", "A")
                .testid("tab-a")
                .tip("Tip A")
                .class("mine")
                .content(html! { <b>{ "Rich" }</b> })
                .after(html! { <i data-after="" /> }),
        ];
        let html = html_of::<Tabs>(props(Some("a"), t));
        assert!(
            html.contains(&format!("{}=\"tab-a\"", crate::testid::ATTR)),
            "{html}"
        );
        assert!(html.contains("data-tip=\"Tip A\""), "{html}");
        assert!(html.contains("aria-label=\"Tip A\""), "{html}");
        assert!(html.contains("mine"), "{html}");
        assert!(html.contains("<b>Rich</b>"), "{html}");
        assert!(html.find("data-after") > html.find("</button>"), "{html}");
    }

    #[test]
    fn after_selected_only_wraps_after_with_the_tab_state() {
        let t = vec![
            TabItem::new("a", "A")
                .after(html! { <i data-after="a" /> })
                .after_selected_only(true),
            TabItem::new("b", "B").after(html! { <i data-after="b" /> }),
        ];
        let html = html_of::<Tabs>(props(Some("a"), t));
        assert!(html.contains("data-selected=\"true\""), "{html}");
        assert_eq!(html.matches("data-selected").count(), 1, "{html}");
    }

    #[test]
    fn an_invalid_tab_is_aria_invalid_and_segmented_is_a_class() {
        let t = vec![TabItem::new("a", "A").invalid(true), TabItem::new("b", "B")];
        let html = html_of::<Tabs>(props(Some("b"), t));
        assert_eq!(html.matches("aria-invalid=\"true\"").count(), 1, "{html}");
        assert!(html.contains(class::INVALID), "{html}");
        assert!(!html.contains(class::SEGMENTED), "{html}");
        let mut p = props(Some("a"), items());
        p.segmented = true;
        let html = html_of::<Tabs>(p);
        assert!(html.contains(class::SEGMENTED), "{html}");
    }

    #[test]
    fn a_tab_names_its_value_and_fill_is_a_class() {
        let html = html_of::<Tabs>(props(Some("a"), items()));
        assert!(html.contains("data-value=\"b\""), "{html}");
        assert!(!html.contains(class::FILL), "{html}");
        let mut p = props(Some("a"), items());
        p.fill = true;
        assert!(html_of::<Tabs>(p).contains(class::FILL));
    }

    #[test]
    fn stacked_is_a_class_on_the_list_the_tabs_and_their_parts() {
        let t = vec![TabItem::new("a", "A").icon(html! { <i /> })];
        let off = html_of::<Tabs>(props(Some("a"), t.clone()));
        assert!(!off.contains(class::STACKED), "{off}");
        let mut p = props(Some("a"), t);
        p.stacked = true;
        let on = html_of::<Tabs>(p);
        // The list, the tab, its icon and its label.
        assert_eq!(on.matches(class::STACKED).count(), 4, "{on}");
    }

    #[test]
    fn link_tabs_stack_too() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<LinkTabs>::with_props(yew::props!(LinkTabsProps {
                tabs: vec![TabItem::new("a", "A").href("/a")],
                label: "Pages",
                stacked: true
            }))
            .hydratable(false)
            .render(),
        );
        assert!(html.contains(class::STACKED), "{html}");
    }

    fn links(value: Option<&str>) -> String {
        let tabs = vec![
            TabItem::new("a", "A").href("/a").testid("tab-a"),
            TabItem::new("b", "B").href("/b"),
            TabItem::new("c", "C").href("/c").disabled(true),
        ];
        futures::executor::block_on(
            yew::LocalServerRenderer::<LinkTabs>::with_props(yew::props!(LinkTabsProps {
                tabs: tabs,
                value: value.map(AttrValue::from),
                label: "Pages",
                segmented: true
            }))
            .hydratable(false)
            .render(),
        )
    }

    #[test]
    fn link_tabs_are_links_the_current_one_aria_current() {
        let html = links(Some("b"));
        assert!(html.starts_with("<nav"), "{html}");
        assert!(!html.contains("role=\"tablist\""), "{html}");
        assert!(!html.contains("tabindex"), "{html}");
        assert!(html.contains(class::SEGMENTED), "{html}");
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{html}");
        assert!(
            html.find("aria-current") > html.find("href=\"/b\""),
            "{html}"
        );
        assert!(
            html.contains(&format!("{}=\"tab-a\"", crate::testid::ATTR)),
            "{html}"
        );
        assert_eq!(links(None).matches("aria-current").count(), 0);
    }

    #[test]
    fn a_disabled_link_tab_has_no_href() {
        let html = links(None);
        assert_eq!(html.matches("href=").count(), 2, "{html}");
        assert!(!html.contains("/c"), "{html}");
        assert_eq!(html.matches("aria-disabled=\"true\"").count(), 1, "{html}");
    }

    #[test]
    fn with_none_selected_the_first_enabled_is_the_tab_stop() {
        let mut t = items();
        t[0] = t[0].clone().disabled(true);
        let html = html_of::<Tabs>(props(None, t));
        assert_eq!(html.matches("aria-selected=\"true\"").count(), 0, "{html}");
        assert_eq!(html.matches("tabindex=\"0\"").count(), 1, "{html}");
        assert!(html.find("tabindex=\"0\"") > html.find("disabled"));
    }
}
