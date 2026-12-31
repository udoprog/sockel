use leptos::prelude::*;
use sockel_leptos08::{
    ChipSelect, Field, FilterChoice, FilterField, FilterPicker, Gap, LibraryToolbar, SearchOption,
    SearchSelect, SearchSelectProps, Stack, search_matches,
};

use super::Fields;
use super::select::control_id;
use crate::class;
use crate::controls::Text;
use crate::pages::pickers::{
    ChipShown, FRUIT, FilterAsked, FilterShown, SEARCH_PAGE, SearchShown, Source, after,
};

fn fruit(text: Text) -> Vec<SearchOption<usize>> {
    let fruit = FRUIT.iter().enumerate();
    let fruit = fruit.map(|(i, &(name, group, detail))| {
        let label = if i == 0 {
            text.of(name)
        } else {
            name.to_owned()
        };
        let option = SearchOption::new(i, label).group(group);
        match detail {
            // A detail is cut before its label is.
            Some(d) if i == 1 => option.detail(text.of(d)),
            Some(d) => option.detail(d),
            None => option,
        }
    });
    fruit.collect()
}

fn matching(all: &[SearchOption<usize>], query: &str) -> Vec<SearchOption<usize>> {
    let found = search_matches(all, query).into_iter();
    found.map(|i| all[i].clone()).collect()
}

pub fn search(state: ArcRwSignal<SearchShown>, on_pick: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let source = set.get(|s| s.settings.source);
    let text = set.get(|s| s.settings.text);
    // Values created from the field, after the fruit.
    let created = RwSignal::new(Vec::<String>::new());
    let all = Signal::derive(move || {
        let mut all = fruit(text.get());
        let created = created.get().into_iter().enumerate();
        all.extend(
            created.map(|(i, name)| SearchOption::new(FRUIT.len() + i, name).group("Added")),
        );
        all
    });
    // Free text given, standing in for a chosen fruit.
    let free = RwSignal::new(None::<String>);
    // The query and how many of its matches are listed, when paged.
    let paging = RwSignal::new((String::new(), SEARCH_PAGE));
    // The latest query asked for, and the answer last kept.
    let asked = RwSignal::new(String::new());
    let answer = RwSignal::new((String::new(), all.get_untracked()));
    let on_search = move |query: String| {
        paging.set((query.clone(), SEARCH_PAGE));
        if source.get_untracked() != Source::Remote {
            return;
        }
        asked.set(query.clone());
        let found = matching(&all.get_untracked(), &query);
        let delay = 900 - 150 * query.len().min(5) as i32;
        after(delay, move || {
            if asked.try_get_untracked().as_ref() == Some(&query) {
                answer.try_set((query, found));
            }
        });
    };
    let paged = set.get(|s| s.settings.paged && s.settings.source == Source::Local);
    let options = Signal::derive(move || match source.get() {
        Source::Local if paged.get() => {
            let (query, limit) = paging.get();
            let mut found = matching(&all.get(), &query);
            found.truncate(limit);
            found
        }
        Source::Local | Source::Stale => all.get(),
        Source::Remote => answer.get().1,
        Source::Loading | Source::Empty => Vec::new(),
    });
    let more = Signal::derive(move || {
        let (query, limit) = paging.get();
        paged.get() && matching(&all.get(), &query).len() > limit
    });
    let busy = Signal::derive(move || match source.get() {
        Source::Remote => asked.get() != answer.get().0,
        Source::Loading | Source::Stale => true,
        Source::Local | Source::Empty => false,
    });
    let answers = Signal::derive(move || match source.get() {
        Source::Remote => Some(answer.get().0),
        Source::Stale => Some("an older query".to_owned()),
        _ => None,
    });
    let filter = Signal::derive(move || {
        !paged.get() && !matches!(source.get(), Source::Remote | Source::Stale)
    });
    let pick = move |value| {
        free.set(None);
        on_pick.run(value);
    };
    let value = set.get(|s| s.value);
    let invalid = set.get(|s| s.settings.invalid);
    let disabled = set.get(|s| s.settings.disabled);
    let free_text = set.get(|s| s.settings.free_text);
    let creates = set.get(|s| s.settings.create);
    let id = control_id();
    let field_id = id.clone();
    let select = move || {
        let mut props = SearchSelectProps::builder()
            .id(id.clone())
            .options(options)
            .value(Signal::derive(move || {
                value.get().filter(|_| free.get().is_none())
            }))
            .on_change(pick)
            .on_search(on_search)
            .filter(filter)
            .answers(answers)
            .busy(busy)
            .more(more)
            .on_more(move |()| paging.update(|(_, limit)| *limit += SEARCH_PAGE))
            .free_text(free_text)
            .on_text(move |text| free.set(Some(text)))
            .text(free)
            .chevron(set.get(|s| s.settings.chevron))
            .open_on_focus(set.get(|s| s.settings.open_on_focus))
            .detail_below(set.get(|s| s.settings.detail_below))
            .maxlength(Signal::derive(move || free_text.get().then_some(40u32)))
            .label("Search fruit")
            .size(set.twin(|s| s.settings.size))
            .fill(set.get(|s| s.settings.fill))
            .invalid(invalid)
            .disabled(disabled)
            .testid("search-select")
            .build();
        props.on_create = creates.get().then(|| {
            Callback::new(move |name: String| {
                created.update(|created| created.push(name));
                pick(FRUIT.len() + created.with_untracked(Vec::len) - 1);
            })
        });
        SearchSelect(props)
    };
    let error = Signal::derive(move || {
        let error = "Pick a fruit that is in season.";
        invalid.get().then(|| error.to_owned())
    });
    view! {
        <Stack>
            <Field id=field_id label=|| "Fruit" error reserve_error=true disabled busy>
                {select}
            </Field>
            <p class=class::SAMPLE>"Type to filter options: the dropdown keeps its width and is only as tall as its matches. With remote options it keeps the height it had while loading. Navigate with the arrow keys, PageUp, and PageDown, press Enter to choose, and press Escape to close. Toggle paged, new value, or free text above to try incremental loading, creating new options, or accepting typed text."</p>
        </Stack>
    }
    .into_any()
}

