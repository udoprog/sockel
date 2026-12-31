//! Picker, PickerMenu, ChoiceList and PickerDialog: a choice among options
//! in a list with a search field over it, opened from a field, a button or
//! a dialog (`style/_picker.scss`).

use crate::l10n::id;
use crate::l10n::use_translator;
use crate::testid::with_testid;
use crate::use_field;
use std::rc::Rc;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::input::size_class;
use crate::l10n::label;
use crate::listbox::scroll_to;
use crate::listbox::{
    ListKey, Listbox, group_runs, heading_id, listbox_group, listbox_option, option_id,
};
use crate::picker_fit::{FIT_WIDTH, content_width, grown};
use crate::picker_keys::{Searched, ranked};
use crate::roving::{menu_step, printable};
use crate::{
    Button, ButtonSize, ButtonVariant, Dialog, DialogSize, Dismiss, Glyph, Icon, InputBox,
    InputSize, Pager, PopoverAlign, SearchField, Side, class, page_count, use_overlays,
};

/// How many options a list has before it offers a search field.
pub const SEARCH_FROM: usize = 8;

/// One option of a [`ChoiceList`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PickerOption<T> {
    pub value: T,
    pub label: AttrValue,
    /// Muted after the label, and searched too.
    pub detail: Option<AttrValue>,
    /// Before the label: an icon, flag or swatch the app supplies. In the
    /// list one larger than a glyph, such as a tile, keeps its size.
    pub icon: Option<Html>,
    /// In a [`Picker`]'s field instead of `icon`, such as a bare glyph
    /// where `icon` is a list tile.
    pub field_icon: Option<Html>,
    /// At the row's end: a tag or badge the app supplies.
    pub badge: Option<Html>,
    /// At the row's end before the badge, muted, sharing the room with the
    /// label: what tells a row apart (its origin, an id).
    pub trailing: Option<Html>,
    /// More words it is found by, not shown, such as a language's codes.
    pub keywords: Option<AttrValue>,
    /// The heading it is listed under. A group's options are given
    /// together; options of no group are listed by themselves.
    pub group: Option<AttrValue>,
    pub disabled: bool,
    /// Checked beside the current one, such as those already chosen.
    pub marked: bool,
    /// Found by the app for the query (see [`ChoiceListProps::on_search`]):
    /// listed whatever it reads like.
    pub found: bool,
    /// The value as text, the row's `data-value`.
    pub data_value: Option<AttrValue>,
}

impl<T> PickerOption<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<AttrValue>) -> Self {
        Self {
            value,
            label: label.into(),
            detail: None,
            icon: None,
            field_icon: None,
            badge: None,
            trailing: None,
            keywords: None,
            group: None,
            disabled: false,
            marked: false,
            found: false,
            data_value: None,
        }
    }

    #[must_use]
    pub fn detail(self, detail: impl Into<AttrValue>) -> Self {
        Self {
            detail: Some(detail.into()),
            ..self
        }
    }

    #[must_use]
    pub fn icon(self, icon: Html) -> Self {
        Self {
            icon: Some(icon),
            ..self
        }
    }

    #[must_use]
    pub fn field_icon(self, icon: Html) -> Self {
        Self {
            field_icon: Some(icon),
            ..self
        }
    }

    #[must_use]
    pub fn badge(self, badge: Html) -> Self {
        Self {
            badge: Some(badge),
            ..self
        }
    }

    #[must_use]
    pub fn trailing(self, trailing: Html) -> Self {
        Self {
            trailing: Some(trailing),
            ..self
        }
    }

    #[must_use]
    pub fn keywords(self, keywords: impl Into<AttrValue>) -> Self {
        Self {
            keywords: Some(keywords.into()),
            ..self
        }
    }

    #[must_use]
    pub fn group(self, group: impl Into<AttrValue>) -> Self {
        Self {
            group: Some(group.into()),
            ..self
        }
    }

    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }

    #[must_use]
    pub fn marked(self, marked: bool) -> Self {
        Self { marked, ..self }
    }

    #[must_use]
    pub fn found(self, found: bool) -> Self {
        Self { found, ..self }
    }

    #[must_use]
    pub fn data_value(self, value: impl Into<AttrValue>) -> Self {
        Self {
            data_value: Some(value.into()),
            ..self
        }
    }
}

/// The indices of the options in which every word of `query` is found (in
/// the label, detail or keywords, ignoring case); all of them for a blank
/// one. Labels starting with the query come first, then those with a word
/// starting with its first word, then the rest, each in their own order:
/// `swed` finds Swedish before English (Sweden). A `found` option is listed
/// whatever the query, among the rest if it does not match. Found options
/// of one group stay together, the group with the best match first.
pub fn picker_matches<T>(options: &[PickerOption<T>], query: &str) -> Vec<usize> {
    ranked(options, query, |o| Searched {
        label: &o.label,
        detail: o.detail.as_deref(),
        keywords: o.keywords.as_deref(),
        group: o.group.as_deref(),
        found: o.found,
    })
}

/// How a [`Picker`]'s field looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PickerVariant {
    /// A form field, as tall as the text fields beside it and
    /// `--menu-width-wide` wide (`--field-width` where set).
    #[default]
    Field,
    /// A small field (`--control-height-small`, `--menu-width` wide), for
    /// dense places.
    Small,
}

impl PickerVariant {
    fn size(self) -> InputSize {
        match self {
            PickerVariant::Field => InputSize::Regular,
            PickerVariant::Small => InputSize::Small,
        }
    }
}

class_options! {
    /// The field of a [`Picker`] or [`PickerMenu`], for markup of one's own:
    /// `PickerField::default().fill(true).classes()`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct PickerField {
        pub variant: PickerVariant,
        pub fill: bool,
        pub invalid: bool,
        pub disabled: bool,
    }
}

impl PickerField {
    pub fn classes(&self) -> Classes {
        classes!(
            InputBox::default()
                .size(self.variant.size())
                .invalid(self.invalid)
                .disabled(self.disabled)
                .busy(false)
                .classes(),
            class::PICKER,
            self.fill.then_some(class::FILL)
        )
    }
}

#[derive(Properties, PartialEq)]
pub struct ChoiceListProps<T: PartialEq + 'static> {
    pub options: Vec<PickerOption<T>>,
    /// The current option, checked.
    #[prop_or_default]
    pub value: Option<T>,
    /// Several at once (`aria-multiselectable`): `chosen` are checked, and
    /// a pick toggles one.
    #[prop_or_default]
    pub multi: bool,
    #[prop_or_default]
    pub chosen: Vec<T>,
    /// Each pick; with `multi`, the owner toggles it (see
    /// [`crate::toggled`]).
    #[prop_or_default]
    pub on_pick: Callback<T>,
    /// The list's accessible name.
    pub label: AttrValue,
    /// Offer the search field however few options there are (it comes
    /// past [`SEARCH_FROM`] anyway).
    #[prop_or_default]
    pub always_search: bool,
    /// The search field's placeholder and name (the app's translator).
    #[prop_or_default]
    pub search_label: Option<AttrValue>,
    /// Said when nothing matches.
    #[prop_or_default]
    pub empty_label: Option<AttrValue>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop_or_default]
    pub clear_label: Option<AttrValue>,
    /// Each row's detail on a second line under its label, wrapping, rather
    /// than after it on one line.
    #[prop_or_default]
    pub detail_below: bool,
    /// Takes the focus when its dialog or popup opens (`data-autofocus`).
    #[prop_or_default]
    pub autofocus: bool,
    /// Told the query as it changes, and blank when the list mounts, for
    /// options the app finds by it (marked `found`).
    #[prop_or_default]
    pub on_search: Callback<String>,
    /// The app is searching for the query: a spinner in the search field
    /// and `aria-busy` on the list, which says `busy_label` while nothing
    /// is listed.
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub busy_label: Option<AttrValue>,
    /// Under the search field, such as a filter by kind
    /// (`CHOICE_LIST_FILTER`).
    #[prop_or_default]
    pub filter: Html,
    /// Lists that many matches at a time, with a [`Pager`] under them;
    /// it opens on the current option's page.
    #[prop_or_default]
    pub page_size: Option<usize>,
    /// Tab and Shift+Tab move the active option, wrapping, rather than
    /// leaving: for a list adding one thing after another.
    #[prop_or_default]
    pub tab_cycles: bool,
    /// Under a search field, the list's height in rows (`--picker-rows`):
    /// for a list whose every option fits.
    #[prop_or_default]
    pub rows: Option<usize>,
    #[prop_or_default]
    pub class: Classes,
    /// Its test id; the search field's is it suffixed `-search`, each
    /// option's `-option`, the pager's `-pager`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl<T: PartialEq + 'static> Default for ChoiceListProps<T> {
    fn default() -> Self {
        Self {
            options: Default::default(),
            value: Default::default(),
            multi: Default::default(),
            chosen: Default::default(),
            on_pick: Default::default(),
            label: Default::default(),
            always_search: Default::default(),
            search_label: Default::default(),
            empty_label: Default::default(),
            clear_label: Default::default(),
            detail_below: Default::default(),
            autofocus: Default::default(),
            on_search: Default::default(),
            busy: Default::default(),
            busy_label: Default::default(),
            filter: Default::default(),
            page_size: Default::default(),
            tab_cycles: Default::default(),
            rows: Default::default(),
            class: Default::default(),
            testid: Default::default(),
        }
    }
}

