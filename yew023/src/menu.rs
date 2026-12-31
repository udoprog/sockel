//! Menu, its items, RowActions, SplitButton and ContextMenu
//! (`style/_menu.scss`).

use crate::testid::with_testid;
use std::cell::Cell;
use std::rc::Rc;

use crate::l10n::id;
use crate::l10n::use_translator;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::l10n::label;
use crate::listener::Listener;
use crate::roving::{Typeahead, menu_step, printable, typeahead};
use crate::timer::Timer;
use crate::{
    Button, ButtonSize, ButtonVariant, Dismiss, Glyph, Icon, PopoverAlign, Side, class,
    use_overlays,
};

/// What the arrow keys, Home, End and type-ahead move between.
const ITEMS: &str = ":is([role=menuitem], [role=menuitemcheckbox], [role=menuitemradio]):not(:disabled, [aria-disabled=true])";

/// What closes the menu when picked: an action, a radio or a single-select
/// listbox's option, not a check, nor an item marked `data-stay`.
const PICKS: &str = ":is([role=menuitem], [role=menuitemradio], [role=listbox]:not([aria-multiselectable=true]) [role=option]):not(:disabled, [aria-disabled=true], [data-stay])";

/// What Tab moves between in a menu that holds fields.
const TABBABLE: &str = "input:not(:disabled), textarea:not(:disabled), select:not(:disabled), button:not(:disabled), a[href], [tabindex]:not([tabindex='-1'])";

/// How long a touch is held to open a context menu, in milliseconds.
const LONG_PRESS_MS: u32 = 500;

/// How far a touch may move and still be a long press, in pixels.
const LONG_PRESS_SLOP: u32 = 10;

/// A menu's least width: its token, and the width it opened at, so it
/// never narrows while open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MenuWidth {
    /// `--menu-width`.
    #[default]
    Regular,
    /// `--menu-width-wide`: a list of names.
    Wide,
    /// `--menu-width-wider`: rows with a second line.
    Wider,
    /// `--menu-width-panel`, fixed: a form-like panel.
    Panel,
}

class_options! {
    /// A menu's open list, for markup of one's own:
    /// `MenuSurface::default().tight(true).placed(placed).classes()`.
    /// `menu`, its width's modifier, `tight` for rows without a gap, `sheet`
    /// when it becomes one on a phone, and `placed` once it has been placed
    /// (hidden until then).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct MenuSurface {
        pub width: MenuWidth,
        pub tight: bool,
        pub sheet: bool,
        pub placed: bool,
    }
}

impl MenuSurface {
    pub fn classes(&self) -> Classes {
        let width = match self.width {
            MenuWidth::Regular => None,
            MenuWidth::Wide => Some(class::WIDE),
            MenuWidth::Wider => Some(class::WIDER),
            MenuWidth::Panel => Some(class::PANEL),
        };
        classes!(
            class::MENU,
            width,
            self.tight.then_some(class::TIGHT),
            self.sheet.then_some(class::SHEET),
            self.placed.then_some(class::PLACED)
        )
    }
}

fn items_of(list: &NodeRef) -> Vec<HtmlElement> {
    let Some(list) = list.cast::<Element>() else {
        return Vec::new();
    };
    let Ok(found) = list.query_selector_all(ITEMS) else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
        .collect()
}

fn focused(items: &[HtmlElement]) -> Option<usize> {
    let active = web_sys::window()?.document()?.active_element()?;
    items
        .iter()
        .position(|item| AsRef::<Element>::as_ref(item) == &active)
}

/// The label an item is found by in type-ahead.
fn label_of(item: &HtmlElement) -> String {
    item.query_selector(&format!(".{}", class::MENU_ITEM_LABEL))
        .ok()
        .flatten()
        .and_then(|label| label.text_content())
        .or_else(|| item.text_content())
        .unwrap_or_default()
}

