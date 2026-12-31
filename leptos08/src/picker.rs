//! Picker, PickerMenu, ChoiceList and PickerDialog: a choice among options
//! in a list with a search field over it, opened from a field, a button or
//! a dialog (`style/_picker.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::attr::{aria_busy, aria_haspopup};
use leptos::context::Provider;
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::input::size_class;
use crate::l10n::{id, use_phrases};
use crate::listbox::{
    ListKey, Listbox, group_runs, heading_id, listbox_group, listbox_option, option_id,
};
use crate::listbox_keys::scroll_to;
use crate::local::after_render;
use crate::picker_fit::{FIT_WIDTH, content_width, grown};
use crate::picker_keys::{Searched, ranked};
use crate::popover::use_popup;
use crate::popup::Stance;
use crate::props::{get, is, live, own, text as optional};
use crate::roving::{menu_step, printable};
use crate::testid::ATTR;
use crate::{
    Button, ButtonProps, ButtonSize, ButtonVariant, Dialog, DialogProps, DialogSize, Dismiss,
    ElementRef, Glyph, Icon, InputBox, InputSize, Pager, PopoverAlign, SearchField, Side, class,
    page_count, use_field, use_overlays,
};

/// How many options a list has before it offers a search field.
pub const SEARCH_FROM: usize = 8;

/// One option of a [`ChoiceList`].
#[derive(Clone)]
#[non_exhaustive]
pub struct PickerOption<T> {
    pub value: T,
    pub label: String,
    /// Muted after the label, and searched too.
    pub detail: Option<String>,
    /// Before the label: an icon, flag or swatch the app supplies. In the
    /// list one larger than a glyph, such as a tile, keeps its size.
    pub icon: Option<ViewFn>,
    /// In a [`Picker`]'s field instead of `icon`, such as a bare glyph
    /// where `icon` is a list tile.
    pub field_icon: Option<ViewFn>,
    /// At the row's end: a tag or badge the app supplies.
    pub badge: Option<ViewFn>,
    /// At the row's end before the badge, muted, sharing the room with the
    /// label: what tells a row apart (its origin, an id).
    pub trailing: Option<ViewFn>,
    /// More words it is found by, not shown, such as a language's codes.
    pub keywords: Option<String>,
    /// The heading it is listed under. A group's options are given
    /// together; options of no group are listed by themselves.
    pub group: Option<String>,
    pub disabled: bool,
    /// Checked beside the current one, such as those already chosen.
    pub marked: bool,
    /// Found by the app for the query (see `on_search`):
    /// listed whatever it reads like.
    pub found: bool,
    /// The value as text, the row's `data-value`.
    pub data_value: Option<String>,
}

impl<T> PickerOption<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<String>) -> Self {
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
    pub fn detail(self, detail: impl Into<String>) -> Self {
        Self {
            detail: Some(detail.into()),
            ..self
        }
    }

    #[must_use]
    pub fn icon(self, icon: impl Into<ViewFn>) -> Self {
        Self {
            icon: Some(icon.into()),
            ..self
        }
    }

    #[must_use]
    pub fn field_icon(self, icon: impl Into<ViewFn>) -> Self {
        Self {
            field_icon: Some(icon.into()),
            ..self
        }
    }

    #[must_use]
    pub fn badge(self, badge: impl Into<ViewFn>) -> Self {
        Self {
            badge: Some(badge.into()),
            ..self
        }
    }

    #[must_use]
    pub fn trailing(self, trailing: impl Into<ViewFn>) -> Self {
        Self {
            trailing: Some(trailing.into()),
            ..self
        }
    }

    #[must_use]
    pub fn keywords(self, keywords: impl Into<String>) -> Self {
        Self {
            keywords: Some(keywords.into()),
            ..self
        }
    }

