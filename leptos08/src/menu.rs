//! Menu, its items, RowActions, SplitButton and ContextMenu
//! (`style/_menu.scss`).

use std::cell::RefCell;
use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::attr::{
    aria_busy, aria_checked, aria_current, aria_disabled, aria_expanded, aria_haspopup,
    aria_keyshortcuts, aria_label, aria_pressed, role, tabindex, title as title_attr,
};
use leptos::ev::{KeyboardEvent, MouseEvent, PointerEvent};
use leptos::prelude::*;
use leptos::tachys::html::event::on;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::l10n::{id, use_phrases};
use crate::local::{Local, after_render};
use crate::menu_keys::{
    ClosingPress, LongPress, MenuKeys, Point, focus_first, focus_in, focus_quietly, picks,
    takes_right_click,
};
use crate::popover::use_popup;
use crate::popup::Stance;
use crate::props::{get, live, own, state, text as optional};
use crate::testid::ATTR;
use crate::{
    Button, ButtonProps, ButtonSize, ButtonVariant, Dismiss, ElementRef, Glyph, Icon, PopoverAlign,
    Side, class, use_navigate, use_overlays,
};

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
    pub fn classes(&self) -> String {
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

/// Holds the width a menu opened at while it stays open.
pub(crate) fn use_held_width(list: ElementRef, placed: Memo<bool>) -> Signal<Option<i32>> {
    let held = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        if !placed.get() {
            held.set(None);
            return;
        }
        after_render(move || {
            let list = untrack(|| list.cast::<HtmlElement>());
            held.try_set(list.map(|list| list.offset_width()));
        });
    });
    held.into()
}

struct List {
    anchor: ElementRef,
    open: Signal<bool>,
    on_dismiss: Callback<Dismiss>,
    /// Gives focus back to the opener (or what had it), at once.
    back: Callback<()>,
    side: Signal<Side>,
    align: Signal<PopoverAlign>,
    within: MaybeProp<String>,
    width: Signal<MenuWidth>,
    tight: Signal<bool>,
    sheet: Signal<bool>,
    label: MaybeProp<String>,
    class: MaybeProp<String>,
    testid: MaybeProp<String>,
    /// Rendered, hidden, while closed.
    keep_mounted: Signal<bool>,
    children: Option<ChildrenFn>,
}

impl List {
    /// The open list in the overlay layer: placed beside `anchor`, closed by
    /// a pick, Tab, Escape or a press outside. A pick gives focus `back`
    /// before the menu goes, so a dialog it opens returns focus there when it
    /// closes.
    fn render(self) -> impl IntoView {
        let Self {
            anchor,
            on_dismiss,
            back,
            side,
            align,
            within,
            width,
            tight,
            sheet,
            label,
            class,
            testid,
            keep_mounted,
            children,
            ..
        } = self;
        let overlays = use_overlays();
        let open = Memo::new(move |_| get(self.open));
        let mounted = Memo::new(move |_| open.get() || get(keep_mounted));
        let list = ElementRef::new();
        let stance = move || Stance {
            side: get(side),
            align: get(align),
            within: own(within),
            ..Stance::default()
        };
        // A kept one is measured only once it is no longer hidden.
        let unhidden = RwSignal::new(false);
        Effect::new(move |_| {
            if open.get() {
                after_render(move || {
                    unhidden.try_set(open.try_get_untracked().unwrap_or_default());
                });
            } else {
                unhidden.set(false);
            }
        });
        let measurable = Memo::new(move |_| open.get() && (!get(keep_mounted) || unhidden.get()));
        let placing = use_popup(measurable.into(), anchor, list, stance, on_dismiss);
        let placed = placing.placed;
        let shown = Memo::new(move |_| get(placed).is_some());
        Effect::new(move |_| {
            if shown.get() {
                // It cannot take the focus while it is hidden.
                after_render(move || {
                    if let Some(list) = list.get_untracked() {
                        focus_first(&list);
                    }
                });
            }
        });
        let held = use_held_width(list, shown);
        let keys = Local::new(|| Rc::new(MenuKeys::default()));

        let keydown = move |e: KeyboardEvent| {
            if let (Some(keys), Some(list)) = (keys.get(), list.get_untracked())
                && keys.press(&list, &e)
            {
                back.try_run(());
                on_dismiss.try_run(Dismiss::Close);
            }
            placing.escape(&e);
        };
        // Ahead of the item's own handler, whose changes are rendered before
        // the click bubbles here: it may disable the item, and a dialog it
        // opens returns focus to what has it then.
        let picked = StoredValue::new(false);
        let picking = move |e: MouseEvent| {
            let picks = picks(&e);
            picked.try_set_value(picks);
            if picks && list.get_untracked().is_some_and(|list| focus_in(&list)) {
                back.try_run(());
            }
        };
        let click = move |_: MouseEvent| {
            if picked.try_update_value(std::mem::take) == Some(true) {
                on_dismiss.try_run(Dismiss::Close);
            }
        };
        let classes = move || {
            let surface = MenuSurface::default()
                .width(get(width))
                .tight(get(tight))
                .sheet(get(sheet))
                .placed(shown.get());
            classes!(surface.classes(), own(class))
        };
        let style = move || {
            get(placed).map(|placed| {
                let held = get(held).map(|w| format!(" --menu-open-width: {w}px;"));
                format!("{}{}", placed.style(), held.unwrap_or_default())
            })
        };
        let view = move || {
            let children = children.clone();
            view! {
                {move || {
                    (get(sheet) && open.get())
                        .then(|| view! { <div class=class::MENU_SCRIM aria-hidden="true"></div> })
                }}
                <div node_ref=list class=classes hidden=move || !open.get() role="menu"
                    aria-label=optional(label) style=style
                    on:click:capture={picking} on:click={click} on:keydown={keydown}
                    {..custom_attribute(ATTR, optional(testid))}>
                    {children.map(|children| children())}
                </div>
            }
        };
        move || mounted.get().then(|| overlays.portal(view.clone()))
    }
}

