//! FilterPicker: a list's filter button of one width, opening a listbox of
//! choices to check (`style/_filter-picker.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use web_sys::HtmlElement;

use crate::l10n::{id, use_phrases};
use crate::listbox::{
    ListKey, Listbox, listbox, listbox_option, option_id, use_released, use_scroll,
};
use crate::local::after_render;
use crate::picker::{ChoiceList, ChoicePopup, PickerOption, SEARCH_FROM};
use crate::popover::use_popup;
use crate::popup::Stance;
use crate::props::{get, is, own, text as optional};
use crate::roving::printable;
use crate::testid::ATTR;
use crate::{Dismiss, ElementRef, Glyph, Icon, PopoverAlign, Side, class, use_overlays};

/// One choice of a [`FilterPicker`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FilterChoice<T> {
    pub value: T,
    pub label: String,
}

impl<T> FilterChoice<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
        }
    }
}

/// What the button says for `chosen` (labels, in the order chosen): `all`
/// for none, else the first, and how many more there are.
pub fn filter_summary(all: &str, chosen: &[&str]) -> (String, usize) {
    match chosen.split_first() {
        None => (all.to_owned(), 0),
        Some((first, rest)) => ((*first).to_owned(), rest.len()),
    }
}

/// `chosen` with `value` taken out if it is there, put at the end if not.
pub fn toggled<T: PartialEq + Clone>(chosen: &[T], value: &T) -> Vec<T> {
    if chosen.contains(value) {
        chosen.iter().filter(|v| *v != value).cloned().collect()
    } else {
        chosen.iter().cloned().chain([value.clone()]).collect()
    }
}

/// The button's classes: a [`crate::Button`]'s, `filter-picker`, and `on`
/// while anything is chosen.
pub fn filter_picker(on: bool) -> String {
    classes!(class::BUTTON, class::FILTER_PICKER, on.then_some(class::ON))
}