/// The quiet ones, under the text they read as.
pub fn quiet(state: ArcRwSignal<Option<usize>>, on_pick: Callback<usize>) -> AnyView {
    let value = Fields::new(state).get(|value| *value);
    let options = Signal::stored(fruit(Text::Short));
    let chosen = move || Some(FRUIT.get(value.get()?)?.0);
    view! {
        <Stack gap=Gap::Snug>
            <div data-testid="quiet-plain">{chosen}</div>
            <SearchSelect quiet=true chevron=true label="Fruit" options value on_change=on_pick
                testid="quiet-chevron" />
            <SearchSelect quiet=true fill=true label="Fruit" options value on_change=on_pick
                testid="quiet-search" />
            <SearchSelect quiet=true label="Fruit" placeholder="" options on_change=on_pick
                testid="quiet-none" />
        </Stack>
    }
    .into_any()
}

pub fn chips(state: ArcRwSignal<ChipShown>, on_change: Callback<Vec<usize>>) -> AnyView {
    let set = Fields::new(state);
    let fruit = ["Apple", "Pear", "Cherry", "Plum", "Fig"];
    let fruit = fruit.into_iter().enumerate();
    let options: Vec<_> = fruit.map(|(i, name)| SearchOption::new(i, name)).collect();
    view! {
        <ChipSelect options value=set.get(|s| s.value.clone()) on_change label="Fruit"
            ordered=set.get(|s| s.ordered) min=set.get(|s| s.min) empty_label="No other fruit"
            invalid=set.get(|s| s.invalid) disabled=set.get(|s| s.disabled) />
    }
    .into_any()
}

pub fn filter(state: ArcRwSignal<FilterShown>, on_ask: Callback<FilterAsked>) -> AnyView {
    let set = Fields::new(state);
    let choices = set.get(|s| {
        let choices = s.choices.iter().enumerate();
        choices
            .map(|(i, label)| FilterChoice::new(i, label.clone()))
            .collect::<Vec<_>>()
    });
    view! {
        <Stack>
            <LibraryToolbar value=set.get(|s| s.query.clone()) label="Search albums"
                testid="albums-search" on_input=move |text| on_ask.run(FilterAsked::Query(text))
                active=set.get(|s| usize::from(!s.chosen.is_empty()))>
                <FilterField label="Genre">
                    <FilterPicker choices chosen=set.get(|s| s.chosen.clone()) label="Genre"
                        on_change=move |chosen| on_ask.run(FilterAsked::Choose(chosen))
                        disabled=set.get(|s| s.disabled) testid="genre-filter" />
                </FilterField>
            </LibraryToolbar>
            <p class=class::SAMPLE>"Select any number of genres: the filter button keeps its fixed width and reserves room for the count badge. Picking leaves the popup open, and choosing 40 choices enables search automatically."</p>
        </Stack>
    }
    .into_any()
}