/// The item Left or Right goes to among the focused item's `[role=group]`,
/// wrapping: a row of items, such as radios.
fn across(key: &str) -> Option<HtmlElement> {
    let active = web_sys::window()?.document()?.active_element()?;
    let group = active.closest("[role=group]").ok()??;
    let found = group.query_selector_all(ITEMS).ok()?;
    let items: Vec<HtmlElement> = (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
        .collect();
    let at = items
        .iter()
        .position(|item| AsRef::<Element>::as_ref(item) == &active)?;
    let to = if key == "ArrowLeft" {
        at.checked_sub(1).unwrap_or(items.len().saturating_sub(1))
    } else {
        at.checked_add(1)
            .filter(|&to| to < items.len())
            .unwrap_or(0)
    };
    (to != at).then(|| items.get(to).cloned()).flatten()
}

/// Focuses `element` where the page stands.
fn focus_quietly(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    _ = element.focus_with_options(&options);
}

fn is_field(e: &Element) -> bool {
    e.matches("input, textarea, select").unwrap_or(false)
}

/// Whether Tab (Shift+Tab with `back`) has another of the list's own
/// controls to go to: only in a list that holds fields.
fn tabs_within(list: &NodeRef, back: bool) -> bool {
    let Some(list) = list.cast::<Element>() else {
        return false;
    };
    if !list
        .query_selector("input, textarea, select")
        .is_ok_and(|f| f.is_some())
    {
        return false;
    }
    let Ok(found) = list.query_selector_all(TABBABLE) else {
        return false;
    };
    let shown: Vec<Element> = (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<Element>().ok())
        .filter(|e| {
            let r = e.get_bounding_client_rect();
            r.width() > 0.0 || r.height() > 0.0
        })
        .collect();
    let active = web_sys::window().and_then(|w| w.document()?.active_element());
    let Some(at) = active.and_then(|a| shown.iter().position(|e| *e == a)) else {
        return false;
    };
    if back {
        at > 0
    } else {
        at.saturating_add(1) < shown.len()
    }
}

/// Whether focus is in `list`, or nowhere.
fn focus_in(list: &NodeRef) -> bool {
    let active = web_sys::window().and_then(|w| w.document()?.active_element());
    crate::placement::focus_lost()
        || list
            .get()
            .is_some_and(|l| active.is_some_and(|a| l.contains(Some(a.as_ref()))))
}

/// The keyboard of an open menu's list: arrows, Home, End, type-ahead;
/// Tab closes it and moves on from where focus goes `back` to, unless it
/// moves between the list's own fields and buttons. A focused field keeps
/// its keys. Escape is the popover layer's.
#[hook]
fn use_menu_keys(
    list: NodeRef,
    back: Callback<()>,
    close: Callback<()>,
) -> Callback<KeyboardEvent> {
    let typed = use_mut_ref(Typeahead::default);
    Callback::from(move |e: KeyboardEvent| {
        if e.key() == "Tab" {
            if tabs_within(&list, e.shift_key()) {
                return;
            }
            // The browser's Tab then moves on from the opener.
            back.emit(());
            close.emit(());
            return;
        }
        if e.target_dyn_into::<Element>().is_some_and(|t| is_field(&t)) {
            return;
        }
        if matches!(e.key().as_str(), "ArrowLeft" | "ArrowRight") {
            if let Some(item) = across(&e.key()) {
                e.prevent_default();
                _ = item.focus();
                if item.has_attribute("data-stay")
                    && item.get_attribute("role").as_deref() == Some("menuitemradio")
                {
                    item.click();
                }
            }
            return;
        }
        let items = items_of(&list);
        let at = focused(&items);
        let next = match menu_step(&e.key(), at, items.len()) {
            Some(next) => Some(next),
            None => {
                let Some(c) = printable(&e) else { return };
                let mut typed = typed.borrow_mut();
                // Space activates the item unless a search is under way.
                let Some(query) = typed.push(c, e.time_stamp()) else {
                    // A button does so itself, a link does not.
                    if let Some(link) = at
                        .and_then(|i| items.get(i))
                        .filter(|item| item.tag_name() == "A")
                    {
                        e.prevent_default();
                        link.click();
                    }
                    return;
                };
                let labels: Vec<_> = items.iter().map(label_of).collect();
                typeahead(&labels, at, query)
            }
        };
        e.prevent_default();
        if let Some(item) = next.and_then(|i| items.get(i)) {
            _ = item.focus();
        }
    })
}

/// Focuses the list's checked radio once the menu is placed, else its
/// first item, else (a menu holding only fields) its first control.
#[hook]
fn use_focus_first(list: NodeRef, placed: bool) {
    use_effect_with(placed, move |&placed| {
        if !placed {
            return;
        }
        let items = items_of(&list);
        let checked = items.iter().find(|i| {
            i.get_attribute("role").as_deref() == Some("menuitemradio")
                && i.get_attribute("aria-checked").as_deref() == Some("true")
        });
        let control = || {
            list.cast::<Element>()?
                .query_selector(TABBABLE)
                .ok()??
                .dyn_into::<HtmlElement>()
                .ok()
        };
        if let Some(item) = checked
            .cloned()
            .or_else(|| items.first().cloned())
            .or_else(control)
        {
            _ = item.focus();
        }
    });
}

/// Holds the width a menu opened at while it stays open.
#[hook]
pub(crate) fn use_held_width(list: NodeRef, placed: bool) -> Option<i32> {
    let held = use_state_eq(|| None::<i32>);
    {
        let held = held.clone();
        use_effect_with(placed, move |&placed| {
            held.set(
                placed
                    .then(|| list.cast::<HtmlElement>().map(|l| l.offset_width()))
                    .flatten(),
            );
        });
    }
    *held
}

#[derive(Properties, PartialEq)]
struct ListProps {
    anchor: NodeRef,
    open: bool,
    on_dismiss: Callback<Dismiss>,
    /// Gives focus back to the opener (or what had it), at once.
    back: Callback<()>,
    side: Side,
    align: PopoverAlign,
    within: Option<AttrValue>,
    width: MenuWidth,
    tight: bool,
    sheet: bool,
    label: Option<AttrValue>,
    class: Classes,
    testid: Option<AttrValue>,
    /// Rendered, hidden, while closed.
    #[prop_or_default]
    keep_mounted: bool,
    children: Html,
}

/// The open list in the overlay layer: placed beside `anchor`, closed by a
/// pick, Tab, Escape or a press outside. A pick gives focus `back` before
/// the menu goes, so a dialog it opens returns focus there when it closes.
#[function_component]
fn MenuList(props: &ListProps) -> Html {
    let overlays = use_overlays();
    let list = use_node_ref();
    let (placed, escape) = crate::popover::use_popover_keyed(
        props.open,
        props.anchor.clone(),
        list.clone(),
        props.side,
        props.align,
        props.within.clone(),
        props.on_dismiss.clone(),
    );
    use_focus_first(list.clone(), placed.is_some());
    let held = use_held_width(list.clone(), placed.is_some());
    let onkeydown = use_menu_keys(
        list.clone(),
        props.back.clone(),
        props.on_dismiss.reform(|()| Dismiss::Close),
    );

    if !props.open && !props.keep_mounted {
        return Html::default();
    }

    let onclick = {
        let (on_dismiss, back, list) = (props.on_dismiss.clone(), props.back.clone(), list.clone());
        Callback::from(move |e: MouseEvent| {
            let picked = e
                .target_dyn_into::<Element>()
                .and_then(|t| t.closest(PICKS).ok().flatten());
            if picked.is_some() {
                if focus_in(&list) {
                    back.emit(());
                }
                on_dismiss.emit(Dismiss::Close);
            }
        })
    };
    let style = placed.map(|p| {
        let held = held.map_or(String::new(), |w| format!(" --menu-open-width: {w}px;"));
        format!("{}{held}", p.style())
    });

    overlays.portal(html! {
        <>
            if props.sheet && props.open {
                <div class={class::MENU_SCRIM} aria-hidden="true"></div>
            }
            { with_testid(html! { <div ref={list}
                class={classes!(MenuSurface::default().width(props.width).tight(props.tight).sheet(props.sheet).placed(placed.is_some()).classes(), props.class.clone())}
                hidden={!props.open}
                role="menu" aria-label={props.label.clone()} {style} {onclick} onkeydown={escape.after(onkeydown)}>
                { props.children.clone() }
            </div> }, props.testid.clone()) }
        </>
    })
}

/// Opens a menu by a right-click on what its opener is in; a second one
/// reaches the browser's own menu.
pub(crate) fn right_click(
    is_open: bool,
    disabled: bool,
    set_open: Callback<bool>,
) -> Callback<MouseEvent> {
    Callback::from(move |e: MouseEvent| {
        if !disabled && !is_open {
            e.prevent_default();
            set_open.emit(true);
        }
    })
}

/// Its own open state, or its owner's.
#[hook]
fn use_open(open: Option<bool>, on_toggle: Callback<bool>) -> (bool, Callback<bool>) {
    let own = use_state(|| false);
    let is_open = open.unwrap_or(*own);
    let set = {
        let controlled = open.is_some();
        Callback::from(move |next: bool| {
            if !controlled {
                own.set(next);
            }
            on_toggle.emit(next);
        })
    };
    (is_open, set)
}

#[derive(Properties, PartialEq)]
pub struct MenuProps {
    /// The opener's visible text; without it the opener is its icon alone.
    #[prop_or_default]
    pub text: Html,
    /// The opener's icon, which the app supplies; without one, a text
    /// opener ends in a chevron.
    #[prop_or_default]
    pub icon: Option<Html>,
    /// The opener ends in a chevron after its icon, as a text opener does
    /// without one.
    #[prop_or_default]
    pub chevron: bool,
    /// The opener is its icon alone below the phone breakpoint
    /// ([`ButtonProps::fold`](crate::ButtonProps::fold)).
    #[prop_or_default]
    pub fold: bool,
    /// The opener is its icon alone from the phone breakpoint up
    /// ([`ButtonProps::fold_wide`](crate::ButtonProps::fold_wide)).
    #[prop_or_default]
    pub fold_wide: bool,
    /// The accessible name of the opener and the menu (`aria-label`).
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub variant: ButtonVariant,
    /// The opener's size: the full control height unless set.
    #[prop_or_default]
    pub size: ButtonSize,
    /// The opener's classes, beside the button's.
    #[prop_or_default]
    pub opener_class: Classes,
    /// The opener's tooltip (`data-tip`, for [`DataTips`](crate::DataTips)).
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    /// The opener's native tooltip (`title`).
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// A click on the opener does this instead of opening the menu, for an
    /// opener that is a tool of its own; a right-click (a long press on a
    /// touch screen) opens the menu, as it does for a [`MenuProps::pressed`]
    /// toggle.
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
    /// The opener is a toggle and whether it is on (`aria-pressed`).
    #[prop_or_default]
    pub pressed: Option<bool>,
    #[prop_or_default]
    pub width: MenuWidth,
    /// No gap between rows.
    #[prop_or_default]
    pub tight: bool,
    /// Below the phone breakpoint, a sheet from the bottom over a scrim
    /// (`SHEET`), as a popover is; off by default.
    #[prop_or_default]
    pub sheet: bool,
    #[prop_or_default]
    pub side: Side,
    /// `End` by default, so it opens toward the page from an opener at a
    /// row's end.
    #[prop_or(PopoverAlign::End)]
    pub align: PopoverAlign,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it (a window of the app's), not the viewport alone.
    #[prop_or_default]
    pub within: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    /// Open, for a menu its owner also opens another way (a right-click on
    /// its row); its own state when `None`.
    #[prop_or_default]
    pub open: Option<bool>,
    /// Told whenever it would open or close.
    #[prop_or_default]
    pub on_toggle: Callback<bool>,
    /// The menu's classes.
    #[prop_or_default]
    pub class: Classes,
    /// The menu's test id; its opener's is it suffixed `-toggle`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The opener's test id, in place of [`MenuProps::testid`] suffixed
    /// `-toggle`.
    #[prop_or_default]
    pub opener_testid: Option<AttrValue>,
    /// Keep the items rendered, hidden, while the menu is closed: for an
    /// item that owns what it opens (a dialog), which closing the menu must
    /// not drop. Off by default: a closed menu renders no list.
    #[prop_or_default]
    pub keep_mounted: bool,
    /// The items: [`MenuItem`], [`MenuCheck`], [`MenuRadio`],
    /// [`MenuSeparator`], [`MenuHeading`], [`MenuNote`].
    #[prop_or_default]
    pub children: Html,
}

impl Default for MenuProps {
    fn default() -> Self {
        Self {
            text: Default::default(),
            icon: Default::default(),
            chevron: Default::default(),
            fold: Default::default(),
            fold_wide: Default::default(),
            label: Default::default(),
            variant: Default::default(),
            size: Default::default(),
            opener_class: Default::default(),
            tip: Default::default(),
            title: Default::default(),
            onclick: Default::default(),
            pressed: Default::default(),
            width: Default::default(),
            tight: Default::default(),
            sheet: Default::default(),
            side: Default::default(),
            align: ::yew::html::IntoPropValue::into_prop_value(PopoverAlign::End),
            within: Default::default(),
            disabled: Default::default(),
            open: Default::default(),
            on_toggle: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            opener_testid: Default::default(),
            keep_mounted: Default::default(),
            children: Default::default(),
        }
    }
}

/// A button opening a list of actions beside it in the overlay layer. A
/// pick, Tab, Escape or a press outside closes it, and all but the press
/// give focus back to the opener (Tab then moves on from it); the arrows,
/// Home, End and type-ahead move between its items.
#[function_component]
pub fn Menu(props: &MenuProps) -> Html {
    let opener = use_node_ref();
    let (is_open, set_open) = use_open(props.open, props.on_toggle.clone());
    let onclick = {
        let (set_open, onclick) = (set_open.clone(), props.onclick.clone());
        Callback::from(move |e: MouseEvent| match &onclick {
            Some(onclick) => {
                if is_open {
                    set_open.emit(false);
                }
                onclick.emit(e);
            }
            None => set_open.emit(!is_open),
        })
    };
    let oncontextmenu = right_click(is_open, props.disabled, set_open.clone());
    let on_dismiss = set_open.reform(|_: Dismiss| false);
    let back = {
        let opener = opener.clone();
        Callback::from(move |()| {
            if let Some(opener) = opener.cast::<HtmlElement>() {
                focus_quietly(&opener);
            }
        })
    };
    // Focus left on the opener (a panel of text alone): its keys close it.
    let onkeydown = {
        let set_open = set_open.clone();
        Callback::from(move |e: KeyboardEvent| {
            if !is_open {
                return;
            }
            match e.key().as_str() {
                "Escape" => {
                    e.stop_propagation();
                    set_open.emit(false);
                }
                "Tab" => set_open.emit(false),
                _ => {}
            }
        })
    };
    let has_text = !crate::button::is_empty(&props.text);
    let (icon, trailing) = match &props.icon {
        Some(icon) => (Some(icon.clone()), false),
        None if has_text => (Some(html! { <Icon glyph={Glyph::ChevronDown} /> }), true),
        None => (Some(html! { <Icon glyph={Glyph::Ellipsis} /> }), false),
    };

    let button = html! {
        <Button node_ref={opener.clone()} variant={props.variant} size={props.size}
            class={props.opener_class.clone()} {icon} {trailing} chevron={props.chevron && props.icon.is_some()}
            fold={props.fold} fold_wide={props.fold_wide}
            label={props.label.clone()} tip={props.tip.clone()} title={props.title.clone()}
            disabled={props.disabled}
            pressed={props.pressed}
            expanded={Some(is_open)} haspopup={AttrValue::Static("menu")}
            testid={props.opener_testid.clone().or_else(|| {
                props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-toggle")))
            })}
            {onclick} {onkeydown}>
            { props.text.clone() }
        </Button>
    };

    html! {
        <>
            // Kept while `onclick` comes and goes, so the opener keeps focus.
            if props.onclick.is_some() || props.pressed.is_some() {
                <span class={class::CONTEXT_TARGET} {oncontextmenu}>{ button }</span>
            } else {
                { button }
            }
            <MenuList anchor={opener} open={is_open} {on_dismiss} {back}
                side={props.side} align={props.align} within={props.within.clone()}
                width={props.width} tight={props.tight} sheet={props.sheet}
                label={props.label.clone()} class={props.class.clone()}
                testid={props.testid.clone()} keep_mounted={props.keep_mounted}>
                { props.children.clone() }
            </MenuList>
        </>
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct MenuItemProps {
    /// Its icon, which the app supplies, in a fixed box.
    #[prop_or_default]
    pub icon: Option<Html>,
    /// Markup leading the row after any icon, at its own width and read
    /// out (`.sockel-menu-item-lead`): a colour swatch, an avatar.
    #[prop_or_default]
    pub lead: Option<Html>,
    /// A second line under the label (an option's detail).
    #[prop_or_default]
    pub detail: Option<AttrValue>,
    /// Markup in the second line, after [`MenuItemProps::detail`]: a mark
    /// or chips the app renders.
    #[prop_or_default]
    pub detail_html: Option<Html>,
    /// A note at the row's end, such as its shortcut.
    #[prop_or_default]
    pub hint: Option<AttrValue>,
    /// Its shortcut as keycaps at the row's end, after any hint (a
    /// [`Chord`](crate::Chord)'s text), also named by `aria-keyshortcuts`.
    #[cfg(feature = "shortcuts")]
    #[prop_or_default]
    pub keys: Option<AttrValue>,
    /// Markup at the row's very end, after any hint and keys, kept whole
    /// (`.sockel-menu-item-end`): a state box the app draws.
    #[prop_or_default]
    pub end: Option<Html>,
    /// A link row (`<a>`): picking it follows the link (through the app's
    /// [`Navigate`](crate::Navigate), when it provides one) and closes the
    /// menu.
    #[prop_or_default]
    pub href: Option<AttrValue>,
    /// A link row opening in a new tab (`target="_blank"`,
    /// `rel="noopener noreferrer"`): another site's page.
    #[prop_or_default]
    pub new_tab: bool,
    /// A link row that downloads what it links to (`download`).
    #[prop_or_default]
    pub download: bool,
    /// The row's native tooltip (`title`).
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// Its accessible name (`aria-label`), when it differs from the visible
    /// label.
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    /// A button row that opens a dialog: whether it is open now
    /// (`aria-haspopup="dialog"`, `aria-expanded`).
    #[prop_or_default]
    pub dialog: Option<bool>,
    /// The page shown (`aria-current="page"`), marked, in a menu of links.
    #[prop_or_default]
    pub current: bool,
    /// A styled tip (`data-tip`, for [`DataTips`](crate::DataTips)) naming
    /// what it acts on.
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    /// In the danger colour (Delete).
    #[prop_or_default]
    pub danger: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// Picking it leaves the menu open (`data-stay`): a step to another
    /// list of the same menu.
    #[prop_or_default]
    pub stay: bool,
    /// Whether it is on now (`aria-pressed`), as a tool's row.
    #[prop_or_default]
    pub pressed: Option<bool>,
    /// Working (`aria-busy`).
    #[prop_or_default]
    pub busy: bool,
    /// What it opens (`aria-haspopup`: `"menu"`, `"listbox"`); it wins over
    /// [`MenuItemProps::dialog`]'s `"dialog"`.
    #[prop_or_default]
    pub haspopup: Option<AttrValue>,
    /// More `data-*` attributes (`("data-kind", ..)`) the app's code reads.
    #[prop_or_default]
    pub data: Vec<(&'static str, AttrValue)>,
    /// The row's element.
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The label, which is all of the row's text: a row with several parts
    /// puts its glyph in `icon`, its label here and trailing marks or a
    /// chevron in `end`. Empty, with no detail, the row has no text part;
    /// with only an `icon` it is a lone glyph, centred (`.sockel-glyph-only`).
    #[prop_or_default]
    pub children: Html,
}

/// A menu item's classes: `menu-item`, `danger` in the danger colour. A
/// row of a lone glyph also has `glyph-only`.
pub fn menu_item(danger: bool) -> Classes {
    classes!(class::MENU_ITEM, danger.then_some(class::DANGER))
}

/// The row every item is: an optional mark (a check's or radio's, whose
/// box is always there), an icon, the label and its detail, a hint.
struct Row<'a> {
    role: &'static str,
    checked: Option<bool>,
    props: &'a MenuItemProps,
    onclick: Callback<MouseEvent>,
    /// The app's router, for a link row.
    navigate: Option<crate::Navigate>,
}

impl Row<'_> {
    fn render(self) -> Html {
        let p = self.props;
        let mark = self.checked.map(|on| {
            html! {
                <span class={classes!(class::MENU_ITEM_MARK, (!on).then_some(class::OFF))} aria-hidden="true">
                    <Icon glyph={Glyph::Check} />
                </span>
            }
        });
        let icon = p.icon.clone().map(|icon| {
            html! { <span class={class::MENU_ITEM_ICON} aria-hidden="true">{ icon }</span> }
        });
        let lead = p.lead.clone().map(|lead| {
            html! { <span class={class::MENU_ITEM_LEAD}>{ lead }</span> }
        });
        let detail = (p.detail.is_some() || p.detail_html.is_some()).then(|| {
            html! {
                <span class={class::MENU_ITEM_DETAIL}>
                    { for p.detail.clone() }
                    { for p.detail_html.clone() }
                </span>
            }
        });
        let text = (detail.is_some() || !crate::button::is_empty(&p.children)).then(|| {
            html! {
                <span class={class::MENU_ITEM_TEXT}>
                    <span class={class::MENU_ITEM_LABEL}>{ p.children.clone() }</span>
                    { for detail }
                </span>
            }
        });
        let end = p.end.clone().map(|end| {
            html! { <span class={class::MENU_ITEM_END}>{ end }</span> }
        });
        let hint = p.hint.clone().map(|hint| {
            html! { <span class={class::MENU_ITEM_HINT}>{ hint }</span> }
        });
        #[cfg(feature = "shortcuts")]
        let hint = hint.into_iter().chain(p.keys.clone().map(|keys| {
            html! { <span class={class::MENU_ITEM_HINT}><crate::Kbd {keys} decorative=true /></span> }
        }));
        #[cfg(feature = "shortcuts")]
        let keyshortcuts = p
            .keys
            .as_deref()
            .map(|keys| crate::Chord::parse(keys).aria(crate::is_apple()));
        #[cfg(not(feature = "shortcuts"))]
        let keyshortcuts: Option<String> = None;
        let onclick = {
            let onclick = crate::navigate::link_click(
                Some(self.onclick),
                p.href.as_ref(),
                self.navigate.as_ref(),
            );
            let disabled = p.disabled;
            Callback::from(move |e: MouseEvent| {
                if let Some(onclick) = onclick.as_ref().filter(|_| !disabled) {
                    onclick.emit(e);
                }
            })
        };
        #[cfg(feature = "shortcuts")]
        let keys_none = p.keys.is_none();
        #[cfg(not(feature = "shortcuts"))]
        let keys_none = true;
        let glyph_only = mark.is_none()
            && icon.is_some()
            && lead.is_none()
            && text.is_none()
            && p.hint.is_none()
            && keys_none
            && end.is_none();
        let content = html! {
            <>
                { for mark }
                { for icon }
                { for lead }
                { for text }
                { for hint }
                { for end }
            </>
        };
        let class = classes!(
            menu_item(p.danger),
            glyph_only.then_some(class::GLYPH_ONLY),
            p.class.clone()
        );
        let disabled = p.disabled.then_some("true");
        let current = p.current.then_some("page");
        let stay = p.stay.then_some("true");
        let pressed = p.pressed.map(|on| on.to_string());
        let busy = p.busy.then_some("true");
        let mut node = match &p.href {
            Some(href) => with_testid(
                html! {
                    <a role={self.role} tabindex="-1" {class}
                        href={(!p.disabled).then(|| href.clone())}
                        target={p.new_tab.then_some("_blank")}
                        rel={p.new_tab.then_some("noopener noreferrer")}
                        download={p.download.then_some("")} title={p.title.clone()}
                        aria-label={p.aria_label.clone()}
                        aria-disabled={disabled} aria-current={current} data-tip={p.tip.clone()}
                        aria-keyshortcuts={keyshortcuts.clone()}
                        aria-pressed={pressed} aria-busy={busy}
                        aria-haspopup={p.haspopup.clone()} ref={p.node_ref.clone()}
                        data-stay={stay} {onclick}>
                        { content }
                    </a>
                },
                p.testid.clone(),
            ),
            None => with_testid(
                html! {
                    <button type="button" role={self.role} tabindex="-1" {class}
                        aria-checked={self.checked.map(|on| on.to_string())}
                        aria-haspopup={p.haspopup.clone().or(p.dialog.map(|_| AttrValue::Static("dialog")))}
                        aria-expanded={p.dialog.map(|open| open.to_string())}
                        title={p.title.clone()} aria-label={p.aria_label.clone()}
                        aria-disabled={disabled} aria-current={current} data-tip={p.tip.clone()}
                        aria-keyshortcuts={keyshortcuts}
                        aria-pressed={pressed} aria-busy={busy} ref={p.node_ref.clone()}
                        data-stay={stay} {onclick}>
                        { content }
                    </button>
                },
                p.testid.clone(),
            ),
        };
        if let Html::VTag(tag) = &mut node {
            for (name, value) in &p.data {
                std::rc::Rc::make_mut(tag).add_attribute(name, value.clone());
            }
        }
        node
    }
}

/// An action: picking it closes the menu.
#[function_component]
pub fn MenuItem(props: &MenuItemProps) -> Html {
    let navigate = crate::use_navigate();
    Row {
        role: "menuitem",
        checked: None,
        props,
        onclick: props.onclick.clone(),
        navigate,
    }
    .render()
}

#[derive(Properties, Default, PartialEq)]
pub struct MenuCheckProps {
    pub checked: bool,
    /// Told the new state; the menu stays open.
    pub on_change: Callback<bool>,
    /// Its icon, in the box after its mark.
    #[prop_or_default]
    pub icon: Option<Html>,
    #[prop_or_default]
    pub detail: Option<AttrValue>,
    #[prop_or_default]
    pub hint: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

fn item_props(
    icon: &Option<Html>,
    detail: &Option<AttrValue>,
    hint: &Option<AttrValue>,
    disabled: bool,
    class: &Classes,
    testid: &Option<AttrValue>,
    children: &Html,
) -> MenuItemProps {
    MenuItemProps {
        icon: icon.clone(),
        detail: detail.clone(),
        lead: None,
        detail_html: None,
        hint: hint.clone(),
        #[cfg(feature = "shortcuts")]
        keys: None,
        end: None,
        href: None,
        new_tab: false,
        download: false,
        title: None,
        aria_label: None,
        dialog: None,
        current: false,
        tip: None,
        danger: false,
        disabled,
        stay: false,
        pressed: None,
        busy: false,
        haspopup: None,
        data: Vec::new(),
        node_ref: NodeRef::default(),
        onclick: Callback::noop(),
        class: class.clone(),
        testid: testid.clone(),
        children: children.clone(),
    }
}

/// An on or off setting (`menuitemcheckbox`): picking it toggles it and
/// leaves the menu open. Its check's box is there either way.
#[function_component]
pub fn MenuCheck(props: &MenuCheckProps) -> Html {
    let item = item_props(
        &props.icon,
        &props.detail,
        &props.hint,
        props.disabled,
        &props.class,
        &props.testid,
        &props.children,
    );
    let checked = props.checked;
    Row {
        role: "menuitemcheckbox",
        checked: Some(checked),
        props: &item,
        onclick: props.on_change.reform(move |_| !checked),
        navigate: None,
    }
    .render()
}

#[derive(Properties, Default, PartialEq)]
pub struct MenuRadioProps {
    pub checked: bool,
    /// Picked; the menu closes, unless `stay`.
    pub on_pick: Callback<()>,
    /// Picking it leaves the menu open (`data-stay`): one of several
    /// choices the menu holds.
    #[prop_or_default]
    pub stay: bool,
    /// Its icon, in the box after its mark.
    #[prop_or_default]
    pub icon: Option<Html>,
    #[prop_or_default]
    pub detail: Option<AttrValue>,
    #[prop_or_default]
    pub hint: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

/// One of a set of choices (`menuitemradio`): picking it closes the menu.
/// Its check's box is there either way.
#[function_component]
pub fn MenuRadio(props: &MenuRadioProps) -> Html {
    let mut item = item_props(
        &props.icon,
        &props.detail,
        &props.hint,
        props.disabled,
        &props.class,
        &props.testid,
        &props.children,
    );
    item.stay = props.stay;
    Row {
        role: "menuitemradio",
        checked: Some(props.checked),
        props: &item,
        onclick: props.on_pick.reform(|_| ()),
        navigate: None,
    }
    .render()
}

#[derive(Properties, Default, PartialEq)]
pub struct MenuPartProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

/// A rule between groups of items.
#[function_component]
pub fn MenuSeparator(props: &MenuPartProps) -> Html {
    with_testid(
        html! { <div role="separator" class={classes!(class::MENU_SEPARATOR, props.class.clone())}></div> },
        props.testid.clone(),
    )
}

/// A group's heading, on one line.
#[function_component]
pub fn MenuHeading(props: &MenuPartProps) -> Html {
    with_testid(
        html! {
            <div role="presentation" class={classes!(class::MENU_HEADING, props.class.clone())}>
                { props.children.clone() }
            </div>
        },
        props.testid.clone(),
    )
}

/// A line of text among the items: that there are none, or what they are.
#[function_component]
pub fn MenuNote(props: &MenuPartProps) -> Html {
    with_testid(
        html! {
            <p role="presentation" class={classes!(class::MENU_NOTE, props.class.clone())}>
                { props.children.clone() }
            </p>
        },
        props.testid.clone(),
    )
}

/// One of a row's actions, shown as its icon and named by its label.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct RowAction {
    pub icon: Html,
    /// Its accessible name and tooltip.
    pub label: AttrValue,
    pub onclick: Callback<MouseEvent>,
    /// Last in the row, muted until pointed at or focused.
    pub danger: bool,
    /// A toggle and whether it is on.
    pub pressed: Option<bool>,
    pub disabled: bool,
    pub testid: Option<AttrValue>,
}

impl RowAction {
    #[must_use]
    pub fn new(icon: Html, label: impl Into<AttrValue>, onclick: Callback<MouseEvent>) -> Self {
        Self {
            icon,
            label: label.into(),
            onclick,
            danger: false,
            pressed: None,
            disabled: false,
            testid: None,
        }
    }

    #[must_use]
    pub fn danger(self, danger: bool) -> Self {
        Self { danger, ..self }
    }

    #[must_use]
    pub fn pressed(self, on: bool) -> Self {
        Self {
            pressed: Some(on),
            ..self
        }
    }

    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }

    #[must_use]
    pub fn testid(self, testid: impl Into<AttrValue>) -> Self {
        Self {
            testid: Some(testid.into()),
            ..self
        }
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct RowActionsProps {
    #[prop_or_default]
    pub actions: Vec<RowAction>,
    /// The overflow menu's items, behind its ellipsis; no menu without.
    #[prop_or_default]
    pub more: Option<Html>,
    /// The overflow menu's opener's accessible name.
    #[prop_or_default]
    pub more_label: Option<AttrValue>,
    /// The menu holds nothing for this row: its opener stays, disabled, so
    /// every row ends the same way.
    #[prop_or_default]
    pub more_disabled: bool,
    /// The overflow menu's test id; its opener's is it suffixed `-toggle`.
    #[prop_or_default]
    pub more_testid: Option<AttrValue>,
    /// Name each action and the overflow opener with a styled tip
    /// (`data-tip`, for [`DataTips`](crate::DataTips)) instead of `title`.
    #[prop_or_default]
    pub tips: bool,
    /// On a phone, fill the line with the danger actions and the menu at its
    /// far end.
    #[prop_or_default]
    pub spread: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// The overflow menu open, for a row that also opens it on a
    /// right-click; its own state when `None`.
    #[prop_or_default]
    pub open: Option<bool>,
    #[prop_or_default]
    pub on_toggle: Callback<bool>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// Shown after the actions, before the danger ones.
    #[prop_or_default]
    pub children: Html,
}

/// A row's actions: small icon buttons of one size, always shown, the
/// danger ones last, then its overflow menu.
#[function_component]
pub fn RowActions(props: &RowActionsProps) -> Html {
    let phrases = use_translator();
    let more_label = label(&phrases, &props.more_label, id!("sockel-row-actions-more"));
    let tips = props.tips;
    let button = |action: &RowAction, end: bool| {
        let (title, tip) = if tips {
            (None, Some(action.label.clone()))
        } else {
            (Some(action.label.clone()), None)
        };
        html! {
            <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}
                class={classes!(action.danger.then_some(class::ROW_ACTION_DANGER), end.then_some(class::END))}
                icon={action.icon.clone()} label={action.label.clone()} {title} {tip}
                pressed={action.pressed} disabled={props.disabled || action.disabled}
                testid={action.testid.clone()} onclick={action.onclick.clone()} />
        }
    };
    let plain = props.actions.iter().filter(|a| !a.danger);
    let plain = plain.map(|action| button(action, false));
    let danger = props.actions.iter().filter(|a| a.danger).enumerate();
    let danger = danger.map(|(at, action)| button(action, props.spread && at == 0));

    with_testid(
        html! {
            <span class={classes!(class::ROW_ACTIONS, props.spread.then_some(class::SPREAD), props.class.clone())}>
                { for plain }
                { props.children.clone() }
                { for danger }
                if let Some(more) = &props.more {
                    <Menu variant={ButtonVariant::Quiet} size={ButtonSize::Small}
                        label={more_label.clone()} disabled={props.disabled || props.more_disabled}
                        tip={tips.then_some(more_label)} testid={props.more_testid.clone()}
                        open={props.open} on_toggle={props.on_toggle.clone()}>
                        { more.clone() }
                    </Menu>
                }
            </span>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, PartialEq)]
pub struct SplitButtonProps {
    /// The main action's label.
    pub text: Html,
    pub onclick: Callback<MouseEvent>,
    #[prop_or(ButtonVariant::Primary)]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub size: ButtonSize,
    /// The main action's icon.
    #[prop_or_default]
    pub icon: Option<Html>,
    /// The chevron's accessible name.
    #[prop_or_default]
    pub menu_label: Option<AttrValue>,
    #[prop_or_default]
    pub width: MenuWidth,
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The menu's items: the action's variants.
    #[prop_or_default]
    pub children: Html,
}

impl Default for SplitButtonProps {
    fn default() -> Self {
        Self {
            text: Default::default(),
            onclick: Default::default(),
            variant: ::yew::html::IntoPropValue::into_prop_value(ButtonVariant::Primary),
            size: Default::default(),
            icon: Default::default(),
            menu_label: Default::default(),
            width: Default::default(),
            busy: Default::default(),
            disabled: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
}

/// A main action joined to a menu of its variants: one control, the two
/// parts sharing a height and a border.
#[function_component]
pub fn SplitButton(props: &SplitButtonProps) -> Html {
    let phrases = use_translator();
    html! {
        <span class={classes!(class::SPLIT_BUTTON, props.class.clone())}>
            <Button variant={props.variant} size={props.size} class={class::SPLIT_BUTTON_MAIN}
                icon={props.icon.clone()} busy={props.busy} disabled={props.disabled}
                testid={props.testid.clone()} onclick={props.onclick.clone()}>
                { props.text.clone() }
            </Button>
            <Menu variant={props.variant} size={props.size}
                opener_class={class::SPLIT_BUTTON_TOGGLE}
                icon={html! { <Icon glyph={Glyph::ChevronDown} /> }}
                label={label(&phrases, &props.menu_label, id!("sockel-split-button-menu"))} width={props.width}
                disabled={props.disabled || props.busy}
                testid={props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-menu")))}>
                { props.children.clone() }
            </Menu>
        </span>
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct ContextMenuProps {
    /// The menu's items.
    pub items: Html,
    #[prop_or_default]
    pub width: MenuWidth,
    #[prop_or_default]
    pub tight: bool,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it (a window of the app's), not the viewport alone.
    #[prop_or_default]
    pub within: Option<AttrValue>,
    /// The menu's accessible name.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// The browser's own menu instead.
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub on_toggle: Callback<bool>,
    /// The menu's classes.
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// What a right-click or a long press opens it on; laid out as if the
    /// ContextMenu were not there (`display: contents`).
    #[prop_or_default]
    pub children: Html,
}

/// Where a context menu opens: a point in viewport coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point(i32, i32);

/// The press that closed a context menu, until the next press or key. The
/// press comes before its `contextmenu` event, which by then finds the menu
/// closed.
struct ClosingPress {
    latest: Rc<Cell<bool>>,
    _listeners: Vec<Listener>,
}

impl ClosingPress {
    fn new() -> Self {
        let latest = Rc::new(Cell::new(true));
        let document = web_sys::window().and_then(|w| w.document());
        let listeners = document.into_iter().flat_map(|document| {
            ["pointerdown", "keydown"].map(|kind| {
                let latest = latest.clone();
                Listener::new(document.clone().into(), kind, true, move |_| {
                    latest.set(false);
                })
            })
        });
        Self {
            _listeners: listeners.collect(),
            latest,
        }
    }
}

/// Whether a right-click is the context menu's own, not the browser's: a
/// second one, with the menu open or just closed by its press, reaches the
/// browser's. A touch's long press is always its own.
fn takes_right_click(disabled: bool, open: bool, closed_by_press: bool, touch: bool) -> bool {
    !disabled && (touch || !(open || closed_by_press))
}

/// A menu opened at the pointer by a right-click on its children, or a
/// long press on a touch screen; otherwise a [`Menu`]'s list. A second
/// right-click closes it and reaches the browser's own menu. Closed by
/// anything but a press outside, it gives focus back to what had it.
#[function_component]
pub fn ContextMenu(props: &ContextMenuProps) -> Html {
    let overlays = use_overlays();
    let at = use_state_eq(|| None::<Point>);
    let point = use_node_ref();
    let press = use_mut_ref(|| None::<(Timer, Point)>);
    let closing = use_mut_ref(|| None::<ClosingPress>);
    // What had focus when it opened, and whether its close gives it back.
    let before = use_mut_ref(|| None::<HtmlElement>);
    let restore = use_mut_ref(|| false);

    let show = {
        let (at, on_toggle, before) = (at.clone(), props.on_toggle.clone(), before.clone());
        Callback::from(move |p: Option<Point>| {
            if p.is_some() && at.is_none() {
                *before.borrow_mut() = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.active_element())
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok());
            }
            on_toggle.emit(p.is_some());
            at.set(p);
        })
    };
    let oncontextmenu = {
        let (show, disabled, open) = (show.clone(), props.disabled, at.is_some());
        let (press, closing) = (press.clone(), closing.clone());
        Callback::from(move |e: MouseEvent| {
            let closed = closing.take().is_some_and(|c| c.latest.get());
            let touch = press.borrow().is_some();
            if takes_right_click(disabled, open, closed, touch) {
                e.prevent_default();
                show.emit(Some(Point(e.client_x(), e.client_y())));
            }
        })
    };
    {
        let press = press.clone();
        use_effect_with((), move |()| move || drop(press.borrow_mut().take()));
    }
    let cancel = {
        let press = press.clone();
        Rc::new(move || {
            press.borrow_mut().take();
        })
    };
    let onpointerdown = {
        let (show, press, cancel, disabled) =
            (show.clone(), press.clone(), cancel.clone(), props.disabled);
        Callback::from(move |e: PointerEvent| {
            cancel();
            if disabled || e.pointer_type() != "touch" {
                return;
            }
            let p = Point(e.client_x(), e.client_y());
            let show = show.clone();
            let timer = Timer::start(LONG_PRESS_MS, move || show.emit(Some(p)));
            *press.borrow_mut() = timer.map(|t| (t, p));
        })
    };
    let onpointermove = {
        let (press, cancel) = (press.clone(), cancel.clone());
        Callback::from(move |e: PointerEvent| {
            let moved = press.borrow().as_ref().is_some_and(|(_, Point(x, y))| {
                e.client_x().abs_diff(*x) > LONG_PRESS_SLOP
                    || e.client_y().abs_diff(*y) > LONG_PRESS_SLOP
            });
            if moved {
                cancel();
            }
        })
    };
    let onpointerup = {
        let cancel = cancel.clone();
        Callback::from(move |_: PointerEvent| cancel())
    };
    let on_dismiss = {
        let (show, restore) = (show.clone(), restore.clone());
        Callback::from(move |why: Dismiss| {
            *restore.borrow_mut() = why.returns_focus();
            *closing.borrow_mut() = (why == Dismiss::Outside).then(ClosingPress::new);
            show.emit(None);
        })
    };
    let back = {
        let before = before.clone();
        Callback::from(move |()| {
            if let Some(before) = before.borrow().as_ref() {
                focus_quietly(before);
            }
        })
    };
    {
        let open = at.is_some();
        use_effect_with(open, move |&open| {
            let back = before.borrow_mut().take();
            if !open
                && std::mem::take(&mut *restore.borrow_mut())
                && crate::placement::focus_lost()
                && let Some(back) = back
            {
                _ = back.focus();
            } else if open {
                *before.borrow_mut() = back;
            }
        });
    }
    let point_style = at.map(|Point(x, y)| format!("--menu-x: {x}px; --menu-y: {y}px;"));
    let open = at.is_some();

    html! {
        <div class={class::CONTEXT_TARGET} {oncontextmenu} {onpointerdown}
            {onpointermove} onpointerup={onpointerup.clone()} onpointercancel={onpointerup}>
            { props.children.clone() }
            if open {
                { overlays.portal(html! {
                    <span ref={point.clone()} class={class::MENU_POINT} style={point_style} aria-hidden="true"></span>
                }) }
            }
            <MenuList anchor={point} {open} {on_dismiss} {back}
                side={Side::Below} align={PopoverAlign::Start} within={props.within.clone()}
                width={props.width} tight={props.tight} sheet=false
                label={props.label.clone()} class={props.class.clone()}
                testid={props.testid.clone()}>
                { props.items.clone() }
            </MenuList>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct MenuPopupProps {
    /// The element it opens beside, the app's own (a toolbar slot, a cell).
    #[prop_or_default]
    pub anchor: NodeRef,
    /// A point in viewport coordinates it opens at instead, as a
    /// [`ContextMenu`] does at the pointer.
    #[prop_or_default]
    pub at: Option<(i32, i32)>,
    pub open: bool,
    /// The owner closes it.
    pub on_dismiss: Callback<Dismiss>,
    #[prop_or_default]
    pub side: Side,
    #[prop_or(PopoverAlign::Start)]
    pub align: PopoverAlign,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it, not the viewport alone.
    #[prop_or_default]
    pub within: Option<AttrValue>,
    #[prop_or_default]
    pub width: MenuWidth,
    #[prop_or_default]
    pub tight: bool,
    #[prop_or_default]
    pub sheet: bool,
    /// The menu's accessible name.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub keep_mounted: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    pub children: Html,
}

impl Default for MenuPopupProps {
    fn default() -> Self {
        Self {
            anchor: Default::default(),
            at: Default::default(),
            open: Default::default(),
            on_dismiss: Default::default(),
            side: Default::default(),
            align: ::yew::html::IntoPropValue::into_prop_value(PopoverAlign::Start),
            within: Default::default(),
            width: Default::default(),
            tight: Default::default(),
            sheet: Default::default(),
            label: Default::default(),
            keep_mounted: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
}

/// A [`Menu`]'s list for an opener the app renders itself: open while
/// `open`, beside `anchor` or at `at`. A pick gives focus back to the anchor.
#[function_component]
pub fn MenuPopup(props: &MenuPopupProps) -> Html {
    let overlays = use_overlays();
    let point = use_node_ref();
    let back = {
        let anchor = props.anchor.clone();
        Callback::from(move |()| {
            if let Some(anchor) = anchor.cast::<HtmlElement>() {
                focus_quietly(&anchor);
            }
        })
    };
    let (anchor, point_span) = match props.at {
        Some((x, y)) => (
            point.clone(),
            props.open.then(|| {
                overlays.portal(html! {
                    <span ref={point} class={class::MENU_POINT}
                        style={format!("--menu-x: {x}px; --menu-y: {y}px;")} aria-hidden="true"></span>
                })
            }),
        ),
        None => (props.anchor.clone(), None),
    };

    html! {
        <>
            { for point_span }
            <MenuList {anchor} open={props.open} on_dismiss={props.on_dismiss.clone()} {back}
                side={props.side} align={props.align} within={props.within.clone()}
                width={props.width} tight={props.tight} sheet={props.sheet}
                label={props.label.clone()} class={props.class.clone()}
                testid={props.testid.clone()} keep_mounted={props.keep_mounted}>
                { props.children.clone() }
            </MenuList>
        </>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn render<C: BaseComponent>(props: C::Properties) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn a_popup_is_a_menu_only_while_open() {
        let popup = |open| {
            render::<MenuPopup>(yew::props!(MenuPopupProps {
                open,
                on_dismiss: Callback::noop(),
                label: Some(AttrValue::from("Grid")),
                children: html! {
                    <>
                        <MenuHeading>{ "Snap" }</MenuHeading>
                        <MenuItem>{ "Beats" }</MenuItem>
                        <MenuSeparator />
                        <MenuNote>{ "Follows the grid" }</MenuNote>
                    </>
                },
            }))
        };
        assert!(!popup(false).contains("role=\"menu\""));
        let html = popup(true);
        assert!(
            html.contains("role=\"menu\"") && html.contains("aria-label=\"Grid\""),
            "{html}"
        );
        for part in [class::MENU_HEADING, class::MENU_SEPARATOR, class::MENU_NOTE] {
            assert!(html.contains(part), "{part} in {html}");
        }
    }

    #[test]
    fn a_disabled_row_neither_moves_nor_closes() {
        assert!(ITEMS.contains("[aria-disabled=true]"));
        assert!(PICKS.contains("[aria-disabled=true]"));
    }

    #[test]
    fn an_item_marked_stay_moves_but_does_not_close() {
        assert!(PICKS.contains("[data-stay]"));
        assert!(!ITEMS.contains("data-stay"));
    }

    #[test]
    fn each_width_and_tight_are_modifiers() {
        let of = |width| names(MenuSurface::default().width(width).classes());
        assert_eq!(of(MenuWidth::Regular), [class::MENU]);
        assert_eq!(of(MenuWidth::Wide), [class::MENU, class::WIDE]);
        assert_eq!(of(MenuWidth::Wider), [class::MENU, class::WIDER]);
        assert_eq!(of(MenuWidth::Panel), [class::MENU, class::PANEL]);
        assert_eq!(
            names(
                MenuSurface::default()
                    .width(MenuWidth::Regular)
                    .tight(true)
                    .sheet(true)
                    .placed(true)
                    .classes()
            ),
            [class::MENU, class::TIGHT, class::SHEET, class::PLACED]
        );
        assert_eq!(names(menu_item(false)), [class::MENU_ITEM]);
        assert_eq!(names(menu_item(true)), [class::MENU_ITEM, class::DANGER]);
    }

    #[test]
    fn a_closed_menu_is_its_opener_alone() {
        let html = render::<Menu>(yew::props!(MenuProps {
            text: html! { "Sort" },
            testid: Some(AttrValue::Static("sort")),
        }));
        assert!(html.contains("aria-haspopup=\"menu\""), "{html}");
        assert!(html.contains("aria-expanded=\"false\""), "{html}");
        assert!(
            html.contains(&format!("{}=\"sort-toggle\"", crate::testid::ATTR)),
            "{html}"
        );
        assert!(!html.contains("role=\"menu\""), "{html}");
        // A text opener ends in its chevron, at the full control height.
        assert!(!html.contains(class::SMALL), "{html}");
        assert!(html.contains(class::BUTTON_LABEL), "{html}");
    }

    #[test]
    fn an_icon_opener_ends_in_a_chevron_only_when_asked() {
        let icons = |chevron| {
            render::<Menu>(yew::props!(MenuProps {
                text: html! { "New" },
                icon: Some(html! { <svg /> }),
                chevron,
            }))
            .matches(class::BUTTON_ICON)
            .count()
        };
        assert_eq!(icons(false), 1);
        assert_eq!(icons(true), 2);
    }

    #[test]
    fn an_opener_folds_to_its_icon() {
        let of = |fold, fold_wide| {
            render::<Menu>(yew::props!(MenuProps {
                text: html! { "Account" },
                icon: Some(html! { <svg /> }),
                fold,
                fold_wide,
            }))
        };
        let label = |fold| format!("\"{} {fold}\"", class::BUTTON_LABEL);
        assert!(!of(false, false).contains(class::FOLD));
        assert!(of(true, false).contains(&label(class::FOLD)));
        assert!(of(false, true).contains(&label(class::FOLD_WIDE)));
    }

    #[test]
    fn an_open_menu_renders_its_items_hidden_until_placed() {
        let html = render::<Menu>(yew::props!(MenuProps {
            open: Some(true),
            label: Some(AttrValue::Static("Row")),
            children: html! {
                <>
                    <MenuHeading>{ "Edit" }</MenuHeading>
                    <MenuItem hint="Ctrl+C" detail="To the clipboard">{ "Copy" }</MenuItem>
                    <MenuSeparator />
                    <MenuItem danger=true>{ "Delete" }</MenuItem>
                </>
            },
        }));
        assert!(html.contains("aria-expanded=\"true\""), "{html}");
        assert!(html.contains("role=\"menu\""), "{html}");
        assert!(!html.contains(class::PLACED), "{html}");
        assert!(html.contains("role=\"menuitem\""), "{html}");
        assert!(html.contains("tabindex=\"-1\""), "{html}");
        assert!(html.contains(class::MENU_ITEM_DETAIL), "{html}");
        assert!(html.contains(class::MENU_ITEM_HINT), "{html}");
        assert!(html.contains(class::MENU_SEPARATOR), "{html}");
        assert!(
            html.contains(&format!("{} {}", class::MENU_ITEM, class::DANGER)),
            "{html}"
        );
    }

    #[test]
    fn a_kept_menu_renders_its_items_hidden_while_closed() {
        let html = render::<Menu>(yew::props!(MenuProps {
            text: html! { "More" },
            keep_mounted: true,
            sheet: true,
            opener_testid: Some(AttrValue::Static("more")),
            children: html! { <MenuItem dialog={Some(false)}>{ "Rename…" }</MenuItem> },
        }));
        assert!(html.contains("aria-expanded=\"false\""), "{html}");
        assert!(
            html.contains(&format!("{}=\"more\"", crate::testid::ATTR)),
            "{html}"
        );
        assert!(html.contains("role=\"menu\""), "{html}");
        assert!(html.contains(" hidden"), "{html}");
        assert!(!html.contains(class::MENU_SCRIM), "{html}");
        assert!(html.contains("aria-haspopup=\"dialog\""), "{html}");
        let html = render::<Menu>(yew::props!(MenuProps {
            open: Some(true),
            keep_mounted: true,
            children: html! { <MenuItem>{ "Rename…" }</MenuItem> },
        }));
        assert!(html.contains("role=\"menu\""), "{html}");
        assert!(!html.contains(" hidden"), "{html}");
    }

    #[test]
    fn a_download_row_downloads_and_takes_a_title() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/export")),
            download: true,
            title: Some(AttrValue::Static("As a file")),
        }));
        assert!(html.contains("download=\"\""), "{html}");
        assert!(html.contains("title=\"As a file\""), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/export")),
        }));
        assert!(!html.contains("download"), "{html}");
        assert!(!html.contains("title"), "{html}");
    }

    #[test]
    fn a_sheet_menu_has_its_scrim() {
        let open = |sheet| {
            render::<Menu>(yew::props!(MenuProps {
                open: Some(true),
                sheet,
                children: html! { <MenuItem>{ "Copy" }</MenuItem> },
            }))
        };
        let html = open(true);
        assert!(html.contains(class::MENU_SCRIM), "{html}");
        assert!(
            html.contains(&format!("{} {}", class::MENU, class::SHEET)),
            "{html}"
        );
        let html = open(false);
        assert!(!html.contains(class::MENU_SCRIM), "{html}");
        assert!(!html.contains(class::SHEET), "{html}");
    }

    #[test]
    fn a_link_item_is_an_anchor_without_its_href_when_disabled() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/help")),
            children: html! { "Help" },
        }));
        assert!(html.starts_with("<a"), "{html}");
        assert!(html.contains("role=\"menuitem\""), "{html}");
        assert!(html.contains("href=\"/help\""), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/help")),
            disabled: true,
        }));
        assert!(!html.contains("href"), "{html}");
        assert!(html.contains("aria-disabled=\"true\""), "{html}");
    }

    #[test]
    fn a_new_tab_link_row_opens_apart_and_its_detail_takes_markup() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("https://example.org/")),
            new_tab: true,
            detail: Some(AttrValue::Static("Lookup")),
            detail_html: Some(html! { <em>{ "chips" }</em> }),
        }));
        assert!(html.contains("target=\"_blank\""), "{html}");
        assert!(html.contains("rel=\"noopener noreferrer\""), "{html}");
        assert!(html.contains("Lookup<em>chips</em>"), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/help")),
        }));
        assert!(!html.contains("target"), "{html}");
        assert!(!html.contains(class::MENU_ITEM_DETAIL), "{html}");
    }

    #[test]
    fn a_choice_takes_an_icon_and_a_note_a_testid() {
        let html = render::<MenuRadio>(yew::props!(MenuRadioProps {
            checked: false,
            on_pick: Callback::noop(),
            icon: Some(html! { <svg /> }),
        }));
        assert!(html.contains(class::MENU_ITEM_ICON), "{html}");
        let html = render::<MenuNote>(yew::props!(MenuPartProps {
            testid: Some(AttrValue::Static("none")),
        }));
        assert!(
            html.contains(&format!("{}=\"none\"", crate::testid::ATTR)),
            "{html}"
        );
    }

    #[test]
    fn an_item_passes_on_pressed_busy_haspopup_and_data() {
        for href in [None, Some(AttrValue::Static("/x"))] {
            let html = render::<MenuItem>(yew::props!(MenuItemProps {
                href: href.clone(),
                pressed: Some(true),
                busy: true,
                haspopup: Some(AttrValue::Static("menu")),
                data: vec![("data-kind", AttrValue::Static("port"))],
                testid: Some(AttrValue::Static("row")),
            }));
            for attr in [
                "aria-pressed=\"true\"",
                "aria-busy=\"true\"",
                "aria-haspopup=\"menu\"",
                "data-kind=\"port\"",
                "role=\"menuitem\"",
                "tabindex=\"-1\"",
            ] {
                assert!(html.contains(attr), "{attr}: {html}");
            }
            let html = render::<MenuItem>(yew::props!(MenuItemProps { href }));
            for attr in ["aria-pressed", "aria-busy", "aria-haspopup", "data-kind"] {
                assert!(!html.contains(attr), "{attr}: {html}");
            }
        }
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            pressed: Some(false),
        }));
        assert!(html.contains("aria-pressed=\"false\""), "{html}");
    }

    #[test]
    fn haspopup_wins_over_a_dialog_rows_and_defaults_are_unchanged() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            dialog: Some(false),
            haspopup: Some(AttrValue::Static("menu")),
        }));
        assert!(html.contains("aria-haspopup=\"menu\""), "{html}");
        assert!(html.contains("aria-expanded=\"false\""), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            children: html! { "Copy" },
        }));
        assert_eq!(
            html,
            format!(
                "<button type=\"button\" role=\"menuitem\" tabindex=\"-1\" class=\"{}\"><span class=\"{}\"><span class=\"{}\">Copy</span></span></button>",
                class::MENU_ITEM,
                class::MENU_ITEM_TEXT,
                class::MENU_ITEM_LABEL
            )
        );
    }

    #[test]
    fn an_item_ends_with_the_apps_markup() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            hint: Some(AttrValue::Static("Ctrl+S")),
            end: Some(html! { <i>{ "box" }</i> }),
            children: html! { "Save" },
        }));
        let hint = html.find(class::MENU_ITEM_HINT).unwrap();
        let end = html
            .find(&format!(
                "<span class=\"{}\"><i>box</i></span>",
                class::MENU_ITEM_END
            ))
            .unwrap_or_else(|| panic!("{html}"));
        assert!(hint < end, "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            children: html! { "Save" },
        }));
        assert!(!html.contains(class::MENU_ITEM_END), "{html}");
    }

    #[test]
    fn an_item_leads_with_the_apps_markup() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            icon: Some(html! { <svg /> }),
            lead: Some(html! { <i>{ "swatch" }</i> }),
            children: html! { "Red" },
        }));
        let icon = html.find(class::MENU_ITEM_ICON).unwrap();
        let lead = html
            .find(&format!(
                "<span class=\"{}\"><i>swatch</i></span>",
                class::MENU_ITEM_LEAD
            ))
            .unwrap_or_else(|| panic!("{html}"));
        let label = html.find(class::MENU_ITEM_LABEL).unwrap();
        assert!(icon < lead && lead < label, "{html}");

        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            icon: Some(html! { <svg /> }),
            lead: Some(html! { <i /> }),
        }));
        assert!(!html.contains(class::GLYPH_ONLY), "{html}");
    }

    #[test]
    fn an_item_takes_an_accessible_name() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            aria_label: Some(AttrValue::Static("Copy the path")),
            children: html! { "Copy" },
        }));
        assert!(html.contains("aria-label=\"Copy the path\""), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/a")),
            aria_label: Some(AttrValue::Static("Open a")),
        }));
        assert!(html.contains("aria-label=\"Open a\""), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            children: html! { "Copy" },
        }));
        assert!(!html.contains("aria-label"), "{html}");
    }

    #[test]
    fn only_a_lone_glyph_row_is_glyph_only() {
        let glyph = || Some(html! { <Icon glyph={Glyph::Plus} /> });
        let html = render::<MenuItem>(yew::props!(MenuItemProps { icon: glyph() }));
        assert!(html.contains(class::GLYPH_ONLY), "{html}");
        for html in [
            render::<MenuItem>(yew::props!(MenuItemProps {
                icon: glyph(),
                children: html! { "Add" },
            })),
            render::<MenuItem>(yew::props!(MenuItemProps {
                icon: glyph(),
                hint: Some(AttrValue::Static("A")),
            })),
            render::<MenuItem>(yew::props!(MenuItemProps {
                icon: glyph(),
                end: Some(html! { <i /> }),
            })),
            render::<MenuItem>(yew::props!(MenuItemProps {
                children: html! { "Add" },
            })),
            render::<MenuItem>(yew::props!(MenuItemProps {})),
        ] {
            assert!(!html.contains(class::GLYPH_ONLY), "{html}");
        }
    }

    #[test]
    fn a_glyph_only_item_has_no_text_part() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            icon: Some(html! { <Icon glyph={Glyph::Plus} /> }),
        }));
        assert!(html.contains(class::MENU_ITEM_ICON), "{html}");
        assert!(!html.contains(class::MENU_ITEM_TEXT), "{html}");
        assert!(!html.contains(class::MENU_ITEM_LABEL), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            icon: Some(html! { <Icon glyph={Glyph::Plus} /> }),
            detail: Some(AttrValue::Static("More")),
        }));
        assert!(html.contains(class::MENU_ITEM_TEXT), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            children: html! { "Copy" },
        }));
        assert!(
            html.contains(&format!(
                "<span class=\"{}\"><span class=\"{}\">Copy</span></span>",
                class::MENU_ITEM_TEXT,
                class::MENU_ITEM_LABEL
            )),
            "{html}"
        );
    }

    #[test]
    fn an_item_takes_a_tip() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            tip: Some(AttrValue::Static("Delete Pia")),
        }));
        assert!(html.contains("data-tip=\"Delete Pia\""), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {}));
        assert!(!html.contains("data-tip"), "{html}");
    }

    #[test]
    fn a_current_item_is_marked_as_the_page_shown() {
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/users")),
            current: true,
        }));
        assert!(html.contains("aria-current=\"page\""), "{html}");
        let html = render::<MenuItem>(yew::props!(MenuItemProps {
            href: Some(AttrValue::Static("/users")),
        }));
        assert!(!html.contains("aria-current"), "{html}");
    }

    #[test]
    fn a_tool_opener_is_pressed_tipped_and_takes_a_right_click() {
        let html = render::<Menu>(yew::props!(MenuProps {
            label: Some(AttrValue::Static("Pen")),
            tip: Some(AttrValue::Static("Pen (right-click for its sizes)")),
            onclick: Some(Callback::noop()),
            pressed: Some(true),
        }));
        assert!(html.contains("aria-pressed=\"true\""), "{html}");
        assert!(html.contains("data-tip=\"Pen (right-click"), "{html}");
        assert!(html.contains(class::CONTEXT_TARGET), "{html}");
        // A plain menu's opener is the button alone.
        let html = render::<Menu>(yew::props!(MenuProps {
            label: Some(AttrValue::Static("Row")),
        }));
        assert!(!html.contains(class::CONTEXT_TARGET), "{html}");
        assert!(!html.contains("data-tip"), "{html}");
    }

    #[test]
    fn tab_reaches_every_control_of_a_field_menu() {
        for part in [
            "input:not(:disabled)",
            "textarea",
            "select",
            "button:not(:disabled)",
            "a[href]",
        ] {
            assert!(TABBABLE.contains(part), "{part}");
        }
    }

    #[test]
    fn a_check_and_a_radio_keep_their_marks_box() {
        let off = render::<MenuCheck>(yew::props!(MenuCheckProps {
            checked: false,
            on_change: Callback::noop(),
            children: html! { "Wrap" },
        }));
        assert!(off.contains("role=\"menuitemcheckbox\""), "{off}");
        assert!(off.contains("aria-checked=\"false\""), "{off}");
        assert!(
            off.contains(&format!("{} {}", class::MENU_ITEM_MARK, class::OFF)),
            "{off}"
        );
        let on = render::<MenuRadio>(yew::props!(MenuRadioProps {
            checked: true,
            on_pick: Callback::noop(),
        }));
        assert!(on.contains("role=\"menuitemradio\""), "{on}");
        assert!(on.contains("aria-checked=\"true\""), "{on}");
        assert!(on.contains(class::MENU_ITEM_MARK), "{on}");
        assert!(!on.contains(class::OFF), "{on}");
    }

    #[test]
    fn row_actions_put_the_danger_ones_last_then_the_menu() {
        let action =
            |label: &'static str| RowAction::new(html! { <svg /> }, label, Callback::noop());
        let html = render::<RowActions>(yew::props!(RowActionsProps {
            actions: vec![action("Delete").danger(true), action("Edit")],
            more: Some(html! { <MenuItem>{ "Rename" }</MenuItem> }),
        }));
        let edit = html.find("aria-label=\"Edit\"").unwrap();
        let delete = html.find("aria-label=\"Delete\"").unwrap();
        let more = html.find("aria-label=\"More actions\"").unwrap();
        assert!(edit < delete && delete < more, "{html}");
        assert!(html.contains(class::ROW_ACTION_DANGER), "{html}");
        assert!(html.contains(class::SMALL), "{html}");
    }

    #[test]
    fn spread_row_actions_end_with_the_danger_ones() {
        let action =
            |label: &'static str| RowAction::new(html! { <svg /> }, label, Callback::noop());
        let render = |spread| {
            render::<RowActions>(yew::props!(RowActionsProps {
                actions: vec![
                    action("Edit"),
                    action("Remove").danger(true),
                    action("Delete").danger(true),
                ],
                spread,
            }))
        };
        let end = format!("{} {}", class::ROW_ACTION_DANGER, class::END);
        let on = render(true);
        assert!(
            on.contains(&format!("{} {}", class::ROW_ACTIONS, class::SPREAD)),
            "{on}"
        );
        assert_eq!(on.matches(&end).count(), 1, "{on}");
        let off = render(false);
        assert!(!off.contains(class::SPREAD), "{off}");
        assert!(!off.contains(&end), "{off}");
    }

    #[test]
    fn row_actions_can_be_tipped_and_their_menu_found() {
        let html = render::<RowActions>(yew::props!(RowActionsProps {
            actions: vec![RowAction::new(html! { <svg /> }, "Edit", Callback::noop())],
            more: Some(html! { <MenuItem>{ "Rename" }</MenuItem> }),
            more_testid: Some(AttrValue::Static("row-more")),
            tips: true,
        }));
        assert!(html.contains("data-tip=\"Edit\""), "{html}");
        assert!(html.contains("data-tip=\"More actions\""), "{html}");
        assert!(!html.contains("title="), "{html}");
        assert!(
            html.contains(&format!("{}=\"row-more-toggle\"", crate::testid::ATTR)),
            "{html}"
        );
        let html = render::<RowActions>(yew::props!(RowActionsProps {
            actions: vec![RowAction::new(html! { <svg /> }, "Edit", Callback::noop())],
        }));
        assert!(html.contains("title=\"Edit\""), "{html}");
        assert!(!html.contains("data-tip"), "{html}");
    }

    #[test]
    fn a_split_button_joins_its_action_and_menu() {
        let html = render::<SplitButton>(yew::props!(SplitButtonProps {
            text: html! { "Save" },
            onclick: Callback::noop(),
        }));
        assert!(html.contains(class::SPLIT_BUTTON_MAIN), "{html}");
        assert!(html.contains(class::SPLIT_BUTTON_TOGGLE), "{html}");
        assert!(html.contains("aria-label=\"More options\""), "{html}");
        assert_eq!(html.matches(class::PRIMARY).count(), 2, "{html}");
    }

    #[test]
    fn a_second_right_click_is_the_browsers() {
        assert!(takes_right_click(false, false, false, false));
        assert!(!takes_right_click(false, true, false, false));
        assert!(!takes_right_click(false, false, true, false));
        // A touch's `contextmenu` can follow the long press that opened it.
        assert!(takes_right_click(false, true, false, true));
        assert!(takes_right_click(false, false, true, true));
        assert!(!takes_right_click(true, false, false, true));
    }

    #[test]
    fn a_context_menu_is_its_children_until_opened() {
        let html = render::<ContextMenu>(yew::props!(ContextMenuProps {
            items: html! { <MenuItem>{ "Copy" }</MenuItem> },
            children: html! { <p>{ "Row" }</p> },
        }));
        assert!(html.contains(class::CONTEXT_TARGET), "{html}");
        assert!(html.contains("<p>Row</p>"), "{html}");
        assert!(!html.contains("role=\"menu\""), "{html}");
    }
}