/// A button `--filter-width` wide saying what is chosen (the first, and a
/// count of the rest in a reserved slot), so choosing never resizes it.
/// It opens a multi-select listbox: an option for all, then a checkable
/// option per choice; a pick leaves it open. Keys as a [`crate::Select`]'s.
/// Past [`SEARCH_FROM`] choices the pop-up is a searchable [`ChoiceList`]
/// instead, a fixed height whatever matches.
#[component]
pub fn FilterPicker<T>(
    #[prop(into)] choices: Signal<Vec<FilterChoice<T>>>,
    /// What is chosen, in the order it was; none is all.
    #[prop(into, optional)]
    chosen: Signal<Vec<T>>,
    /// The choices after a pick (see [`toggled`]); empty for all.
    #[prop(into, optional)]
    on_change: Option<Callback<Vec<T>>>,
    /// The button's accessible name, before what it says: "Genre".
    #[prop(into)]
    label: Signal<String>,
    /// The button's words when nothing is chosen, and the all option's
    /// (the app's translator).
    #[prop(into, optional)]
    all: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The button's test id; the list's is it suffixed `-options`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    let all = use_phrases().label(all, id!("sockel-filter-picker-all"));
    let overlays = use_overlays();
    let base = Signal::stored(crate::ids::next_id("filter-picker"));
    let (face, list) = (ElementRef::new(), ElementRef::new());
    let open = RwSignal::new(false);
    let state = RwSignal::new(Listbox::default());
    let swallow = StoredValue::new(false);
    let opened = move || open.try_get_untracked().unwrap_or_default();
    Effect::new(move |_| {
        if get(disabled) {
            open.set(false);
        }
    });

    // Row 0 is all; row `i` past it is choice `i - 1`.
    let labels = Memo::new(move |_| {
        let mut labels = vec![get(all)];
        choices.try_with(|choices| labels.extend(choices.iter().map(|c| c.label.clone())));
        labels
    });
    let searchable = Memo::new(move |_| labels.with(Vec::len) > SEARCH_FROM.saturating_add(1));
    let pickable = Memo::new(move |_| (0..labels.with(Vec::len)).collect::<Vec<_>>());
    let checked = Memo::new(move |_| {
        let chosen = get(chosen);
        if chosen.is_empty() {
            return vec![0];
        }
        choices
            .try_with(|choices| {
                let rows = (1..).zip(choices);
                let rows = rows.filter(|(_, c)| chosen.contains(&c.value));
                rows.map(|(i, _)| i).collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let chosen_labels = Memo::new(move |_| {
        let chosen = get(chosen);
        choices
            .try_with(|choices| {
                let choice = |v| choices.iter().find(|c| &c.value == v);
                let chosen = chosen.iter().filter_map(choice);
                chosen.map(|c| c.label.clone()).collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });

    let on_dismiss = Callback::new(move |_: Dismiss| {
        open.try_set(false);
    });
    let lists = Memo::new(move |_| open.get() && !searchable.get());
    let stance = || Stance {
        side: Side::Below,
        align: PopoverAlign::Start,
        ..Stance::default()
    };
    let placing = use_popup(lists.into(), face, list, stance, on_dismiss);
    let placed = placing.placed;
    use_scroll(state, base, lists.into());

    let pick = move |i: usize| {
        let chosen = untrack(|| get(chosen));
        let next = match i.checked_sub(1) {
            None if chosen.is_empty() => return,
            None => Vec::new(),
            Some(i) => {
                let value = |choices: &Vec<FilterChoice<T>>| Some(choices.get(i)?.value.clone());
                let Some(value) = choices.try_with_untracked(value).flatten() else {
                    return;
                };
                toggled(&chosen, &value)
            }
        };
        if let Some(on_change) = on_change {
            on_change.try_run(next);
        }
    };
    let show = move |last: bool| {
        if !untrack(|| get(disabled)) {
            let pickable = pickable.try_get_untracked().unwrap_or_default();
            state.try_update(|state| state.go_to_end(&pickable, last));
            open.try_set(true);
        }
    };
    let find = move |c: char, now: f64| {
        let labels = labels.try_get_untracked().unwrap_or_default();
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        state.try_update(|state| state.typeahead(&pickable, &labels, c, now));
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
    let keydown = move |e: &KeyboardEvent| {
        let key = e.key();
        swallow.try_set_value(matches!(key.as_str(), "Enter" | " "));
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
                if !searchable.try_get_untracked().unwrap_or_default() {
                    find(c, e.time_stamp());
                }
            }
            return;
        }
        if key == "Tab" {
            open.try_set(false);
            return;
        }
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        let taken =
            state.try_update(|state| state.key(&key, e.alt_key(), &pickable, e.time_stamp()));
        match taken.unwrap_or(ListKey::Ignored) {
            ListKey::Moved => {}
            ListKey::Pick(i) => pick(i),
            ListKey::Ignored => match printable(e) {
                Some(c) => find(c, e.time_stamp()),
                None => return,
            },
        }
        e.prevent_default();
    };

    let list_id = move || format!("{}-list", get(base));
    let active = Memo::new(move |_| {
        let active = state.with(Listbox::active);
        active.filter(|_| lists.get())
    });
    let row = move |(i, label): (usize, String)| {
        let selected = Memo::new(move |_| checked.with(|checked| checked.contains(&i)));
        let is_active = Memo::new(move |_| active.get() == Some(i));
        let hover = move |_: MouseEvent| {
            if !is_active.try_get_untracked().unwrap_or(true) {
                state.try_update(|state| state.hover(i));
            }
        };
        view! {
            <div id=option_id(&get(base), i) role="option"
                class=move || listbox_option(is_active.get())
                aria-selected=move || selected.get().to_string()
                on:click=move |_| pick(i) on:mousemove={hover}>
                <span class=move || {
                    classes!(class::LISTBOX_OPTION_MARK, (!selected.get()).then_some(class::OFF))
                } aria-hidden="true">
                    <Icon glyph=Glyph::Check />
                </span>
                <span class=class::LISTBOX_OPTION_LABEL>{label}</span>
            </div>
        }
    };
    let rows = move || labels.get().into_iter().enumerate().map(row).collect_view();
    let face_width = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        if lists.get() {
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
        Some(style)
    };
    let list_testid = MaybeProp::derive(move || own(testid).map(|t| format!("{t}-options")));
    let popup = move || {
        let classes = move || classes!(listbox(get(placed).is_some()), class::FILTER_PICKER_LIST);
        view! {
            <div node_ref=list id=list_id role="listbox" aria-multiselectable="true"
                class={classes} aria-label=move || get(label) style={style}
                on:mousedown=|e: MouseEvent| e.prevent_default()
                {..custom_attribute(ATTR, optional(list_testid))}>
                {rows}
            </div>
        }
    };
    let popup = move || lists.get().then(|| overlays.portal(popup));
    let options = Signal::derive(move || {
        let labels = labels.get().into_iter().enumerate();
        labels
            .map(|(i, label)| PickerOption::new(i, label))
            .collect::<Vec<_>>()
    });
    let search = move || {
        searchable.get().then(|| {
            view! {
                <ChoicePopup anchor=face open on_dismiss testid>
                    <ChoiceList options multi=true chosen=checked on_pick=pick label
                        autofocus=true testid=list_testid />
                </ChoicePopup>
            }
        })
    };

    let said = Memo::new(move |_| {
        let chosen = chosen_labels.get();
        let chosen: Vec<&str> = chosen.iter().map(String::as_str).collect();
        filter_summary(&get(all), &chosen)
    });
    let more = move || said.with(|(_, more)| *more);
    let name = move || {
        let (label, all) = (get(label), get(all));
        let chosen = chosen_labels.get();
        let words = if chosen.is_empty() {
            all
        } else {
            chosen.join(", ")
        };
        format!("{label}: {words}")
    };
    let count = move || {
        classes!(
            class::FILTER_PICKER_COUNT,
            (more() == 0).then_some(class::OFF)
        )
    };
    let released = use_released(swallow);
    view! {
        <button node_ref=face type="button" role="combobox" aria-haspopup="listbox"
            class=move || classes!(filter_picker(!get(chosen).is_empty()), own(class))
            aria-expanded=move || open.get().to_string()
            aria-controls=move || lists.get().then(list_id)
            aria-activedescendant=move || active.get().map(|i| option_id(&get(base), i))
            aria-label={name} title={name} disabled=is(disabled) on:click={click}
            on:mousedown=move |_| { swallow.try_set_value(false); } on:keyup={released}
            on:keydown=move |e| {
                keydown(&e);
                placing.escape(&e);
            }
            {..custom_attribute(ATTR, optional(testid))}>
            <span class=class::FILTER_PICKER_TEXT>{move || said.get().0}</span>
            <span class={count} aria-hidden="true">{move || format!("+{}", more())}</span>
            <span class=class::FILTER_PICKER_CHEVRON aria-hidden="true">
                <Icon glyph=Glyph::ChevronDown />
            </span>
        </button>
        {popup}
        {search}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_choices_after_the_first() {
        assert_eq!(filter_summary("All", &[]), ("All".to_owned(), 0));
        assert_eq!(
            filter_summary("All", &["Rock", "Jazz"]),
            ("Rock".to_owned(), 1)
        );
        assert_eq!(
            filter_picker(true),
            [class::BUTTON, class::FILTER_PICKER, class::ON].join(" ")
        );
    }

    #[test]
    fn a_pick_toggles_a_choice_keeping_the_order_chosen() {
        let chosen = toggled(&[3, 1], &2);
        assert_eq!(chosen, [3, 1, 2]);
        assert_eq!(toggled(&chosen, &1), [3, 2]);
    }
}
