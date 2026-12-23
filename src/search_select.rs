//! SearchSelect: a text field filtering a [`Listbox`] of options under it
//! (`style/_search-select.scss`).

use crate::l10n::id;
use crate::l10n::use_translator;
use crate::testid::with_testid;
use crate::use_field;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::l10n::label;
use crate::listbox::{ListKey, Listbox, listbox_option, listbox_sized, option_id};
use crate::select::scroll_to;
use crate::{Dismiss, Glyph, Icon, InputBox, InputSize, PopoverAlign, Side, class, use_overlays};

/// One option of a [`SearchSelect`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SearchOption<T> {
    pub value: T,
    pub label: AttrValue,
    /// Muted after the label, or under it with
    /// [`SearchSelectProps::detail_below`], and searched too.
    pub detail: Option<AttrValue>,
    pub icon: Option<Html>,
    /// The heading it is listed under; options of a group are adjacent.
    pub group: Option<AttrValue>,
    pub disabled: bool,
}

impl<T> SearchOption<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<AttrValue>) -> Self {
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

/// How many options a fitting list is sized by.
const SIZED_BY: usize = 8;

/// The options whose label and detail are longest, in order: what a fitting
/// list is sized by. East Asian characters count as two. With `detail_below`
/// the longer of the two counts, the detail's smaller text as 3/4.
fn longest<T>(options: &[SearchOption<T>], detail_below: bool) -> Vec<usize> {
    let length = |text: &str| -> usize {
        text.chars()
            .map(|c| if c >= '\u{1100}' { 2 } else { 1 })
            .sum()
    };
    let mut sized: Vec<(usize, usize)> = options
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let detail = o.detail.as_deref().map_or(0, length);
            let label = length(&o.label);
            let length = if detail_below {
                label.saturating_mul(4).max(detail.saturating_mul(3))
            } else {
                label.saturating_add(detail)
            };
            (length, i)
        })
        .collect();
    sized.sort_by_key(|&(length, _)| std::cmp::Reverse(length));
    sized.truncate(SIZED_BY);
    let mut longest: Vec<usize> = sized.into_iter().map(|(_, i)| i).collect();
    longest.sort_unstable();
    longest
}

/// The option to make active once the page asked for when there were `from`
/// options is in: the first new one, else the last of `pickable`.
fn after_more(pickable: &[usize], from: usize) -> Option<usize> {
    pickable
        .iter()
        .find(|&&i| i >= from)
        .or(pickable.last())
        .copied()
}

