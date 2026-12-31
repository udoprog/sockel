//! AppShell and BottomNav: an app's frame, a top bar over a scrolling main,
//! and its section navigation, which is in the bar on a wide screen and a
//! tab bar at the bottom on a narrow one (`style/_shell.scss`).

use std::ops::Not;
use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::bar_room::{Bar, Measured, Place, Watch, move_focus};
use crate::l10n::{id, use_phrases};
use crate::local::{Local, after_render};
use crate::overflow::Room;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;
use crate::{
    Count, Dismiss, ElementRef, Glyph, Icon, MenuItem, MenuItemProps, MenuPopup, MenuWidth,
    PopoverAlign, Side, class, use_navigate,
};

/// An app shell's classes.
pub fn app_shell() -> String {
    class::APP_SHELL.to_owned()
}

/// An app's frame, `--app-shell-height` (the window's, `100dvh`) high: a
/// top bar of `start`, `nav` and `end` over the page, which scrolls on its
/// own, so the bar and the navigation never move. Below
/// `$app-shell-breakpoint` (`phone`) of its own width, a container query,
/// the bar holds `start` and `end` alone and `nav` is a bar at the bottom.
/// One `nav` element moves by the grid alone, so nothing re-renders and its
/// focus stays where it was.
#[component]
pub fn AppShell(
    /// What begins the top bar: a back button, the title, a switcher.
    #[prop(into, optional)]
    start: Option<ViewFn>,
    /// What ends the top bar: status, an actions menu.
    #[prop(into, optional)]
    end: Option<ViewFn>,
    /// The section navigation, usually a [`BottomNav`]: between `start` and
    /// `end` from `$app-shell-breakpoint` up, a tab bar at the bottom below.
    #[prop(into, optional)]
    nav: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The page under the bar, which scrolls.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=move || classes!(app_shell(), own(class))
            {..custom_attribute(ATTR, text(testid))}>
            <div class=class::APP_SHELL_FRAME>
                <header class=class::APP_SHELL_BAR>
                    <div class=class::APP_SHELL_START>{start.map(live)}</div>
                    <div class=class::APP_SHELL_END>{end.map(live)}</div>
                </header>
                <div class=class::APP_SHELL_NAV>{nav.map(live)}</div>
                <main class=classes!(class::APP_SHELL_MAIN, class::SCROLL_AREA)>
                    {children.map(|children| children())}
                </main>
            </div>
        </div>
    }
}