/// Its own open state, or its owner's, and what changes it.
fn use_open(
    open: MaybeProp<bool>,
    on_toggle: Option<Callback<bool>>,
) -> (Memo<bool>, impl Fn(bool) + Copy + Send + Sync + 'static) {
    let held = RwSignal::new(false);
    let is_open = Memo::new(move |_| own(open).unwrap_or_else(|| held.get()));
    let set = move |next: bool| {
        if untrack(|| own(open)).is_none() {
            held.try_set(next);
        }
        if let Some(on_toggle) = on_toggle {
            on_toggle.try_run(next);
        }
    };
    (is_open, set)
}

/// What gives focus back to `anchor`.
fn back_to(anchor: ElementRef) -> Callback<()> {
    Callback::new(move |()| {
        if let Some(anchor) = untrack(|| anchor.cast::<HtmlElement>()) {
            focus_quietly(&anchor);
        }
    })
}

/// A button opening a list of actions beside it in the overlay layer. A
/// pick, Tab, Escape or a press outside closes it, and all but the press
/// give focus back to the opener (Tab then moves on from it); the arrows,
/// Home, End and type-ahead move between its items.
#[component]
pub fn Menu(
    /// The opener's visible text; without it the opener is its icon alone.
    #[prop(into, optional)]
    text: Option<ViewFn>,
    /// The opener's icon, which the app supplies; without one, a text
    /// opener ends in a chevron.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// The opener ends in a chevron after its icon, as a text opener does
    /// without one.
    #[prop(into, optional)]
    chevron: Signal<bool>,
    /// The opener is its icon alone below the phone breakpoint, as a
    /// [`Button`]'s `fold`.
    #[prop(into, optional)]
    fold: Signal<bool>,
    /// The opener is its icon alone from the phone breakpoint up, as a
    /// [`Button`]'s `fold_wide`.
    #[prop(into, optional)]
    fold_wide: Signal<bool>,
    /// The accessible name of the opener and the menu (`aria-label`).
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    /// The opener's size: the full control height unless set.
    #[prop(into, optional)]
    size: Signal<ButtonSize>,
    /// The opener's classes, beside the button's.
    #[prop(into, optional)]
    opener_class: MaybeProp<String>,
    /// The opener's tooltip (`data-tip`, for `DataTips`).
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    /// The opener's native tooltip (`title`).
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// A click on the opener does this instead of opening the menu, for an
    /// opener that is a tool of its own; a right-click (a long press on a
    /// touch screen) opens the menu, as it does for a `pressed` toggle.
    #[prop(into, optional)]
    on_click: Option<Callback<MouseEvent>>,
    /// The opener is a toggle and whether it is on (`aria-pressed`).
    #[prop(into, optional)]
    pressed: MaybeProp<bool>,
    #[prop(into, optional)] width: Signal<MenuWidth>,
    /// No gap between rows.
    #[prop(into, optional)]
    tight: Signal<bool>,
    /// Below the phone breakpoint, a sheet from the bottom over a scrim
    /// (`SHEET`), as a popover is; off by default.
    #[prop(into, optional)]
    sheet: Signal<bool>,
    #[prop(into, optional)] side: Signal<Side>,
    /// `End` by default, so it opens toward the page from an opener at a
    /// row's end.
    #[prop(into, default = PopoverAlign::End.into())]
    align: Signal<PopoverAlign>,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it (a window of the app's), not the viewport alone.
    #[prop(into, optional)]
    within: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Open, for a menu its owner also opens another way (a right-click on
    /// its row); its own state when `None`.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Told whenever it would open or close.
    #[prop(into, optional)]
    on_toggle: Option<Callback<bool>>,
    /// The menu's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The menu's test id; its opener's is it suffixed `-toggle`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
    /// The opener's test id, in place of `testid` suffixed `-toggle`.
    #[prop(into, optional)]
    opener_testid: MaybeProp<String>,
    /// Keep the items rendered, hidden, while the menu is closed: for an
    /// item that owns what it opens (a dialog), which closing the menu must
    /// not drop. Off by default: a closed menu renders no list.
    #[prop(into, optional)]
    keep_mounted: Signal<bool>,
    /// The items: [`MenuItem`], [`MenuCheck`], [`MenuRadio`],
    /// [`MenuSeparator`], [`MenuHeading`], [`MenuNote`].
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let opener = ElementRef::new();
    let (is_open, set_open) = use_open(open, on_toggle);
    let opened = move || is_open.try_get_untracked().unwrap_or_default();
    let click = move |e: MouseEvent| match on_click {
        Some(on_click) => {
            if opened() {
                set_open(false);
            }
            on_click.try_run(e);
        }
        None => set_open(!opened()),
    };
    // Focus left on the opener (a panel of text alone): its keys close it.
    let keydown = move |e: KeyboardEvent| {
        if !opened() {
            return;
        }
        match e.key().as_str() {
            "Escape" => {
                e.stop_propagation();
                set_open(false);
            }
            "Tab" => set_open(false),
            _ => {}
        }
    };
    let own_icon = icon.is_some();
    let (icon, trailing) = match icon {
        Some(icon) => (icon, false),
        None if text.is_some() => (
            (|| view! { <Icon glyph=Glyph::ChevronDown /> }).into(),
            true,
        ),
        None => ((|| view! { <Icon glyph=Glyph::Ellipsis /> }).into(), false),
    };
    let opener_testid = Signal::derive(move || {
        own(opener_testid).or_else(|| own(testid).map(|testid| format!("{testid}-toggle")))
    });
    let mut button = ButtonProps::builder()
        .node_ref(opener)
        .variant(variant)
        .size(size)
        .class(opener_class)
        .icon(icon)
        .trailing(trailing)
        .chevron(Signal::derive(move || own_icon && get(chevron)))
        .fold(fold)
        .fold_wide(fold_wide)
        .label(label)
        .tip(tip)
        .title(title)
        .disabled(disabled)
        .pressed(pressed)
        .expanded(Signal::derive(move || Some(is_open.get())))
        .testid(opener_testid)
        .on_click(click)
        .build();
    button.children = text.map(|text| Box::new(move || live(text).into_any()) as Children);
    // A tool of its own, which a right-click opens the menu of.
    let is_tool = move || on_click.is_some() || untrack(|| own(pressed)).is_some();
    let right_click = move |e: MouseEvent| {
        if is_tool() && !disabled.try_get_untracked().unwrap_or_default() && !opened() {
            e.prevent_default();
            set_open(true);
        }
    };
    let button = Button(button).add_any_attr((
        aria_haspopup("menu"),
        on(leptos::ev::keydown, keydown),
        on(leptos::ev::contextmenu, right_click),
    ));
    let button = if is_tool() {
        view! { <span class=class::CONTEXT_TARGET>{button}</span> }.into_any()
    } else {
        button.into_any()
    };
    let list = List {
        anchor: opener,
        open: is_open.into(),
        on_dismiss: Callback::new(move |_| set_open(false)),
        back: back_to(opener),
        side,
        align,
        within,
        width,
        tight,
        sheet,
        label,
        class,
        testid,
        keep_mounted,
        children,
    };
    view! {
        {button}
        {list.render()}
    }
}

/// A menu item's classes: `menu-item`, `danger` in the danger colour. A
/// row of a lone glyph also has `glyph-only`.
pub fn menu_item(danger: bool) -> String {
    classes!(class::MENU_ITEM, danger.then_some(class::DANGER))
}

/// An action: picking it closes the menu. More `data-*` attributes the app's
/// code reads go on it as on any component (`attr:data-kind=".."`).
#[component]
pub fn MenuItem(
    /// Its icon, which the app supplies, in a fixed box.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Markup leading the row after any icon, at its own width and read
    /// out (`.sockel-menu-item-lead`): a colour swatch, an avatar.
    #[prop(into, optional)]
    lead: Option<ViewFn>,
    /// A second line under the label (an option's detail).
    #[prop(into, optional)]
    detail: MaybeProp<String>,
    /// Markup in the second line, after `detail`: a mark or chips the app
    /// renders.
    #[prop(into, optional)]
    detail_html: Option<ViewFn>,
    /// A note at the row's end, such as its shortcut.
    #[prop(into, optional)]
    hint: MaybeProp<String>,
    /// Its shortcut as keycaps at the row's end, after any hint (a
    /// `Chord`'s text), also named by `aria-keyshortcuts`; nothing without
    /// the `shortcuts` feature.
    #[prop(into, optional)]
    keys: MaybeProp<String>,
    /// Markup at the row's very end, after any hint and keys, kept whole
    /// (`.sockel-menu-item-end`): a state box the app draws.
    #[prop(into, optional)]
    end: Option<ViewFn>,
    /// A link row (`<a>`): picking it follows the link (through the app's
    /// [`Navigate`](crate::Navigate), when it provides one) and closes the
    /// menu.
    #[prop(into, optional)]
    href: Option<Signal<String>>,
    /// A link row opening in a new tab (`target="_blank"`,
    /// `rel="noopener noreferrer"`): another site's page.
    #[prop(into, optional)]
    new_tab: Signal<bool>,
    /// A link row that downloads what it links to (`download`).
    #[prop(into, optional)]
    download: Signal<bool>,
    /// The row's native tooltip (`title`).
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// Its accessible name (`aria-label`), when it differs from the visible
    /// label.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// A button row that opens a dialog: whether it is open now
    /// (`aria-haspopup="dialog"`, `aria-expanded`).
    #[prop(into, optional)]
    dialog: MaybeProp<bool>,
    /// The page shown (`aria-current="page"`), marked, in a menu of links.
    #[prop(into, optional)]
    current: Signal<bool>,
    /// A styled tip (`data-tip`, for `DataTips`) naming what it acts on.
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    /// In the danger colour (Delete).
    #[prop(into, optional)]
    danger: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Picking it leaves the menu open (`data-stay`): a step to another
    /// list of the same menu.
    #[prop(into, optional)]
    stay: Signal<bool>,
    /// Whether it is on now (`aria-pressed`), as a tool's row.
    #[prop(into, optional)]
    pressed: MaybeProp<bool>,
    /// Working (`aria-busy`).
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// What it opens (`aria-haspopup`: `"menu"`, `"listbox"`); it wins over
    /// `dialog`'s `"dialog"`.
    #[prop(into, optional)]
    haspopup: MaybeProp<String>,
    /// The row's element.
    #[prop(optional)]
    node_ref: ElementRef,
    #[prop(into, optional)] on_click: Option<Callback<MouseEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The label, which is all of the row's text: a row with several parts
    /// puts its glyph in `icon`, its label here and trailing marks or a
    /// chevron in `end`. Without it or a detail the row has no text part;
    /// with only an `icon` it is a lone glyph, centred (`.sockel-glyph-only`).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    Row {
        role: "menuitem",
        checked: MaybeProp::default(),
        icon,
        lead,
        detail,
        detail_html,
        hint,
        keys,
        end,
        href,
        new_tab,
        download,
        title,
        label,
        dialog,
        current,
        tip,
        danger,
        disabled,
        stay,
        pressed,
        busy,
        haspopup,
        node_ref,
        on_click,
        class,
        testid,
        children,
    }
    .render()
}

/// The row every item is: an optional mark (a check's or radio's, whose
/// box is always there), an icon, the label and its detail, a hint.
#[derive(Default)]
struct Row {
    role: &'static str,
    checked: MaybeProp<bool>,
    icon: Option<ViewFn>,
    lead: Option<ViewFn>,
    detail: MaybeProp<String>,
    detail_html: Option<ViewFn>,
    hint: MaybeProp<String>,
    keys: MaybeProp<String>,
    end: Option<ViewFn>,
    href: Option<Signal<String>>,
    new_tab: Signal<bool>,
    download: Signal<bool>,
    title: MaybeProp<String>,
    label: MaybeProp<String>,
    dialog: MaybeProp<bool>,
    current: Signal<bool>,
    tip: MaybeProp<String>,
    danger: Signal<bool>,
    disabled: Signal<bool>,
    stay: Signal<bool>,
    pressed: MaybeProp<bool>,
    busy: Signal<bool>,
    haspopup: MaybeProp<String>,
    node_ref: ElementRef,
    on_click: Option<Callback<MouseEvent>>,
    class: MaybeProp<String>,
    testid: MaybeProp<String>,
    children: Option<Children>,
}

#[cfg(feature = "shortcuts")]
fn keycaps(keys: MaybeProp<String>) -> impl IntoView {
    move || {
        own(keys).map(|keys| {
            view! {
                <span class=class::MENU_ITEM_HINT><crate::Kbd keys decorative=true /></span>
            }
        })
    }
}

#[cfg(not(feature = "shortcuts"))]
fn keycaps(_: MaybeProp<String>) -> impl IntoView {}

/// `keys` as `aria-keyshortcuts` names them.
fn key_names(keys: MaybeProp<String>) -> Option<String> {
    #[cfg(feature = "shortcuts")]
    return own(keys).map(|keys| crate::Chord::parse(&keys).aria(crate::is_apple()));
    #[cfg(not(feature = "shortcuts"))]
    return own(keys).and(None);
}

impl Row {
    fn render(self) -> AnyView {
        let Self {
            checked,
            detail,
            hint,
            keys,
            href,
            disabled,
            danger,
            on_click,
            class,
            dialog,
            haspopup,
            new_tab,
            download,
            ..
        } = self;
        // Whether it is a check or radio stays as it is made.
        let marked = untrack(|| own(checked)).is_some();
        let mark = marked.then(|| {
            view! {
                <span aria-hidden="true" class=move || {
                    let off = own(checked) != Some(true);
                    classes!(class::MENU_ITEM_MARK, off.then_some(class::OFF))
                }>
                    <Icon glyph=Glyph::Check />
                </span>
            }
        });
        let (icon, lead, end) = (self.icon, self.lead, self.end);
        let lone = !marked
            && icon.is_some()
            && lead.is_none()
            && self.children.is_none()
            && self.detail_html.is_none()
            && end.is_none();
        let glyph_only = move || {
            let keyed = cfg!(feature = "shortcuts") && own(keys).is_some();
            lone && own(detail).is_none() && own(hint).is_none() && !keyed
        };
        let icon = icon.map(|icon| {
            view! { <span class=class::MENU_ITEM_ICON aria-hidden="true">{live(icon)}</span> }
        });
        let lead = lead.map(|lead| view! { <span class=class::MENU_ITEM_LEAD>{live(lead)}</span> });
        let end = end.map(|end| view! { <span class=class::MENU_ITEM_END>{live(end)}</span> });
        let detail_html = self.detail_html;
        let has_detail = Memo::new({
            let markup = detail_html.is_some();
            move |_| markup || own(detail).is_some()
        });
        let second = move || {
            has_detail.get().then(|| {
                view! {
                    <span class=class::MENU_ITEM_DETAIL>
                        {optional(detail)} {detail_html.as_ref().map(ViewFn::run)}
                    </span>
                }
            })
        };
        let text = match self.children {
            Some(children) => view! {
                <span class=class::MENU_ITEM_TEXT>
                    <span class=class::MENU_ITEM_LABEL>{children()}</span>
                    {second}
                </span>
            }
            .into_any(),
            None => (move || {
                has_detail.get().then(|| {
                    view! {
                        <span class=class::MENU_ITEM_TEXT>
                            <span class=class::MENU_ITEM_LABEL></span>
                            {second.clone()}
                        </span>
                    }
                })
            })
            .into_any(),
        };
        let hint =
            move || own(hint).map(|hint| view! { <span class=class::MENU_ITEM_HINT>{hint}</span> });
        let content = view! { {mark}{icon}{lead}{text}{hint}{keycaps(keys)}{end} };

        let navigate = use_navigate();
        let click = move |e: MouseEvent| {
            if disabled.try_get_untracked().unwrap_or_default() {
                return;
            }
            if let Some(on_click) = on_click {
                on_click.try_run(e.clone());
            }
            if let (Some(href), Some(navigate)) = (href, navigate)
                && let Some(href) = href.try_get_untracked()
            {
                navigate.follow(&href, &e);
            }
        };
        let classes = move || {
            let lone = glyph_only().then_some(class::GLYPH_ONLY);
            classes!(menu_item(get(danger)), lone, own(class))
        };
        let on_when = |signal: Signal<bool>| move || get(signal).then_some("true");
        let current = self.current;
        let shared = (
            role(self.role),
            tabindex("-1"),
            title_attr(optional(self.title)),
            aria_label(optional(self.label)),
            aria_disabled(on_when(disabled)),
            aria_current(move || get(current).then_some("page")),
            aria_keyshortcuts(move || key_names(keys)),
            aria_pressed(state(self.pressed)),
            aria_busy(on_when(self.busy)),
            custom_attribute("data-tip", optional(self.tip)),
            custom_attribute("data-stay", on_when(self.stay)),
            custom_attribute(ATTR, optional(self.testid)),
        );
        let node_ref = self.node_ref;
        match href {
            Some(href) => view! {
                <a node_ref=node_ref class=classes
                    href=move || (!get(disabled)).then(|| get(href))
                    target=move || get(new_tab).then_some("_blank")
                    rel=move || get(new_tab).then_some("noopener noreferrer")
                    download=move || get(download).then_some("")
                    aria-haspopup=optional(haspopup) on:click={click} {..shared}>
                    {content}
                </a>
            }
            .into_any(),
            None => {
                let popup =
                    move || own(haspopup).or_else(|| own(dialog).map(|_| "dialog".to_owned()));
                let states = (
                    aria_checked(state(checked)),
                    aria_expanded(state(dialog)),
                    aria_haspopup(popup),
                );
                view! {
                    <button type="button" node_ref=node_ref class=classes on:click={click}
                        {..states} {..shared}>
                        {content}
                    </button>
                }
                .into_any()
            }
        }
    }
}

/// An on or off setting (`menuitemcheckbox`): picking it toggles it and
/// leaves the menu open. Its check's box is there either way.
#[component]
pub fn MenuCheck(
    #[prop(into)] checked: Signal<bool>,
    /// Told the new state; the menu stays open.
    #[prop(into)]
    on_change: Callback<bool>,
    /// Its icon, in the box after its mark.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    #[prop(into, optional)] detail: MaybeProp<String>,
    #[prop(into, optional)] hint: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    Row {
        role: "menuitemcheckbox",
        checked: checked.into(),
        on_click: Some(Callback::new(move |_| {
            on_change.try_run(!checked.try_get_untracked().unwrap_or_default());
        })),
        icon,
        detail,
        hint,
        disabled,
        class,
        testid,
        children,
        ..Row::default()
    }
    .render()
}