/// The height an open list keeps while its options load.
#[derive(Default)]
struct HeldHeight {
    loaded: bool,
    height: Option<String>,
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
    pub fn classes(&self) -> Classes {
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
    pub fn classes(&self) -> Classes {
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

#[derive(Properties, PartialEq)]
pub struct SearchSelectProps<T: PartialEq + 'static> {
    pub options: Vec<SearchOption<T>>,
    /// What is chosen, shown in the field while it is not being edited.
    #[prop_or_default]
    pub value: Option<T>,
    #[prop_or_default]
    pub on_change: Callback<T>,
    /// Each edit of the query, for options loaded elsewhere.
    #[prop_or_default]
    pub on_search: Callback<String>,
    /// Filter `options` by the query here; off when `on_search` loads
    /// them already filtered.
    #[prop_or(true)]
    pub filter: bool,
    /// The query the options answer: until it is the one typed, they are
    /// stale and a loading row stands in their place.
    #[prop_or_default]
    pub answers: Option<AttrValue>,
    /// Options are loading (`aria-busy`): a spinner in the field, and a
    /// loading row while there are none.
    #[prop_or_default]
    pub busy: bool,
    /// The accessible name, and the placeholder without one of its own.
    pub label: AttrValue,
    /// A placeholder other than the `label`; empty shows none.
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    /// The loading row's words (the app's translator).
    #[prop_or_default]
    pub loading_label: Option<AttrValue>,
    /// Said when nothing matches.
    #[prop_or_default]
    pub empty_label: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub size: InputSize,
    /// As wide as its container (`.sockel-fill`).
    #[prop_or_default]
    pub fill: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub autofocus: bool,
    #[prop_or_default]
    pub class: Classes,
    /// The input's test id; the list's is it suffixed `-options`.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// There are more results than listed: a more-results row ends the
    /// list, calling `on_more`, for paged server results.
    #[prop_or_default]
    pub more: bool,
    #[prop_or_default]
    pub on_more: Callback<()>,
    /// The more-results row's words (the app's translator).
    #[prop_or_default]
    pub more_label: Option<AttrValue>,
    /// Offers what is typed as a new value, in a row after the options,
    /// while no option's label is it ([`offers_new`]).
    #[prop_or_default]
    pub on_create: Option<Callback<String>>,
    /// The new-value row's words before the typed text.
    #[prop_or_default]
    pub create_label: Option<AttrValue>,
    /// Free text: no option is active until the arrows move, and Enter
    /// without one, a press outside or focus leaving the field give the
    /// typed text to `on_text`. Escape still gives the field back what is
    /// chosen.
    #[prop_or_default]
    pub free_text: bool,
    #[prop_or_default]
    pub on_text: Callback<String>,
    /// Shown in the field while `value` is none of the options: free text
    /// given earlier.
    #[prop_or_default]
    pub text: Option<AttrValue>,
    /// The most characters the field takes, for `free_text`.
    #[prop_or_default]
    pub maxlength: Option<u32>,
    /// Ends in a chevron in place of the search glyph, as a drop-down does;
    /// a press on it opens and closes the list.
    #[prop_or_default]
    pub chevron: bool,
    /// Opens the list when the field takes focus, and closes it when focus
    /// leaves.
    #[prop_or_default]
    pub open_on_focus: bool,
    /// Each option's detail on a second line under its label, cut with an
    /// ellipsis, rather than after it. Every row is then two lines high,
    /// with a detail or without.
    #[prop_or_default]
    pub detail_below: bool,
    /// Reads as the text around it until hovered or focused (`.sockel-quiet`),
    /// its frame outside the text: `--quiet-out`, `--quiet-pad` and
    /// `--quiet-height` set the room, and `size` does nothing. The glyph
    /// is at the end, with `chevron` or without, and a press on it opens and
    /// closes the list. An empty `placeholder` leaves a faint line when
    /// nothing is chosen.
    #[prop_or_default]
    pub quiet: bool,
}

impl<T: PartialEq + 'static> Default for SearchSelectProps<T> {
    fn default() -> Self {
        Self {
            options: Default::default(),
            value: Default::default(),
            on_change: Default::default(),
            on_search: Default::default(),
            filter: ::yew::html::IntoPropValue::into_prop_value(true),
            answers: Default::default(),
            busy: Default::default(),
            label: Default::default(),
            placeholder: Default::default(),
            loading_label: Default::default(),
            empty_label: Default::default(),
            id: Default::default(),
            describedby: Default::default(),
            size: Default::default(),
            fill: Default::default(),
            invalid: Default::default(),
            disabled: Default::default(),
            autofocus: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            more: Default::default(),
            on_more: Default::default(),
            more_label: Default::default(),
            on_create: Default::default(),
            create_label: Default::default(),
            free_text: Default::default(),
            on_text: Default::default(),
            text: Default::default(),
            maxlength: Default::default(),
            chevron: Default::default(),
            open_on_focus: Default::default(),
            detail_below: Default::default(),
            quiet: Default::default(),
        }
    }
}

/// The WAI-ARIA editable combobox with list autocomplete: typing filters
/// the options in a listbox under the field, which keeps the focus. The
/// arrows, PageUp and PageDown move, Enter picks, Escape and Tab close.
/// The list is one width whatever it lists: the field's, or its longest
/// options' if wider; without `filter`, `--menu-width-wide` or the field's if
/// wider. It is as high as what it lists, up to `--picker-rows` rows; without
/// `filter`, it keeps the height it had while options load.
#[function_component]
pub fn SearchSelect<T>(props: &SearchSelectProps<T>) -> Html
where
    T: PartialEq + Clone + 'static,
{
    let (field_id, describedby, invalid) =
        use_field()
            .unwrap_or_default()
            .control(&props.id, &props.describedby, props.invalid);
    let phrases = use_translator();
    let id = use_state(|| crate::tooltip::next_id("search-select"));
    let overlays = use_overlays();
    let field = use_node_ref();
    let input = use_node_ref();
    let list = use_node_ref();
    let open = use_state_eq(|| false);
    // The text typed since the last pick; `None` shows what is chosen.
    let query = use_state_eq(|| None::<String>);
    // Free text typed and not yet given to `on_text`: taken by the first of
    // a press outside, Tab and the blur after them, so it is given once.
    let pending = use_mut_ref(|| None::<String>);
    // The window lost focus, not the field: its return is no new focus.
    let away = use_mut_ref(|| false);
    let state = use_mut_ref(Listbox::default);
    let redraw = use_force_update();
    // How many options there were when more were asked for, while the
    // more-results row is active.
    let paging = use_mut_ref(|| None::<usize>);
    let held_height = use_mut_ref(HeldHeight::default);

    let on_dismiss = {
        let (open, query, pending) = (open.clone(), query.clone(), pending.clone());
        let on_text = props.free_text.then(|| props.on_text.clone());
        Callback::from(move |why: Dismiss| {
            let typed = pending.take();
            if why == Dismiss::Outside
                && let (Some(on_text), Some(typed)) = (&on_text, typed)
            {
                on_text.emit(typed);
            }
            open.set(false);
            query.set(None);
        })
    };
    {
        let (open, query) = (open.clone(), query.clone());
        use_effect_with(props.disabled, move |&disabled| {
            if disabled {
                open.set(false);
                query.set(None);
            }
        });
    }
    // Opened with nothing typed while the options answer the last search:
    // those of no search are asked for.
    {
        let on_search = props.on_search.clone();
        let answered = props.answers.as_ref().is_some_and(|a| !a.trim().is_empty());
        let fresh = !props.filter && query.is_none() && answered;
        use_effect_with(*open, move |&open| {
            if open && fresh {
                on_search.emit(String::new());
            }
        });
    }
    let (placed, escape) = crate::popover::use_popover_keyed(
        *open,
        field.clone(),
        list.clone(),
        Side::Below,
        PopoverAlign::Start,
        None,
        on_dismiss.clone(),
    );
    {
        let (state, base, is_open) = (state.clone(), (*id).clone(), *open);
        use_effect(move || {
            let mut state = state.borrow_mut();
            if is_open
                && state.take_scroll()
                && let Some(active) = state.active()
            {
                scroll_to(&option_id(&base, active));
            }
        });
    }

    let options = &props.options;
    let sizer: Vec<usize> = if *open && props.filter {
        longest(options, props.detail_below)
    } else {
        Vec::new()
    };
    // The widest it has been while open: options replaced by shorter ones
    // do not narrow it.
    let held = use_state_eq(|| 0);
    {
        let (held, list) = (held.clone(), list.clone());
        let sized: Vec<_> = sizer
            .iter()
            .filter_map(|&i| options.get(i))
            .map(|o| (o.label.clone(), o.detail.clone()))
            .collect();
        use_effect_with(
            (placed.is_some() && props.filter, sized),
            move |&(fits, _)| {
                let width = list
                    .cast::<web_sys::HtmlElement>()
                    .map_or(0, |l| l.offset_width());
                held.set(if fits { width.max(*held) } else { 0 });
            },
        );
    }
    let current = props
        .value
        .as_ref()
        .and_then(|v| options.iter().position(|o| &o.value == v));
    let typed = (*query).clone().unwrap_or_default();
    let shown = listed(
        options,
        &typed,
        props.answers.as_deref(),
        props.busy,
        props.filter,
    );
    let rows = match &shown {
        Listed::Options(rows) => rows.clone(),
        Listed::Loading => Vec::new(),
    };
    let loaded = matches!(shown, Listed::Options(_));
    if *open && !props.filter {
        let mut held = held_height.borrow_mut();
        if loaded {
            held.height = None;
        } else if held.loaded {
            // Still the list of the render before. The computed height, as
            // its entrance scales its box.
            held.height = list.cast::<web_sys::Element>().and_then(|l| {
                let style = web_sys::window()?.get_computed_style(&l).ok()??;
                style.get_property_value("height").ok()
            });
        }
        held.loaded = loaded;
    } else {
        held_height.take();
    }
    // The rows after the options take the indices past them.
    let (create_row, more_row) = (options.len(), options.len().saturating_add(1));
    let creating = loaded && props.on_create.is_some() && offers_new(options, &typed);
    let more = loaded && props.more;
    let mut pickable: Vec<usize> = rows
        .iter()
        .copied()
        .filter(|&i| options.get(i).is_some_and(|o| !o.disabled))
        .collect();
    pickable.extend(creating.then_some(create_row));
    pickable.extend((more && !props.busy).then_some(more_row));
    if *open {
        let mut state = state.borrow_mut();
        let mut paging = paging.borrow_mut();
        let from = paging.filter(|from| state.active() == Some(from.saturating_add(1)));
        // The more-results row stays active until its page is in, and the
        // list where it is scrolled to.
        let waiting = more && from == Some(options.len());
        *paging = from.filter(|_| waiting);
        if let Some(next) = from
            .filter(|_| !waiting)
            .and_then(|from| after_more(&pickable, from))
        {
            state.hover(next);
        }
        if !waiting && !props.free_text {
            state.settle(&pickable);
        } else if !waiting && state.active().is_some_and(|a| !pickable.contains(&a)) {
            state.set(None);
        }
    }
    let active = (*open).then(|| state.borrow().active()).flatten();

    let pick = {
        let (open, query, on_change) = (open.clone(), query.clone(), props.on_change.clone());
        let (on_create, on_more) = (props.on_create.clone(), props.on_more.clone());
        let values: Vec<(T, bool)> = options
            .iter()
            .map(|o| (o.value.clone(), o.disabled))
            .collect();
        let (typed, pending) = (typed.clone(), pending.clone());
        let (paging, busy) = (paging.clone(), props.busy);
        move |i: usize| {
            if i == more_row {
                if !busy {
                    paging.replace(Some(create_row));
                    on_more.emit(());
                }
                return;
            }
            if i == create_row
                && let Some(on_create) = &on_create
            {
                pending.take();
                open.set(false);
                query.set(None);
                on_create.emit(typed.trim().to_owned());
                return;
            }
            let Some((value, false)) = values.get(i) else {
                return;
            };
            pending.take();
            open.set(false);
            query.set(None);
            if current != Some(i) {
                on_change.emit(value.clone());
            }
        }
    };

    let oninput = {
        let (open, query, state) = (open.clone(), query.clone(), state.clone());
        let (on_search, pending) = (props.on_search.clone(), pending.clone());
        Callback::from(move |e: InputEvent| {
            let text = e.target_unchecked_into::<HtmlInputElement>().value();
            state.borrow_mut().set(None);
            pending.replace(Some(text.clone()));
            on_search.emit(text.clone());
            query.set(Some(text));
            open.set(true);
        })
    };
    let onkeydown = {
        let (is_open, state, redraw) = (*open, state.clone(), redraw.clone());
        let (open, pick, pickable) = (open.clone(), pick.clone(), pickable.clone());
        let (on_dismiss, free_text) = (on_dismiss.clone(), props.free_text);
        let (typed, pending) = (typed.clone(), pending.clone());
        Callback::from(move |e: KeyboardEvent| {
            // An input method's own keys.
            if e.is_composing() {
                return;
            }
            let key = e.key();
            // A key can come before the render its typing asked for: the
            // list is open by then, and the rows here are not its matches.
            let (typing, stale) = match &*pending.borrow() {
                Some(text) => (true, *text != typed),
                None => (false, false),
            };
            let pickable: &[usize] = if stale { &[] } else { &pickable };
            if !is_open && !typing {
                if matches!(key.as_str(), "ArrowDown" | "ArrowUp") {
                    e.prevent_default();
                    state.borrow_mut().go_to_end(pickable, key == "ArrowUp");
                    open.set(true);
                }
                return;
            }
            match key.as_str() {
                "Tab" => on_dismiss.emit(Dismiss::Outside),
                "Enter" if free_text && state.borrow().active().is_none() => {
                    e.prevent_default();
                    on_dismiss.emit(Dismiss::Outside);
                }
                // Home, End and Space edit the text.
                "ArrowDown" | "ArrowUp" | "PageDown" | "PageUp" | "Enter" => {
                    e.prevent_default();
                    if let ListKey::Pick(i) =
                        state
                            .borrow_mut()
                            .key(&key, e.alt_key(), pickable, e.time_stamp())
                    {
                        pick(i);
                    }
                    redraw.force_update();
                }
                _ => {}
            }
        })
    };
    let onclick = {
        let (open, disabled) = (open.clone(), props.disabled);
        Callback::from(move |_: MouseEvent| {
            if !disabled {
                open.set(true);
            }
        })
    };
    let onfocus = props.open_on_focus.then(|| {
        let (open, away) = (open.clone(), away.clone());
        Callback::from(move |_: FocusEvent| {
            if !away.replace(false) {
                open.set(true);
            }
        })
    });
    let onblur = (props.free_text || props.open_on_focus).then(|| {
        let (input, away, on_dismiss) = (input.clone(), away.clone(), on_dismiss.clone());
        Callback::from(move |_: FocusEvent| {
            let focused = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.active_element());
            let left = focused.is_none() || focused != input.cast::<web_sys::Element>();
            away.replace(!left);
            if left {
                on_dismiss.emit(Dismiss::Outside);
            }
        })
    });
    // The marks let presses through to the box, which stands in for the
    // chevron; the input has its own.
    let on_input = {
        let input = input.clone();
        move |e: &MouseEvent| e.target_dyn_into::<HtmlInputElement>() == input.cast()
    };
    let mark_at_end = props.chevron || props.quiet;
    let box_onmousedown = mark_at_end.then(|| {
        let on_input = on_input.clone();
        Callback::from(move |e: MouseEvent| {
            if !on_input(&e) {
                e.prevent_default();
            }
        })
    });
    let box_onclick = (mark_at_end && !props.disabled).then(|| {
        let (input, open, is_open) = (input.clone(), open.clone(), *open);
        let on_dismiss = on_dismiss.clone();
        Callback::from(move |e: MouseEvent| {
            if on_input(&e) {
                return;
            }
            if is_open {
                on_dismiss.emit(Dismiss::Outside);
                return;
            }
            if let Some(input) = input.cast::<HtmlInputElement>() {
                _ = input.focus();
            }
            open.set(true);
        })
    });

