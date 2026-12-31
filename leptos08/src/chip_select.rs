//! ChipSelect: removable chips of what is picked, over a [`SearchSelect`]
//! of what is not.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

use crate::props::get;
use crate::{Chip, ChipList, Gap, InputSize, SearchOption, SearchSelect, stack};

/// A chip select's classes: a tight stack of the chips and the search.
pub fn chip_select() -> String {
    stack(Gap::Tight)
}

/// The picks after `picked` joins `value`: last when `ordered`, else in the
/// options' order.
fn added<T: Clone + PartialEq>(
    options: &[SearchOption<T>],
    value: &[T],
    picked: T,
    ordered: bool,
) -> Vec<T> {
    let mut next = value.to_vec();
    next.push(picked);
    if !ordered {
        let rank = |v: &T| options.iter().position(|o| &o.value == v);
        next.sort_by_key(rank);
    }
    next
}

/// A [`ChipList`] of the picked options, each removable by its cross, and
/// a [`SearchSelect`] of the others. The chip row keeps its height and the
/// search its place as picks come and go. Backspace in the empty search
/// removes the last chip.
#[component]
pub fn ChipSelect<T>(
    /// Everything that may be picked.
    #[prop(into)]
    options: Signal<Vec<SearchOption<T>>>,
    /// The picks. A pick that is none of the options shows no chip but is
    /// kept.
    #[prop(into)]
    value: Signal<Vec<T>>,
    #[prop(into)] on_change: Callback<Vec<T>>,
    /// The chips' group name, and the search's placeholder and name.
    #[prop(into)]
    label: Signal<String>,
    /// The picks keep the order they were picked in; else they follow the
    /// options'.
    #[prop(into, optional)]
    ordered: Signal<bool>,
    /// The fewest picks: at it, no chip can be removed.
    #[prop(into, optional)]
    min: Signal<usize>,
    /// Said when no option is left to pick.
    #[prop(into, optional)]
    empty_label: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<InputSize>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let shown = move || {
        let (options, value) = (get(options), get(value));
        let picked: Vec<SearchOption<T>> = if get(ordered) {
            let option = |v| options.iter().find(|o| &o.value == v).cloned();
            value.iter().filter_map(option).collect()
        } else {
            let mut options = options;
            options.retain(|o| value.contains(&o.value));
            options
        };
        picked
    };
    let removable = move || !get(disabled) && get(value).len() > get(min);
    let remove = move |gone: &T| {
        let mut rest = untrack(|| get(value));
        rest.retain(|v| v != gone);
        on_change.try_run(rest);
    };
    let left = Signal::derive(move || {
        let (mut options, value) = (get(options), get(value));
        options.retain(|o| !value.contains(&o.value));
        options
    });
    let pick = move |picked: T| {
        let next = untrack(|| added(&get(options), &get(value), picked, get(ordered)));
        on_change.try_run(next);
    };
    let keydown = move |e: KeyboardEvent| {
        let target = e.target();
        let empty = target
            .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
            .is_some_and(|input| input.value().is_empty());
        if e.key() == "Backspace"
            && empty
            && untrack(removable)
            && let Some(last) = untrack(shown).last()
        {
            remove(&last.value);
        }
    };
    let chips = move || {
        let removable = removable();
        let chips = shown().into_iter().map(|o| {
            let value = o.value;
            let mut chip = crate::ChipProps::builder()
                .children(Box::new(move || o.label.into_any()))
                .build();
            chip.on_remove = removable.then(|| Callback::new(move |_| remove(&value)));
            Chip(chip)
        });
        chips.collect_view()
    };
    view! {
        <div class=chip_select() on:keydown={keydown}>
            <ChipList label>{chips}</ChipList>
            <SearchSelect options=left label on_change=pick empty_label id size invalid disabled
                fill=true testid />
        </div>
    }
}