/// One of a set of choices (`menuitemradio`): picking it closes the menu.
/// Its check's box is there either way.
#[component]
pub fn MenuRadio(
    #[prop(into)] checked: Signal<bool>,
    /// Picked; the menu closes, unless `stay`.
    #[prop(into)]
    on_pick: Callback<()>,
    /// Picking it leaves the menu open (`data-stay`): one of several
    /// choices the menu holds.
    #[prop(into, optional)]
    stay: Signal<bool>,
    /// Its icon, in the box after its mark.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    #[prop(into, optional)] detail: MaybeProp<String>,
    #[prop(into, optional)] hint: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    Row {
        role: "menuitemradio",
        checked: checked.into(),
        on_click: Some(Callback::new(move |_| {
            on_pick.try_run(());
        })),
        stay,
        icon,
        detail,
        hint,
        disabled,
        class,
        testid,
        children,
        ..Row::default()
    }
    .render()
}

/// A rule between groups of items.
#[component]
pub fn MenuSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div role="separator" class=move || classes!(class::MENU_SEPARATOR, own(class))
            {..custom_attribute(ATTR, optional(testid))}></div>
    }
}

/// A group's heading, on one line.
#[component]
pub fn MenuHeading(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div role="presentation" class=move || classes!(class::MENU_HEADING, own(class))
            {..custom_attribute(ATTR, optional(testid))}>
            {children.map(|children| children())}
        </div>
    }
}