/// Options in a listbox `--picker-rows` rows high, under a search field
/// when there are more than a few (or `always_search`). Focus stays in the
/// field (or on the list, without one), naming the active option with
/// `aria-activedescendant`: the arrows, PageUp and PageDown move, Enter
/// picks; without a field, Home, End, Space and type-ahead too. Under a
/// field no option starts active (unless `tab_cycles`): ArrowDown goes to
/// the first, and Enter picks the first match.
#[function_component]
pub fn ChoiceList<T>(props: &ChoiceListProps<T>) -> Html
where
    T: PartialEq + Clone + 'static,
{
    let phrases = use_translator();
    let search_label = label(&phrases, &props.search_label, id!("sockel-picker-search"));
    let id = use_state(|| crate::ids::next_id("choice-list"));
    let query = use_state_eq(String::new);
    let state = use_mut_ref(Listbox::default);
    let started = use_mut_ref(|| false);
    let redraw = use_force_update();

    let options = &props.options;
    let is_chosen = |i: usize| {
        let Some(o) = options.get(i) else {
            return false;
        };
        let value = &o.value;
        if o.marked {
            true
        } else if props.multi {
            props.chosen.contains(value)
        } else {
            props.value.as_ref() == Some(value)
        }
    };
    let searchable = props.always_search || options.len() > SEARCH_FROM;
    let rests = searchable && !props.tab_cycles;
    let matches = picker_matches(options, &query);
    let page = use_state_eq(|| {
        let size = props.page_size.unwrap_or(usize::MAX).max(1);
        matches
            .iter()
            .position(|&i| is_chosen(i))
            .map_or(0, |at| at.checked_div(size).unwrap_or(0))
    });
    let (shown, pages) = match props.page_size {
        Some(size) => {
            let size = size.max(1);
            let pages = page_count(matches.len(), size);
            let start = (*page).min(pages.saturating_sub(1)).saturating_mul(size);
            let shown = matches.iter().skip(start).take(size).copied().collect();
            (shown, pages)
        }
        None => (matches.clone(), 1),
    };
    {
        let on_search = props.on_search.clone();
        use_effect_with((), move |()| on_search.emit(String::new()));
    }
    let runs = group_runs(
        shown
            .iter()
            .filter_map(|&i| Some((i, options.get(i)?.group.as_ref()))),
    );
    let pickable: Vec<usize> = shown
        .iter()
        .copied()
        .filter(|&i| options.get(i).is_some_and(|o| !o.disabled))
        .collect();
    {
        let mut state = state.borrow_mut();
        let first = !std::mem::replace(&mut *started.borrow_mut(), true);
        if rests {
            if !state.active().is_some_and(|a| pickable.contains(&a)) {
                state.set(None);
            }
        } else if first {
            match pickable.iter().copied().find(|&i| is_chosen(i)) {
                Some(i) => state.set(Some(i)),
                None => state.go_to_end(&pickable, false),
            }
        } else {
            state.settle(&pickable);
        }
    }
    let active = state.borrow().active();
    {
        // The options its popup was last fitted to with none left out.
        let fitted = use_mut_ref(|| None::<Vec<PickerOption<T>>>);
        let changed = use_context::<Refit>().and_then(|refit| refit.changed);
        let fits = changed.map(|changed| (changed, options.clone(), query.is_empty()));
        use_effect_with(fits, move |fits| {
            let Some((changed, options, all)) = fits else {
                return;
            };
            let mut fitted = fitted.borrow_mut();
            if fitted.as_ref() != Some(options) {
                changed.emit(());
                if *all {
                    *fitted = Some(options.clone());
                }
            }
        });
    }
    {
        // The current option in view, though not active.
        let current = rests
            .then(|| shown.iter().copied().find(|&i| is_chosen(i)))
            .flatten();
        let base = (*id).clone();
        use_effect_with((), move |()| {
            if let Some(i) = current {
                scroll_to(&option_id(&base, i));
            }
        });
    }
    {
        let (state, base) = (state.clone(), (*id).clone());
        // A group's first option brings its heading into view.
        let headings: Vec<(usize, usize)> = runs
            .iter()
            .enumerate()
            .filter(|(_, (group, _))| group.is_some())
            .filter_map(|(n, (_, run))| Some((*run.iter().find(|i| pickable.contains(i))?, n)))
            .collect();
        use_effect(move || {
            let mut state = state.borrow_mut();
            if state.take_scroll()
                && let Some(active) = state.active()
            {
                if let Some((_, n)) = headings.iter().find(|(first, _)| *first == active) {
                    scroll_to(&heading_id(&base, *n));
                }
                scroll_to(&option_id(&base, active));
            }
        });
    }

    let pick = {
        let on_pick = props.on_pick.clone();
        let values: Vec<(T, bool)> = options
            .iter()
            .map(|o| (o.value.clone(), o.disabled))
            .collect();
        move |i: usize| {
            if let Some((value, false)) = values.get(i) {
                on_pick.emit(value.clone());
            }
        }
    };
    // A keyboard pick is the option's click, so a container that hears
    // clicks (a menu that closes on one) hears it too.
    let press = {
        let (pick, base) = (pick.clone(), (*id).clone());
        move |i: usize| {
            let option = web_sys::window()
                .and_then(|w| w.document()?.get_element_by_id(&option_id(&base, i)))
                .and_then(|e| wasm_bindgen::JsCast::dyn_into::<HtmlElement>(e).ok());
            match option {
                Some(option) => option.click(),
                None => pick(i),
            }
        }
    };
    let onkeydown = {
        let (state, redraw, pick, pickable) =
            (state.clone(), redraw.clone(), press, pickable.clone());
        let labels: Vec<String> = options.iter().map(|o| o.label.to_string()).collect();
        let tab_cycles = props.tab_cycles;
        Callback::from(move |e: KeyboardEvent| {
            // An input method's own keys.
            if e.is_composing() {
                return;
            }
            let key = e.key();
            if tab_cycles && key == "Tab" {
                let at = state.borrow().active();
                let at = pickable.iter().position(|&i| Some(i) == at);
                let arrow = if e.shift_key() {
                    "ArrowUp"
                } else {
                    "ArrowDown"
                };
                if let Some(&next) =
                    menu_step(arrow, at, pickable.len()).and_then(|next| pickable.get(next))
                {
                    e.prevent_default();
                    e.stop_propagation();
                    state.borrow_mut().set(Some(next));
                    redraw.force_update();
                }
                return;
            }
            // In the search field, Home, End and Space edit the text.
            if searchable && matches!(key.as_str(), "Home" | "End" | " ") {
                return;
            }
            if rests && key == "Enter" && state.borrow().active().is_none() {
                if let Some(&first) = pickable.first() {
                    e.prevent_default();
                    pick(first);
                }
                return;
            }
            let taken = state
                .borrow_mut()
                .key(&key, e.alt_key(), &pickable, e.time_stamp());
            match taken {
                ListKey::Moved => {}
                ListKey::Pick(i) => pick(i),
                ListKey::Ignored if searchable => return,
                ListKey::Ignored => match printable(&e) {
                    Some(c) => {
                        let names: Vec<&str> = labels.iter().map(String::as_str).collect();
                        state
                            .borrow_mut()
                            .typeahead(&pickable, &names, c, e.time_stamp());
                    }
                    None => return,
                },
            }
            e.prevent_default();
            redraw.force_update();
        })
    };
    let on_input = {
        let (query, state, page) = (query.clone(), state.clone(), page.clone());
        let on_search = props.on_search.clone();
        Callback::from(move |text: String| {
            state.borrow_mut().set(None);
            page.set(0);
            on_search.emit(text.clone());
            query.set(text);
        })
    };
    let on_page = {
        let (page, state) = (page.clone(), state.clone());
        Callback::from(move |p: usize| {
            state.borrow_mut().set(None);
            page.set(p);
        })
    };

    let list_id = format!("{}-list", *id);
    let decorated = options.iter().any(|o| o.icon.is_some());
    let detail_below = props.detail_below;
    let option_testid = props
        .testid
        .as_ref()
        .map(|t| AttrValue::from(format!("{t}-option")));
    let option = |i: usize| {
        let Some(o) = options.get(i) else {
            return Html::default();
        };
        let selected = is_chosen(i);
        let is_active = active == Some(i);
        let onclick = {
            let pick = pick.clone();
            Callback::from(move |_: MouseEvent| pick(i))
        };
        let onmousemove = (!is_active && !o.disabled).then(|| {
            let (state, redraw) = (state.clone(), redraw.clone());
            Callback::from(move |_: MouseEvent| {
                if state.borrow_mut().hover(i) {
                    redraw.force_update();
                }
            })
        });
        with_testid(
            html! {
                <div id={option_id(&id, i)} role="option" class={listbox_option(is_active)}
                    aria-selected={selected.to_string()}
                    aria-disabled={o.disabled.then_some("true")}
                    data-value={o.data_value.clone()} {onclick} {onmousemove}>
                    <span class={classes!(class::LISTBOX_OPTION_MARK, (!selected).then_some(class::OFF))}
                        aria-hidden="true">
                        <Icon glyph={Glyph::Check} />
                    </span>
                    if decorated {
                        <span class={class::LISTBOX_OPTION_ICON} aria-hidden="true">
                            { o.icon.clone().unwrap_or_default() }
                        </span>
                    }
                    if let (Some(detail), true) = (&o.detail, detail_below) {
                        <span class={class::LISTBOX_OPTION_TEXT}>
                            <span class={class::LISTBOX_OPTION_LABEL}>{ o.label.clone() }</span>
                            <span class={class::LISTBOX_OPTION_DESCRIPTION}>{ detail.clone() }</span>
                        </span>
                    } else {
                        <span class={class::LISTBOX_OPTION_LABEL}>{ o.label.clone() }</span>
                        if let Some(detail) = &o.detail {
                            <span class={class::CHOICE_LIST_DETAIL}>{ detail.clone() }</span>
                        }
                    }
                    if let Some(trailing) = &o.trailing {
                        <span class={class::CHOICE_LIST_TRAILING}>
                            { trailing.clone() }
                            if let Some(badge) = &o.badge {
                                <span class={class::CHOICE_LIST_BADGE}>{ badge.clone() }</span>
                            }
                        </span>
                    } else if let Some(badge) = &o.badge {
                        <span class={class::CHOICE_LIST_BADGE}>{ badge.clone() }</span>
                    }
                </div>
            },
            option_testid.clone(),
        )
    };
    let active_id = active.map(|i| option_id(&id, i));
    // Focus stays in the search field.
    let onmousedown = searchable.then(|| Callback::from(|e: MouseEvent| e.prevent_default()));

    with_testid(
        html! {
            <div class={classes!(class::CHOICE_LIST, props.class.clone())}>
                if searchable {
                    <SearchField class={class::CHOICE_LIST_SEARCH} value={AttrValue::from((*query).clone())}
                        {on_input} label={search_label} clear_label={props.clear_label.clone()}
                        controls={AttrValue::from(list_id.clone())} activedescendant={active_id.clone().map(AttrValue::from)}
                        autofocus={props.autofocus} onkeydown={onkeydown.clone()} busy={props.busy}
                        testid={props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-search")))} />
                }
                if props.filter != Html::default() {
                    <div class={class::CHOICE_LIST_FILTER}>{ props.filter.clone() }</div>
                }
                <div id={list_id.clone()} role="listbox" class={class::CHOICE_LIST_OPTIONS}
                    aria-label={props.label.clone()}
                    aria-multiselectable={props.multi.then_some("true")}
                    aria-busy={props.busy.then_some("true")}
                    tabindex={(!searchable).then_some("0")}
                    aria-activedescendant={(!searchable).then_some(active_id).flatten()}
                    style={match (searchable, props.rows) {
                        (false, _) => Some(AttrValue::Static("--choice-list-height: auto;")),
                        (true, Some(rows)) => Some(AttrValue::from(format!("--picker-rows: {rows};"))),
                        (true, None) => None,
                    }}
                    data-autofocus={(props.autofocus && !searchable).then_some("")}
                    onkeydown={(!searchable).then_some(onkeydown)} onmousedown={onmousedown.clone()}>
                    if shown.is_empty() && props.busy {
                        <div class={class::CHOICE_LIST_NOTE} role="status">{ label(&phrases, &props.busy_label, id!("sockel-picker-searching")) }</div>
                    } else if shown.is_empty() {
                        <div class={class::CHOICE_LIST_NOTE} role="status">{ label(&phrases, &props.empty_label, id!("sockel-picker-empty")) }</div>
                    } else {
                        { for runs.into_iter().enumerate().map(|(n, (group, run))| {
                            listbox_group(&id, n, group, run.into_iter().map(option).collect())
                        }) }
                    }
                </div>
                if pages > 1 {
                    <div class={class::CHOICE_LIST_PAGER} onmousedown={onmousedown.clone()}>
                        <Pager page={(*page).min(pages.saturating_sub(1))} {pages} {on_page} slots={5} edges={false}
                            testid={props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-pager")))} />
                    </div>
                }
            </div>
        },
        props.testid.clone(),
    )
}

/// Told by a list in a fitting popup that its options changed.
#[derive(Clone, PartialEq)]
struct Refit {
    /// None in a popup that does not fit.
    changed: Option<Callback<()>>,
}

/// The width a fitting popup is held at while it is open.
#[derive(Default, PartialEq)]
struct FitWidth {
    width: Option<f64>,
}

enum FitAction {
    Opened(Option<f64>),
    Changed(f64),
    Closed,
}

impl Reducible for FitWidth {
    type Action = FitAction;

    fn reduce(self: Rc<Self>, action: FitAction) -> Rc<Self> {
        let width = match action {
            FitAction::Opened(width) => width,
            FitAction::Changed(content) => grown(self.width, content),
            FitAction::Closed => None,
        };
        Rc::new(Self { width })
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct ChoicePopupProps {
    /// The opener it sits below, which the app renders.
    pub anchor: NodeRef,
    pub open: bool,
    /// Escape, Tab or a press outside; a pick is the owner's to close on.
    pub on_dismiss: Callback<Dismiss>,
    #[prop_or_default]
    pub align: PopoverAlign,
    /// Its width (its least with `fit`) in place of `$picker-popup-width`, a
    /// length such as `var(--menu-width-wide)`.
    #[prop_or_default]
    pub width: Option<AttrValue>,
    /// As wide as its widest option (`FIT`), measured on open and as the
    /// options change; it only ever grows, so searching never narrows it. At
    /// least `width` and the anchor's, at most `$picker-popup-fit-max-width`
    /// or the window, past which labels are cut. Off by default.
    #[prop_or_default]
    pub fit: bool,
    /// Below the phone breakpoint, a sheet from the bottom over a scrim
    /// (`SHEET`, `PICKER_SCRIM`), headed by `title` and a close button
    /// (`PICKER_POPUP_HEAD`); its search field is not focused there, so the
    /// keyboard does not cover it. Off by default.
    #[prop_or_default]
    pub sheet: bool,
    /// The sheet's heading.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// The sheet's close button's accessible name (the catalog's when none).
    #[prop_or_default]
    pub close_label: Option<AttrValue>,
    /// The size of its rows and text, its field's.
    #[prop_or_default]
    pub size: InputSize,
    /// Suffixed `-popup`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// A [`ChoiceList`] (with `autofocus`), and any note or action beside it.
    pub children: Html,
}

/// A [`ChoiceList`]'s surface below `anchor` in the overlay layer, as a
/// [`Picker`] opens it, for any opener: its `data-autofocus` element is
/// focused once placed, and Tab closes it and moves on from `anchor`.
#[function_component]
pub fn ChoicePopup(props: &ChoicePopupProps) -> Html {
    let phrases = use_translator();
    let overlays = use_overlays();
    let popup = use_node_ref();
    let head = use_node_ref();
    let (placed, escape) = crate::popover::use_popover_keyed(
        props.open,
        props.anchor.clone(),
        popup.clone(),
        Side::Below,
        props.align,
        None,
        props.on_dismiss.clone(),
    );
    {
        let (popup, head) = (popup.clone(), head.clone());
        use_effect_with(placed.is_some(), move |&placed| {
            // On a sheet the popup itself, so the keyboard stays down.
            let sheet = head
                .cast::<HtmlElement>()
                .is_some_and(|h| h.offset_height() > 0);
            let target = placed
                .then(|| popup.cast::<Element>())
                .flatten()
                .and_then(|p| {
                    if sheet {
                        Some(p)
                    } else {
                        p.query_selector("[data-autofocus]").ok().flatten()
                    }
                })
                .and_then(|e| wasm_bindgen::JsCast::dyn_into::<HtmlElement>(e).ok());
            if let Some(target) = target {
                _ = target.focus();
            }
        });
    }
    // Its width once placed at its content's.
    let fit_width = use_reducer_eq(FitWidth::default);
    {
        let popup = popup.clone();
        let (held, fit_width) = (fit_width.width, fit_width.dispatcher());
        let fits = props.fit && props.open;
        use_effect_with((fits, placed.is_some()), move |&(fits, placed)| {
            if !fits {
                fit_width.dispatch(FitAction::Closed);
            } else if placed && held.is_none() {
                let content = popup.cast::<Element>().and_then(|p| content_width(&p));
                fit_width.dispatch(FitAction::Opened(content));
            }
        });
    }
    let changed = {
        let (popup, fit_width) = (popup.clone(), fit_width.dispatcher());
        use_callback((), move |(), ()| {
            let popup = popup.cast::<Element>();
            if let Some(content) = popup.and_then(|p| content_width(&p)) {
                fit_width.dispatch(FitAction::Changed(content));
            }
        })
    };
    if !props.open {
        return Html::default();
    }
    // Tab goes on from the opener, as if the list had not been open.
    let onkeydown = {
        let (on_dismiss, anchor) = (props.on_dismiss.clone(), props.anchor.clone());
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Tab" {
                if let Some(anchor) = anchor.cast::<HtmlElement>() {
                    _ = anchor.focus();
                }
                on_dismiss.emit(Dismiss::Outside);
            }
        })
    };
    let anchor_width = props.anchor.cast::<HtmlElement>().map(|a| a.offset_width());
    let width = props.width.clone();
    let style = placed.map(|p| {
        let mut style = p.style();
        if let Some(w) = anchor_width {
            style.push_str(&format!(" --listbox-anchor-width: {w}px;"));
        }
        if let Some(width) = &width {
            style.push_str(&format!(" --picker-popup-width: {width};"));
        }
        if let Some(w) = fit_width.width {
            style.push_str(&format!(" {FIT_WIDTH}: {w}px;"));
        }
        style
    });
    let refit = Refit {
        changed: props.fit.then_some(changed),
    };
    let sheet_head = props.sheet.then(|| {
        let close = {
            let (on_dismiss, anchor) = (props.on_dismiss.clone(), props.anchor.clone());
            Callback::from(move |_: MouseEvent| {
                if let Some(anchor) = anchor.cast::<HtmlElement>() {
                    _ = anchor.focus();
                }
                on_dismiss.emit(Dismiss::Close);
            })
        };
        html! {
            <div ref={head} class={class::PICKER_POPUP_HEAD}>
                <span class={class::PICKER_POPUP_TITLE}>{ props.title.clone() }</span>
                <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}
                    icon={html! { <Icon glyph={Glyph::Close} /> }}
                    label={label(&phrases, &props.close_label, id!("sockel-picker-close"))} onclick={close} />
            </div>
        }
    });
    overlays.portal(html! {
        <>
            if props.sheet {
                <div class={class::PICKER_SCRIM} aria-hidden="true"></div>
            }
            { with_testid(html! { <div ref={popup}
                class={classes!(
                    class::PICKER_POPUP,
                    size_class(props.size),
                    props.fit.then_some(class::FIT),
                    props.sheet.then_some(class::SHEET),
                    placed.is_some().then_some(class::PLACED)
                )}
                {style} onkeydown={escape.after(onkeydown)} tabindex={props.sheet.then_some("-1")}
                aria-label={props.sheet.then(|| props.title.clone()).flatten()}>
                { for sheet_head }
                <ContextProvider<Refit> context={refit}>
                    { props.children.clone() }
                </ContextProvider<Refit>>
            </div> }, props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-popup")))) }
        </>
    })
}

#[derive(Properties, PartialEq)]
pub struct PickerProps<T: PartialEq + 'static> {
    pub options: Vec<PickerOption<T>>,
    /// The current option, shown in the field.
    #[prop_or_default]
    pub value: Option<T>,
    #[prop_or_default]
    pub on_change: Callback<T>,
    /// The field's and the list's accessible name.
    pub label: AttrValue,
    /// Shown, muted, while nothing is current.
    #[prop_or_default]
    pub placeholder: AttrValue,
    #[prop_or_default]
    pub variant: PickerVariant,
    /// As wide as its container (`.sockel-fill`).
    #[prop_or_default]
    pub fill: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// See [`ChoiceListProps::always_search`].
    #[prop_or_default]
    pub always_search: bool,
    #[prop_or_default]
    pub search_label: Option<AttrValue>,
    #[prop_or_default]
    pub empty_label: Option<AttrValue>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop_or_default]
    pub clear_label: Option<AttrValue>,
    /// See [`ChoiceListProps::detail_below`].
    #[prop_or_default]
    pub detail_below: bool,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    /// The field's tooltip.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// The current option's icon alone below the phone breakpoint, its
    /// label kept for a screen reader (`.sockel-fold` on the text).
    #[prop_or_default]
    pub fold: bool,
    /// See [`ChoiceListProps::on_search`].
    #[prop_or_default]
    pub on_search: Callback<String>,
    /// See [`ChoiceListProps::page_size`].
    #[prop_or_default]
    pub page_size: Option<usize>,
    /// See [`ChoiceListProps::busy`].
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub busy_label: Option<AttrValue>,
    /// See [`ChoiceListProps::filter`].
    #[prop_or_default]
    pub filter: Html,
    /// See [`ChoicePopupProps::fit`].
    #[prop_or_default]
    pub fit: bool,
    /// A sheet on a phone, headed by `label`: see [`ChoicePopupProps::sheet`].
    #[prop_or_default]
    pub sheet: bool,
    /// The sheet's close button's accessible name.
    #[prop_or_default]
    pub close_label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    /// The field's test id; the popup's is it suffixed `-popup`, the
    /// list's `-list` unless `list_testid` names it.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub list_testid: Option<AttrValue>,
}

