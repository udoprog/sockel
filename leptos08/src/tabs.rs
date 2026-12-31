//! Tabs, SubTabs and LinkTabs (`style/_tabs.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;

use crate::local::{Local, after_render};
use crate::overflow::Room;
use crate::props::{get, live, own, text};
use crate::roving::{self, Arrows};
use crate::tab_row::{Measuring, SELECTED_TAB, focus_selected, measure, reveal_tab};
use crate::testid::ATTR;
use crate::{ElementRef, class, use_navigate};

/// One tab of [`Tabs`].
#[derive(Clone)]
#[non_exhaustive]
pub struct TabItem {
    pub value: String,
    pub label: String,
    /// An icon the app supplies, before the label; hidden on a phone.
    pub icon: Option<ViewFn>,
    pub disabled: bool,
    /// Extra classes on the tab.
    pub class: String,
    /// The tab's `data-testid`.
    pub testid: Option<String>,
    /// A tip (`data-tip`) that also names the tab (`aria-label`): for a tab
    /// whose label is an icon.
    pub tip: Option<String>,
    /// Markup for the label where text is not enough (a flag, a mark); the
    /// `label` is then the tab's accessible name. Not hidden on a phone.
    pub content: Option<ViewFn>,
    /// Markup right after the tab, in the tab list: a control that belongs
    /// to the tab (a remove cross), not itself a tab.
    pub after: Option<ViewFn>,
    /// Below the phone breakpoint, `after` shows only while its tab is
    /// selected (a remove cross for the open tab alone).
    pub after_selected_only: bool,
    /// The tab's content is refused (`aria-invalid`), and the tab shows it
    /// in `--danger`.
    pub invalid: bool,
    /// The address a [`LinkTabs`] tab links to, which the app's
    /// [`Navigate`](crate::Navigate) follows when it provides one.
    pub href: Option<String>,
    /// Called on a click of a [`LinkTabs`] tab, before the browser or the
    /// app's [`Navigate`](crate::Navigate) follows it; preventing the
    /// default keeps it where it is.
    pub on_click: Option<Callback<MouseEvent>>,
}

impl TabItem {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            class: String::new(),
            testid: None,
            tip: None,
            content: None,
            after: None,
            after_selected_only: false,
            invalid: false,
            href: None,
            on_click: None,
        }
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn testid(mut self, testid: impl Into<String>) -> Self {
        self.testid = Some(testid.into());
        self
    }

    #[must_use]
    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    #[must_use]
    pub fn content(mut self, content: impl Into<ViewFn>) -> Self {
        self.content = Some(content.into());
        self
    }

    #[must_use]
    pub fn after(mut self, after: impl Into<ViewFn>) -> Self {
        self.after = Some(after.into());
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
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn on_click<M>(
        mut self,
        on_click: impl IntoReactiveValue<Callback<MouseEvent>, M>,
    ) -> Self {
        self.on_click = Some(on_click.into_reactive_value());
        self
    }
}

/// A tab list's classes: `tabs`, and `small` for the smaller variant.
pub fn tabs(small: bool) -> String {
    classes!(class::TABS, small.then_some(class::SMALL))
}

/// How a list looks: the props [`Tabs`] and [`LinkTabs`] share.
#[derive(Clone, Copy)]
struct Look {
    small: Signal<bool>,
    segmented: Signal<bool>,
    fill: Signal<bool>,
    stacked: Signal<bool>,
    class: MaybeProp<String>,
}

impl Look {
    fn classes(self, overflow: bool) -> String {
        classes!(
            tabs(get(self.small)),
            get(self.segmented).then_some(class::SEGMENTED),
            get(self.fill).then_some(class::FILL),
            self.stacked(),
            overflow.then_some(class::OVERFLOW),
            own(self.class)
        )
    }

    fn stacked(self) -> Option<&'static str> {
        get(self.stacked).then_some(class::STACKED)
    }

    /// What a tab holds: its icon and its label.
    fn face(self, tab: &TabItem) -> impl IntoView + use<> {
        let icon = tab.icon.clone().map(|icon| {
            view! {
                <span class=move || classes!(class::TAB_ICON, self.stacked()) aria-hidden="true">
                    {live(icon)}
                </span>
            }
        });
        view! {
            {icon}
            <span class=move || classes!(class::TAB_LABEL, self.stacked())>{words(tab)}</span>
        }
    }

    fn tab_class(self, tab: &TabItem) -> String {
        classes!(
            class::TAB,
            self.stacked(),
            tab.invalid.then_some(class::INVALID)
        )
    }
}

/// A tab's label, in its own markup where it has some.
fn words(tab: &TabItem) -> AnyView {
    match tab.content.clone() {
        Some(content) => live(content).into_any(),
        None => tab.label.clone().into_any(),
    }
}