/// A line of text among the items: that there are none, or what they are.
#[component]
pub fn MenuNote(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <p role="presentation" class=move || classes!(class::MENU_NOTE, own(class))
            {..custom_attribute(ATTR, optional(testid))}>
            {children.map(|children| children())}
        </p>
    }
}

/// One of a row's actions, shown as its icon and named by its label.
#[derive(Clone)]
#[non_exhaustive]
pub struct RowAction {
    pub icon: ViewFn,
    /// Its accessible name and tooltip.
    pub label: Signal<String>,
    pub on_click: Callback<MouseEvent>,
    /// Last in the row, muted until pointed at or focused.
    pub danger: bool,
    /// A toggle and whether it is on.
    pub pressed: MaybeProp<bool>,
    pub disabled: Signal<bool>,
    pub testid: Option<String>,
}

impl RowAction {
    #[must_use]
    pub fn new<M>(
        icon: impl Into<ViewFn>,
        label: impl Into<Signal<String>>,
        on_click: impl IntoReactiveValue<Callback<MouseEvent>, M>,
    ) -> Self {
        Self {
            icon: icon.into(),
            label: label.into(),
            on_click: on_click.into_reactive_value(),
            danger: false,
            pressed: MaybeProp::default(),
            disabled: Signal::default(),
            testid: None,
        }
    }