    let list_id = format!("{}-list", *id);
    let text = match (&*query, current.and_then(|i| options.get(i))) {
        (Some(typed), _) => AttrValue::from(typed.clone()),
        (None, Some(o)) => o.label.clone(),
        (None, None) => props.text.clone().unwrap_or_default(),
    };
    let placeholder = props
        .placeholder
        .clone()
        .unwrap_or_else(|| props.label.clone());
    let quiet = props.quiet.then(|| {
        classes!(
            class::QUIET,
            open.then_some(class::OPEN),
            (text.is_empty() && placeholder.is_empty()).then_some(class::EMPTY)
        )
    });
    let glyph = match (props.busy, props.chevron) {
        (true, _) => Glyph::Spinner,
        (false, true) => Glyph::ChevronDown,
        (false, false) => Glyph::Search,
    };
    let mark = html! { <span class={class::INPUT_MARK}><Icon {glyph} /></span> };
    let (before, after) = if mark_at_end {
        (None, Some(mark))
    } else {
        (Some(mark), None)
    };

    let popup = (*open).then(|| {
        let handlers = |i: usize, disabled: bool| {
            let onclick = {
                let pick = pick.clone();
                Callback::from(move |_: MouseEvent| pick(i))
            };
            let onmousemove = (active != Some(i) && !disabled).then(|| {
                let (state, redraw) = (state.clone(), redraw.clone());
                Callback::from(move |_: MouseEvent| {
                    if state.borrow_mut().hover(i) {
                        redraw.force_update();
                    }
                })
            });
            (onclick, onmousemove)
        };
        let sizer = props.filter.then(|| {
            html! {
                <div class={class::SEARCH_SELECT_SIZER} aria-hidden="true">
                    { for sizer.iter().filter_map(|&i| options.get(i)).map(|o| html! {
                        <div class={listbox_option(false)}>{ parts(o, false, props.detail_below) }</div>
                    }) }
                </div>
            }
        });
        let option = |i: usize| {
            let Some(o) = options.get(i) else {
                return Html::default();
            };
            let selected = current == Some(i);
            let (onclick, onmousemove) = handlers(i, o.disabled);
            html! {
                <div id={option_id(&id, i)} role="option" class={listbox_option(active == Some(i))}
                    aria-selected={selected.to_string()}
                    aria-disabled={o.disabled.then_some("true")} {onclick} {onmousemove}>
                    { parts(o, selected, props.detail_below) }
                </div>
            }
        };
        let body = match &shown {
            Listed::Loading => html! {
                <div class={class::SEARCH_SELECT_NOTE} role="status">
                    <Icon glyph={Glyph::Spinner} />
                    { label(&phrases, &props.loading_label, id!("sockel-search-select-loading")) }
                </div>
            },
            Listed::Options(rows) if rows.is_empty() => html! {
                <div class={class::SEARCH_SELECT_NOTE} role="status">{ label(&phrases, &props.empty_label, id!("sockel-search-select-empty")) }</div>
            },
            Listed::Options(rows) => html! {
                { for groups(options, rows).into_iter().enumerate().map(|(g, (label, members))| {
                    let members = html! { { for members.into_iter().map(option) } };
                    match label {
                        None => members,
                        Some(label) => {
                            let heading = format!("{}-group-{g}", *id);
                            html! {
                                <div role="group" class={class::SEARCH_SELECT_GROUP}
                                    aria-labelledby={heading.clone()}>
                                    <div id={heading} role="presentation"
                                        class={class::SEARCH_SELECT_HEADING}>{ label }</div>
                                    { members }
                                </div>
                            }
                        }
                    }
                }) }
            },
        };
        let extra = |i: usize, glyph: Glyph, words: Html, disabled: bool| {
            let (onclick, onmousemove) = handlers(i, disabled);
            html! {
                <div id={option_id(&id, i)} role="option"
                    class={SearchSelectRow::default().active(active == Some(i)).more(i == more_row).classes()}
                    aria-selected="false" aria-disabled={disabled.then_some("true")}
                    {onclick} {onmousemove}>
                    <span class={class::LISTBOX_OPTION_MARK} aria-hidden="true">
                        <Icon {glyph} />
                    </span>
                    <span class={class::LISTBOX_OPTION_LABEL}>{ words }</span>
                </div>
            }
        };
        let create = creating.then(|| {
            let words = html! {
                <>
                    { label(&phrases, &props.create_label, id!("sockel-search-select-new")) }
                    { " " }
                    <q class={class::SEARCH_SELECT_TYPED}>{ typed.trim().to_owned() }</q>
                </>
            };
            extra(create_row, Glyph::Plus, words, false)
        });
        let more = more.then(|| {
            let glyph = if props.busy { Glyph::Spinner } else { Glyph::ChevronDown };
            let words = html! { label(&phrases, &props.more_label, id!("sockel-search-select-more-results")) };
            extra(more_row, glyph, words, props.busy)
        });
        let body = match (&shown, &create) {
            (Listed::Options(rows), Some(_)) if rows.is_empty() => Html::default(),
            _ => body,
        };
        let onmousedown = Callback::from(|e: MouseEvent| e.prevent_default());
        let anchor_width = field
            .cast::<web_sys::HtmlElement>()
            .map(|f| f.offset_width());
        let style = placed.map(|p| {
            let mut style = p.style();
            if let Some(w) = anchor_width {
                style.push_str(&format!(" --listbox-anchor-width: {w}px;"));
            }
            if *held > 0 {
                style.push_str(&format!(" --listbox-open-width: {}px;", *held));
            }
            if let Some(height) = &held_height.borrow().height {
                style.push_str(&format!(" --listbox-held-height: {height};"));
            }
            style
        });
        overlays.portal(with_testid(html! {
            <div ref={list.clone()} id={list_id.clone()} role="listbox"
                class={classes!(listbox_sized(placed.is_some(), props.size), class::SEARCH_SELECT_LIST,
                    props.filter.then_some(class::FIT), props.detail_below.then_some(class::STACKED))}
                aria-label={props.label.clone()} aria-busy={(shown == Listed::Loading).then_some("true")}
                {style} {onmousedown}>
                { body }
                { create.unwrap_or_default() }
                { more.unwrap_or_default() }
                { for sizer }
            </div>
        }, props.testid.as_ref().map(|t| AttrValue::from(format!("{t}-options")))))
    });

