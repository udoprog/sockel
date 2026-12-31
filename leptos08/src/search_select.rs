//! SearchSelect: a text field filtering a [`Listbox`] of options under it
//! (`style/_search-select.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::attr::{
    aria_activedescendant, aria_controls, aria_describedby, aria_expanded, aria_invalid,
    aria_label, autocomplete, maxlength as maxlength_attr, placeholder as placeholder_attr,
    spellcheck,
};
use leptos::ev::{FocusEvent, KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement};

use crate::l10n::{id, use_phrases};
use crate::listbox::{
    ListKey, Listbox, group_runs, heading_id, listbox_option, listbox_sized, option_id, use_scroll,
};
use crate::local::after_render;
use crate::popover::use_popup;
use crate::popup::Stance;
use crate::props::{get, is, live, own, text as optional};
use crate::search_keys::{after_more, longest};
use crate::testid::ATTR;
use crate::{
    Dismiss, ElementRef, Glyph, Icon, InputBox, InputSize, PopoverAlign, Side, class, use_field,
    use_overlays,
};

/// One option of a [`SearchSelect`].
#[derive(Clone)]
#[non_exhaustive]
pub struct SearchOption<T> {
    pub value: T,
    pub label: String,
    /// Muted after the label, or under it with
    /// `detail_below`, and searched too.
    pub detail: Option<String>,
    pub icon: Option<ViewFn>,
    /// The heading it is listed under; options of a group are adjacent.
    pub group: Option<String>,
    pub disabled: bool,
}

impl<T> SearchOption<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            detail: None,
            icon: None,
            group: None,
            disabled: false,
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
}

/// The indices of the options whose label or detail contains `query`,
/// ignoring case and surrounding space; all of them for a blank one.
pub fn search_matches<T>(options: &[SearchOption<T>], query: &str) -> Vec<usize> {
    let needle = query.trim().to_lowercase();
    let has = |text: &str| text.to_lowercase().contains(&needle);
    options
        .iter()
        .enumerate()
        .filter(|(_, o)| needle.is_empty() || has(&o.label) || o.detail.as_deref().is_some_and(has))
        .map(|(i, _)| i)
        .collect()
}

/// What an open [`SearchSelect`] lists.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Listed {
    /// Options for an earlier query, or none yet: a loading row.
    Loading,
    /// These options, by index.
    Options(Vec<usize>),
}

/// What to list for `query`: the options answer the query `answers` (or
/// any, when `None`), so results arriving for an older query than the one
/// typed are ignored. With `filter`, they are filtered here.
pub fn listed<T>(
    options: &[SearchOption<T>],
    query: &str,
    answers: Option<&str>,
    loading: bool,
    filter: bool,
) -> Listed {
    let stale = answers.is_some_and(|a| a.trim() != query.trim());
    if stale || (loading && options.is_empty()) {
        return Listed::Loading;
    }
    Listed::Options(if filter {
        search_matches(options, query)
    } else {
        (0..options.len()).collect()
    })
}

/// Whether `query` may be offered as a new value: it is not blank and no
/// option's label is it, ignoring case and surrounding space.
pub fn offers_new<T>(options: &[SearchOption<T>], query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    !needle.is_empty()
        && !options
            .iter()
            .any(|o| o.label.trim().to_lowercase() == needle)
}

class_options! {
    /// A row after a [`SearchSelect`]'s options, for markup of one's own: the
    /// listbox option's classes and `search-select-create` (a new value), or
    /// `search-select-more` (more results) when `more`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SearchSelectRow {
        pub active: bool,
        pub more: bool,
    }
}

impl SearchSelectRow {
    pub fn classes(&self) -> String {
        classes!(
            listbox_option(self.active),
            if self.more {
                class::SEARCH_SELECT_MORE
            } else {
                class::SEARCH_SELECT_CREATE
            }
        )
    }
}

class_options! {
    /// The field of a [`SearchSelect`], for markup of one's own:
    /// `SearchSelectField::default().fill(true).classes()`. The
    /// input box's classes, `search-select` and `fill`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SearchSelectField {
        pub size: InputSize,
        pub fill: bool,
        pub invalid: bool,
        pub disabled: bool,
        pub busy: bool,
    }
}

