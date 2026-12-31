use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use yew::prelude::*;

use sockel_yew023::{
    ChipSelect, Field, FilterChoice, FilterField, FilterPicker, Gap, InputSize, LibraryToolbar,
    SearchOption, SearchSelect, Stack, field_describedby, search_matches,
};

use super::fields::use_control_id;
use super::leptos::pickers as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select as Control, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const SIZES: &[(&str, InputSize)] = &[
    ("Regular", InputSize::Regular),
    ("Small", InputSize::Small),
    ("Touch", InputSize::Touch),
];

const TEXTS: &[(&str, Text)] = &[
    ("Short", Text::Short),
    ("Long", Text::Long),
    ("Long, unbroken", Text::Unbroken),
];

/// What the options are and where they come from.
#[derive(Clone, Copy, PartialEq)]
pub enum Source {
    Local,
    /// Loaded after a delay per query, the shorter queries slower, so
    /// answers arrive out of order.
    Remote,
    /// Loading, nothing yet.
    Loading,
    /// Results for an older query than the one typed.
    Stale,
    Empty,
}

const SOURCES: &[(&str, Source)] = &[
    ("local", Source::Local),
    ("remote (out of order)", Source::Remote),
    ("loading", Source::Loading),
    ("stale results", Source::Stale),
    ("empty", Source::Empty),
];

/// Calls `f` after `ms` milliseconds.
pub fn after(ms: i32, f: impl FnOnce() + 'static) {
    if let Some(window) = web_sys::window() {
        let f = Closure::once_into_js(f);
        _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(f.unchecked_ref(), ms);
    }
}

/// Each fruit's name, group and detail.
pub const FRUIT: [(&str, &str, Option<&str>); 10] = [
    ("Apple", "Pome", None),
    ("Pear", "Pome", Some("Conference")),
    ("Quince", "Pome", None),
    ("Cherry", "Stone", None),
    ("Plum", "Stone", Some("Victoria")),
    ("Apricot", "Stone", None),
    ("Peach", "Stone", None),
    ("Lemon", "Citrus", None),
    ("Lime", "Citrus", None),
    ("Orange", "Citrus", Some("Seville")),
];