    #[must_use]
    pub fn danger(self, danger: bool) -> Self {
        Self { danger, ..self }
    }

    #[must_use]
    pub fn pressed(self, on: impl Into<MaybeProp<bool>>) -> Self {
        Self {
            pressed: on.into(),
            ..self
        }
    }

    #[must_use]
    pub fn disabled(self, disabled: impl Into<Signal<bool>>) -> Self {
        Self {
            disabled: disabled.into(),
            ..self
        }
    }

    #[must_use]
    pub fn testid(self, testid: impl Into<String>) -> Self {
        Self {
            testid: Some(testid.into()),
            ..self
        }
    }
}

/// A row's actions: small icon buttons of one size, always shown, the
/// danger ones last, then its overflow menu.
#[component]
pub fn RowActions(
    #[prop(optional)] actions: Vec<RowAction>,
    /// The overflow menu's items, behind its ellipsis; no menu without.
    #[prop(into, optional)]
    more: Option<ViewFn>,
    /// The overflow menu's opener's accessible name.
    #[prop(into, optional)]
    more_label: MaybeProp<String>,
    /// The menu holds nothing for this row: its opener stays, disabled, so
    /// every row ends the same way.
    #[prop(into, optional)]
    more_disabled: Signal<bool>,
    /// The overflow menu's test id; its opener's is it suffixed `-toggle`.
    #[prop(into, optional)]
    more_testid: MaybeProp<String>,
    /// Name each action and the overflow opener with a styled tip
    /// (`data-tip`, for `DataTips`) instead of `title`.
    #[prop(into, optional)]
    tips: Signal<bool>,
    /// On a phone, fill the line with the danger actions and the menu at its
    /// far end.
    #[prop(into, optional)]
    spread: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// The overflow menu open, for a row that also opens it on a
    /// right-click; its own state when `None`.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(into, optional)] on_toggle: Option<Callback<bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// Shown after the actions, before the danger ones.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let more_label = use_phrases().label(more_label, id!("sockel-row-actions-more"));
    let button = move |action: RowAction, first_danger: bool| {
        let (label, off) = (action.label, action.disabled);
        let class = Signal::derive(move || {
            classes!(
                action.danger.then_some(class::ROW_ACTION_DANGER),
                (first_danger && get(spread)).then_some(class::END)
            )
        });
        view! {
            <Button variant=ButtonVariant::Quiet size=ButtonSize::Small class icon=action.icon label
                title=Signal::derive(move || (!get(tips)).then(|| get(label)))
                tip=Signal::derive(move || get(tips).then(|| get(label)))
                pressed=action.pressed disabled=Signal::derive(move || get(disabled) || get(off))
                testid=action.testid on_click=action.on_click />
        }
    };
    let (danger, plain): (Vec<_>, Vec<_>) = actions.into_iter().partition(|a| a.danger);
    let plain = plain.into_iter().map(|a| button(a, false)).collect_view();
    let danger = danger.into_iter().enumerate();
    let danger = danger.map(|(at, a)| button(a, at == 0)).collect_view();
    let more = more.map(|more| {
        let mut menu = MenuProps::builder()
            .variant(ButtonVariant::Quiet)
            .size(ButtonSize::Small)
            .label(more_label)
            .disabled(Signal::derive(move || get(disabled) || get(more_disabled)))
            .tip(Signal::derive(move || get(tips).then(|| get(more_label))))
            .testid(more_testid)
            .open(open)
            .children(std::sync::Arc::new(move || live(more.clone()).into_any()))
            .build();
        menu.on_toggle = on_toggle;
        Menu(menu)
    });
    let classes = move || {
        let spread = get(spread).then_some(class::SPREAD);
        classes!(class::ROW_ACTIONS, spread, own(class))
    };
    view! {
        <span class={classes} {..custom_attribute(ATTR, optional(testid))}>
            {plain}
            {children.map(|children| children())}
            {danger}
            {more}
        </span>
    }
}