    #[must_use]
    pub fn group(self, group: impl Into<String>) -> Self {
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
    pub fn data_value(self, value: impl Into<String>) -> Self {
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
    pub fn classes(&self) -> String {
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

/// `testid` with `part` after it.
fn part_testid(testid: MaybeProp<String>, part: &'static str) -> MaybeProp<String> {
    MaybeProp::derive(move || own(testid).map(|testid| format!("{testid}-{part}")))
}

/// The list's test id: `list` or the opener's suffixed `-list`.
fn list_testid(testid: MaybeProp<String>, list: MaybeProp<String>) -> MaybeProp<String> {
    let suffixed = part_testid(testid, "list");
    MaybeProp::derive(move || own(list).or_else(|| own(suffixed)))
}

/// Focuses `node`, when it is there.
fn focus(node: ElementRef) {
    if let Some(node) = untrack(|| node.cast::<HtmlElement>()) {
        _ = node.focus();
    }
}

/// Options in a listbox `--picker-rows` rows high, under a search field
/// when there are more than a few (or `always_search`). Focus stays in the
/// field (or on the list, without one), naming the active option with
/// `aria-activedescendant`: the arrows, PageUp and PageDown move, Enter
/// picks; without a field, Home, End, Space and type-ahead too. Under a
/// field no option starts active (unless `tab_cycles`): ArrowDown goes to
/// the first, and Enter picks the first match.
#[component]
pub fn ChoiceList<T>(
    #[prop(into)] options: Signal<Vec<PickerOption<T>>>,
    /// The current option, checked.
    #[prop(into, optional)]
    value: MaybeProp<T>,
    /// Several at once (`aria-multiselectable`): `chosen` are checked, and
    /// a pick toggles one.
    #[prop(into, optional)]
    multi: Signal<bool>,
    #[prop(into, optional)] chosen: Signal<Vec<T>>,
    /// Each pick; with `multi`, the owner toggles it (see
    /// [`crate::toggled`]).
    #[prop(into, optional)]
    on_pick: Option<Callback<T>>,
    /// The list's accessible name.
    #[prop(into)]
    label: Signal<String>,
    /// Offer the search field however few options there are (it comes
    /// past [`SEARCH_FROM`] anyway).
    #[prop(into, optional)]
    always_search: Signal<bool>,
    /// The search field's placeholder and name (the app's translator).
    #[prop(into, optional)]
    search_label: MaybeProp<String>,
    /// Said when nothing matches.
    #[prop(into, optional)]
    empty_label: MaybeProp<String>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop(into, optional)]
    clear_label: MaybeProp<String>,
    /// Each row's detail on a second line under its label, wrapping, rather
    /// than after it on one line.
    #[prop(into, optional)]
    detail_below: Signal<bool>,
    /// Takes the focus when its dialog or popup opens (`data-autofocus`).
    #[prop(optional)]
    autofocus: bool,
    /// Told the query as it changes, and blank when the list mounts, for
    /// options the app finds by it (marked `found`).
    #[prop(into, optional)]
    on_search: Option<Callback<String>>,
    /// The app is searching for the query: a spinner in the search field
    /// and `aria-busy` on the list, which says `busy_label` while nothing
    /// is listed.
    #[prop(into, optional)]
    busy: Signal<bool>,
    #[prop(into, optional)] busy_label: MaybeProp<String>,
    /// Under the search field, such as a filter by kind
    /// (`CHOICE_LIST_FILTER`).
    #[prop(into, optional)]
    filter: Option<ViewFn>,
    /// Lists that many matches at a time, with a [`Pager`] under them;
    /// it opens on the current option's page.
    #[prop(into, optional)]
    page_size: MaybeProp<usize>,
    /// Tab and Shift+Tab move the active option, wrapping, rather than
    /// leaving: for a list adding one thing after another.
    #[prop(into, optional)]
    tab_cycles: Signal<bool>,
    /// Under a search field, the list's height in rows (`--picker-rows`):
    /// for a list whose every option fits.
    #[prop(into, optional)]
    rows: MaybeProp<usize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Its test id; the search field's is it suffixed `-search`, each
    /// option's `-option`, the pager's `-pager`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    let phrases = use_phrases();
    let search_label = phrases.label(search_label, id!("sockel-picker-search"));
    let busy_label = phrases.label(busy_label, id!("sockel-picker-searching"));
    let empty_label = phrases.label(empty_label, id!("sockel-picker-empty"));
    let base = crate::ids::next_id("choice-list");
    let list_id = format!("{base}-list");
    let base = Signal::stored(base);
    let query = RwSignal::new(String::new());
    let state = RwSignal::new(Listbox::default());

    let checked = Memo::new(move |_| {
        let (value, chosen, multi) = (own(value), get(chosen), get(multi));
        let is_chosen = |o: &PickerOption<T>| {
            o.marked
                || if multi {
                    chosen.contains(&o.value)
                } else {
                    value.as_ref() == Some(&o.value)
                }
        };
        options
            .try_with(|options| {
                let options = options.iter().enumerate();
                let checked = options.filter(|(_, o)| is_chosen(o)).map(|(i, _)| i);
                checked.collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let count = Memo::new(move |_| options.try_with(Vec::len).unwrap_or_default());
    let searchable = Memo::new(move |_| get(always_search) || count.get() > SEARCH_FROM);
    // Whether no option is active until the arrows move.
    let rests = move || !get(tab_cycles) && searchable.get();
    let matches = Memo::new(move |_| {
        let query = query.get();
        options
            .try_with(|options| picker_matches(options, &query))
            .unwrap_or_default()
    });
    let page = RwSignal::new(untrack(|| {
        let size = own(page_size).unwrap_or(usize::MAX).max(1);
        let checked = checked.get();
        let at = matches.with(|matches| matches.iter().position(|i| checked.contains(i)));
        at.map_or(0, |at| at.checked_div(size).unwrap_or(0))
    }));
    let pages = Memo::new(move |_| {
        own(page_size).map_or(1, |size| page_count(matches.with(Vec::len), size))
    });
    let at = Memo::new(move |_| page.get().min(pages.get().saturating_sub(1)));
    let shown = Memo::new(move |_| {
        let matches = matches.get();
        match own(page_size).map(|size| size.max(1)) {
            Some(size) => {
                let start = at.get().saturating_mul(size);
                matches.into_iter().skip(start).take(size).collect()
            }
            None => matches,
        }
    });
    let pickable = Memo::new(move |_| {
        let shown = shown.get().into_iter();
        options
            .try_with(|options| {
                shown
                    .filter(|&i| options.get(i).is_some_and(|o| !o.disabled))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let runs = Memo::new(move |_| {
        let shown = shown.get().into_iter();
        options
            .try_with(|options| {
                let shown = shown.filter_map(|i| Some((i, options.get(i)?.group.clone())));
                group_runs(shown)
            })
            .unwrap_or_default()
    });

    // Where the list starts, and then the active option kept one of those
    // shown.
    untrack(|| {
        if !rests() {
            let (pickable, checked) = (pickable.get(), checked.get());
            let current = pickable.iter().copied().find(|i| checked.contains(i));
            state.update(|state| match current {
                Some(i) => state.set(Some(i)),
                None => state.go_to_end(&pickable, false),
            });
        }
    });
    let settle = move || {
        let pickable = pickable.get();
        let mut next = state.get();
        if !rests() {
            next.settle(&pickable);
        } else if next.active().is_some_and(|a| !pickable.contains(&a)) {
            next.set(None);
        }
        if state.with(|state| state.active() != next.active()) {
            state.set(next);
        }
    };
    Effect::new(move |_| settle());
    // Told once it is there; the current option comes in view, though not
    // active.
    Effect::new(move |_| {
        if let Some(on_search) = on_search {
            untrack(|| on_search.try_run(String::new()));
        }
        let checked = checked.get_untracked();
        let shown = shown.get_untracked().into_iter();
        let current = shown.into_iter().find(|i| checked.contains(i));
        if let Some(i) = current.filter(|_| untrack(rests)) {
            after_render(move || scroll_to(&option_id(&untrack(|| get(base)), i)));
        }
    });
    Effect::new(move |_| {
        state.track();
        after_render(move || {
            let took = state.try_update_untracked(|state| {
                state.take_scroll().then(|| state.active()).flatten()
            });
            let Some(active) = took.flatten() else {
                return;
            };
            let base = untrack(|| get(base));
            let pickable = pickable.try_get_untracked().unwrap_or_default();
            // A group's first option brings its heading into view.
            let runs = runs.try_get_untracked().unwrap_or_default();
            let mut runs = runs.iter().enumerate().filter(|(_, (g, _))| g.is_some());
            let heads = |run: &[usize]| run.iter().find(|i| pickable.contains(i)) == Some(&active);
            if let Some((n, _)) = runs.find(|(_, (_, run))| heads(run)) {
                scroll_to(&heading_id(&base, n));
            }
            scroll_to(&option_id(&base, active));
        });
    });

    if let Some(refit) = use_context::<Refit>() {
        // Whether options that came during a search may be left out by it.
        let left_out = StoredValue::new(false);
        Effect::new(move |before: Option<()>| {
            options.try_with(|_| ());
            if before.is_some() {
                let searching = !query.with_untracked(String::is_empty);
                left_out.set_value(searching);
                refit.changed.run(());
            }
        });
        Effect::new(move |_| {
            if query.with(String::is_empty) && left_out.get_value() {
                left_out.set_value(false);
                refit.changed.run(());
            }
        });
    }

    let pick = move |i: usize| {
        let value = options.try_with_untracked(|options| {
            let option = options.get(i).filter(|o| !o.disabled);
            option.map(|o| o.value.clone())
        });
        if let (Some(value), Some(on_pick)) = (value.flatten(), on_pick) {
            on_pick.try_run(value);
        }
    };
    // A keyboard pick is the option's click, so a container that hears
    // clicks (a menu that closes on one) hears it too.
    let press = move |i: usize| {
        let option = document().get_element_by_id(&option_id(&untrack(|| get(base)), i));
        match option.and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
            Some(option) => option.click(),
            None => pick(i),
        }
    };
    let keydown = move |e: KeyboardEvent| {
        // An input method's own keys.
        if e.is_composing() {
            return;
        }
        untrack(settle);
        let key = e.key();
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        let active = state.try_with_untracked(Listbox::active).flatten();
        let searchable = searchable.try_get_untracked().unwrap_or_default();
        if key == "Tab" && untrack(|| get(tab_cycles)) {
            let at = pickable.iter().position(|&i| Some(i) == active);
            let arrow = if e.shift_key() {
                "ArrowUp"
            } else {
                "ArrowDown"
            };
            let next = menu_step(arrow, at, pickable.len());
            if let Some(&next) = next.and_then(|next| pickable.get(next)) {
                e.prevent_default();
                e.stop_propagation();
                state.try_update(|state| state.set(Some(next)));
            }
            return;
        }
        // In the search field, Home, End and Space edit the text.
        if searchable && matches!(key.as_str(), "Home" | "End" | " ") {
            return;
        }
        if untrack(rests) && key == "Enter" && active.is_none() {
            if let Some(&first) = pickable.first() {
                e.prevent_default();
                press(first);
            }
            return;
        }
        let taken =
            state.try_update(|state| state.key(&key, e.alt_key(), &pickable, e.time_stamp()));
        match taken.unwrap_or(ListKey::Ignored) {
            ListKey::Moved => {}
            ListKey::Pick(i) => press(i),
            ListKey::Ignored if searchable => return,
            ListKey::Ignored => {
                let Some(c) = printable(&e) else {
                    return;
                };
                let options = options.try_get_untracked().unwrap_or_default();
                let names: Vec<&str> = options.iter().map(|o| o.label.as_str()).collect();
                state.try_update(|state| state.typeahead(&pickable, &names, c, e.time_stamp()));
            }
        }
        e.prevent_default();
    };
    let edited = move |text: String| {
        state.try_update(|state| state.set(None));
        page.try_set(0);
        if let Some(on_search) = on_search {
            on_search.try_run(text.clone());
        }
        query.try_set(text);
    };
    let turned = move |to: usize| {
        state.try_update(|state| state.set(None));
        page.try_set(to);
    };

    let active = Memo::new(move |_| state.with(Listbox::active));
    let active_id = Memo::new(move |_| active.get().map(|i| option_id(&get(base), i)));
    let decorated = Memo::new(move |_| {
        options
            .try_with(|options| options.iter().any(|o| o.icon.is_some()))
            .unwrap_or_default()
    });
    let option_testid = part_testid(testid, "option");
    let row = move |i: usize, o: PickerOption<T>| {
        let selected = Memo::new(move |_| checked.with(|checked| checked.contains(&i)));
        let is_active = Memo::new(move |_| active.get() == Some(i));
        let enabled = !o.disabled;
        let hover = move |_: MouseEvent| {
            if enabled && !is_active.try_get_untracked().unwrap_or(true) {
                state.try_update(|state| state.hover(i));
            }
        };
        let label = view! { <span class=class::LISTBOX_OPTION_LABEL>{o.label}</span> };
        let words = match o.detail {
            Some(detail) if get(detail_below) => view! {
                <span class=class::LISTBOX_OPTION_TEXT>
                    {label}
                    <span class=class::LISTBOX_OPTION_DESCRIPTION>{detail}</span>
                </span>
            }
            .into_any(),
            Some(detail) => view! {
                {label}
                <span class=class::CHOICE_LIST_DETAIL>{detail}</span>
            }
            .into_any(),
            None => label.into_any(),
        };
        let badge = o.badge.map(|badge| {
            view! { <span class=class::CHOICE_LIST_BADGE>{live(badge)}</span> }
        });
        let end = match o.trailing {
            Some(trailing) => view! {
                <span class=class::CHOICE_LIST_TRAILING>{live(trailing)}{badge}</span>
            }
            .into_any(),
            None => badge.into_any(),
        };
        let icon = decorated.get().then(|| {
            view! {
                <span class=class::LISTBOX_OPTION_ICON aria-hidden="true">{o.icon.map(live)}</span>
            }
        });
        view! {
            <div id=option_id(&get(base), i) role="option"
                class=move || listbox_option(is_active.get())
                aria-selected=move || selected.get().to_string()
                aria-disabled=o.disabled.then_some("true") data-value=o.data_value
                on:click=move |_| pick(i) on:mousemove={hover}
                {..custom_attribute(ATTR, optional(option_testid))}>
                <span class=move || {
                    classes!(class::LISTBOX_OPTION_MARK, (!selected.get()).then_some(class::OFF))
                } aria-hidden="true">
                    <Icon glyph=Glyph::Check />
                </span>
                {icon}
                {words}
                {end}
            </div>
        }
        .into_any()
    };
    let nothing = Memo::new(move |_| shown.with(Vec::is_empty));
    let listed = move || {
        let options = get(options);
        if nothing.get() {
            let said = move || get(if get(busy) { busy_label } else { empty_label });
            return view! { <div class=class::CHOICE_LIST_NOTE role="status">{said}</div> }
                .into_any();
        }
        let base = get(base);
        let runs = runs.get().into_iter().enumerate();
        let runs = runs.map(|(n, (group, run))| {
            let run = run.into_iter();
            let run = run.filter_map(|i| Some(row(i, options.get(i)?.clone())));
            listbox_group(&base, n, group, run.collect())
        });
        runs.collect_view().into_any()
    };
    // Focus stays in the search field.
    let keep_focus = move |e: MouseEvent| {
        if searchable.try_get_untracked().unwrap_or_default() {
            e.prevent_default();
        }
    };
    let search_testid = part_testid(testid, "search");
    let controls = list_id.clone();
    let search = move || {
        let controls = controls.clone();
        searchable.get().then(|| {
            view! {
                <SearchField class=class::CHOICE_LIST_SEARCH value=query on_input=edited
                    label=search_label clear_label controls activedescendant=active_id
                    autofocus on_keydown=keydown busy testid=search_testid />
            }
        })
    };
    let pager_testid = part_testid(testid, "pager");
    let pager = move || {
        (pages.get() > 1).then(|| {
            view! {
                <div class=class::CHOICE_LIST_PAGER on:mousedown={keep_focus}>
                    <Pager page=at pages on_page=turned slots=5 edges=false
                        testid=pager_testid />
                </div>
            }
        })
    };
    let style = move || match (own(rows), searchable.get()) {
        (_, false) => Some("--choice-list-height: auto;".to_owned()),
        (Some(rows), true) => Some(format!("--picker-rows: {rows};")),
        (None, true) => None,
    };
    let filter = filter.map(|filter| {
        view! { <div class=class::CHOICE_LIST_FILTER>{live(filter)}</div> }
    });
    view! {
        <div class=move || classes!(class::CHOICE_LIST, own(class))
            {..custom_attribute(ATTR, optional(testid))}>
            {search}
            {filter}
            <div id=list_id role="listbox" class=class::CHOICE_LIST_OPTIONS
                aria-label=move || get(label)
                aria-multiselectable=move || get(multi).then_some("true")
                tabindex=move || (!searchable.get()).then_some("0")
                aria-activedescendant=move || active_id.get().filter(|_| !searchable.get())
                style={style}
                data-autofocus=move || (autofocus && !searchable.get()).then_some("")
                on:keydown=move |e| {
                    if !searchable.try_get_untracked().unwrap_or(true) {
                        keydown(e);
                    }
                }
                on:mousedown={keep_focus} {..aria_busy(move || get(busy).then_some("true"))}>
                {listed}
            </div>
            {pager}
        </div>
    }
}

/// Told by a list in a fitting popup that its options changed.
#[derive(Clone, Copy)]
struct Refit {
    changed: Callback<()>,
}

/// A [`ChoiceList`]'s surface below `anchor` in the overlay layer, as a
/// [`Picker`] opens it, for any opener: its `data-autofocus` element is
/// focused once placed, and Tab closes it and moves on from `anchor`.
#[component]
pub fn ChoicePopup(
    /// The opener it sits below, which the app renders.
    #[prop(into)]
    anchor: ElementRef,
    #[prop(into)] open: Signal<bool>,
    /// Escape, Tab or a press outside; a pick is the owner's to close on.
    #[prop(into)]
    on_dismiss: Callback<Dismiss>,
    #[prop(into, optional)] align: Signal<PopoverAlign>,
    /// Its width (its least with `fit`) in place of `$picker-popup-width`, a
    /// length such as `var(--menu-width-wide)`.
    #[prop(into, optional)]
    width: MaybeProp<String>,
    /// As wide as its widest option (`FIT`), measured on open and as the
    /// options change; it only ever grows, so searching never narrows it. At
    /// least `width` and the anchor's, at most `$picker-popup-fit-max-width`
    /// or the window, past which labels are cut. Off by default.
    #[prop(into, optional)]
    fit: Signal<bool>,
    /// Below the phone breakpoint, a sheet from the bottom over a scrim
    /// (`SHEET`, `PICKER_SCRIM`), headed by `title` and a close button
    /// (`PICKER_POPUP_HEAD`); its search field is not focused there, so the
    /// keyboard does not cover it. Off by default.
    #[prop(into, optional)]
    sheet: Signal<bool>,
    /// The sheet's heading.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// The sheet's close button's accessible name (the catalog's when none).
    #[prop(into, optional)]
    close_label: MaybeProp<String>,
    /// The size of its rows and text, its field's.
    #[prop(into, optional)]
    size: Signal<InputSize>,
    /// Suffixed `-popup`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
    /// A [`ChoiceList`] (with `autofocus`), and any note or action beside it.
    children: ChildrenFn,
) -> impl IntoView {
    let close_label = use_phrases().label(close_label, id!("sockel-picker-close"));
    let overlays = use_overlays();
    let (popup, head) = (ElementRef::new(), ElementRef::new());
    let stance = move || Stance {
        side: Side::Below,
        align: get(align),
        ..Stance::default()
    };
    let placing = use_popup(open, anchor, popup, stance, on_dismiss);
    let placed = placing.placed;
    let is_placed = Memo::new(move |_| get(placed).is_some());
    let is_open = Memo::new(move |_| get(open));
    Effect::new(move |_| {
        if !is_placed.get() {
            return;
        }
        after_render(move || {
            // On a sheet the popup itself, so the keyboard stays down.
            let head = untrack(|| head.cast::<HtmlElement>());
            let sheet = head.is_some_and(|head| head.offset_height() > 0);
            let target = popup.get_untracked().and_then(|popup| {
                if sheet {
                    Some(popup)
                } else {
                    popup.query_selector("[data-autofocus]").ok().flatten()
                }
            });
            if let Some(target) = target.and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
                _ = target.focus();
            }
        });
    });
    // Its width once placed at its content's.
    let fit_width = RwSignal::new(None::<f64>);
    let measured = move || {
        popup
            .get_untracked()
            .and_then(|popup| content_width(&popup))
    };
    Effect::new(move |_| {
        if !get(fit) || !is_open.get() {
            fit_width.set(None);
        } else if is_placed.get() && fit_width.with_untracked(Option::is_none) {
            after_render(move || {
                fit_width.try_set(measured());
            });
        }
    });
    let refit = Refit {
        changed: Callback::new(move |()| {
            after_render(move || {
                if !fit.try_get_untracked().unwrap_or_default() {
                    return;
                }
                if let Some(content) = measured() {
                    fit_width.try_update(|width| *width = grown(*width, content));
                }
            });
        }),
    };
    let anchor_width = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        if is_open.get() {
            after_render(move || {
                let anchor = untrack(|| anchor.cast::<HtmlElement>());
                anchor_width.try_set(anchor.map(|anchor| anchor.offset_width()));
            });
        }
    });
    let style = move || {
        let mut style = get(placed)?.style();
        if let Some(w) = anchor_width.get() {
            style.push_str(&format!(" --listbox-anchor-width: {w}px;"));
        }
        if let Some(width) = own(width) {
            style.push_str(&format!(" --picker-popup-width: {width};"));
        }
        if let Some(w) = fit_width.get() {
            style.push_str(&format!(" {FIT_WIDTH}: {w}px;"));
        }
        Some(style)
    };
    let sheet_head = move || {
        let close = move |_: MouseEvent| {
            focus(anchor);
            on_dismiss.try_run(Dismiss::Close);
        };
        get(sheet).then(|| {
            view! {
                <div node_ref=head class=class::PICKER_POPUP_HEAD>
                    <span class=class::PICKER_POPUP_TITLE>{optional(title)}</span>
                    <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                        icon=|| view! { <Icon glyph=Glyph::Close /> } label=close_label
                        on_click=close />
                </div>
            }
        })
    };
    let classes = move || {
        classes!(
            class::PICKER_POPUP,
            size_class(get(size)),
            get(fit).then_some(class::FIT),
            get(sheet).then_some(class::SHEET),
            is_placed.get().then_some(class::PLACED)
        )
    };
    let popup_testid = part_testid(testid, "popup");
    let surface = move || {
        let children = children.clone();
        view! {
            {move || get(sheet).then(|| view! {
                <div class=class::PICKER_SCRIM aria-hidden="true"></div>
            })}
            <div node_ref=popup class={classes} style={style}
                tabindex=move || get(sheet).then_some("-1")
                aria-label=move || own(title).filter(|_| get(sheet))
                on:keydown=move |e: KeyboardEvent| {
                    // Tab goes on from the opener, as if the list had not
                    // been open.
                    if e.key() == "Tab" {
                        focus(anchor);
                        on_dismiss.try_run(Dismiss::Outside);
                    }
                    placing.escape(&e);
                }
                {..custom_attribute(ATTR, optional(popup_testid))}>
                {sheet_head}
                <Provider value=refit>{children()}</Provider>
            </div>
        }
    };
    move || {
        let surface = surface.clone();
        is_open.get().then(|| overlays.portal(surface))
    }
}

/// A field of one width showing the current option (its icon and label),
/// opening a [`ChoiceList`] below it; a pick closes it, and Escape, Tab or
/// a press outside too. ArrowDown, ArrowUp, Enter and Space open it.
#[component]
pub fn Picker<T>(
    #[prop(into)] options: Signal<Vec<PickerOption<T>>>,
    /// The current option, shown in the field.
    #[prop(into, optional)]
    value: MaybeProp<T>,
    #[prop(into, optional)] on_change: Option<Callback<T>>,
    /// The field's and the list's accessible name.
    #[prop(into)]
    label: Signal<String>,
    /// Shown, muted, while nothing is current.
    #[prop(into, optional)]
    placeholder: Signal<String>,
    #[prop(into, optional)] variant: Signal<PickerVariant>,
    /// As wide as its container (`.sockel-fill`).
    #[prop(into, optional)]
    fill: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    always_search: Signal<bool>,
    #[prop(into, optional)] search_label: MaybeProp<String>,
    #[prop(into, optional)] empty_label: MaybeProp<String>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop(into, optional)]
    clear_label: MaybeProp<String>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    detail_below: Signal<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] describedby: MaybeProp<String>,
    /// The field's tooltip.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// The current option's icon alone below the phone breakpoint, its
    /// label kept for a screen reader (`.sockel-fold` on the text).
    #[prop(into, optional)]
    fold: Signal<bool>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    on_search: Option<Callback<String>>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    page_size: MaybeProp<usize>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    busy: Signal<bool>,
    #[prop(into, optional)] busy_label: MaybeProp<String>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    filter: Option<ViewFn>,
    /// As [`ChoicePopup`]'s.
    #[prop(into, optional)]
    fit: Signal<bool>,
    /// A sheet on a phone, headed by `label`, as [`ChoicePopup`]'s.
    #[prop(into, optional)]
    sheet: Signal<bool>,
    /// The sheet's close button's accessible name.
    #[prop(into, optional)]
    close_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The field's test id; the popup's is it suffixed `-popup`, the
    /// list's `-list` unless `list_testid` names it.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
    #[prop(into, optional)]
    #[prop(name = "list_testid")]
    list_id: MaybeProp<String>,
) -> impl IntoView
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    let field = use_field()
        .unwrap_or_default()
        .control(id, describedby, invalid);
    let invalid = field.invalid;
    let face = ElementRef::new();
    let open = RwSignal::new(false);
    Effect::new(move |_| {
        if get(disabled) {
            open.set(false);
        }
    });
    let on_pick = Callback::new(move |picked: T| {
        open.try_set(false);
        if untrack(|| own(value)).as_ref() != Some(&picked)
            && let Some(on_change) = on_change
        {
            on_change.try_run(picked);
        }
    });
    let current = Memo::new(move |_| {
        let value = own(value)?;
        options
            .try_with(|options| options.iter().position(|o| o.value == value))
            .flatten()
    });
    let current = move || {
        let options = get(options);
        options.into_iter().nth(current.get()?)
    };
    let shown = move || {
        let Some(o) = current() else {
            return view! {
                <span class=class::PICKER_PLACEHOLDER>{move || get(placeholder)}</span>
            }
            .into_any();
        };
        let icon = o.field_icon.or(o.icon);
        let has_icon = icon.is_some();
        let words = move || {
            classes!(
                class::PICKER_TEXT,
                (has_icon && get(fold)).then_some(class::FOLD)
            )
        };
        view! {
            {icon.map(|icon| view! {
                <span class=class::PICKER_ICON aria-hidden="true">{live(icon)}</span>
            })}
            <span class={words}>{o.label}</span>
        }
        .into_any()
    };
    let name = move || match current() {
        Some(o) => format!("{}: {}", get(label), o.label),
        None => get(label),
    };
    let classes = move || {
        let field = PickerField::default()
            .variant(get(variant))
            .fill(get(fill))
            .invalid(get(invalid))
            .disabled(get(disabled));
        classes!(field.classes(), own(class))
    };
    let size = Signal::derive(move || get(variant).size());
    let list_id = list_testid(testid, list_id);
    let list = move || {
        let mut list = ChoiceListProps::builder()
            .options(options)
            .value(value)
            .on_pick(on_pick)
            .label(label)
            .always_search(always_search)
            .search_label(search_label)
            .empty_label(empty_label)
            .clear_label(clear_label)
            .detail_below(detail_below)
            .autofocus(true)
            .page_size(page_size)
            .busy(busy)
            .busy_label(busy_label)
            .testid(list_id)
            .build();
        list.on_search = on_search;
        list.filter = filter.clone();
        ChoiceList(list)
    };
    view! {
        <button node_ref=face type="button" id=optional(field.id) class={classes}
            aria-haspopup="listbox" aria-expanded=move || open.get().to_string()
            aria-label={name} aria-describedby=optional(field.describedby)
            title=optional(title) aria-invalid=move || get(invalid).then_some("true")
            disabled=is(disabled)
            on:click=move |_| {
                if !untrack(|| get(disabled)) {
                    open.try_update(|open| *open = !*open);
                }
            }
            on:keydown=move |e: KeyboardEvent| {
                let closed = !open.try_get_untracked().unwrap_or(true);
                if closed && matches!(e.key().as_str(), "ArrowDown" | "ArrowUp") {
                    e.prevent_default();
                    open.try_set(true);
                }
            }
            {..custom_attribute(ATTR, optional(testid))}>
            {shown}
            <span class=class::PICKER_CHEVRON aria-hidden="true">
                <Icon glyph=Glyph::ChevronDown />
            </span>
        </button>
        <ChoicePopup anchor=face open on_dismiss=move |_| { open.try_set(false); } testid size fit
            sheet title=Signal::derive(move || Some(get(label))) close_label>
            {list()}
        </ChoicePopup>
    }
}

/// A [`Button`] for an action that takes an option (adding one), opening a
/// [`ChoiceList`] as a [`Picker`] does; a pick closes it, unless `multi`.
#[component]
pub fn PickerMenu<T>(
    #[prop(into)] options: Signal<Vec<PickerOption<T>>>,
    /// The current option, checked.
    #[prop(into, optional)]
    value: MaybeProp<T>,
    /// Several at once: `chosen` are checked, and a pick toggles one and
    /// leaves the list open.
    #[prop(into, optional)]
    multi: Signal<bool>,
    #[prop(into, optional)] chosen: Signal<Vec<T>>,
    #[prop(into, optional)] on_pick: Option<Callback<T>>,
    /// Whether it is open, for a list its owner also closes (a Done
    /// button); its own state when unset.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Told whenever it would open or close.
    #[prop(into, optional)]
    on_toggle: Option<Callback<bool>>,
    #[prop(into, optional)] align: Signal<PopoverAlign>,
    /// The button's styled tip (`data-tip`).
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    /// Above the list in the popup, such as a note.
    #[prop(into, optional)]
    head: Option<ViewFn>,
    /// Below the list in the popup, such as a Done button.
    #[prop(optional)]
    children: Option<ChildrenFn>,
    /// The button's visible text: the action, such as Add a key.
    #[prop(into, optional)]
    text: Option<ViewFn>,
    /// The button's icon, which the app supplies; else it ends in a chevron.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Ends in a chevron beside an `icon` too.
    #[prop(into, optional)]
    chevron: Signal<bool>,
    /// The button's and the list's accessible name.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] always_search: Signal<bool>,
    #[prop(into, optional)] search_label: MaybeProp<String>,
    #[prop(into, optional)] empty_label: MaybeProp<String>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop(into, optional)]
    clear_label: MaybeProp<String>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    detail_below: Signal<bool>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    on_search: Option<Callback<String>>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    page_size: MaybeProp<usize>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    tab_cycles: Signal<bool>,
    /// As [`ChoiceList`]'s.
    #[prop(into, optional)]
    rows: MaybeProp<usize>,
    /// As [`ChoicePopup`]'s.
    #[prop(into, optional)]
    width: MaybeProp<String>,
    /// As [`ChoicePopup`]'s.
    #[prop(into, optional)]
    fit: Signal<bool>,
    /// As [`Button`]'s.
    #[prop(into, optional)]
    fold: Signal<bool>,
    /// The opener is a [`Picker`]'s field (its icon, its text cut short and
    /// a chevron in the input box), not a button: a field of several
    /// choices, such as a filter. ArrowDown and ArrowUp open it.
    #[prop(optional)]
    field: bool,
    /// With `field`, as wide as its container (`.sockel-fill`).
    #[prop(into, optional)]
    fill: Signal<bool>,
    /// The button's classes, beside the button's own.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The button's test id; the popup's is it suffixed `-popup`, the
    /// list's `-list` unless `list_testid` names it.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
    #[prop(into, optional)]
    #[prop(name = "list_testid")]
    list_id: MaybeProp<String>,
) -> impl IntoView
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    let opener = ElementRef::new();
    let kept = RwSignal::new(false);
    let is_open = Memo::new(move |_| own(open).unwrap_or_else(|| kept.get()));
    let opened = move || is_open.try_get_untracked().unwrap_or_default();
    let set = move |to: bool| {
        kept.try_set(to);
        if let Some(on_toggle) = on_toggle {
            on_toggle.try_run(to);
        }
    };
    let picked = Callback::new(move |value: T| {
        if !untrack(|| get(multi)) {
            set(false);
        }
        if let Some(on_pick) = on_pick {
            on_pick.try_run(value);
        }
    });
    let button = if field {
        let classes = move || {
            let field = PickerField::default()
                .fill(get(fill))
                .disabled(get(disabled));
            classes!(field.classes(), own(class))
        };
        view! {
            <button node_ref=opener type="button" class={classes} aria-haspopup="listbox"
                aria-expanded=move || is_open.get().to_string() aria-label=move || get(label)
                data-tip=optional(tip) disabled=is(disabled) on:click=move |_| set(!opened())
                on:keydown=move |e: KeyboardEvent| {
                    if !opened() && matches!(e.key().as_str(), "ArrowDown" | "ArrowUp") {
                        e.prevent_default();
                        set(true);
                    }
                }
                {..custom_attribute(ATTR, optional(testid))}>
                {icon.map(|icon| view! {
                    <span class=class::PICKER_ICON aria-hidden="true">{live(icon)}</span>
                })}
                <span class=class::PICKER_TEXT>{text.map(live)}</span>
                <span class=class::PICKER_CHEVRON aria-hidden="true">
                    <Icon glyph=Glyph::ChevronDown />
                </span>
            </button>
        }
        .into_any()
    } else {
        let trailing = icon.is_none();
        let icon = icon.unwrap_or_else(|| (|| view! { <Icon glyph=Glyph::ChevronDown /> }).into());
        let mut button = ButtonProps::builder()
            .node_ref(opener)
            .variant(variant)
            .size(size)
            .class(class)
            .icon(icon)
            .trailing(trailing)
            .fold(fold)
            .chevron(Signal::derive(move || get(chevron) && !trailing))
            .label(label)
            .disabled(disabled)
            .tip(tip)
            .expanded(is_open)
            .testid(testid)
            .on_click(move |_| set(!opened()))
            .build();
        button.children = text.map(|text| -> Children { Box::new(move || live(text).into_any()) });
        Button(button)
            .add_any_attr(aria_haspopup("listbox"))
            .into_any()
    };
    let list_id = list_testid(testid, list_id);
    let list = move || {
        let mut list = ChoiceListProps::builder()
            .options(options)
            .value(value)
            .multi(multi)
            .chosen(chosen)
            .on_pick(picked)
            .label(label)
            .always_search(always_search)
            .search_label(search_label)
            .empty_label(empty_label)
            .clear_label(clear_label)
            .detail_below(detail_below)
            .autofocus(true)
            .page_size(page_size)
            .tab_cycles(tab_cycles)
            .rows(rows)
            .testid(list_id)
            .build();
        list.on_search = on_search;
        ChoiceList(list)
    };
    view! {
        {button}
        <ChoicePopup anchor=opener open=is_open on_dismiss=move |_| set(false) align width fit
            testid>
            {head.clone().map(live)}
            {list()}
            {children.clone().map(|children| children())}
        </ChoicePopup>
    }
}

/// The searchable picker shell for a large set (languages, countries): a
/// [`Dialog`] holding a [`ChoiceList`] that always searches, its field
/// focused, the dialog one height whatever matches.
#[component]
pub fn PickerDialog<T>(
    #[prop(into)] open: Signal<bool>,
    #[prop(into)] on_dismiss: Callback<Dismiss>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] options: Signal<Vec<PickerOption<T>>>,
    /// The current option, checked.
    #[prop(into, optional)]
    value: MaybeProp<T>,
    /// Several at once, as [`ChoiceList`]'s.
    #[prop(into, optional)]
    multi: Signal<bool>,
    #[prop(into, optional)] chosen: Signal<Vec<T>>,
    /// Each pick; the owner closes it after a single one.
    #[prop(into, optional)]
    on_pick: Option<Callback<T>>,
    #[prop(into, optional)] search_label: MaybeProp<String>,
    #[prop(into, optional)] empty_label: MaybeProp<String>,
    /// The search field's clear button's name (the catalog's when none).
    #[prop(into, optional)]
    clear_label: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<DialogSize>,
    /// The footer's buttons, such as Done for a multi-select.
    #[prop(into, optional)]
    actions: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The dialog's test id; the list's is it suffixed `-list`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    let list = move || {
        let mut list = ChoiceListProps::builder()
            .options(options)
            .value(value)
            .multi(multi)
            .chosen(chosen)
            .label(title)
            .always_search(true)
            .autofocus(true)
            .search_label(search_label)
            .empty_label(empty_label)
            .clear_label(clear_label)
            .testid(part_testid(testid, "list"))
            .build();
        list.on_pick = on_pick;
        ChoiceList(list).into_any()
    };
    let mut dialog = DialogProps::builder()
        .open(open)
        .on_dismiss(on_dismiss)
        .title(title)
        .size(size)
        .class(class)
        .testid(testid)
        .children(std::sync::Arc::new(list))
        .build();
    dialog.actions = actions;
    Dialog(dialog)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_fill_and_states_are_modifiers() {
        assert_eq!(
            PickerField::default().classes(),
            [class::INPUT_BOX, class::PICKER].join(" ")
        );
        let small = PickerField::default()
            .variant(PickerVariant::Small)
            .fill(true)
            .invalid(true);
        assert_eq!(
            small.classes(),
            [
                class::INPUT_BOX,
                class::SMALL,
                class::INVALID,
                class::PICKER,
                class::FILL
            ]
            .join(" ")
        );
    }

    #[test]
    fn ranks_label_starts_then_word_starts_then_the_rest() {
        let options = [
            PickerOption::new(0, "English (Sweden)").detail("en-SE"),
            PickerOption::new(1, "Dutch").keywords("swe"),
            PickerOption::new(2, "Swedish").detail("sv"),
            PickerOption::new(3, "Klingon").found(true),
        ];
        assert_eq!(picker_matches(&options, ""), [0, 1, 2, 3]);
        assert_eq!(picker_matches(&options, "swe"), [2, 0, 1, 3]);
        assert_eq!(picker_matches(&options, " SWEDISH sv "), [2, 3]);
    }
}