impl<T: PartialEq + 'static> Default for PickerProps<T> {
    fn default() -> Self {
        Self {
            options: Default::default(),
            value: Default::default(),
            on_change: Default::default(),
            label: Default::default(),
            placeholder: Default::default(),
            variant: Default::default(),
            fill: Default::default(),
            invalid: Default::default(),
            disabled: Default::default(),
            always_search: Default::default(),
            search_label: Default::default(),
            empty_label: Default::default(),
            clear_label: Default::default(),
            detail_below: Default::default(),
            id: Default::default(),
            describedby: Default::default(),
            title: Default::default(),
            fold: Default::default(),
            on_search: Default::default(),
            page_size: Default::default(),
            busy: Default::default(),
            busy_label: Default::default(),
            filter: Default::default(),
            fit: Default::default(),
            sheet: Default::default(),
            close_label: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            list_testid: Default::default(),
        }
    }
}

/// The list's test id: `list` or the opener's suffixed `-list`.
fn list_testid(testid: &Option<AttrValue>, list: &Option<AttrValue>) -> Option<AttrValue> {
    list.clone().or_else(|| {
        testid
            .as_ref()
            .map(|t| AttrValue::from(format!("{t}-list")))
    })
}

/// A field of one width showing the current option (its icon and label),
/// opening a [`ChoiceList`] below it; a pick closes it, and Escape, Tab or
/// a press outside too. ArrowDown, ArrowUp, Enter and Space open it.
#[function_component]
pub fn Picker<T>(props: &PickerProps<T>) -> Html
where
    T: PartialEq + Clone + 'static,
{
    let (field_id, describedby, invalid) =
        use_field()
            .unwrap_or_default()
            .control(&props.id, &props.describedby, props.invalid);
    let face = use_node_ref();
    let open = use_state_eq(|| false);
    let on_dismiss = {
        let open = open.clone();
        Callback::from(move |_: Dismiss| open.set(false))
    };
    {
        let open = open.clone();
        use_effect_with(props.disabled, move |&disabled| {
            if disabled {
                open.set(false);
            }
        });
    }
    let on_pick = {
        let (open, on_change, value) = (open.clone(), props.on_change.clone(), props.value.clone());
        Callback::from(move |v: T| {
            open.set(false);
            if value.as_ref() != Some(&v) {
                on_change.emit(v);
            }
        })
    };
    let toggle = {
        let (open, disabled) = (open.clone(), props.disabled);
        Callback::from(move |_: MouseEvent| {
            if !disabled {
                open.set(!*open);
            }
        })
    };
    let onkeydown = {
        let open = open.clone();
        Callback::from(move |e: KeyboardEvent| {
            if !*open && matches!(e.key().as_str(), "ArrowDown" | "ArrowUp") {
                e.prevent_default();
                open.set(true);
            }
        })
    };

    let current = props
        .value
        .as_ref()
        .and_then(|v| props.options.iter().find(|o| &o.value == v));
    let text = match current {
        Some(o) => {
            let icon = o.field_icon.as_ref().or(o.icon.as_ref());
            html! {
            <>
                if let Some(icon) = icon {
                    <span class={class::PICKER_ICON} aria-hidden="true">{ icon.clone() }</span>
                }
                <span class={classes!(class::PICKER_TEXT, (props.fold && icon.is_some()).then_some(class::FOLD))}>
                    { o.label.clone() }
                </span>
            </>
            }
        }
        None => html! {
            <span class={class::PICKER_PLACEHOLDER}>{ props.placeholder.clone() }</span>
        },
    };
    let name = match current {
        Some(o) => format!("{}: {}", props.label, o.label),
        None => props.label.to_string(),
    };

    html! {
        <>
            { with_testid(html! { <button ref={face.clone()} type="button" id={field_id.clone()}
                class={classes!(
                    PickerField::default().variant(props.variant).fill(props.fill).invalid(invalid).disabled(props.disabled).classes(),
                    props.class.clone()
                )}
                aria-haspopup="listbox" aria-expanded={open.to_string()}
                aria-label={name} aria-describedby={describedby.clone()}
                title={props.title.clone()}
                aria-invalid={invalid.then_some("true")}
                disabled={props.disabled}
                onclick={toggle} {onkeydown}>
                { text }
                <span class={class::PICKER_CHEVRON} aria-hidden="true">
                    <Icon glyph={Glyph::ChevronDown} />
                </span>
            </button> }, props.testid.clone()) }
            <ChoicePopup anchor={face} open={*open} {on_dismiss} testid={props.testid.clone()}
                size={props.variant.size()} fit={props.fit} sheet={props.sheet}
                title={Some(props.label.clone())} close_label={props.close_label.clone()}>
                <ChoiceList<T> options={props.options.clone()} value={props.value.clone()} {on_pick}
                    label={props.label.clone()} always_search={props.always_search}
                    search_label={props.search_label.clone()} empty_label={props.empty_label.clone()}
                    clear_label={props.clear_label.clone()} detail_below={props.detail_below}
                    autofocus=true on_search={props.on_search.clone()} page_size={props.page_size}
                    busy={props.busy} busy_label={props.busy_label.clone()} filter={props.filter.clone()}
                    testid={list_testid(&props.testid, &props.list_testid)} />
            </ChoicePopup>
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct PickerMenuProps<T: PartialEq + 'static> {
    pub options: Vec<PickerOption<T>>,
    /// The current option, checked.
    #[prop_or_default]
    pub value: Option<T>,
    /// Several at once: `chosen` are checked, and a pick toggles one and
    /// leaves the list open.
    #[prop_or_default]
    pub multi: bool,
    #[prop_or_default]
    pub chosen: Vec<T>,
    #[prop_or_default]
    pub on_pick: Callback<T>,
    /// Whether it is open, for a list its owner also closes (a Done
    /// button); its own state when none.
    #[prop_or_default]
    pub open: Option<bool>,
    /// Told whenever it would open or close.
    #[prop_or_default]
    pub on_toggle: Callback<bool>,
    #[prop_or_default]
    pub align: PopoverAlign,
    /// The button's styled tip (`data-tip`).
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    /// Above the list in the popup, such as a note.
    #[prop_or_default]
    pub head: Html,
    /// Below the list in the popup, such as a Done button.
    #[prop_or_default]
    pub children: Html,
    /// The button's visible text: the action, such as Add a key.
    #[prop_or_default]
    pub text: Html,
    /// The button's icon, which the app supplies; else it ends in a chevron.
    #[prop_or_default]
    pub icon: Option<Html>,
    /// Ends in a chevron beside an `icon` too.
    #[prop_or_default]
    pub chevron: bool,
    /// The button's and the list's accessible name.
    pub label: AttrValue,
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub size: ButtonSize,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub always_search: bool,
    #[prop_or_default]
    pub search_label: Option<AttrValue>,
    #[prop_or_default]
    pub empty_label: Option<AttrValue>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop_or_default]
    pub clear_label: Option<AttrValue>,
    /// See [`ChoiceListProps::detail_below`].
    #[prop_or_default]
    pub detail_below: bool,
    /// See [`ChoiceListProps::on_search`].
    #[prop_or_default]
    pub on_search: Callback<String>,
    /// See [`ChoiceListProps::page_size`].
    #[prop_or_default]
    pub page_size: Option<usize>,
    /// See [`ChoiceListProps::tab_cycles`].
    #[prop_or_default]
    pub tab_cycles: bool,
    /// See [`ChoiceListProps::rows`].
    #[prop_or_default]
    pub rows: Option<usize>,
    /// See [`ChoicePopupProps::width`].
    #[prop_or_default]
    pub width: Option<AttrValue>,
    /// See [`ChoicePopupProps::fit`].
    #[prop_or_default]
    pub fit: bool,
    /// See [`crate::ButtonProps::fold`].
    #[prop_or_default]
    pub fold: bool,
    /// The opener is a [`Picker`]'s field (its icon, its text cut short and
    /// a chevron in the input box), not a button: a field of several
    /// choices, such as a filter. ArrowDown and ArrowUp open it.
    #[prop_or_default]
    pub field: bool,
    /// With `field`, as wide as its container (`.sockel-fill`).
    #[prop_or_default]
    pub fill: bool,
    /// The button's classes, beside the button's own.
    #[prop_or_default]
    pub class: Classes,
    /// The button's test id; the popup's is it suffixed `-popup`, the
    /// list's `-list` unless `list_testid` names it.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub list_testid: Option<AttrValue>,
}