/// A main action joined to a menu of its variants: one control, the two
/// parts sharing a height and a border.
#[component]
pub fn SplitButton(
    /// The main action's label.
    #[prop(into)]
    text: ViewFn,
    #[prop(into)] on_click: Callback<MouseEvent>,
    #[prop(into, default = ButtonVariant::Primary.into())] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    /// The main action's icon.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// The chevron's accessible name.
    #[prop(into, optional)]
    menu_label: MaybeProp<String>,
    #[prop(into, optional)] width: Signal<MenuWidth>,
    #[prop(into, optional)] busy: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The menu's items: the action's variants.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let mut main = ButtonProps::builder()
        .variant(variant)
        .size(size)
        .class(class::SPLIT_BUTTON_MAIN)
        .busy(busy)
        .disabled(disabled)
        .testid(testid)
        .on_click(on_click)
        .children(Box::new(move || live(text).into_any()))
        .build();
    main.icon = icon;
    let mut menu = MenuProps::builder()
        .variant(variant)
        .size(size)
        .opener_class(class::SPLIT_BUTTON_TOGGLE)
        .icon(|| view! { <Icon glyph=Glyph::ChevronDown /> })
        .label(use_phrases().label(menu_label, id!("sockel-split-button-menu")))
        .width(width)
        .disabled(Signal::derive(move || get(disabled) || get(busy)))
        .testid(Signal::derive(move || {
            own(testid).map(|testid| format!("{testid}-menu"))
        }))
        .build();
    menu.children = children;
    view! {
        <span class=move || classes!(class::SPLIT_BUTTON, own(class))>
            {Button(main)}
            {Menu(menu)}
        </span>
    }
}