/// One section of a [`BottomNav`].
#[derive(Clone)]
#[non_exhaustive]
pub struct BottomNavItem {
    pub value: String,
    pub label: String,
    /// An icon the app supplies, over the label in the bottom bar and
    /// before it in the top bar.
    pub icon: Option<ViewFn>,
    /// A link to this address, which the app's [`Navigate`](crate::Navigate)
    /// follows when it provides one; without one the section is a button.
    pub href: Option<String>,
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
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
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
    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    #[must_use]
    pub fn href(mut self, href: impl Into<String>) -> Self {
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

/// A bottom navigation's classes.
pub fn bottom_nav() -> String {
    class::BOTTOM_NAV.to_owned()
}

/// What an item of the bar shows: its icon, its name and its count.
fn content(
    icon: Option<ViewFn>,
    name: Signal<String>,
    count: Signal<Option<u32>>,
    max: Signal<u32>,
) -> impl IntoView {
    let counted = Memo::new(move |_| get(count).is_some());
    let count = Signal::derive(move || get(count).unwrap_or_default());
    view! {
        <span class=class::BOTTOM_NAV_ICON aria-hidden="true">{icon.map(live)}</span>
        <span class=class::BOTTOM_NAV_LABEL>{move || get(name)}</span>
        {move || counted.get().then(|| view! {
            <Count class=class::BOTTOM_NAV_COUNT value=count max hide_zero=true />
        })}
    }
}

/// The counts of `items` together; none where no item has one.
fn total(items: &[BottomNavItem]) -> Option<u32> {
    items
        .iter()
        .filter_map(|item| item.count)
        .reduce(u32::saturating_add)
}

/// What `nav`'s sections, `pinned` or not, have room for in an [`AppShell`]'s
/// top bar; none at the bottom, outside a shell and until it is measured,
/// which is before the first paint. Measured again before the paint of any
/// change, and only then: it has the browser lay the page out several times.
fn use_bar_room(
    nav: ElementRef,
    items: Signal<Vec<BottomNavItem>>,
    pinned: Memo<Vec<bool>>,
) -> RwSignal<Option<Room>> {
    let room = RwSignal::new(None::<Room>);
    let watch = Local::<Rc<Watch>>::empty();
    let measured = StoredValue::new(Measured::default());
    let measure = move || {
        let Some(pinned) = pinned.try_get_untracked() else {
            return;
        };
        if measured.try_update_value(|measured| measured.due(&pinned)) != Some(true) {
            return;
        }
        let now = watch.get().and_then(|watch| watch.bar.room(&pinned));
        let same = room.try_with_untracked(|room| Room::same(room.as_ref(), now.as_ref()));
        if same == Some(false) {
            room.try_set(now);
        }
    };
    let changed = move || {
        measured.try_update_value(Measured::changed);
    };
    Effect::new(move |_| {
        items.track();
        pinned.track();
        after_render(move || {
            let bar = nav.get_untracked().and_then(|nav| Bar::of(&nav));
            let held = watch.get();
            if held.as_ref().map(|watch| &watch.bar) != bar.as_ref() {
                changed();
                // Before the next, as it takes the room it kept back.
                drop((held, watch.take()));
                let next = bar.and_then(|bar| {
                    Watch::new(bar, move || {
                        changed();
                        measure();
                    })
                });
                watch.put(next.map(Rc::new));
            }
            measure();
        });
    });
    room
}

/// The bar's last item, opening the sections out of it as a menu. The menu
/// closes when More goes or the navigation moves to the other bar.
struct More {
    place: Memo<Place>,
    /// The sections behind it.
    items: Signal<Vec<BottomNavItem>>,
    /// Whether any section that may go behind it has a count, whose room it
    /// then keeps, so it is as wide whatever is behind it.
    counted: Memo<bool>,
    value: MaybeProp<String>,
    on_select: Option<Callback<String>>,
    max: Signal<u32>,
    label: Signal<String>,
    icon: Option<ViewFn>,
    testid: MaybeProp<String>,
}

impl More {
    fn render(self) -> impl IntoView {
        let Self {
            place,
            items,
            counted,
            value,
            on_select,
            max,
            label,
            icon,
            testid,
        } = self;
        let opener = ElementRef::new();
        // Where More was as the menu opened, which closes as soon as it is not.
        let opened = RwSignal::new(None::<Place>);
        let open = Memo::new(move |_| opened.get() == Some(place.get()));
        Effect::new(move |before: Option<Place>| {
            let now = place.get();
            let was_open = opened.try_get_untracked().flatten().is_some();
            if was_open && before.is_some_and(|before| before != now) {
                opened.try_set(None);
                if now == Place::Gone {
                    after_render(move || {
                        if crate::placement::focus_lost()
                            && let Some(opener) = opener.get_untracked()
                        {
                            move_focus(&opener);
                        }
                    });
                }
            }
            now
        });
        let bottom = move || place.get() == Place::BottomBar;
        let count = Signal::derive(move || {
            let items = get(items);
            total(&items).or(counted.get().then_some(0))
        });
        let current = move || {
            let value = own(value);
            let mut items = get(items).into_iter();
            items
                .any(|item| value.as_ref() == Some(&item.value))
                .then_some("true")
        };
        let icon = icon.unwrap_or_else(|| (|| view! { <Icon glyph=Glyph::Ellipsis /> }).into());
        let toggle = move |_| {
            let next = (!open.get_untracked()).then(|| place.get_untracked());
            opened.set(next);
        };
        let part = move |suffix: &'static str| {
            MaybeProp::derive(move || own(testid).map(|id| format!("{id}-{suffix}")))
        };

        // A row keeps its element, and so its focus, as others come and go.
        let key = |item: &BottomNavItem| {
            (
                item.value.clone(),
                item.icon.is_some(),
                item.href.is_some(),
                item.count.is_some(),
            )
        };
        let row = move |item: BottomNavItem| {
            let of = item.value.clone();
            let now = move || get(items).into_iter().find(|item| item.value == of);
            let name = {
                let (now, label) = (now.clone(), item.label.clone());
                Signal::derive(move || now().map_or_else(|| label.clone(), |item| item.label))
            };
            let href = item.href.clone().map(|href| {
                let now = now.clone();
                Signal::derive(move || {
                    now()
                        .and_then(|item| item.href)
                        .unwrap_or_else(|| href.clone())
                })
            });
            let icon = item.icon.clone().map(|icon| {
                let now = now.clone();
                ViewFn::from(move || {
                    now()
                        .and_then(|item| item.icon)
                        .unwrap_or(icon.clone())
                        .run()
                })
            });
            let end = item.count.map(|count| {
                let count = Signal::derive(move || now().and_then(|i| i.count).unwrap_or(count));
                ViewFn::from(move || view! { <Count value=count max hide_zero=true /> })
            });
            let (this, picked) = (item.value.clone(), item.value);
            let mut props = MenuItemProps::builder()
                .current(Signal::derive(move || own(value).as_ref() == Some(&this)))
                .on_click(move |_| {
                    if let Some(on_select) = on_select {
                        on_select.try_run(picked.clone());
                    }
                })
                .children(Box::new(move || (move || get(name)).into_any()))
                .build();
            props.icon = icon;
            props.end = end;
            props.href = href;
            MenuItem(props)
        };
        view! {
            <button node_ref=opener type="button" class=class::BOTTOM_NAV_ITEM
                aria-current={current} aria-haspopup="menu"
                aria-expanded=move || open.get().to_string() on:click={toggle}
                {..custom_attribute(ATTR, text(part("more")))}>
                {content(Some(icon), label, count, max)}
            </button>
            <MenuPopup anchor=opener open on_dismiss=move |_: Dismiss| opened.set(None)
                side=Signal::derive(move || if bottom() { Side::Above } else { Side::Below })
                align=PopoverAlign::End width=MenuWidth::Wide
                class=MaybeProp::derive(move || bottom().then(|| class::TOUCH.to_owned()))
                label testid=part("more-menu")>
                <For each=move || get(items) key={key} children={row} />
            </MenuPopup>
        }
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
/// `start` and `end` leave, and the [`pinned`](BottomNavItem::pinned) never.
/// They stay in the middle of the bar while the pinned ones and More fit
/// there; else they move off it towards the narrower of `start` and `end`,
/// and where that is not enough either, their names are cut short. The
/// bottom bar holds the pinned ones alone, and all of them, without More,
/// where none is pinned.
#[component]
pub fn BottomNav(
    #[prop(into)] items: Signal<Vec<BottomNavItem>>,
    /// The current section's value (`aria-current="page"`).
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Called with a section's value when it is pressed (a link's too,
    /// before the app's [`Navigate`](crate::Navigate)).
    #[prop(into, optional)]
    on_select: Option<Callback<String>>,
    /// What the navigation is for (`aria-label` of the `nav`).
    #[prop(into)]
    label: Signal<String>,
    /// The largest count shown whole, above it `max+`.
    #[prop(into, default = 99.into())]
    max: Signal<u32>,
    /// The name of More, the last item where some sections are behind it, and
    /// of the menu it opens; "More" in the app's language by default.
    #[prop(into, optional)]
    more_label: MaybeProp<String>,
    /// More's icon, [`Glyph::Ellipsis`] by default.
    #[prop(into, optional)]
    more_icon: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The navigation's test id; More's is it suffixed `-more`, and its
    /// menu's `-more-menu`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView {
    let navigate = use_navigate();
    let nav = ElementRef::new();
    let more_label = use_phrases().label(more_label, id!("sockel-bottom-nav-more"));
    let pinned = Memo::new(move |_| {
        get(items)
            .iter()
            .map(|item| item.pinned)
            .collect::<Vec<_>>()
    });
    let room = use_bar_room(nav, items, pinned);

    let all = Memo::new(move |_| pinned.get().iter().all(|pinned| *pinned));
    let folds = Memo::new(move |_| {
        let pinned = pinned.get();
        pinned.contains(&true) && pinned.contains(&false)
    });
    let shown = Memo::new(move |_| {
        let pinned = pinned.get();
        match room.get() {
            Some(room) => room.fit(&pinned),
            None => vec![true; pinned.len()],
        }
    });
    // While they fit, no rounding cuts a name, nor does any change size as
    // another goes.
    let holds = Memo::new(move |_| {
        room.get()
            .is_some_and(|room| room.holds_at_most(&shown.get()))
    });
    let fixed = move || holds.get().then_some(class::FIXED);
    // Else they share the room there is, their names cut short.
    let style = move || {
        let room = room.get();
        room.filter(|_| !holds.get())
            .map(|room| format!("max-width: {}px", room.most))
    };
    let place = Memo::new(move |_| match room.get() {
        Some(_) if shown.get().contains(&false) => Place::TopBar,
        None if folds.get() => Place::BottomBar,
        _ => Place::Gone,
    });
    let counted = Memo::new(move |_| {
        let items = get(items);
        items
            .iter()
            .any(|item| !item.pinned && item.count.is_some())
    });
    let behind = Signal::derive(move || {
        let items = get(items);
        let in_bar = match place.get() {
            Place::BottomBar => pinned.get(),
            Place::TopBar | Place::Gone => shown.get(),
        };
        let out = items.into_iter().zip(in_bar).filter(|(_, in_bar)| !in_bar);
        out.map(|(item, _)| item).collect::<Vec<_>>()
    });

    Effect::new(move |_| {
        shown.track();
        place.track();
        after_render(|| {
            let document = web_sys::window().and_then(|w| w.document());
            if let Some(focused) = document.and_then(|d| d.active_element()) {
                move_focus(&focused);
            }
        });
    });

    let one = move |(i, item): (usize, BottomNavItem)| {
        let of = item.value.clone();
        let current = move || (own(value).as_ref() == Some(&of)).then_some("page");
        let click = {
            let href = item.href.clone();
            move |e: MouseEvent| {
                if let Some(on_select) = on_select {
                    on_select.try_run(item.value.clone());
                }
                if let (Some(href), Some(navigate)) = (&href, navigate) {
                    navigate.follow(href, &e);
                }
            }
        };
        let content = content(
            item.icon,
            Signal::stored(item.label),
            Signal::stored(item.count),
            max,
        );
        let entry = match item.href {
            Some(href) => view! {
                <a class=class::BOTTOM_NAV_ITEM href=href aria-current={current}
                    on:click={click}>
                    {content}
                </a>
            }
            .into_any(),
            None => view! {
                <button type="button" class=class::BOTTOM_NAV_ITEM aria-current={current}
                    on:click={click}>
                    {content}
                </button>
            }
            .into_any(),
        };
        let fold = move || (folds.get() && !item.pinned).then_some(class::FOLD);
        let fold_wide = move || {
            let shown = shown.with(|shown| shown.get(i).copied().unwrap_or(true));
            shown.not().then_some(class::FOLD_WIDE)
        };
        view! {
            <li class=move || classes!(class::BOTTOM_NAV_ENTRY, fold(), fold_wide(), fixed())>
                {entry}
            </li>
        }
    };
    let more = move || {
        let classes = move || {
            classes!(
                class::BOTTOM_NAV_ENTRY,
                folds.get().not().then_some(class::FOLD),
                (place.get() != Place::TopBar).then_some(class::FOLD_WIDE),
                fixed()
            )
        };
        let more = More {
            place,
            items: behind,
            counted,
            value,
            on_select,
            max,
            label: more_label,
            icon: more_icon.clone(),
            testid,
        };
        view! { <li class={classes}>{more.render()}</li> }
    };
    view! {
        <nav node_ref=nav class=move || classes!(bottom_nav(), own(class)) style={style}
            aria-label=move || get(label) {..custom_attribute(ATTR, text(testid))}>
            <ul class=class::BOTTOM_NAV_ITEMS>
                {move || get(items).into_iter().enumerate().map(one).collect_view()}
                {move || (!all.get()).then(&more)}
            </ul>
        </nav>
    }
}