/// The markup after a tab: bare, or when `after_selected_only` in a
/// `tab-after` span that a phone hides unless the tab is `selected`.
fn after(
    after: Option<ViewFn>,
    selected_only: bool,
    selected: impl Fn() -> bool + Send + 'static,
) -> AnyView {
    match (after.map(live), selected_only) {
        (Some(after), true) => view! {
            <span class=class::TAB_AFTER data-selected=move || selected().to_string()>{after}</span>
        }
        .into_any(),
        (after, _) => after.into_any(),
    }
}

fn name(tab: &TabItem) -> Option<String> {
    tab.tip
        .clone()
        .or_else(|| tab.content.as_ref().map(|_| tab.label.clone()))
}

fn disabled(tabs: &[TabItem]) -> Vec<bool> {
    tabs.iter().map(|t| t.disabled).collect()
}

/// Which of `tabs` is the selected one.
fn selected(tabs: Signal<Vec<TabItem>>, value: MaybeProp<String>) -> Memo<Option<usize>> {
    Memo::new(move |_| {
        let value = own(value);
        get(tabs)
            .iter()
            .position(|t| Some(&t.value) == value.as_ref())
    })
}

/// Scrolls the list's own bar, never the page, to the selected tab (marked by
/// `selector`) when it first draws and whenever `selected` changes.
fn reveal_selected(list: ElementRef, selected: Memo<Option<usize>>, selector: &'static str) {
    Effect::new(move |_| {
        if selected.get().is_some() {
            after_render(move || {
                if let Some(list) = list.get_untracked() {
                    reveal_tab(&list, selector);
                }
            });
        }
    });
}

/// For an overflowing list (`on`), which of `tabs` show in the row; all of
/// them until it is measured, which is before the first paint.
fn use_overflow(
    on: Memo<bool>,
    list: ElementRef,
    tabs: Signal<Vec<TabItem>>,
    selected: Memo<Option<usize>>,
) -> Memo<Vec<bool>> {
    let room = RwSignal::new(None::<Room>);
    let measuring = Local::<Measuring>::empty();
    let watch = move || {
        let Some(list) = list
            .get_untracked()
            .filter(|_| on.try_get_untracked() == Some(true))
        else {
            measuring.take();
            return;
        };
        let parts = Measuring::parts(&list);
        if let Some(held) = measuring.take()
            && held.parts == parts
        {
            measuring.put(Some(held));
            return;
        }
        measuring.put(Measuring::new(parts, move || {
            let measured = measure(&list);
            let same = room.try_with_untracked(|room| Room::same(room.as_ref(), measured.as_ref()));
            if same == Some(false) {
                room.try_set(measured);
            }
        }));
    };
    Effect::new(move |_| {
        tabs.track();
        on.track();
        after_render(watch);
    });

    Memo::new(move |_| {
        let count = get(tabs).len();
        let selected = selected.get();
        let kept: Vec<bool> = (0..count).map(|i| Some(i) == selected).collect();
        room.get()
            .filter(|_| on.get())
            .map_or_else(|| vec![true; count], |room| room.fit(&kept))
    })
}

/// Gives focus to the selected tab once it is the one held: a tab chosen by
/// key or from the menu while out of the row, so not focusable when chosen.
fn use_focus_chosen(list: ElementRef, value: MaybeProp<String>) -> StoredValue<Option<String>> {
    let pending = StoredValue::new(None::<String>);
    let value = Memo::new(move |_| own(value));
    Effect::new(move |_| {
        let value = value.get();
        let chosen = pending.try_update_value(Option::take).flatten();
        if chosen.is_some() && chosen == value {
            after_render(move || {
                if let Some(list) = list.get_untracked() {
                    focus_selected(&list);
                }
            });
        }
    });
    pending
}