    html! {
        <>
            <span ref={field} class={classes!(
                SearchSelectField::default().size(props.size).fill(props.fill).invalid(invalid).disabled(props.disabled).busy(props.busy).classes(),
                quiet,
                props.class.clone()
            )} aria-busy={props.busy.then_some("true")} onmousedown={box_onmousedown} onclick={box_onclick}>
                { for before }
                { with_testid(html! { <input ref={input} class={class::INPUT_CONTROL} type="text" id={field_id.clone()}
                    value={text} {placeholder}
                    role="combobox" aria-autocomplete="list" aria-expanded={open.to_string()}
                    aria-controls={open.then(|| list_id.clone())}
                    aria-activedescendant={active.map(|i| option_id(&id, i))}
                    aria-label={props.label.clone()} aria-describedby={describedby.clone()}
                    aria-invalid={invalid.then_some("true")}
                    autocomplete="off" spellcheck="false" disabled={props.disabled}
                    data-autofocus={props.autofocus.then_some("")}
                    maxlength={props.maxlength.map(|n| n.to_string())}
                    {oninput} onkeydown={escape.after(onkeydown)} {onclick} {onfocus} {onblur} /> }, props.testid.clone()) }
                { for after }
            </span>
            { popup.unwrap_or_default() }
        </>
    }
}

