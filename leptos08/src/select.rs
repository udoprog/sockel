//! Select: a field's box showing what is chosen, opening a [`Listbox`] of
//! its options (`style/_select.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::attr::{
    aria_activedescendant, aria_busy, aria_controls, aria_describedby, aria_expanded,
    aria_haspopup, aria_invalid, aria_label,
};
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlInputElement};

use crate::l10n::{id, use_phrases};
use crate::listbox::{
    ListKey, Listbox, face_label, listbox_group, listbox_option, listbox_sized, option_id,
    summarize, use_released, use_scroll,
};
use crate::local::after_render;
use crate::menu::use_held_width;
use crate::popover::use_popup;
use crate::popup::Stance;
use crate::props::{get, is, live, own, text};
use crate::roving::printable;
use crate::testid::ATTR;
use crate::{
    Button, ButtonSize, ButtonVariant, Dismiss, ElementRef, Glyph, Icon, InputBox, InputSize,
    PopoverAlign, Side, class, use_field, use_overlays,
};

/// One option of a [`Select`].
#[derive(Clone)]
#[non_exhaustive]
pub struct SelectOption<T> {
    pub value: T,
    pub label: String,
    /// Before its label in the list (not on the face, which keeps one
    /// width).
    pub icon: Option<ViewFn>,
    /// Shown, but cannot be picked.
    pub disabled: bool,
    /// A line under its label in the list, such as why it cannot be picked
    /// (the app's, so it may carry its own class or test id).
    pub description: Option<ViewFn>,
    /// The heading it is listed under. A group's options are given
    /// together; options of no group are listed by themselves.
    pub group: Option<String>,
    /// Its row's test id.
    pub testid: Option<String>,
}

impl<T> SelectOption<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            icon: None,
            disabled: false,
            description: None,
            group: None,
            testid: None,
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
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }

    #[must_use]
    pub fn description(self, description: impl Into<ViewFn>) -> Self {
        Self {
            description: Some(description.into()),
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
    pub fn testid(self, testid: impl Into<String>) -> Self {
        Self {
            testid: Some(testid.into()),
            ..self
        }
    }
}

/// How wide a [`Select`]'s face is, whatever is chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SelectWidth {
    /// Its widest option or placeholder, cut past its container.
    #[default]
    Widest,
    /// Its container's (`.sockel-fill`).
    Fill,
}

class_options! {
    /// The face of a [`Select`], for markup of one's own:
    /// `SelectFace::default().width(SelectWidth::Fill).classes()`.
    /// The input box's classes (`input-box`, size, `invalid`, `disabled`,
    /// `busy`), `select`, and `fill` for [`SelectWidth::Fill`].
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SelectFace {
        pub size: InputSize,
        pub width: SelectWidth,
        pub invalid: bool,
        pub disabled: bool,
        pub busy: bool,
    }
}

impl SelectFace {
    pub fn classes(&self) -> String {
        classes!(
            InputBox::default()
                .size(self.size)
                .invalid(self.invalid)
                .disabled(self.disabled)
                .busy(self.busy)
                .classes(),
            class::SELECT,
            (self.width == SelectWidth::Fill).then_some(class::FILL)
        )
    }
}

/// Whether `option` is listed with `filter` typed: its label or its
/// group's holds it, ignoring case.
pub fn filter_matches<T>(option: &SelectOption<T>, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    let filter = filter.to_lowercase();
    option.label.to_lowercase().contains(&filter)
        || option
            .group
            .as_ref()
            .is_some_and(|g| g.to_lowercase().contains(&filter))
}

/// The index of the option holding `value`.
pub fn chosen<T: PartialEq>(options: &[SelectOption<T>], value: Option<&T>) -> Option<usize> {
    let value = value?;
    options.iter().position(|o| &o.value == value)
}

/// The indexes of the options picked: `values` with `multiple`, else the
/// one holding `value`.
pub fn picked<T: PartialEq>(
    options: &[SelectOption<T>],
    multiple: bool,
    value: Option<&T>,
    values: &[T],
) -> Vec<usize> {
    if !multiple {
        return chosen(options, value).into_iter().collect();
    }
    options
        .iter()
        .enumerate()
        .filter(|(_, o)| values.contains(&o.value))
        .map(|(i, _)| i)
        .collect()
}