impl SearchSelectField {
    pub fn classes(&self) -> String {
        classes!(
            InputBox::default()
                .size(self.size)
                .invalid(self.invalid)
                .disabled(self.disabled)
                .busy(self.busy)
                .classes(),
            class::SEARCH_SELECT,
            self.fill.then_some(class::FILL)
        )
    }
}

/// Whether the event's target is the field's own input.
fn on_input(e: &MouseEvent) -> bool {
    e.target()
        .is_some_and(|t| t.dyn_into::<HtmlInputElement>().is_ok())
}

/// The WAI-ARIA editable combobox with list autocomplete: typing filters
/// the options in a listbox under the field, which keeps the focus. The
/// arrows, PageUp and PageDown move, Enter picks, Escape and Tab close.
/// The list is one width whatever it lists: the field's, or its longest
/// options' if wider; without `filter`, `--menu-width-wide` or the field's if
/// wider. It is as high as what it lists, up to `--picker-rows` rows; without
/// `filter`, it keeps the height it had while options load.
#[component]
pub fn SearchSelect<T>(
    #[prop(into)] options: Signal<Vec<SearchOption<T>>>,
    /// What is chosen, shown in the field while it is not being edited.
    #[prop(into, optional)]
    value: MaybeProp<T>,
    #[prop(into, optional)] on_change: Option<Callback<T>>,
    /// Each edit of the query, for options loaded elsewhere.
    #[prop(into, optional)]
    on_search: Option<Callback<String>>,
    /// Filter `options` by the query here; off when `on_search` loads
    /// them already filtered.
    #[prop(into, default = true.into())]
    filter: Signal<bool>,
    /// The query the options answer: until it is the one typed, they are
    /// stale and a loading row stands in their place.
    #[prop(into, optional)]
    answers: MaybeProp<String>,
    /// Options are loading (`aria-busy`): a spinner in the field, and a
    /// loading row while there are none.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// The accessible name, and the placeholder without one of its own.
    #[prop(into)]
    label: Signal<String>,
    /// A placeholder other than the `label`; empty shows none.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// The loading row's words (the app's translator).
    #[prop(into, optional)]
    loading_label: MaybeProp<String>,
    /// Said when nothing matches.
    #[prop(into, optional)]
    empty_label: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] describedby: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<InputSize>,
    /// As wide as its container (`.sockel-fill`).
    #[prop(into, optional)]
    fill: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] autofocus: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The input's test id; the list's is it suffixed `-options`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
    /// There are more results than listed: a more-results row ends the
    /// list, calling `on_more`, for paged server results.
    #[prop(into, optional)]
    more: Signal<bool>,
    #[prop(into, optional)] on_more: Option<Callback<()>>,
    /// The more-results row's words (the app's translator).
    #[prop(into, optional)]
    more_label: MaybeProp<String>,
    /// Offers what is typed as a new value, in a row after the options,
    /// while no option's label is it ([`offers_new`]).
    #[prop(into, optional)]
    on_create: Option<Callback<String>>,
    /// The new-value row's words before the typed text.
    #[prop(into, optional)]
    create_label: MaybeProp<String>,
    /// Free text: no option is active until the arrows move, and Enter
    /// without one, a press outside or focus leaving the field give the
    /// typed text to `on_text`. Escape still gives the field back what is
    /// chosen.
    #[prop(into, optional)]
    free_text: Signal<bool>,
    #[prop(into, optional)] on_text: Option<Callback<String>>,
    /// Shown in the field while `value` is none of the options: free text
    /// given earlier.
    #[prop(into, optional)]
    text: MaybeProp<String>,
    /// The most characters the field takes, for `free_text`.
    #[prop(into, optional)]
    maxlength: MaybeProp<u32>,
    /// Ends in a chevron in place of the search glyph, as a drop-down does;
    /// a press on it opens and closes the list.
    #[prop(into, optional)]
    chevron: Signal<bool>,
    /// Opens the list when the field takes focus, and closes it when focus
    /// leaves.
    #[prop(into, optional)]
    open_on_focus: Signal<bool>,
    /// Each option's detail on a second line under its label, cut with an
    /// ellipsis, rather than after it. Every row is then two lines high,
    /// with a detail or without.
    #[prop(into, optional)]
    detail_below: Signal<bool>,
    /// Reads as the text around it until hovered or focused (`.sockel-quiet`),
    /// its frame outside the text: `--quiet-out`, `--quiet-pad` and
    /// `--quiet-height` set the room, and `size` does nothing. The glyph
    /// is at the end, with `chevron` or without, and a press on it opens and
    /// closes the list. An empty `placeholder` leaves a faint line when
    /// nothing is chosen.
    #[prop(into, optional)]
    quiet: Signal<bool>,
) -> impl IntoView
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    let control = use_field()
        .unwrap_or_default()
        .control(id, describedby, invalid);
    let invalid = control.invalid;
    let phrases = use_phrases();
    let loading_label = phrases.label(loading_label, id!("sockel-search-select-loading"));
    let empty_label = phrases.label(empty_label, id!("sockel-search-select-empty"));
    let create_label = phrases.label(create_label, id!("sockel-search-select-new"));
    let more_label = phrases.label(more_label, id!("sockel-search-select-more-results"));
    let overlays = use_overlays();
    let base = Signal::stored(crate::ids::next_id("search-select"));
    let (field, input, list) = (ElementRef::new(), ElementRef::new(), ElementRef::new());
    let open = RwSignal::new(false);
    // The text typed since the last pick; `None` shows what is chosen.
    let query = RwSignal::new(None::<String>);
    // Free text typed and not yet given to `on_text`: taken by the first of
    // a press outside, Tab and the blur after them, so it is given once.
    let pending = StoredValue::new(None::<String>);
    // The window lost focus, not the field: its return is no new focus.
    let away = StoredValue::new(false);
    let state = RwSignal::new(Listbox::default());
    // How many options there were when more were asked for, while the
    // more-results row is active.
    let paging = StoredValue::new(None::<usize>);
    let now = |signal: Signal<bool>| signal.try_get_untracked().unwrap_or_default();
    let opened = move || open.try_get_untracked().unwrap_or_default();

    let close = move || {
        open.try_set(false);
        query.try_set(None);
    };
    let dismiss = move |why: Dismiss| {
        let typed = pending.try_update_value(Option::take).flatten();
        if why == Dismiss::Outside
            && now(free_text)
            && let (Some(on_text), Some(typed)) = (on_text, typed)
        {
            on_text.try_run(typed);
        }
        close();
    };
    Effect::new(move |_| {
        if get(disabled) {
            open.set(false);
            query.set(None);
        }
    });
    // Opened with nothing typed while the options answer the last search:
    // those of no search are asked for.
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let answered = untrack(|| own(answers)).is_some_and(|a| !a.trim().is_empty());
        if !now(filter)
            && answered
            && query.with_untracked(Option::is_none)
            && let Some(on_search) = on_search
        {
            untrack(|| on_search.try_run(String::new()));
        }
    });
    let stance = || Stance {
        side: Side::Below,
        align: PopoverAlign::Start,
        ..Stance::default()
    };
    let placing = use_popup(open.into(), field, list, stance, Callback::new(dismiss));
    let placed = placing.placed;
    let is_placed = Memo::new(move |_| get(placed).is_some());
    use_scroll(state, base, open.into());

    let count = Memo::new(move |_| options.try_with(Vec::len).unwrap_or_default());
    // The rows after the options take the indices past them.
    let create_row = move || count.try_get().unwrap_or_default();
    let more_row = move || create_row().saturating_add(1);
    let current = Memo::new(move |_| {
        let value = own(value)?;
        options
            .try_with(|options| options.iter().position(|o| o.value == value))
            .flatten()
    });
    let typed = Memo::new(move |_| query.get().unwrap_or_default());
    let shown = Memo::new(move |_| {
        let (typed, answers) = (typed.get(), own(answers));
        options
            .try_with(|options| listed(options, &typed, answers.as_deref(), get(busy), get(filter)))
            .unwrap_or(Listed::Loading)
    });
    let loaded = Memo::new(move |_| shown.with(|shown| matches!(shown, Listed::Options(_))));
    let creating = Memo::new(move |_| {
        let offers = |options: &Vec<_>| offers_new(options, &typed.get());
        loaded.get() && on_create.is_some() && options.try_with(offers).unwrap_or_default()
    });
    let has_more = Memo::new(move |_| loaded.get() && get(more));
    let pickable = Memo::new(move |_| {
        let mut pickable = match shown.get() {
            Listed::Options(rows) => rows,
            Listed::Loading => Vec::new(),
        };
        options.try_with(|options| {
            pickable.retain(|&i| options.get(i).is_some_and(|o| !o.disabled));
        });
        pickable.extend(creating.get().then(create_row));
        pickable.extend((has_more.get() && !get(busy)).then(more_row));
        pickable
    });
    // Keeps the active option one of those listed.
    let settle = move || {
        if !open.get() {
            return;
        }
        let free_text = get(free_text);
        let (rows, more) = (create_row(), has_more.get());
        let pickable = pickable.get();
        let mut next = state.get();
        let asked = paging.try_get_value().flatten();
        let from = asked.filter(|from| next.active() == Some(from.saturating_add(1)));
        // The more-results row stays active until its page is in, and the
        // list where it is scrolled to.
        let waiting = more && from == Some(rows);
        paging.try_set_value(from.filter(|_| waiting));
        if let Some(found) = from
            .filter(|_| !waiting)
            .and_then(|from| after_more(&pickable, from))
        {
            next.hover(found);
        }
        if !waiting && !free_text {
            next.settle(&pickable);
        } else if !waiting && next.active().is_some_and(|a| !pickable.contains(&a)) {
            next.set(None);
        }
        if state.with(|state| state.active() != next.active()) {
            state.set(next);
        }
    };
    Effect::new(move |_| settle());
    let active = Memo::new(move |_| {
        let active = state.with(Listbox::active);
        active.filter(|_| open.get())
    });

    let pick = move |i: usize| {
        if i == untrack(more_row) {
            if !now(busy) {
                paging.try_set_value(Some(untrack(create_row)));
                if let Some(on_more) = on_more {
                    on_more.try_run(());
                }
            }
            return;
        }
        if i == untrack(create_row)
            && let Some(on_create) = on_create
        {
            let typed = typed.try_get_untracked().unwrap_or_default();
            pending.try_set_value(None);
            close();
            on_create.try_run(typed.trim().to_owned());
            return;
        }
        let value = options.try_with_untracked(|options| {
            let option = options.get(i).filter(|o| !o.disabled);
            option.map(|o| o.value.clone())
        });
        let Some(value) = value.flatten() else {
            return;
        };
        let chosen = current.try_get_untracked().flatten();
        pending.try_set_value(None);
        close();
        if chosen != Some(i)
            && let Some(on_change) = on_change
        {
            on_change.try_run(value);
        }
    };

    let edited = move |e| {
        let text = event_target_value(&e);
        state.try_update(|state| state.set(None));
        pending.try_set_value(Some(text.clone()));
        if let Some(on_search) = on_search {
            on_search.try_run(text.clone());
        }
        query.try_set(Some(text));
        open.try_set(true);
    };
    let keydown = move |e: &KeyboardEvent| {
        // An input method's own keys.
        if e.is_composing() {
            return;
        }
        let key = e.key();
        if !opened() {
            if matches!(key.as_str(), "ArrowDown" | "ArrowUp") {
                e.prevent_default();
                let pickable = pickable.try_get_untracked().unwrap_or_default();
                state.try_update(|state| state.go_to_end(&pickable, key == "ArrowUp"));
                open.try_set(true);
            }
            return;
        }
        untrack(settle);
        match key.as_str() {
            "Tab" => dismiss(Dismiss::Outside),
            "Enter" if now(free_text) && active.try_get_untracked().flatten().is_none() => {
                e.prevent_default();
                dismiss(Dismiss::Outside);
            }
            // Home, End and Space edit the text.
            "ArrowDown" | "ArrowUp" | "PageDown" | "PageUp" | "Enter" => {
                e.prevent_default();
                let pickable = pickable.try_get_untracked().unwrap_or_default();
                let taken = state
                    .try_update(|state| state.key(&key, e.alt_key(), &pickable, e.time_stamp()));
                if let Some(ListKey::Pick(i)) = taken {
                    pick(i);
                }
            }
            _ => {}
        }
    };
    let focused = move |_: FocusEvent| {
        let was_away = away.try_get_value().unwrap_or_default();
        away.try_set_value(false);
        if now(open_on_focus) && !was_away {
            open.try_set(true);
        }
    };
    let blurred = move |_: FocusEvent| {
        if !now(free_text) && !now(open_on_focus) {
            return;
        }
        let focused = document().active_element();
        let left = focused.is_none() || focused != untrack(|| input.cast::<Element>());
        away.try_set_value(!left);
        if left {
            dismiss(Dismiss::Outside);
        }
    };
    // The marks let presses through to the box, which stands in for the
    // chevron; the input has its own.
    let mark_at_end = Memo::new(move |_| get(chevron) || get(quiet));
    let ends = move || mark_at_end.try_get_untracked().unwrap_or_default();
    let box_pressed = move |e: MouseEvent| {
        if ends() && !on_input(&e) {
            e.prevent_default();
        }
    };
    let box_clicked = move |e: MouseEvent| {
        if !ends() || now(disabled) || on_input(&e) {
            return;
        }
        if opened() {
            dismiss(Dismiss::Outside);
            return;
        }
        if let Some(input) = untrack(|| input.cast::<HtmlInputElement>()) {
            _ = input.focus();
        }
        open.try_set(true);
    };

    // The widest the list has been while open: options replaced by shorter
    // ones do not narrow it.
    let sizer = Memo::new(move |_| {
        if !open.get() || !get(filter) {
            return Vec::new();
        }
        let below = get(detail_below);
        options
            .try_with(|options| {
                let texts = options.iter().map(|o| (&*o.label, o.detail.as_deref()));
                let longest = longest(texts, below).into_iter();
                let longest = longest.filter_map(|i| Some((i, options.get(i)?)));
                longest
                    .map(|(i, o)| (i, o.label.clone(), o.detail.clone()))
                    .collect()
            })
            .unwrap_or_default()
    });
    let held = RwSignal::new(0);
    Effect::new(move |_| {
        if !get(filter) || !is_placed.get() {
            held.set(0);
            return;
        }
        sizer.track();
        after_render(move || {
            let width = untrack(|| list.cast::<HtmlElement>()).map_or(0, |l| l.offset_width());
            if held.try_get_untracked().is_some_and(|held| width > held) {
                held.try_set(width);
            }
        });
    });
    // The height an open list keeps while its options load.
    let held_height = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        if !open.get() || get(filter) || loaded.get() {
            held_height.set(None);
        }
    });
    // Called as the loading row is rendered, with the options still in
    // place. The computed height, as its entrance scales its box.
    let hold_height = move || {
        if !untrack(|| get(filter))
            && let Some(list) = list.get_untracked()
            && let Ok(Some(style)) = window().get_computed_style(&list)
            && let Ok(height) = style.get_property_value("height")
        {
            held_height.try_set(Some(height));
        }
    };
    let field_width = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        if open.get() {
            after_render(move || {
                let field = untrack(|| field.cast::<HtmlElement>());
                field_width.try_set(field.map(|field| field.offset_width()));
            });
        }
    });

    let list_id = move || format!("{}-list", get(base));
    let row = move |i: usize, enabled: bool| {
        let is_active = Memo::new(move |_| active.get() == Some(i));
        let hover = move |_: MouseEvent| {
            if enabled && !is_active.try_get_untracked().unwrap_or(true) {
                state.try_update(|state| state.hover(i));
            }
        };
        (is_active, hover, move |_: MouseEvent| pick(i))
    };
    let option = move |i: usize, o: &SearchOption<T>| {
        let selected = Memo::new(move |_| current.get() == Some(i));
        let (is_active, hover, click) = row(i, !o.disabled);
        view! {
            <div id=option_id(&get(base), i) role="option"
                class=move || listbox_option(is_active.get())
                aria-selected=move || selected.get().to_string()
                aria-disabled=o.disabled.then_some("true") on:click={click} on:mousemove={hover}>
                {parts(o, selected.into(), get(detail_below))}
            </div>
        }
        .into_any()
    };
    let was_loaded = StoredValue::new(false);
    let body = move || {
        let options = get(options);
        let shown = shown.get();
        let held = was_loaded.try_get_value().unwrap_or_default();
        was_loaded.try_set_value(shown != Listed::Loading);
        let rows = match shown {
            Listed::Loading => {
                if held {
                    hold_height();
                }
                return view! {
                    <div class=class::SEARCH_SELECT_NOTE role="status">
                        <Icon glyph=Glyph::Spinner />
                        {move || get(loading_label)}
                    </div>
                }
                .into_any();
            }
            Listed::Options(rows) => rows,
        };
        if rows.is_empty() {
            return (move || {
                (!creating.get()).then(|| {
                    view! {
                        <div class=class::SEARCH_SELECT_NOTE role="status">
                            {move || get(empty_label)}
                        </div>
                    }
                })
            })
            .into_any();
        }
        let grouped = rows
            .iter()
            .filter_map(|&i| Some((i, options.get(i)?.group.clone())));
        let runs = group_runs(grouped).into_iter().enumerate();
        let runs = runs.map(|(n, (group, run))| {
            let members = run.into_iter();
            let members: Vec<_> = members
                .filter_map(|i| Some(option(i, options.get(i)?)))
                .collect();
            let Some(group) = group else {
                return members.into_any();
            };
            let heading = heading_id(&get(base), n);
            let labelledby = heading.clone();
            view! {
                <div role="group" class=class::SEARCH_SELECT_GROUP aria-labelledby=labelledby>
                    <div id=heading role="presentation" class=class::SEARCH_SELECT_HEADING>
                        {group}
                    </div>
                    {members}
                </div>
            }
            .into_any()
        });
        runs.collect_view().into_any()
    };
    let extra = move |i: usize, is_more: bool, glyph: Glyph, words: AnyView, enabled: bool| {
        let (is_active, hover, click) = row(i, enabled);
        view! {
            <div id=option_id(&get(base), i) role="option" aria-selected="false"
                class=move || {
                    SearchSelectRow::default().active(is_active.get()).more(is_more).classes()
                }
                aria-disabled=(!enabled).then_some("true") on:click={click} on:mousemove={hover}>
                <span class=class::LISTBOX_OPTION_MARK aria-hidden="true"><Icon glyph /></span>
                <span class=class::LISTBOX_OPTION_LABEL>{words}</span>
            </div>
        }
    };
    let create = move || {
        creating.get().then(|| {
            let words = view! {
                {move || get(create_label)}
                " "
                <q class=class::SEARCH_SELECT_TYPED>{move || typed.get().trim().to_owned()}</q>
            };
            extra(create_row(), false, Glyph::Plus, words.into_any(), true)
        })
    };
    let next = move || {
        let busy = get(busy);
        has_more.get().then(|| {
            let glyph = if busy {
                Glyph::Spinner
            } else {
                Glyph::ChevronDown
            };
            let words = (move || get(more_label)).into_any();
            extra(more_row(), true, glyph, words, !busy)
        })
    };
    let sizers = move || {
        get(filter).then(|| {
            let below = get(detail_below);
            let options = get(options);
            let sizer = sizer.get().into_iter();
            let sizer = sizer.filter_map(|(i, ..)| {
                let parts = parts(options.get(i)?, false.into(), below);
                Some(view! { <div class=listbox_option(false)>{parts}</div> })
            });
            view! {
                <div class=class::SEARCH_SELECT_SIZER aria-hidden="true">{sizer.collect_view()}</div>
            }
        })
    };
    let style = move || {
        let mut style = get(placed)?.style();
        if let Some(w) = field_width.get() {
            style.push_str(&format!(" --listbox-anchor-width: {w}px;"));
        }
        if let w @ 1.. = held.get() {
            style.push_str(&format!(" --listbox-open-width: {w}px;"));
        }
        if let Some(height) = held_height.get() {
            style.push_str(&format!(" --listbox-held-height: {height};"));
        }
        Some(style)
    };
    let list_classes = move || {
        classes!(
            listbox_sized(is_placed.get(), get(size)),
            class::SEARCH_SELECT_LIST,
            get(filter).then_some(class::FIT),
            get(detail_below).then_some(class::STACKED)
        )
    };
    let list_testid = MaybeProp::derive(move || own(testid).map(|t| format!("{t}-options")));
    let popup = move || {
        view! {
            <div node_ref=list id=list_id role="listbox" class=list_classes
                aria-label=move || get(label)
                aria-busy=move || (!loaded.get()).then_some("true") style=style
                on:mousedown=|e: MouseEvent| e.prevent_default()
                {..custom_attribute(ATTR, optional(list_testid))}>
                {body}
                {create}
                {next}
                {sizers}
            </div>
        }
    };
    let popup = move || {
        open.get().then(|| {
            // Its rows are new.
            was_loaded.try_set_value(false);
            overlays.portal(popup)
        })
    };

    let shown_text = Memo::new(move |_| {
        query
            .get()
            .or_else(|| {
                let at = current.get()?;
                let label =
                    |options: &Vec<SearchOption<T>>| options.get(at).map(|o| o.label.clone());
                options.try_with(label).flatten()
            })
            .or_else(|| own(text))
            .unwrap_or_default()
    });
    let hint = move || own(placeholder).unwrap_or_else(|| get(label));
    let classes = move || {
        let field = SearchSelectField::default()
            .size(get(size))
            .fill(get(fill))
            .invalid(get(invalid))
            .disabled(get(disabled))
            .busy(get(busy));
        let quiet = get(quiet);
        let empty = quiet && shown_text.with(String::is_empty) && hint().is_empty();
        classes!(
            field.classes(),
            quiet.then_some(class::QUIET),
            (quiet && open.get()).then_some(class::OPEN),
            empty.then_some(class::EMPTY),
            own(class)
        )
    };
    let mark = move || {
        let glyph = move || match (get(busy), get(chevron)) {
            (true, _) => Glyph::Spinner,
            (false, true) => Glyph::ChevronDown,
            (false, false) => Glyph::Search,
        };
        view! { <span class=class::INPUT_MARK>{move || view! { <Icon glyph=glyph() /> }}</span> }
    };
    let states = (
        placeholder_attr(hint),
        aria_expanded(move || open.get().to_string()),
        aria_controls(move || open.get().then(list_id)),
        aria_activedescendant(move || active.get().map(|i| option_id(&get(base), i))),
        aria_label(move || get(label)),
        aria_describedby(optional(control.describedby)),
        aria_invalid(move || get(invalid).then_some("true")),
        autocomplete("off"),
        spellcheck("false"),
        maxlength_attr(move || own(maxlength).map(|n| n.to_string())),
        custom_attribute("data-autofocus", autofocus.then_some("")),
        custom_attribute(ATTR, optional(testid)),
    );
    view! {
        <span node_ref=field class={classes} aria-busy=move || get(busy).then_some("true")
            on:mousedown={box_pressed} on:click={box_clicked}>
            {move || (!mark_at_end.get()).then(mark)}
            <input node_ref=input class=class::INPUT_CONTROL type="text" id=optional(control.id)
                value=move || shown_text.get() prop:value=move || shown_text.get()
                role="combobox" aria-autocomplete="list" disabled=is(disabled)
                on:input={edited} on:focus={focused} on:blur={blurred}
                on:click=move |_| {
                    if !now(disabled) {
                        open.try_set(true);
                    }
                }
                on:keydown=move |e| {
                    keydown(&e);
                    placing.escape(&e);
                }
                {..states} />
            {move || mark_at_end.get().then(mark)}
        </span>
        {popup}
    }
}

/// What an option's row holds.
fn parts<T>(
    o: &SearchOption<T>,
    selected: Signal<bool>,
    detail_below: bool,
) -> impl IntoView + use<T> {
    let icon = o.icon.clone().map(|icon| {
        view! { <span class=class::LISTBOX_OPTION_ICON aria-hidden="true">{live(icon)}</span> }
    });
    let label = view! { <span class=class::LISTBOX_OPTION_LABEL>{o.label.clone()}</span> };
    let text = match o.detail.clone() {
        Some(detail) if detail_below => view! {
            <span class=class::LISTBOX_OPTION_TEXT>
                {label}
                <span class=classes!(class::LISTBOX_OPTION_DESCRIPTION, class::STACKED)>
                    {detail}
                </span>
            </span>
        }
        .into_any(),
        Some(detail) => view! {
            {label}
            <span class=class::SEARCH_SELECT_DETAIL>{detail}</span>
        }
        .into_any(),
        None => label.into_any(),
    };
    view! {
        <span class=move || {
            classes!(class::LISTBOX_OPTION_MARK, (!get(selected)).then_some(class::OFF))
        } aria-hidden="true">
            <Icon glyph=Glyph::Check />
        </span>
        {icon}
        {text}
    }
}