/// The "More" tab and its menu of the tabs out of the row; itself out of
/// the row, but measured, while every tab fits.
#[cfg(feature = "menu")]
fn more(
    hidden: Signal<Vec<TabItem>>,
    on_pick: Callback<String>,
    testid: MaybeProp<String>,
) -> AnyView {
    use crate::l10n::{id, use_phrases};
    use crate::{Dismiss, Glyph, Icon, MenuItem, MenuItemProps, MenuPopup, PopoverAlign};

    let opener = ElementRef::new();
    let open = RwSignal::new(false);
    let phrases = use_phrases();
    let label = phrases.label(MaybeProp::default(), id!("sockel-tabs-more-label"));
    let part = move |suffix: &'static str| {
        MaybeProp::derive(move || own(testid).map(|id| format!("{id}-{suffix}")))
    };
    let item = move |tab: TabItem| {
        let value = tab.value.clone();
        let own_words = tab.clone();
        let mut props = MenuItemProps::builder()
            .label(name(&tab))
            .disabled(tab.disabled)
            .on_click(move |_| {
                on_pick.try_run(value.clone());
            })
            .children(Box::new(move || words(&own_words)))
            .build();
        props.icon = tab.icon;
        MenuItem(props)
    };
    let row = move || {
        let out = hidden.with(Vec::is_empty).then_some(class::OVERFLOWED);
        classes!(class::TAB, class::TAB_MORE, out)
    };
    view! {
        <button node_ref=opener type="button" class={row} aria-haspopup="menu"
            aria-expanded=move || open.get().to_string() aria-label=move || get(label)
            tabindex="-1" on:click=move |_| open.update(|open| *open = !*open)
            {..custom_attribute(ATTR, text(part("more")))}>
            <span class=class::TAB_LABEL>
                {move || phrases.say(id!("sockel-tabs-more"))}
                <Icon glyph=Glyph::ChevronDown />
            </span>
        </button>
        <MenuPopup anchor=opener open on_dismiss=move |_: Dismiss| open.set(false)
            align=PopoverAlign::End label testid=part("more-menu")>
            {move || get(hidden).into_iter().map(item).collect_view()}
        </MenuPopup>
    }
    .into_any()
}

#[cfg(not(feature = "menu"))]
fn more(_: Signal<Vec<TabItem>>, _: Callback<String>, _: MaybeProp<String>) -> AnyView {
    ().into_any()
}

fn tab_list(props: TabsProps, small: bool) -> impl IntoView {
    let TabsProps {
        class,
        tabs,
        value,
        on_change,
        label,
        testid,
        segmented,
        fill,
        stacked,
        overflow,
    } = props;
    let look = Look {
        small: Signal::stored(small),
        segmented,
        fill,
        stacked,
        class,
    };
    let list = ElementRef::new();
    let selected = selected(tabs, value);
    reveal_selected(list, selected, SELECTED_TAB);
    let overflow =
        Memo::new(move |_| get(overflow) && cfg!(feature = "menu") && !get(fill) && !get(stacked));
    let shown = use_overflow(overflow, list, tabs, selected);
    let pending = use_focus_chosen(list, value);
    let stop = Memo::new(move |_| {
        let off = disabled(&get(tabs));
        roving::stop(&off, selected.get())
    });

    let choose = Callback::new(move |value: String| {
        if overflow.try_get_untracked().unwrap_or_default() {
            pending.try_set_value(Some(value.clone()));
        }
        on_change.try_run(value);
    });
    let keydown = move |e: KeyboardEvent| {
        let tabs = tabs.try_get_untracked().unwrap_or_default();
        let stop = stop.try_get_untracked().flatten();
        let more = format!(".{}", class::TAB_MORE);
        let next = roving::keydown(
            &e,
            "tablist",
            "tab",
            &disabled(&tabs),
            stop,
            Arrows::Horizontal,
            Some(&more),
        );
        if let Some(tab) = next.and_then(|next| tabs.get(next)) {
            choose.try_run(tab.value.clone());
        }
    };

    let one = move |(i, tab): (usize, TabItem)| {
        let current = move || selected.get() == Some(i);
        let in_row = move || shown.with(|shown| shown.get(i).copied().unwrap_or(true));
        let face = look.face(&tab);
        let name = name(&tab);
        let picked = tab.value.clone();
        let extra = tab.class.clone();
        let of = tab.clone();
        let classes = move || {
            classes!(
                look.tab_class(&of),
                (!in_row()).then_some(class::OVERFLOWED),
                extra.as_str()
            )
        };
        let (beside, selected_only) = (tab.after, tab.after_selected_only);
        view! {
            <button type="button" role="tab" class={classes}
                aria-selected=move || current().to_string()
                aria-invalid=tab.invalid.then_some("true") aria-label=name data-tip=tab.tip
                data-value=tab.value
                tabindex=move || if stop.get() == Some(i) && in_row() { "0" } else { "-1" }
                disabled=tab.disabled
                on:click=move |_| { on_change.try_run(picked.clone()); }
                {..custom_attribute(ATTR, tab.testid)}>
                {face}
            </button>
            {beside.map(|beside| move || {
                in_row().then(|| after(Some(beside.clone()), selected_only, current))
            })}
        }
    };
    let hidden = Signal::derive(move || {
        let tabs = get(tabs);
        let shown = shown.get();
        let out = tabs.into_iter().zip(shown).filter(|(_, shown)| !shown);
        out.map(|(tab, _)| tab).collect::<Vec<_>>()
    });
    view! {
        <div node_ref=list role="tablist" class=move || look.classes(overflow.get())
            aria-label=move || get(label) on:keydown={keydown}
            {..custom_attribute(ATTR, text(testid))}>
            {move || get(tabs).into_iter().enumerate().map(one).collect_view()}
            {move || overflow.get().then(|| more(hidden, choose, testid))}
        </div>
    }
}