/// `testid` with `part` after it.
fn part_testid(testid: MaybeProp<String>, part: &'static str) -> MaybeProp<String> {
    MaybeProp::derive(move || own(testid).map(|testid| format!("{testid}-{part}")))
}

/// Keeps focus on the face, or in the filter field.
fn keep_focus(e: MouseEvent) {
    let in_field = e
        .target()
        .is_some_and(|t| t.dyn_into::<HtmlInputElement>().is_ok());
    if !in_field {
        e.prevent_default();
    }
}

/// Focuses `node`, when it is there.
fn focus(node: ElementRef) {
    if let Some(node) = untrack(|| node.cast::<HtmlElement>()) {
        _ = node.focus();
    }
}

/// The WAI-ARIA select-only combobox: a face in the tab order (a button,
/// `role="combobox"`) showing what is chosen, opening a listbox in the
/// overlay layer while focus stays on it. The arrows, Enter, Space, Home,
/// End and typing open it; open, the arrows, PageUp, PageDown, Home, End
/// and type-ahead move, Enter, Space and Alt+ArrowUp pick, Escape and Tab
/// close. Its face is one width whatever is chosen ([`SelectWidth`]).
#[component]
pub fn Select<T>(
    #[prop(into)] options: Signal<Vec<SelectOption<T>>>,
    /// What is chosen; the placeholder while `None` or not an option.
    #[prop(into, optional)]
    value: MaybeProp<T>,
    /// Told an option picked that is not the one chosen.
    #[prop(into, optional)]
    on_change: Option<Callback<T>>,
    /// Shown, muted, while nothing is chosen.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// The accessible name without a `Field` (`aria-label`).
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// The face's id, a `Field`'s `id`, so its label names and opens it.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] describedby: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<InputSize>,
    #[prop(into, optional)] width: Signal<SelectWidth>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Its options are loading: it opens on what it has (`aria-busy`).
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// The face's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The face's test id; the list's is it suffixed `-options`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
    /// From how many options the list has a filter field above it, which
    /// takes focus on opening; `None` (the default), never.
    #[prop(into, optional)]
    filter_from: MaybeProp<usize>,
    /// The filter field's placeholder and accessible name.
    #[prop(into, optional)]
    filter_label: MaybeProp<String>,
    /// Shown when the filter matches no option.
    #[prop(into, optional)]
    no_match: MaybeProp<String>,
    /// Picks several values (`values`) in place of one: a pick checks or
    /// unchecks its option and the list stays open.
    #[prop(into, optional)]
    multiple: Signal<bool>,
    /// What is picked, with `multiple`.
    #[prop(into, optional)]
    values: Signal<Vec<T>>,
    /// Told the values picked after one was checked or unchecked, in the
    /// options' order, with `multiple`.
    #[prop(into, optional)]
    on_change_values: Option<Callback<Vec<T>>>,
    /// The face's text while several are picked, such as how many rows
    /// they match together; by default the first picked and how many more
    /// (`Small +2`).
    #[prop(into, optional)]
    summary: MaybeProp<String>,
    /// Below the phone breakpoint, the list is a sheet from the bottom over
    /// a scrim, headed by `label` and a close button, its filter field (if
    /// any) not focused on opening so the keyboard does not cover it. Off
    /// by default.
    #[prop(into, optional)]
    sheet: Signal<bool>,
    /// The sheet's close button's accessible name.
    #[prop(into, optional)]
    close_label: MaybeProp<String>,
) -> impl IntoView
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    let field = use_field()
        .unwrap_or_default()
        .control(id, describedby, invalid);
    let invalid = field.invalid;
    let phrases = use_phrases();
    let filter_label = phrases.label(filter_label, id!("sockel-select-filter-label"));
    let no_match = phrases.label(no_match, id!("sockel-select-no-match"));
    let close_label = phrases.label(close_label, id!("sockel-select-close"));
    let overlays = use_overlays();
    let base = Signal::stored(crate::ids::next_id("select"));
    let (face, list) = (ElementRef::new(), ElementRef::new());
    // The filter field, and the sheet's head, shown only while it is one.
    let (input, head) = (ElementRef::new(), ElementRef::new());
    let open = RwSignal::new(false);
    let state = RwSignal::new(Listbox::default());
    let filter = RwSignal::new(String::new());
    // Enter or Space opened or picked: the browser's click that follows
    // would toggle it again.
    let swallow = StoredValue::new(false);

    let opened = move || open.try_get_untracked().unwrap_or_default();
    let filtering = Memo::new(move |_| {
        let count = options.try_with(Vec::len).unwrap_or_default();
        own(filter_from).is_some_and(|from| count >= from)
    });
    let checked = Memo::new(move |_| {
        let (value, values) = (own(value), get(values));
        options
            .try_with(|options| picked(options, get(multiple), value.as_ref(), &values))
            .unwrap_or_default()
    });
    // The one on the face, and where the list opens.
    let current = Memo::new(move |_| checked.with(|checked| checked.first().copied()));
    let current_label = Memo::new(move |_| {
        let at = current.get()?;
        options
            .try_with(|options| options.get(at).map(|o| o.label.clone()))
            .flatten()
    });
    let many = Memo::new(move |_| {
        let count = checked.with(Vec::len);
        let first = current_label.get().unwrap_or_default();
        summarize(&first, count, own(summary).as_deref())
    });
    let shown = Memo::new(move |_| {
        let filter = if filtering.get() {
            filter.get()
        } else {
            String::new()
        };
        options
            .try_with(|options| {
                let options = options.iter().enumerate();
                let shown = options.filter(|(_, o)| filter_matches(o, &filter));
                shown.map(|(i, o)| (i, !o.disabled)).collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let pickable = Memo::new(move |_| {
        shown.with(|shown| {
            let enabled = shown.iter().filter(|(_, enabled)| *enabled);
            enabled.map(|(i, _)| *i).collect::<Vec<_>>()
        })
    });
    let settle = move || {
        let filtering = filtering.get();
        let pickable = pickable.get();
        let settled = state.with(|state| match state.active() {
            Some(active) => pickable.contains(&active),
            None => pickable.is_empty(),
        });
        if open.get() && filtering && !settled {
            state.update(|state| state.settle(&pickable));
        }
    };
    // What the filter leaves: the active option one of them.
    Effect::new(move |_| settle());
    use_scroll(state, base, open.into());
    Effect::new(move |_| {
        if get(disabled) {
            open.set(false);
        }
    });

    let stance = || Stance {
        side: Side::Below,
        align: PopoverAlign::Start,
        ..Stance::default()
    };
    let on_dismiss = Callback::new(move |_: Dismiss| {
        open.try_set(false);
    });
    let placing = use_popup(open.into(), face, list, stance, on_dismiss);
    let placed = placing.placed;
    let is_placed = Memo::new(move |_| get(placed).is_some());
    let held = use_held_width(list, is_placed);
    Effect::new(move |_| {
        if is_placed.get() && filtering.get() {
            after_render(move || {
                // Not on a sheet: the keyboard would cover it.
                let sheet = untrack(|| head.cast::<HtmlElement>());
                if sheet.is_none_or(|head| head.offset_height() == 0)
                    && let Some(input) = untrack(|| input.cast::<HtmlInputElement>())
                {
                    let options = web_sys::FocusOptions::new();
                    options.set_prevent_scroll(true);
                    _ = input.focus_with_options(&options);
                    let end = input.value().encode_utf16().count() as u32;
                    _ = input.set_selection_range(end, end);
                }
            });
        }
    });

    let show = move |last: bool| {
        if disabled.try_get_untracked().unwrap_or_default() {
            return;
        }
        // Every enabled option, now that nothing filters them.
        filter.try_set(String::new());
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        let current = current.try_get_untracked().flatten();
        state.try_update(|state| match current.filter(|i| pickable.contains(i)) {
            Some(i) => state.set(Some(i)),
            None => state.go_to_end(&pickable, last),
        });
        open.try_set(true);
    };
    let pick = move |i: usize| {
        let checked = checked.try_get_untracked().unwrap_or_default();
        let options = options.try_get_untracked().unwrap_or_default();
        let Some(option) = options.get(i).filter(|o| !o.disabled) else {
            return;
        };
        if multiple.try_get_untracked().unwrap_or_default() {
            // Checked or unchecked, the list kept open.
            let on = !checked.contains(&i);
            let picked = |j| if j == i { on } else { checked.contains(&j) };
            let next = options.iter().enumerate().filter(|(j, _)| picked(*j));
            if let Some(on_change_values) = on_change_values {
                on_change_values.try_run(next.map(|(_, o)| o.value.clone()).collect());
            }
            return;
        }
        open.try_set(false);
        if checked.first() != Some(&i)
            && let Some(on_change) = on_change
        {
            on_change.try_run(option.value.clone());
        }
    };
    let find = move |c: char, now: f64| {
        let labels = options.try_get_untracked().unwrap_or_default();
        let labels: Vec<&str> = labels.iter().map(|o| o.label.as_str()).collect();
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        state.try_update(|state| state.typeahead(&pickable, &labels, c, now));
    };
    // What the list makes of a key.
    let list_key = move |e: &KeyboardEvent| {
        untrack(settle);
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        let key =
            state.try_update(|state| state.key(&e.key(), e.alt_key(), &pickable, e.time_stamp()));
        key.unwrap_or(ListKey::Ignored)
    };

    let click = move |_: MouseEvent| {
        if swallow.try_get_value().unwrap_or_default() {
            swallow.try_set_value(false);
        } else if opened() {
            open.try_set(false);
        } else {
            show(false);
        }
    };
    let face_key = move |e: &KeyboardEvent| {
        let key = e.key();
        swallow.try_set_value(matches!(key.as_str(), "Enter" | " "));
        let filters = filtering.try_get_untracked().unwrap_or_default();
        if !opened() {
            if matches!(
                key.as_str(),
                "ArrowDown" | "ArrowUp" | "Enter" | " " | "Home" | "End"
            ) {
                e.prevent_default();
                show(matches!(key.as_str(), "ArrowUp" | "End"));
            } else if let Some(c) = printable(e) {
                e.prevent_default();
                show(false);
                if filters {
                    // Into the filter, which takes focus once placed.
                    filter.try_update(|filter| filter.push(c));
                } else {
                    find(c, e.time_stamp());
                }
            }
            return;
        }
        if key == "Tab" {
            open.try_set(false);
            return;
        }
        match list_key(e) {
            ListKey::Moved => {}
            ListKey::Pick(i) => pick(i),
            ListKey::Ignored => match printable(e) {
                // Open with the filter, focus back on the face (a press on
                // it, a sheet's): into the filter, focused.
                Some(c) if filters => {
                    filter.try_update(|filter| filter.push(c));
                    focus(input);
                }
                Some(c) => find(c, e.time_stamp()),
                None => return,
            },
        }
        e.prevent_default();
    };
    let filter_key = move |e: &KeyboardEvent| {
        // An input method's own keys.
        if e.is_composing() {
            return;
        }
        let key = e.key();
        if key == "Tab" {
            // From the face, so Tab goes on as from a closed field.
            focus(face);
            open.try_set(false);
            return;
        }
        // Home, End and Space are the text's.
        if matches!(key.as_str(), "Home" | "End" | " ") {
            return;
        }
        match list_key(e) {
            ListKey::Ignored => return,
            ListKey::Moved => {}
            ListKey::Pick(i) => pick(i),
        }
        e.prevent_default();
    };

    let list_id = move || format!("{}-list", get(base));
    let active = Memo::new(move |_| state.with(Listbox::active));
    let active_id = move || active.get().map(|i| option_id(&get(base), i));

    let row = move |i: usize, o: SelectOption<T>| {
        let selected = Memo::new(move |_| checked.with(|checked| checked.contains(&i)));
        let is_active = Memo::new(move |_| active.get() == Some(i));
        let enabled = !o.disabled;
        let hover = move |_| {
            if enabled && !is_active.try_get_untracked().unwrap_or(true) {
                state.try_update(|state| state.hover(i));
            }
        };
        let label = view! { <span class=class::LISTBOX_OPTION_LABEL>{o.label}</span> };
        let label = match o.description {
            Some(description) => view! {
                <span class=class::LISTBOX_OPTION_TEXT>
                    {label}
                    <span class=class::LISTBOX_OPTION_DESCRIPTION>{live(description)}</span>
                </span>
            }
            .into_any(),
            None => label.into_any(),
        };
        view! {
            <div id=option_id(&get(base), i) role="option"
                class=move || listbox_option(is_active.get())
                aria-selected=move || selected.get().to_string()
                aria-disabled=o.disabled.then_some("true")
                on:click=move |_| pick(i) on:mousemove={hover}
                {..custom_attribute(ATTR, o.testid)}>
                <span class=move || {
                    classes!(class::LISTBOX_OPTION_MARK, (!selected.get()).then_some(class::OFF))
                } aria-hidden="true">
                    <Icon glyph=Glyph::Check />
                </span>
                {o.icon.map(|icon| view! {
                    <span class=class::LISTBOX_OPTION_ICON aria-hidden="true">{live(icon)}</span>
                })}
                {label}
            </div>
        }
        .into_any()
    };
    let rows = move || {
        let (options, base) = (get(options), untrack(|| get(base)));
        let shown = shown.get();
        let runs = crate::listbox::group_runs(options.iter().map(|o| o.group.clone()).enumerate());
        let runs = runs
            .into_iter()
            .enumerate()
            .filter_map(|(n, (group, run))| {
                let run = run.into_iter();
                let run = run.filter(|i| shown.iter().any(|(shown, _)| shown == i));
                let run: Vec<_> = run
                    .filter_map(|i| Some(row(i, options.get(i)?.clone())))
                    .collect();
                (!run.is_empty()).then(|| listbox_group(&base, n, group, run))
            });
        runs.collect_view()
    };
    // Several picked may widen the face while the list is open.
    let face_width = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        checked.track();
        if open.get() {
            after_render(move || {
                let face = untrack(|| face.cast::<HtmlElement>());
                face_width.try_set(face.map(|face| face.offset_width()));
            });
        }
    });
    let style = move || {
        let mut style = get(placed)?.style();
        if let Some(w) = face_width.get() {
            style.push_str(&format!(" --listbox-anchor-width: {w}px;"));
        }
        if let Some(w) = get(held) {
            style.push_str(&format!(" --listbox-open-width: {w}px;"));
        }
        Some(style)
    };
    let list_class = move || listbox_sized(is_placed.get(), get(size));
    let several = move || get(multiple).then_some("true");
    let list_testid = part_testid(testid, "options");

    let filter_field = move || {
        view! {
            <div class=class::SELECT_FILTER>
                <span class=InputBox::default().classes()>
                    <span class=class::INPUT_MARK><Icon glyph=Glyph::Search /></span>
                    <input node_ref=input class=class::INPUT_CONTROL type="text"
                        prop:value=move || filter.get() placeholder=move || get(filter_label)
                        aria-label=move || get(filter_label) role="combobox"
                        aria-autocomplete="list" aria-expanded="true" aria-controls=list_id
                        aria-activedescendant=active_id autocomplete="off" spellcheck="false"
                        on:input=move |e| { filter.try_set(event_target_value(&e)); }
                        on:keydown=move |e| {
                            filter_key(&e);
                            placing.escape(&e);
                        }
                        {..custom_attribute(ATTR, text(part_testid(testid, "filter")))} />
                </span>
            </div>
        }
    };
    let inner = move || {
        view! {
            {move || filtering.get().then(filter_field)}
            <div id=list_id role="listbox" class=class::SELECT_OPTIONS aria-label=text(label)
                aria-multiselectable=several>
                {rows}
            </div>
            {move || {
                (filtering.get() && shown.with(Vec::is_empty)).then(|| {
                    view! { <p class=class::SELECT_EMPTY>{move || get(no_match)}</p> }
                })
            }}
        }
    };
    let close = move |_| {
        focus(face);
        open.try_set(false);
    };
    let popup = move || {
        if get(sheet) {
            view! {
                <div class=class::SELECT_SCRIM aria-hidden="true"></div>
                <div node_ref=list style=style on:mousedown={keep_focus} class=move || {
                    let filters = filtering.get().then_some(class::SELECT_POPUP);
                    classes!(list_class(), filters, class::SELECT_SHEET)
                } {..custom_attribute(ATTR, text(list_testid))}>
                    <div node_ref=head class=class::SELECT_HEAD>
                        <span class=class::SELECT_TITLE>{text(label)}</span>
                        <Button variant=ButtonVariant::Quiet size=ButtonSize::Small
                            icon=|| view! { <Icon glyph=Glyph::Close /> } label=close_label
                            on_click=close />
                    </div>
                    <div class=class::SELECT_BODY>{inner()}</div>
                </div>
            }
            .into_any()
        } else if filtering.get() {
            view! {
                <div node_ref=list style=style on:mousedown={keep_focus}
                    class=move || classes!(list_class(), class::SELECT_POPUP)
                    {..custom_attribute(ATTR, text(list_testid))}>
                    {inner()}
                </div>
            }
            .into_any()
        } else {
            view! {
                <div node_ref=list id=list_id role="listbox" class=list_class
                    aria-label=text(label) aria-multiselectable=several style=style
                    on:mousedown={keep_focus} {..custom_attribute(ATTR, text(list_testid))}>
                    {rows}
                </div>
            }
            .into_any()
        }
    };
    let popup = move || open.get().then(|| overlays.portal(move || popup));

    let hides =
        |shown: bool, class: &'static str| classes!(class, (!shown).then_some(class::HIDDEN));
    let texts = move || {
        let labels = get(options).into_iter().enumerate();
        let labels = labels.map(|(i, option)| {
            let shown = Memo::new(move |_| current.get() == Some(i) && many.with(Option::is_none));
            view! {
                <span class=move || hides(shown.get(), class::SELECT_TEXT)
                    aria-hidden=move || (!shown.get()).then_some("true")>
                    {option.label}
                </span>
            }
        });
        labels.collect_view()
    };
    let unset = move || current.get().is_none();
    let placeholder = move || {
        own(placeholder).map(|placeholder| {
            view! {
                <span class=move || hides(unset(), class::SELECT_PLACEHOLDER)
                    aria-hidden=move || (!unset()).then_some("true")>
                    {placeholder}
                </span>
            }
        })
    };
    let summary = move || {
        let many = many.get();
        many.map(|many| view! { <span class=class::SELECT_TEXT>{many}</span> })
    };
    let classes = move || {
        let face = SelectFace::default()
            .size(get(size))
            .width(get(width))
            .invalid(get(invalid))
            .disabled(get(disabled))
            .busy(get(busy));
        classes!(face.classes(), own(class))
    };
    let named = move || {
        let label = own(label);
        let current = current_label.get();
        let value = many.get().or(current);
        face_label(label.as_deref(), value.as_deref())
    };
    let states = (
        aria_haspopup("listbox"),
        aria_expanded(move || open.get().to_string()),
        aria_controls(move || open.get().then(list_id)),
        aria_activedescendant(move || (open.get() && !filtering.get()).then(active_id).flatten()),
        aria_label(named),
        aria_describedby(text(field.describedby)),
        aria_invalid(move || get(invalid).then_some("true")),
        aria_busy(move || get(busy).then_some("true")),
        custom_attribute(ATTR, text(testid)),
    );
    let released = use_released(swallow);
    view! {
        <button node_ref=face type="button" role="combobox" id=text(field.id) class=classes
            disabled=is(disabled) on:click={click} on:keyup={released}
            on:mousedown=move |_| { swallow.try_set_value(false); }
            on:keydown=move |e| {
                face_key(&e);
                placing.escape(&e);
            }
            {..states}>
            <span class=class::SELECT_VALUE>{texts}{summary}{placeholder}</span>
            <span class=class::SELECT_CHEVRON aria-hidden="true">
                <Icon glyph=Glyph::ChevronDown />
            </span>
        </button>
        {popup}
    }
}