/// What an option's row holds.
fn parts<T>(o: &SearchOption<T>, selected: bool, detail_below: bool) -> Html {
    html! {
        <>
            <span class={classes!(class::LISTBOX_OPTION_MARK, (!selected).then_some(class::OFF))}
                aria-hidden="true">
                <Icon glyph={Glyph::Check} />
            </span>
            if let Some(icon) = &o.icon {
                <span class={class::LISTBOX_OPTION_ICON} aria-hidden="true">{ icon.clone() }</span>
            }
            if let (Some(detail), true) = (&o.detail, detail_below) {
                <span class={class::LISTBOX_OPTION_TEXT}>
                    <span class={class::LISTBOX_OPTION_LABEL}>{ o.label.clone() }</span>
                    <span class={classes!(class::LISTBOX_OPTION_DESCRIPTION, class::STACKED)}>
                        { detail.clone() }
                    </span>
                </span>
            } else {
                <span class={class::LISTBOX_OPTION_LABEL}>{ o.label.clone() }</span>
                if let Some(detail) = &o.detail {
                    <span class={class::SEARCH_SELECT_DETAIL}>{ detail.clone() }</span>
                }
            }
        </>
    }
}

/// `rows` split into runs of one group, in order.
fn groups<T>(options: &[SearchOption<T>], rows: &[usize]) -> Vec<(Option<AttrValue>, Vec<usize>)> {
    let mut runs: Vec<(Option<AttrValue>, Vec<usize>)> = Vec::new();
    for &i in rows {
        let Some(SearchOption { group, .. }) = options.get(i) else {
            continue;
        };
        match runs.last_mut() {
            Some((g, members)) if g == group => members.push(i),
            _ => runs.push((group.clone(), vec![i])),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn fruit() -> Vec<SearchOption<u32>> {
        vec![
            SearchOption::new(0, "Apple").group("Pome"),
            SearchOption::new(1, "Pear")
                .group("Pome")
                .detail("Conference"),
            SearchOption::new(2, "Cherry").group("Stone"),
            SearchOption::new(3, "Plum").group("Stone").disabled(true),
        ]
    }

    #[test]
    fn fill_and_the_input_box_states_are_modifiers() {
        assert_eq!(
            names(SearchSelectField::default().classes()),
            [class::INPUT_BOX, class::SEARCH_SELECT]
        );
        assert_eq!(
            names(
                SearchSelectField::default()
                    .size(InputSize::Small)
                    .fill(true)
                    .invalid(true)
                    .disabled(true)
                    .busy(true)
                    .classes()
            ),
            [
                class::INPUT_BOX,
                class::SMALL,
                class::INVALID,
                class::DISABLED,
                class::BUSY,
                class::SEARCH_SELECT,
                class::FILL
            ]
        );
    }

    #[test]
    fn filters_by_label_and_detail_ignoring_case() {
        let options = fruit();
        assert_eq!(search_matches(&options, ""), [0, 1, 2, 3]);
        assert_eq!(search_matches(&options, "  P "), [0, 1, 3]);
        assert_eq!(search_matches(&options, "CONF"), [1]);
        assert_eq!(search_matches(&options, "kiwi"), Vec::<usize>::new());
    }

    #[test]
    fn a_list_is_sized_by_its_longest_options() {
        assert_eq!(longest(&fruit(), false), [0, 1, 2, 3]);
        let mut options: Vec<_> = (0..20)
            .map(|i| SearchOption::new(i, format!("Option {i:02}")))
            .collect();
        options[4] = SearchOption::new(4, "Kiwi").detail("Actinidia deliciosa");
        options[17] = SearchOption::new(17, "富士りんご");
        assert_eq!(longest(&options, false), [0, 1, 2, 3, 4, 5, 6, 17]);
    }

    #[test]
    fn with_details_below_a_list_is_sized_by_the_longer_line() {
        // 20 characters of label are wider than 24 of detail.
        let mut options: Vec<_> = (0..20)
            .map(|i| SearchOption::new(i, "9mm").detail("d".repeat(24)))
            .collect();
        options[17] = SearchOption::new(17, "l".repeat(20));
        assert_eq!(longest(&options, false), [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(longest(&options, true), [0, 1, 2, 3, 4, 5, 6, 17]);
    }

    #[test]
    fn a_detail_below_is_the_rows_second_line() {
        #[derive(Properties, PartialEq)]
        struct RowProps {
            option: SearchOption<u32>,
            below: bool,
        }
        #[function_component]
        fn Row(props: &RowProps) -> Html {
            parts(&props.option, false, props.below)
        }
        let render = |option: SearchOption<u32>, below: bool| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<Row>::with_props(RowProps { option, below })
                    .hydratable(false)
                    .render(),
            )
        };
        let luger = || SearchOption::new(0, "9mm Luger").detail("Submachine Guns");

        let html = render(luger(), true);
        let description = format!(
            "class=\"{} {}\">Submachine Guns<",
            class::LISTBOX_OPTION_DESCRIPTION,
            class::STACKED
        );
        assert!(html.contains(class::LISTBOX_OPTION_TEXT), "{html}");
        assert!(html.contains(&description), "{html}");
        assert!(!html.contains(class::SEARCH_SELECT_DETAIL), "{html}");

        let html = render(luger(), false);
        assert!(html.contains(class::SEARCH_SELECT_DETAIL), "{html}");
        assert!(!html.contains(class::LISTBOX_OPTION_TEXT), "{html}");

        let html = render(SearchOption::new(0, "9mm Luger"), true);
        assert!(!html.contains(class::LISTBOX_OPTION_TEXT), "{html}");

        assert_eq!(search_matches(&[luger()], "submachine"), [0]);
    }

    #[test]
    fn stale_results_are_ignored_until_the_typed_query_is_answered() {
        let options = fruit();
        // Results for "ap" arrive after "che" was typed.
        assert_eq!(
            listed(&options, "che", Some("ap"), true, false),
            Listed::Loading
        );
        assert_eq!(
            listed(&options, "che", Some("che"), false, false),
            Listed::Options(vec![0, 1, 2, 3])
        );
        assert_eq!(
            listed(&options, "che", None, false, true),
            Listed::Options(vec![2])
        );
        assert_eq!(listed::<u32>(&[], "", None, true, true), Listed::Loading);
        assert_eq!(
            listed::<u32>(&[], "", None, false, true),
            Listed::Options(vec![])
        );
    }

    #[test]
    fn the_first_new_option_follows_the_more_results_row() {
        // 4 options, then 4 more, the first of them disabled.
        assert_eq!(after_more(&[0, 1, 2, 3, 5, 6, 7], 4), Some(5));
        // The page was empty.
        assert_eq!(after_more(&[0, 1, 2, 3], 4), Some(3));
        assert_eq!(after_more(&[], 4), None);
    }

    #[test]
    fn rows_after_the_options_are_listbox_options_with_a_part() {
        assert_eq!(
            names(SearchSelectRow::default().classes()),
            [class::LISTBOX_OPTION, class::SEARCH_SELECT_CREATE]
        );
        assert_eq!(
            names(SearchSelectRow::default().active(true).more(true).classes()),
            [
                class::LISTBOX_OPTION,
                class::ACTIVE,
                class::SEARCH_SELECT_MORE
            ]
        );
    }

    #[test]
    fn a_new_value_is_offered_unless_blank_or_a_label() {
        let options = fruit();
        assert!(offers_new(&options, "Kiwi"));
        assert!(offers_new(&options, "app"));
        assert!(!offers_new(&options, " apple "));
        assert!(!offers_new(&options, "  "));
    }

    #[test]
    fn groups_are_runs_of_adjacent_options() {
        let options = fruit();
        let runs = groups(&options, &[0, 1, 2]);
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].0.as_deref(), Some("Pome"));
        assert_eq!(runs[0].1, [0, 1]);
        assert_eq!(runs[1].1, [2]);
    }

    #[test]
    fn renders_a_closed_combobox_showing_the_chosen_label() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<SearchSelect<u32>>::with_props(yew::props!(
                SearchSelectProps<u32> {
                    options: fruit(),
                    value: Some(2),
                    label: AttrValue::Static("Fruit"),
                }
            ))
            .hydratable(false)
            .render(),
        );
        assert!(html.contains("role=\"combobox\""), "{html}");
        assert!(html.contains("aria-expanded=\"false\""), "{html}");
        assert!(html.contains("value=\"Cherry\""), "{html}");
        assert!(!html.contains("role=\"listbox\""), "{html}");
    }

    #[test]
    fn free_text_given_earlier_shows_with_no_option_chosen() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<SearchSelect<u32>>::with_props(yew::props!(
                SearchSelectProps<u32> {
                    options: fruit(),
                    label: AttrValue::Static("Fruit"),
                    free_text: true,
                    text: Some(AttrValue::Static("Kiwi")),
                }
            ))
            .hydratable(false)
            .render(),
        );
        assert!(html.contains("value=\"Kiwi\""), "{html}");
        assert!(!html.contains("maxlength"), "{html}");
        assert!(html.find(class::INPUT_MARK) < html.find("<input"), "{html}");
    }

    #[test]
    fn a_placeholder_stands_in_for_the_label() {
        let render = |placeholder: Option<AttrValue>| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<SearchSelect<u32>>::with_props(yew::props!(
                    SearchSelectProps<u32> {
                        options: fruit(),
                        label: AttrValue::Static("Fruit"),
                        placeholder,
                    }
                ))
                .hydratable(false)
                .render(),
            )
        };
        assert!(render(None).contains("placeholder=\"Fruit\""));
        let html = render(Some(AttrValue::Static("")));
        assert!(!html.contains("placeholder=\"Fruit\""), "{html}");
        assert!(html.contains("aria-label=\"Fruit\""), "{html}");
    }

    #[test]
    fn a_quiet_field_ends_in_its_glyph_and_marks_nothing_chosen() {
        let render = |quiet: bool, value: Option<u32>, placeholder: Option<AttrValue>| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<SearchSelect<u32>>::with_props(yew::props!(
                    SearchSelectProps<u32> {
                        options: fruit(),
                        label: AttrValue::Static("Fruit"),
                        value,
                        placeholder,
                        quiet,
                    }
                ))
                .hydratable(false)
                .render(),
            )
        };
        let blank = || Some(AttrValue::Static(""));
        let html = render(true, Some(2), blank());
        assert!(html.contains(class::QUIET), "{html}");
        assert!(!html.contains(class::EMPTY), "{html}");
        assert!(!html.contains(class::OPEN), "{html}");
        assert!(html.find("<input") < html.find(class::INPUT_MARK), "{html}");
        assert!(render(true, None, blank()).contains(class::EMPTY));
        assert!(!render(true, None, None).contains(class::EMPTY));
        let plain = render(false, None, blank());
        assert!(!plain.contains(class::QUIET), "{plain}");
        assert!(!plain.contains(class::EMPTY), "{plain}");
    }

    #[test]
    fn a_chevron_ends_the_field_in_place_of_the_search_glyph() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<SearchSelect<u32>>::with_props(yew::props!(
                SearchSelectProps<u32> {
                    options: fruit(),
                    label: AttrValue::Static("Fruit"),
                    free_text: true,
                    chevron: true,
                    maxlength: Some(40),
                }
            ))
            .hydratable(false)
            .render(),
        );
        assert_eq!(html.matches(class::INPUT_MARK).count(), 1, "{html}");
        assert!(html.find("<input") < html.find(class::INPUT_MARK), "{html}");
        assert!(html.contains("maxlength=\"40\""), "{html}");
    }
}