/// A row of tabs (`role="tablist"`): the selected one marked by its colour
/// and an underline drawn inside its box, so none changes size when selected.
/// One tab stop; Left, Right, Home and End select and focus a tab. Tabs past
/// the width scroll sideways, none is hidden, unless `overflow` moves them
/// into a menu.
#[component]
pub fn Tabs(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] tabs: Signal<Vec<TabItem>>,
    /// The selected tab's value; none selected when it matches no tab.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Called with the newly selected value, by click or arrow key.
    #[prop(into)]
    on_change: Callback<String>,
    /// What the tabs switch between (`aria-label` of the tablist).
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// Segmented: the tabs sit on a sunken track and the selected one is its
    /// thumb, instead of an underline; the look Choice has.
    #[prop(into, optional)]
    segmented: Signal<bool>,
    /// The list spans its container and the tabs share its width equally.
    #[prop(into, optional)]
    fill: Signal<bool>,
    /// Stacked, a bar: each tab's icon over its one-line label, every tab the
    /// same width and the bar spanning its container (`STACKED`).
    #[prop(into, optional)]
    stacked: Signal<bool>,
    /// The list spans its container, and the tabs past its width move into
    /// a menu opened from a last "More" tab, the selected tab always kept in
    /// the row; the arrows still step across every tab. A hidden tab's
    /// `after` goes with it. Needs the `menu` feature; with `fill` or
    /// `stacked`, which share the width out, it does nothing.
    #[prop(into, optional)]
    overflow: Signal<bool>,
) -> impl IntoView {
    let props = TabsProps {
        class,
        tabs,
        value,
        on_change,
        label,
        testid,
        segmented,
        fill,
        stacked,
        overflow,
    };
    tab_list(props, false)
}

/// [`Tabs`] at the small control height, for tabs inside a panel.
#[allow(non_snake_case)]
pub fn SubTabs(props: TabsProps) -> impl IntoView {
    tab_list(props, true)
}

/// Tabs that are links to pages, drawn as [`Tabs`]: a `nav` of links, the
/// current one `aria-current="page"`. Each link is a tab stop of its own and
/// the arrows are the page's, as for any links. A disabled tab has no
/// `href` (`aria-disabled`).
#[component]
pub fn LinkTabs(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The tabs, each with its `href`.
    #[prop(into)]
    tabs: Signal<Vec<TabItem>>,
    /// The current tab's value (`aria-current="page"`).
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Where the tabs lead (`aria-label` of the `nav`).
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(into, optional)] segmented: Signal<bool>,
    #[prop(into, optional)] fill: Signal<bool>,
    /// Stacked, as for [`Tabs`].
    #[prop(into, optional)]
    stacked: Signal<bool>,
    /// At the small control height, as [`SubTabs`].
    #[prop(into, optional)]
    small: Signal<bool>,
) -> impl IntoView {
    let look = Look {
        small,
        segmented,
        fill,
        stacked,
        class,
    };
    let navigate = use_navigate();
    let list = ElementRef::new();
    let selected = selected(tabs, value);
    reveal_selected(list, selected, "[aria-current=page]");
    let one = move |(i, tab): (usize, TabItem)| {
        let current = move || selected.get() == Some(i);
        let face = look.face(&tab);
        let name = name(&tab);
        let href = tab.href.clone().filter(|_| !tab.disabled);
        let on_click = tab.on_click.filter(|_| !tab.disabled);
        let extra = tab.class.clone();
        let of = tab.clone();
        let click = {
            let href = href.clone();
            move |e: MouseEvent| {
                if let Some(on_click) = on_click {
                    on_click.try_run(e.clone());
                }
                if let (Some(href), Some(navigate)) = (&href, navigate) {
                    navigate.follow(href, &e);
                }
            }
        };
        view! {
            <a class=move || classes!(look.tab_class(&of), extra.as_str()) href=href
                aria-current=move || current().then_some("page")
                aria-disabled=tab.disabled.then_some("true")
                aria-invalid=tab.invalid.then_some("true") aria-label=name data-tip=tab.tip
                data-value=tab.value on:click={click}
                {..custom_attribute(ATTR, tab.testid)}>
                {face}
            </a>
            {after(tab.after, tab.after_selected_only, current)}
        }
    };
    view! {
        <nav node_ref=list class=move || look.classes(false) aria-label=move || get(label)
            {..custom_attribute(ATTR, text(testid))}>
            {move || get(tabs).into_iter().enumerate().map(one).collect_view()}
        </nav>
    }
}