impl<T: PartialEq + 'static> Default for PickerMenuProps<T> {
    fn default() -> Self {
        Self {
            options: Default::default(),
            value: Default::default(),
            multi: Default::default(),
            chosen: Default::default(),
            on_pick: Default::default(),
            open: Default::default(),
            on_toggle: Default::default(),
            align: Default::default(),
            tip: Default::default(),
            head: Default::default(),
            children: Default::default(),
            text: Default::default(),
            icon: Default::default(),
            chevron: Default::default(),
            label: Default::default(),
            variant: Default::default(),
            size: Default::default(),
            disabled: Default::default(),
            always_search: Default::default(),
            search_label: Default::default(),
            empty_label: Default::default(),
            clear_label: Default::default(),
            detail_below: Default::default(),
            on_search: Default::default(),
            page_size: Default::default(),
            tab_cycles: Default::default(),
            rows: Default::default(),
            width: Default::default(),
            fit: Default::default(),
            fold: Default::default(),
            field: Default::default(),
            fill: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            list_testid: Default::default(),
        }
    }
}

/// A [`Button`] for an action that takes an option (adding one), opening a
/// [`ChoiceList`] as a [`Picker`] does; a pick closes it, unless `multi`.
#[function_component]
pub fn PickerMenu<T>(props: &PickerMenuProps<T>) -> Html
where
    T: PartialEq + Clone + 'static,
{
    let opener = use_node_ref();
    let own = use_state_eq(|| false);
    let is_open = props.open.unwrap_or(*own);
    let set = {
        let (own, on_toggle) = (own.clone(), props.on_toggle.clone());
        Callback::from(move |to: bool| {
            own.set(to);
            on_toggle.emit(to);
        })
    };
    let on_dismiss = {
        let set = set.clone();
        Callback::from(move |_: Dismiss| set.emit(false))
    };
    let on_pick = {
        let (set, on_pick, multi) = (set.clone(), props.on_pick.clone(), props.multi);
        Callback::from(move |v: T| {
            if !multi {
                set.emit(false);
            }
            on_pick.emit(v);
        })
    };
    let onclick = {
        let set = set.clone();
        Callback::from(move |_: MouseEvent| set.emit(!is_open))
    };
    let (icon, trailing) = match &props.icon {
        Some(icon) => (Some(icon.clone()), false),
        None => (Some(html! { <Icon glyph={Glyph::ChevronDown} /> }), true),
    };
    let opener_html = if props.field {
        let onkeydown = {
            let set = set.clone();
            Callback::from(move |e: KeyboardEvent| {
                if !is_open && matches!(e.key().as_str(), "ArrowDown" | "ArrowUp") {
                    e.prevent_default();
                    set.emit(true);
                }
            })
        };
        with_testid(
            html! {
                <button ref={opener.clone()} type="button"
                    class={classes!(
                        PickerField::default().fill(props.fill).disabled(props.disabled).classes(),
                        props.class.clone()
                    )}
                    aria-haspopup="listbox" aria-expanded={is_open.to_string()}
                    aria-label={props.label.clone()} data-tip={props.tip.clone()}
                    disabled={props.disabled}
                    {onclick} {onkeydown}>
                    if let Some(icon) = &props.icon {
                        <span class={class::PICKER_ICON} aria-hidden="true">{ icon.clone() }</span>
                    }
                    <span class={class::PICKER_TEXT}>{ props.text.clone() }</span>
                    <span class={class::PICKER_CHEVRON} aria-hidden="true">
                        <Icon glyph={Glyph::ChevronDown} />
                    </span>
                </button>
            },
            props.testid.clone(),
        )
    } else {
        html! {
            <Button node_ref={opener.clone()} variant={props.variant} size={props.size}
                class={props.class.clone()} {icon} {trailing} fold={props.fold}
                chevron={props.chevron && !trailing}
                label={Some(props.label.clone())} disabled={props.disabled} tip={props.tip.clone()}
                expanded={Some(is_open)} haspopup={AttrValue::Static("listbox")}
                testid={props.testid.clone()} {onclick}>
                { props.text.clone() }
            </Button>
        }
    };

    html! {
        <>
            { opener_html }
            <ChoicePopup anchor={opener} open={is_open} {on_dismiss} align={props.align}
                width={props.width.clone()} fit={props.fit} testid={props.testid.clone()}>
                { props.head.clone() }
                <ChoiceList<T> options={props.options.clone()} {on_pick}
                    value={props.value.clone()} multi={props.multi} chosen={props.chosen.clone()}
                    label={props.label.clone()} always_search={props.always_search}
                    search_label={props.search_label.clone()} empty_label={props.empty_label.clone()}
                    autofocus=true on_search={props.on_search.clone()} page_size={props.page_size}
                    tab_cycles={props.tab_cycles} clear_label={props.clear_label.clone()}
                    detail_below={props.detail_below} rows={props.rows}
                    testid={list_testid(&props.testid, &props.list_testid)} />
                { props.children.clone() }
            </ChoicePopup>
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct PickerDialogProps<T: PartialEq + 'static> {
    pub open: bool,
    pub on_dismiss: Callback<Dismiss>,
    pub title: AttrValue,
    pub options: Vec<PickerOption<T>>,
    /// The current option, checked.
    #[prop_or_default]
    pub value: Option<T>,
    /// Several at once: see [`ChoiceListProps::multi`].
    #[prop_or_default]
    pub multi: bool,
    #[prop_or_default]
    pub chosen: Vec<T>,
    /// Each pick; the owner closes it after a single one.
    #[prop_or_default]
    pub on_pick: Callback<T>,
    #[prop_or_default]
    pub search_label: Option<AttrValue>,
    #[prop_or_default]
    pub empty_label: Option<AttrValue>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop_or_default]
    pub clear_label: Option<AttrValue>,
    #[prop_or_default]
    pub size: DialogSize,
    /// The footer's buttons, such as Done for a multi-select.
    #[prop_or_default]
    pub actions: Html,
    #[prop_or_default]
    pub class: Classes,
    /// The dialog's test id; the list's is it suffixed `-list`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

impl<T: PartialEq + 'static> Default for PickerDialogProps<T> {
    fn default() -> Self {
        Self {
            open: Default::default(),
            on_dismiss: Default::default(),
            title: Default::default(),
            options: Default::default(),
            value: Default::default(),
            multi: Default::default(),
            chosen: Default::default(),
            on_pick: Default::default(),
            search_label: Default::default(),
            empty_label: Default::default(),
            clear_label: Default::default(),
            size: Default::default(),
            actions: Default::default(),
            class: Default::default(),
            testid: Default::default(),
        }
    }
}