/// A point the menu opens at, in the overlay layer while there is one.
fn point_view(point: ElementRef, at: Signal<Option<Point>>) -> impl IntoView {
    let overlays = use_overlays();
    let shown = Memo::new(move |_| get(at).is_some());
    move || {
        shown.get().then(|| {
            overlays.portal(move || {
                view! {
                    <span node_ref=point class=class::MENU_POINT aria-hidden="true"
                        style=move || get(at).map(Point::style)></span>
                }
            })
        })
    }
}

/// What a context menu keeps between its events.
#[derive(Default)]
struct Presses {
    press: LongPress,
    closing: RefCell<Option<ClosingPress>>,
    /// What had focus when it opened.
    before: RefCell<Option<HtmlElement>>,
}

/// A menu opened at the pointer by a right-click on its children, or a
/// long press on a touch screen; otherwise a [`Menu`]'s list. A second
/// right-click closes it and reaches the browser's own menu. Closed by
/// anything but a press outside, it gives focus back to what had it.
#[component]
pub fn ContextMenu(
    /// The menu's items.
    #[prop(into)]
    items: ViewFn,
    #[prop(into, optional)] width: Signal<MenuWidth>,
    #[prop(into, optional)] tight: Signal<bool>,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it (a window of the app's), not the viewport alone.
    #[prop(into, optional)]
    within: MaybeProp<String>,
    /// The menu's accessible name.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// The browser's own menu instead.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    #[prop(into, optional)] on_toggle: Option<Callback<bool>>,
    /// The menu's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// What a right-click or a long press opens it on; laid out as if the
    /// ContextMenu were not there (`display: contents`).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let at = RwSignal::new(None::<Point>);
    let point = ElementRef::new();
    let presses = Local::new(|| Rc::new(Presses::default()));
    let opened = move || at.try_get_untracked().flatten().is_some();
    let is_disabled = move || disabled.try_get_untracked().unwrap_or_default();

    let show = move |to: Option<Point>| {
        if to.is_some()
            && !opened()
            && let Some(presses) = presses.get()
        {
            *presses.before.borrow_mut() = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.active_element())
                .and_then(|e| e.dyn_into().ok());
        }
        if let Some(on_toggle) = on_toggle {
            on_toggle.try_run(to.is_some());
        }
        at.try_set(to);
    };
    let menu = move |e: MouseEvent| {
        let Some(presses) = presses.get() else {
            return;
        };
        let closing = presses.closing.take();
        let closed = closing.is_some_and(|closing| closing.is_latest());
        if takes_right_click(is_disabled(), opened(), closed, presses.press.is_held()) {
            e.prevent_default();
            show(Some(Point(e.client_x(), e.client_y())));
        }
    };
    let pressed = move |e: PointerEvent| {
        if let Some(presses) = presses.get() {
            presses.press.cancel();
            if !is_disabled() {
                presses.press.start(&e, move |at| show(Some(at)));
            }
        }
    };
    let moved = move |e: PointerEvent| {
        if let Some(presses) = presses.get() {
            presses.press.moved(&e);
        }
    };
    let released = move |_: PointerEvent| {
        if let Some(presses) = presses.get() {
            presses.press.cancel();
        }
    };
    let back = Callback::new(move |()| {
        if let Some(presses) = presses.get()
            && let Some(before) = &*presses.before.borrow()
        {
            focus_quietly(before);
        }
    });
    let on_dismiss = Callback::new(move |why: Dismiss| {
        let before = presses.get().and_then(|presses| {
            *presses.closing.borrow_mut() = (why == Dismiss::Outside).then(ClosingPress::new);
            presses.before.take()
        });
        show(None);
        if why.returns_focus()
            && let Some(before) = before
        {
            after_render(move || {
                if crate::placement::focus_lost() {
                    _ = before.focus();
                }
            });
        }
    });
    let list = List {
        anchor: point,
        open: Signal::derive(move || at.get().is_some()),
        on_dismiss,
        back,
        side: Side::Below.into(),
        align: PopoverAlign::Start.into(),
        within,
        width,
        tight,
        sheet: false.into(),
        label,
        class,
        testid,
        keep_mounted: false.into(),
        children: Some(std::sync::Arc::new(move || live(items.clone()).into_any())),
    };
    view! {
        <div class=class::CONTEXT_TARGET on:contextmenu={menu} on:pointerdown={pressed}
            on:pointermove={moved} on:pointerup={released} on:pointercancel={released}>
            {children.map(|children| children())}
            {point_view(point, at.into())}
            {list.render()}
        </div>
    }
}