fn fruit(text: Text) -> Vec<SearchOption<usize>> {
    FRUIT
        .iter()
        .enumerate()
        .map(|(i, &(name, group, detail))| {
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
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
pub struct SearchSettings {
    pub text: Text,
    pub source: Source,
    pub size: InputSize,
    pub fill: bool,
    pub invalid: bool,
    pub disabled: bool,
    pub paged: bool,
    pub create: bool,
    pub free_text: bool,
    pub chevron: bool,
    pub open_on_focus: bool,
    pub detail_below: bool,
}

/// How many local matches a page of the paged sample lists.
pub const SEARCH_PAGE: usize = 4;

#[derive(Clone, PartialEq)]
pub struct SearchShown {
    pub settings: SearchSettings,
    pub value: Option<usize>,
}

#[derive(Clone, PartialEq)]
pub struct FilterShown {
    pub choices: Vec<String>,
    pub chosen: Vec<usize>,
    pub query: String,
    pub disabled: bool,
}

pub enum FilterAsked {
    Query(String),
    Choose(Vec<usize>),
}

#[derive(Clone, PartialEq)]
pub struct ChipShown {
    pub value: Vec<usize>,
    pub ordered: bool,
    pub min: usize,
    pub invalid: bool,
    pub disabled: bool,
}

#[derive(Properties, PartialEq)]
struct SearchSampleProps {
    settings: SearchSettings,
    value: Option<usize>,
    on_change: Callback<usize>,
}

#[function_component]
fn SearchSample(props: &SearchSampleProps) -> Html {
    let s = props.settings;
    let id = use_control_id();
    // Values created from the field, after the fruit.
    let created = use_state(Vec::<String>::new);
    let mut all = fruit(s.text);
    let first_created = all.len();
    all.extend(
        created
            .iter()
            .enumerate()
            .map(|(i, name)| SearchOption::new(first_created + i, name.clone()).group("Added")),
    );
    // Free text given, standing in for a chosen fruit.
    let free = use_state(|| None::<String>);
    // The query and how many of its matches are listed, when paged.
    let paging = use_state(|| (String::new(), SEARCH_PAGE));
    // The latest query asked for, and the answer last kept.
    let asked = use_mut_ref(String::new);
    let answer = use_state(|| (String::new(), all.clone()));
    let on_search = {
        let (asked, answer, all) = (asked.clone(), answer.clone(), all.clone());
        let paging = paging.clone();
        Callback::from(move |query: String| {
            paging.set((query.clone(), SEARCH_PAGE));
            if s.source != Source::Remote {
                return;
            }
            *asked.borrow_mut() = query.clone();
            let found: Vec<_> = search_matches(&all, &query)
                .into_iter()
                .map(|i| all[i].clone())
                .collect();
            let delay = 900 - 150 * query.len().min(5) as i32;
            let (asked, answer) = (asked.clone(), answer.clone());
            after(delay, move || {
                if *asked.borrow() == query {
                    answer.set((query, found));
                }
            });
        })
    };
    let paged = s.paged && s.source == Source::Local;
    let (options, answers, busy, filter) = match s.source {
        Source::Local if paged => {
            let found: Vec<_> = search_matches(&all, &paging.0)
                .into_iter()
                .map(|i| all[i].clone())
                .collect();
            (found, None, false, false)
        }
        Source::Local => (all, None, false, true),
        Source::Remote => {
            let (q, found) = (*answer).clone();
            let busy = *asked.borrow() != q;
            (found, Some(AttrValue::from(q)), busy, false)
        }
        Source::Loading => (Vec::new(), None, true, true),
        Source::Stale => (all, Some(AttrValue::Static("an older query")), true, false),
        Source::Empty => (Vec::new(), None, false, true),
    };
    let (options, more) = if paged {
        let limit = paging.1;
        let more = options.len() > limit;
        (options.into_iter().take(limit).collect(), more)
    } else {
        (options, false)
    };
    let on_more = {
        let paging = paging.clone();
        Callback::from(move |()| {
            let (query, limit) = (*paging).clone();
            paging.set((query, limit + SEARCH_PAGE));
        })
    };
    let on_change = {
        let (free, on_change) = (free.clone(), props.on_change.clone());
        Callback::from(move |v| {
            free.set(None);
            on_change.emit(v);
        })
    };
    let on_create = s.create.then(|| {
        let (created, on_change) = (created.clone(), on_change.clone());
        Callback::from(move |name: String| {
            let mut next = (*created).clone();
            next.push(name);
            on_change.emit(first_created + next.len() - 1);
            created.set(next);
        })
    });
    let on_text = {
        let free = free.clone();
        Callback::from(move |text: String| free.set(Some(text)))
    };
    let value = if free.is_some() { None } else { props.value };
    let text = (*free).clone().map(AttrValue::from);
    let error = s
        .invalid
        .then(|| html! { "Pick a fruit that is in season." });

    html! {
        <Stack>
            <Field id={id.clone()} label={html! { "Fruit" }} error={error} reserve_error=true
                disabled={s.disabled} busy={busy}>
                <SearchSelect<usize> id={id.clone()} {options} {value}
                    {on_change} {on_search} {filter} {answers} {busy} {more} {on_more}
                    {on_create} free_text={s.free_text} {on_text} {text}
                    chevron={s.chevron} open_on_focus={s.open_on_focus} detail_below={s.detail_below}
                    maxlength={s.free_text.then_some(40)}
                    label="Search fruit" size={s.size} fill={s.fill} invalid={s.invalid}
                    disabled={s.disabled} describedby={field_describedby(&id, false, s.invalid)}
                    testid="search-select" />
            </Field>
            <p class={class::SAMPLE}>{ "Type to filter options: the dropdown keeps its width and is only as tall as its matches. With remote options it keeps the height it had while loading. Navigate with the arrow keys, PageUp, and PageDown, press Enter to choose, and press Escape to close. Toggle paged, new value, or free text above to try incremental loading, creating new options, or accepting typed text." }</p>
        </Stack>
    }
}

#[function_component]
pub fn SearchSelectPage() -> Html {
    let framework = use_framework();
    let settings = use_state(|| SearchSettings {
        text: Text::Short,
        source: Source::Local,
        size: InputSize::Regular,
        fill: false,
        invalid: false,
        disabled: false,
        paged: false,
        create: false,
        free_text: false,
        chevron: false,
        open_on_focus: false,
        detail_below: false,
    });
    let value = use_state(|| Some(3usize));
    let s = *settings;
    let set = |f: fn(&mut SearchSettings, bool)| {
        let settings = settings.clone();
        Callback::from(move |on| {
            let mut next = *settings;
            f(&mut next, on);
            settings.set(next);
        })
    };
    let pick = {
        let value = value.clone();
        Callback::from(move |v: usize| value.set(Some(v)))
    };

    let controls = html! {
        <>
            <Control<Source> label="options" options={SOURCES} value={s.source} on_change={{
                let settings = settings.clone();
                Callback::from(move |source| settings.set(SearchSettings { source, ..*settings }))
            }} />
            <Control<Text> label="Option text" options={TEXTS} value={s.text} on_change={{
                let settings = settings.clone();
                Callback::from(move |text| settings.set(SearchSettings { text, ..*settings }))
            }} />
            <Control<InputSize> label="size" options={SIZES} value={s.size} on_change={{
                let settings = settings.clone();
                Callback::from(move |size| settings.set(SearchSettings { size, ..*settings }))
            }} />
            <Toggle label="fill" value={s.fill} on_change={set(|s, on| s.fill = on)} />
            <Toggle label="invalid" value={s.invalid} on_change={set(|s, on| s.invalid = on)} />
            <Toggle label="disabled" value={s.disabled} on_change={set(|s, on| s.disabled = on)} />
            <Toggle label="paged (local)" value={s.paged} on_change={set(|s, on| s.paged = on)} />
            <Toggle label="new value" value={s.create} on_change={set(|s, on| s.create = on)} />
            <Toggle label="free text" value={s.free_text} on_change={set(|s, on| s.free_text = on)} />
            <Toggle label="chevron" value={s.chevron} on_change={set(|s, on| s.chevron = on)} />
            <Toggle label="open on focus" value={s.open_on_focus} on_change={set(|s, on| s.open_on_focus = on)} />
            <Toggle label="detail_below" value={s.detail_below} on_change={set(|s, on| s.detail_below = on)} />
        </>
    };

    let chosen = fruit(Text::Short)
        .into_iter()
        .find(|o| Some(o.value) == *value)
        .map(|o| o.label);
    let remote = matches!(s.source, Source::Remote | Source::Stale);
    let code = snippet_in(
        framework,
        &[
            "let options = vec![".to_owned(),
            "    SearchOption::new(Fruit::Apple, \"Apple\").group(\"Pome\"),".to_owned(),
            "    SearchOption::new(Fruit::Pear, \"Pear\").group(\"Pome\").detail(\"Conference\"),"
                .to_owned(),
            "];".to_owned(),
        ],
        El::new("SearchSelect<Fruit>")
            .expr("id", "id")
            .expr("options", "options")
            .expr("value", "fruit")
            .expr("on_change", "set_fruit")
            .expr_if(remote, "on_search", "load")
            .flag("filter", !remote)
            .expr_if(remote, "answers", "answered_query")
            .flag(
                "busy",
                matches!(s.source, Source::Loading | Source::Stale | Source::Remote),
            )
            .text("label", "Search fruit")
            .variant("size", s.size)
            .flag("fill", s.fill)
            .flag("invalid", s.invalid)
            .flag("disabled", s.disabled)
            .expr_if(s.paged && s.source == Source::Local, "more", "has_more")
            .expr_if(s.paged && s.source == Source::Local, "on_more", "next_page")
            .expr_if(s.create, "on_create", "add_fruit")
            .flag("free_text", s.free_text)
            .expr_if(s.free_text, "on_text", "set_text")
            .expr_if(s.free_text, "text", "text")
            .expr_if(s.free_text, "maxlength", "Some(40)")
            .flag("chevron", s.chevron)
            .flag("open_on_focus", s.open_on_focus)
            .flag("detail_below", s.detail_below),
    );

    let (sample, quiets) = match framework {
        Framework::Yew023 => (
            html! { <SearchSample settings={s} value={*value} on_change={pick.clone()} /> },
            html! {
                <Stack gap={Gap::Snug}>
                    <div data-testid="quiet-plain">{ chosen }</div>
                    <SearchSelect<usize> quiet=true chevron=true label="Fruit" options={fruit(Text::Short)}
                        value={*value} on_change={pick.clone()} testid="quiet-chevron" />
                    <SearchSelect<usize> quiet=true fill=true label="Fruit" options={fruit(Text::Short)}
                        value={*value} on_change={pick.clone()} testid="quiet-search" />
                    <SearchSelect<usize> quiet=true label="Fruit" placeholder="" options={fruit(Text::Short)}
                        value={None::<usize>} on_change={pick} testid="quiet-none" />
                </Stack>
            },
        ),
        Framework::Leptos08 => (
            html! {
                <Island<SearchShown, usize> state={SearchShown { settings: s, value: *value }}
                    on_event={pick.clone()} view={leptos::search as fn(_, _) -> _} />
            },
            html! {
                <Island<Option<usize>, usize> state={*value} on_event={pick}
                    view={leptos::quiet as fn(_, _) -> _} />
            },
        ),
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SearchSelect<T>` when users need to type to narrow down a list of \
                   options, either filtered locally (`filter=true`, the default) or fetched from \
                   a server. Pass `options` as `Vec<SearchOption<T>>` (supporting `.group(...)` \
                   and `.detail(...)`), `value`, `on_change`, and an accessible `label`. For \
                   asynchronous search, set `filter=false`, handle queries in `on_search`, pass \
                   `busy`, and pass the query string your current results belong to in `answers` \
                   so out-of-order responses for older queries are ignored. The popup is \
                   as tall as its matches, up to `--picker-rows`, and with `filter=false` keeps its height while loading; enable optional behaviours with `more` \
                   and `on_more` for pagination, `on_create` to offer creating a new option, or \
                   `free_text`, `text`, and `on_text` to accept arbitrary input (`maxlength` caps it). \
                   `chevron` and `open_on_focus` make it read and open as a drop-down, and \
                   `detail_below` gives each option's detail a line of its own under the label. Try the controls \
                   below and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
            </Demo>
            <p class={class::PROSE}>
                { prose("With `quiet` it reads as the text around it until hovered, focused or \
                   open. Its glyph is at the end, with `chevron` or without. An empty \
                   `placeholder` leaves a faint line when nothing is chosen.") }
            </p>
            <div data-testid="quiet-selects">
                { quiets }
            </div>
        </Stack>
    }
}

const PICK_MINIMUMS: &[(&str, usize)] = &[("0", 0), ("1", 1), ("2", 2)];

#[function_component]
pub fn ChipSelectPage() -> Html {
    let framework = use_framework();
    let value = use_state(|| vec![2usize, 0]);
    let ordered = use_state(|| false);
    let min = use_state(|| 1usize);
    let invalid = use_state(|| false);
    let disabled = use_state(|| false);

    let options: Vec<SearchOption<usize>> = ["Apple", "Pear", "Cherry", "Plum", "Fig"]
        .into_iter()
        .enumerate()
        .map(|(i, label)| SearchOption::new(i, label))
        .collect();

    let controls = html! {
        <>
            <Toggle label="ordered" value={*ordered} on_change={bind(&ordered)} />
            <Control<usize> label="min" options={PICK_MINIMUMS} value={*min} on_change={bind(&min)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("ChipSelect<Fruit>")
            .expr("options", "options")
            .expr("value", "picks")
            .expr("on_change", "set_picks")
            .text("label", "Fruit")
            .flag("ordered", *ordered)
            .expr_if(*min > 0, "min", min.to_string())
            .text("empty_label", "No other fruit")
            .flag("invalid", *invalid)
            .flag("disabled", *disabled),
    );

    let demo = match framework {
        Framework::Yew023 => html! {
                <ChipSelect<usize> {options} value={(*value).clone()} on_change={bind(&value)}
                    label="Fruit" ordered={*ordered} min={*min} empty_label="No other fruit"
                    invalid={*invalid} disabled={*disabled} />
        },
        Framework::Leptos08 => {
            let state = ChipShown {
                value: (*value).clone(),
                ordered: *ordered,
                min: *min,
                invalid: *invalid,
                disabled: *disabled,
            };
            html! {
                <Island<ChipShown, Vec<usize>> {state} on_event={bind(&value)}
                    view={leptos::chips as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `ChipSelect<T>` for choosing multiple values (such as tags or \
                   categories) by searching and adding them one by one. Pass all available \
                   `options` (`Vec<SearchOption<T>>`), the selected `value` (`Vec<T>`), \
                   `on_change`, and an accessible `label`; already-picked items appear as \
                   removable chips above the search box while remaining items stay searchable \
                   below. Set `ordered=true` to show numbered positions, set `min` to prevent \
                   removing the last required chips, and pass `empty_label` for when every option \
                   has been picked. Pressing Backspace in an empty search box removes the last \
                   chip, and the chip row holds its height so the search input never jumps. Try \
                   adding and removing items below, then copy the generated Yew markup from the \
                   Code panel.") }
            </p>
            <Demo {controls} {code}>{ demo }</Demo>
        </Stack>
    }
}

const GENRES: [&str; 6] = ["Rock", "Jazz", "Folk", "Classical", "Electronic", "Hip hop"];

const GENRE_COUNTS: &[(&str, usize)] = &[("6", 6), ("40", 40)];

const CHOSEN: &[(&str, Option<&[usize]>)] = &[
    ("none (all)", Some(&[])),
    ("one", Some(&[1])),
    ("three", Some(&[3, 0, 5])),
    ("every one", Some(&[0, 1, 2, 3, 4, 5])),
    ("picked by hand", None),
];

#[function_component]
pub fn FilterPickerPage() -> Html {
    let framework = use_framework();
    let chosen = use_state(|| vec![1usize]);
    let text = use_state(|| Text::Short);
    let disabled = use_state(|| false);
    let count = use_state(|| 6usize);
    let query = use_state(String::new);
    let preset = CHOSEN
        .iter()
        .find_map(|(_, c)| c.filter(|c| *c == chosen.as_slice()));

    let choices: Vec<FilterChoice<usize>> = (0..*count)
        .map(|i| {
            let g = GENRES[i % GENRES.len()];
            let label = match i {
                3 => text.of(g),
                _ if i >= GENRES.len() => format!("{g} {}", i / GENRES.len() + 1),
                _ => g.to_owned(),
            };
            FilterChoice::new(i, label)
        })
        .collect();
    let on_change = bind(&chosen);

    let controls = html! {
        <>
            <Control<Option<&'static [usize]>> label="chosen"
                options={CHOSEN}
                value={preset} on_change={{
                    let chosen = chosen.clone();
                    Callback::from(move |c: Option<&'static [usize]>| {
                        if let Some(c) = c {
                            chosen.set(c.to_vec());
                        }
                    })
                }} />
            <Control<usize> label="choices" options={GENRE_COUNTS} value={*count} on_change={bind(&count)} />
            <Control<Text> label="Choice text" options={TEXTS} value={*text} on_change={bind(&text)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };

    let code = snippet_in(
        framework,
        &["let choices: Vec<FilterChoice<Genre>> = genres.iter().map(..).collect();".to_owned()],
        El::new("FilterPicker<Genre>")
            .expr("choices", "choices")
            .expr("chosen", "genres")
            .expr("on_change", "set_genres")
            .text("label", "Genre")
            .text("all", "All")
            .flag("disabled", *disabled),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
                <Stack>
                    <LibraryToolbar value={(*query).clone()} label="Search albums" testid="albums-search"
                        on_input={bind(&query)} active={usize::from(!chosen.is_empty())}>
                        <FilterField label="Genre">
                            <FilterPicker<usize> choices={choices} chosen={(*chosen).clone()}
                                {on_change} label="Genre" disabled={*disabled} testid="genre-filter" />
                        </FilterField>
                    </LibraryToolbar>
                    <p class={class::SAMPLE}>{ "Select any number of genres: the filter button keeps its fixed width and reserves room for the count badge. Picking leaves the popup open, and choosing 40 choices enables search automatically." }</p>
                </Stack>
        },
        Framework::Leptos08 => {
            let state = FilterShown {
                choices: choices.iter().map(|c| c.label.to_string()).collect(),
                chosen: (*chosen).clone(),
                query: (*query).clone(),
                disabled: *disabled,
            };
            let on_query = bind(&query);
            let on_event = Callback::from(move |asked| match asked {
                FilterAsked::Query(text) => on_query.emit(text),
                FilterAsked::Choose(chosen) => on_change.emit(chosen),
            });
            html! {
                <Island<FilterShown, FilterAsked> {state} {on_event}
                    view={leptos::filter as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `FilterPicker<T>` inside a `LibraryToolbar` or `FilterField` when \
                   users can filter a list by zero, one, or many categories. Pass `choices` as \
                   `Vec<FilterChoice<T>>`, the selected `chosen` values (`Vec<T>`, where empty \
                   means \"All\"), `on_change`, an accessible `label`, and an optional custom \
                   `all` label. The button stays `--filter-width` wide and reserves space for its \
                   \"+N\" count even when nothing or only one item is selected, so neighbouring \
                   filters never shift. Clicking an option toggles it while keeping the popup \
                   open, and lists with more than eight choices gain a search box automatically. \
                   Try the controls below and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
            </Demo>
        </Stack>
    }
}