/// The searchable picker shell for a large set (languages, countries): a
/// [`Dialog`] holding a [`ChoiceList`] that always searches, its field
/// focused, the dialog one height whatever matches.
#[function_component]
pub fn PickerDialog<T>(props: &PickerDialogProps<T>) -> Html
where
    T: PartialEq + Clone + 'static,
{
    html! {
        <Dialog open={props.open} on_dismiss={props.on_dismiss.clone()} title={props.title.clone()}
            size={props.size} actions={props.actions.clone()}
            class={props.class.clone()} testid={props.testid.clone()}>
            <ChoiceList<T> options={props.options.clone()} value={props.value.clone()}
                multi={props.multi} chosen={props.chosen.clone()} on_pick={props.on_pick.clone()}
                label={props.title.clone()} always_search=true autofocus=true
                search_label={props.search_label.clone()} empty_label={props.empty_label.clone()}
                clear_label={props.clear_label.clone()}
                testid={props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-list")))} />
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn picker(variant: PickerVariant, fill: bool, invalid: bool, disabled: bool) -> Classes {
        PickerField::default()
            .variant(variant)
            .fill(fill)
            .invalid(invalid)
            .disabled(disabled)
            .classes()
    }

    fn render(props: ChoiceListProps<u32>) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<ChoiceList<u32>>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn grouped() -> Vec<PickerOption<u32>> {
        vec![
            PickerOption::new(0, "Modifier"),
            PickerOption::new(1, "Might").group("Physical"),
            PickerOption::new(2, "Stamina").group("Physical"),
            PickerOption::new(3, "Wits").group("Mental"),
            PickerOption::new(4, "Stillness of mind").group("Mental"),
        ]
    }

    #[test]
    fn found_options_of_a_group_stay_together_the_best_match_first() {
        let options = grouped();
        assert_eq!(picker_matches(&options, ""), [0, 1, 2, 3, 4]);
        let options: Vec<_> = options.into_iter().map(|o| o.keywords("wi")).collect();
        assert_eq!(picker_matches(&options, "wi"), [3, 4, 0, 1, 2]);
    }

    #[test]
    fn a_group_is_named_by_its_heading() {
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: grouped(),
            label: "Add",
        }));
        assert_eq!(html.matches("role=\"group\"").count(), 2, "{html}");
        assert_eq!(html.matches(class::LISTBOX_GROUP_NAME).count(), 2, "{html}");
        assert!(
            html.find("Modifier") < html.find("role=\"group\""),
            "{html}"
        );
        assert!(html.contains("aria-labelledby"), "{html}");
    }

    fn languages() -> Vec<PickerOption<u32>> {
        vec![
            PickerOption::new(0, "English (Sweden)").detail("en-SE"),
            PickerOption::new(1, "Lule Sami (Sweden)"),
            PickerOption::new(2, "Dutch").keywords("swe"),
            PickerOption::new(3, "Swedish").detail("sv"),
            PickerOption::new(4, "Swedish (Finland)").detail("sv-FI"),
        ]
    }

    #[test]
    fn variant_fill_and_states_are_modifiers() {
        assert_eq!(
            names(picker(PickerVariant::Field, false, false, false)),
            [class::INPUT_BOX, class::PICKER]
        );
        assert_eq!(
            names(picker(PickerVariant::Small, true, true, true)),
            [
                class::INPUT_BOX,
                class::SMALL,
                class::INVALID,
                class::DISABLED,
                class::PICKER,
                class::FILL
            ]
        );
    }

    #[test]
    fn ranks_label_starts_then_word_starts_then_the_rest() {
        let o = languages();
        assert_eq!(picker_matches(&o, ""), [0, 1, 2, 3, 4]);
        assert_eq!(picker_matches(&o, "swed"), [3, 4, 0, 1]);
        assert_eq!(picker_matches(&o, "swe"), [3, 4, 0, 1, 2]);
        assert_eq!(picker_matches(&o, " SWEDISH fi "), [4]);
        assert_eq!(picker_matches(&o, "sv-fi"), [4]);
        assert!(picker_matches(&o, "dutch sv").is_empty());
    }

    #[test]
    fn a_few_options_list_without_a_search_field() {
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: languages(),
            value: Some(3),
            label: AttrValue::Static("Language"),
        }));
        assert!(!html.contains("role=\"combobox\""), "{html}");
        assert!(html.contains("tabindex=\"0\""), "{html}");
        assert!(html.contains("aria-selected=\"true\""), "{html}");
        assert!(html.contains(">en-SE</span>"), "{html}");
        assert!(html.contains("--choice-list-height: auto;"), "{html}");
    }

    #[test]
    fn multi_checks_every_chosen_one_under_a_search_field() {
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: languages(),
            multi: true,
            chosen: vec![1, 4],
            always_search: true,
            label: AttrValue::Static("Languages"),
        }));
        assert!(html.contains("role=\"combobox\""), "{html}");
        assert!(html.contains("aria-multiselectable=\"true\""), "{html}");
        assert_eq!(html.matches("aria-selected=\"true\"").count(), 2, "{html}");
    }

    #[test]
    fn a_found_option_is_listed_whatever_the_query() {
        let mut o = languages();
        o.push(PickerOption::new(5, "Klingon").found(true));
        assert_eq!(picker_matches(&o, "swedish fi"), [4, 5]);
        assert_eq!(picker_matches(&o, "kling"), [5]);
    }

    #[test]
    fn marked_options_are_checked_beside_the_current_one() {
        let options: Vec<_> = languages()
            .into_iter()
            .map(|o| {
                let (marked, text) = (o.value == 1, format!("lang-{}", o.value));
                o.marked(marked).data_value(text)
            })
            .collect();
        let html = render(yew::props!(ChoiceListProps<u32> {
            options,
            value: Some(3),
            label: AttrValue::Static("Language"),
        }));
        assert_eq!(html.matches("aria-selected=\"true\"").count(), 2, "{html}");
        assert!(html.contains("data-value=\"lang-4\""), "{html}");
    }

    #[test]
    fn rows_set_a_searching_lists_height() {
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: languages(),
            always_search: true,
            rows: Some(7),
            label: AttrValue::Static("Languages"),
        }));
        assert!(html.contains("--picker-rows: 7;"), "{html}");
    }

    #[test]
    fn a_page_size_lists_a_page_with_a_pager() {
        let options: Vec<_> = (0..30u32)
            .map(|i| PickerOption::new(i, format!("Option {i}")))
            .collect();
        let html = render(yew::props!(ChoiceListProps<u32> {
            options,
            value: Some(27),
            page_size: Some(25),
            label: AttrValue::Static("Options"),
            testid: AttrValue::Static("list"),
        }));
        assert_eq!(html.matches("role=\"option\"").count(), 5, "{html}");
        assert!(html.contains(">Option 27<"), "{html}");
        assert!(
            html.contains(&format!("{}=\"list-pager\"", crate::testid::ATTR)),
            "{html}"
        );
        assert!(html.contains(class::CHOICE_LIST_PAGER), "{html}");
    }

    #[test]
    fn a_detail_below_is_the_rows_second_line() {
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: languages(),
            detail_below: true,
            label: AttrValue::Static("Language"),
        }));
        assert!(html.contains(class::LISTBOX_OPTION_DESCRIPTION), "{html}");
        assert!(!html.contains(class::CHOICE_LIST_DETAIL), "{html}");
        assert_eq!(
            html.matches(class::LISTBOX_OPTION_TEXT).count(),
            3,
            "{html}"
        );
    }

    #[test]
    fn under_a_search_field_no_option_starts_active() {
        let options = || -> Vec<_> {
            (0..=SEARCH_FROM as u32)
                .map(|i| PickerOption::new(i, format!("Option {i}")))
                .collect()
        };
        let active = format!("{} {}", class::LISTBOX_OPTION, class::ACTIVE);
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: options(),
            value: Some(3),
            label: AttrValue::Static("Options"),
        }));
        assert!(!html.contains(&active), "{html}");
        assert!(html.contains(class::INPUT_CLEAR), "{html}");
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: options(),
            tab_cycles: true,
            label: AttrValue::Static("Options"),
        }));
        assert!(html.contains(&active), "{html}");
    }

    #[test]
    fn a_closed_choice_popup_renders_nothing() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<ChoicePopup>::with_props(yew::props!(ChoicePopupProps {
                anchor: NodeRef::default(),
                open: false,
                on_dismiss: Callback::noop(),
                children: html! { <p>{ "list" }</p> },
            }))
            .hydratable(false)
            .render(),
        );
        assert!(!html.contains("list"), "{html}");
    }

    #[test]
    fn a_picker_menu_can_be_opened_by_its_owner() {
        let render = |open: Option<bool>| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<PickerMenu<u32>>::with_props(yew::props!(
                    PickerMenuProps<u32> {
                        options: languages(),
                        label: AttrValue::Static("Languages"),
                        tip: Some(AttrValue::Static("Pick languages")),
                        multi: true,
                        open,
                    }
                ))
                .hydratable(false)
                .render(),
            )
        };
        let closed = render(None);
        assert!(closed.contains("aria-expanded=\"false\""), "{closed}");
        assert!(closed.contains("data-tip=\"Pick languages\""), "{closed}");
        let open = render(Some(true));
        assert!(open.contains("aria-expanded=\"true\""), "{open}");
    }

    #[test]
    fn a_pickers_field_shows_the_field_icon_over_the_icon() {
        let render = |option: PickerOption<u32>| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<Picker<u32>>::with_props(yew::props!(PickerProps<u32> {
                    options: vec![option],
                    value: Some(0),
                    label: AttrValue::Static("Owner"),
                }))
                .hydratable(false)
                .render(),
            )
        };
        let tile = PickerOption::new(0, "Fay").icon(html! { <i title="tile" /> });
        let html = render(tile.clone());
        assert!(html.contains("<i title=\"tile\">"), "{html}");
        let html = render(tile.field_icon(html! { <i title="glyph" /> }));
        assert!(html.contains("<i title=\"glyph\">"), "{html}");
        assert!(!html.contains("tile"), "{html}");
    }

    #[test]
    fn a_picker_menu_field_is_a_pickers_face() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<PickerMenu<u32>>::with_props(yew::props!(
                PickerMenuProps<u32> {
                    options: languages(),
                    label: AttrValue::Static("Languages"),
                    text: html! { "Swedish +1" },
                    field: true,
                    fill: true,
                }
            ))
            .hydratable(false)
            .render(),
        );
        for part in [
            class::PICKER,
            class::FILL,
            class::PICKER_TEXT,
            class::PICKER_CHEVRON,
        ] {
            assert!(html.contains(part), "{part}: {html}");
        }
        assert!(!html.contains(class::BUTTON_CONTENT), "{html}");
    }

    #[test]
    fn trailing_content_ends_the_row_with_its_badge() {
        let mut options = languages();
        options[0] = options[0]
            .clone()
            .trailing(html! { "origin" })
            .badge(html! { "new" });
        options[1] = options[1].clone().badge(html! { "old" });
        let html = render(yew::props!(ChoiceListProps<u32> {
            options,
            label: AttrValue::Static("Language"),
        }));
        assert_eq!(
            html.matches(class::CHOICE_LIST_TRAILING).count(),
            1,
            "{html}"
        );
        assert!(
            html.contains(&format!(
                "<span class=\"{}\">origin<span class=\"{}\">new</span></span>",
                class::CHOICE_LIST_TRAILING,
                class::CHOICE_LIST_BADGE
            )),
            "{html}"
        );
        assert_eq!(html.matches(class::CHOICE_LIST_BADGE).count(), 2, "{html}");
    }

    #[test]
    fn a_busy_list_says_it_is_searching_with_its_filter_under_the_field() {
        let html = render(yew::props!(ChoiceListProps<u32> {
            options: Vec::new(),
            always_search: true,
            busy: true,
            filter: html! { <button>{ "Units" }</button> },
            label: AttrValue::Static("Records"),
        }));
        assert!(html.contains("aria-busy=\"true\""), "{html}");
        assert!(html.contains(">Searching<"), "{html}");
        assert!(html.contains(class::CHOICE_LIST_FILTER), "{html}");
        let idle = render(yew::props!(ChoiceListProps<u32> {
            options: Vec::new(),
            always_search: true,
            label: AttrValue::Static("Records"),
        }));
        assert!(!idle.contains("aria-busy"), "{idle}");
        assert!(idle.contains(">No matches<"), "{idle}");
        assert!(!idle.contains(class::CHOICE_LIST_FILTER), "{idle}");
    }

    #[test]
    fn a_sheet_popup_has_its_scrim_head_and_modifier() {
        let render = |sheet: bool| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<ChoicePopup>::with_props(yew::props!(
                    ChoicePopupProps {
                        anchor: NodeRef::default(),
                        open: true,
                        on_dismiss: Callback::noop(),
                        sheet,
                        title: Some(AttrValue::Static("Language")),
                        children: html! { <p>{ "list" }</p> },
                    }
                ))
                .hydratable(false)
                .render(),
            )
        };
        let html = render(true);
        assert!(
            html.contains(&format!("\"{} {}\"", class::PICKER_POPUP, class::SHEET)),
            "{html}"
        );
        assert!(html.contains(class::PICKER_SCRIM), "{html}");
        assert!(html.contains(class::PICKER_POPUP_HEAD), "{html}");
        assert!(html.contains(">Language<"), "{html}");
        let html = render(false);
        assert!(!html.contains(class::SHEET), "{html}");
        assert!(!html.contains(class::PICKER_SCRIM), "{html}");
        assert!(!html.contains(class::PICKER_POPUP_HEAD), "{html}");
    }

    #[test]
    fn a_fitting_popup_has_its_modifier() {
        let render = |fit: bool| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<ChoicePopup>::with_props(yew::props!(
                    ChoicePopupProps {
                        anchor: NodeRef::default(),
                        open: true,
                        on_dismiss: Callback::noop(),
                        fit,
                        children: html! { <p>{ "list" }</p> },
                    }
                ))
                .hydratable(false)
                .render(),
            )
        };
        let html = render(true);
        assert!(
            html.contains(&format!("\"{} {}\"", class::PICKER_POPUP, class::FIT)),
            "{html}"
        );
        assert!(!render(false).contains(class::FIT), "{html}");
    }

    #[test]
    fn a_popup_takes_its_fields_size() {
        assert_eq!(PickerVariant::Small.size(), InputSize::Small);
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<ChoicePopup>::with_props(yew::props!(ChoicePopupProps {
                anchor: NodeRef::default(),
                open: true,
                on_dismiss: Callback::noop(),
                size: PickerVariant::Small.size(),
                children: html! { <p>{ "list" }</p> },
            }))
            .hydratable(false)
            .render(),
        );
        assert!(
            html.contains(&format!("\"{} {}\"", class::PICKER_POPUP, class::SMALL)),
            "{html}"
        );
    }

    #[test]
    fn many_options_offer_the_search_field() {
        let options: Vec<_> = (0..=SEARCH_FROM as u32)
            .map(|i| PickerOption::new(i, format!("Option {i}")))
            .collect();
        let html = render(yew::props!(ChoiceListProps<u32> {
            options,
            label: AttrValue::Static("Options"),
        }));
        assert!(html.contains("role=\"combobox\""), "{html}");
    }
}