/// A [`Menu`]'s list for an opener the app renders itself: open while
/// `open`, beside `anchor` or at `at`. A pick gives focus back to the anchor.
#[component]
pub fn MenuPopup(
    /// The element it opens beside, the app's own (a toolbar slot, a cell).
    #[prop(into, optional)]
    anchor: ElementRef,
    /// A point in viewport coordinates it opens at instead, as a
    /// [`ContextMenu`] does at the pointer.
    #[prop(into, optional)]
    at: MaybeProp<(i32, i32)>,
    #[prop(into)] open: Signal<bool>,
    /// The owner closes it.
    #[prop(into)]
    on_dismiss: Callback<Dismiss>,
    #[prop(into, optional)] side: Signal<Side>,
    #[prop(into, optional)] align: Signal<PopoverAlign>,
    /// A selector: keep it inside the anchor's closest ancestor matching
    /// it, not the viewport alone.
    #[prop(into, optional)]
    within: MaybeProp<String>,
    #[prop(into, optional)] width: Signal<MenuWidth>,
    #[prop(into, optional)] tight: Signal<bool>,
    #[prop(into, optional)] sheet: Signal<bool>,
    /// The menu's accessible name.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] keep_mounted: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let point = ElementRef::new();
    let shown = Signal::derive(move || {
        let (x, y) = own(at).filter(|_| get(open))?;
        Some(Point(x, y))
    });
    let beside = Signal::derive(move || {
        let anchor = if own(at).is_some() { point } else { anchor };
        anchor.get().map(send_wrapper::SendWrapper::new)
    });
    let list = List {
        anchor: beside.into(),
        open,
        on_dismiss,
        back: back_to(anchor),
        side,
        align,
        within,
        width,
        tight,
        sheet,
        label,
        class,
        testid,
        keep_mounted,
        children,
    };
    view! {
        {point_view(point, shown)}
        {list.render()}
    }
}
