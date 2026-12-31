use yew::prelude::*;

use super::leptos::library as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{FilterField, Gap, LibraryToolbar, Stack, Switch};

use crate::code::{El, each, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

pub const PICKS: &[&str] = &["All", "Mine", "A much longer choice than the others"];
const FILTERS: &[(&str, usize)] = &[
    ("4", 4),
    ("0 (search only)", 0),
    ("1", 1),
    ("3", 3),
    ("8", 8),
];

#[derive(Clone, PartialEq)]
pub struct Shown {
    pub value: String,
    pub label: String,
    pub autofocus: bool,
    pub filters: usize,
    pub labelled: bool,
    pub switch: bool,
    pub switched: bool,
    pub picked: Vec<usize>,
    pub active: usize,
}

pub enum Asked {
    Search(String),
    /// The next choice of a filter.
    Turn(usize),
    Switch(bool),
}

/// A sliders glyph, as an app would supply one.
fn sliders() -> Html {
    html! {
        <svg class={class::SVG_ICON} viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"
            fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
            <path d="M2 4h7M13 4h1M2 8h2M8 8h6M2 12h8M14 12h0" />
            <circle cx="11" cy="4" r="1.75" />
            <circle cx="6" cy="8" r="1.75" />
            <circle cx="12" cy="12" r="1.75" />
        </svg>
    }
}

#[function_component]
pub fn LibraryToolbarPage() -> Html {
    let framework = use_framework();
    let value = use_state(String::new);
    let label = use_state(|| Text::Short);
    let autofocus = use_state(|| false);
    let filters = use_state(|| 4);
    let labelled = use_state(|| true);
    let preset = use_state(|| false);
    let filtered = use_state(|| false);
    let switch = use_state(|| false);
    let switched = use_state(|| false);
    let picked = use_state(|| vec![0; 20]);

    // The first filter's default is "Mine" with a preset: holding it, the
    // filter does not count as narrowing the list.
    let default = |n: usize| usize::from(*preset && n == 0);
    let active = (0..*filters).filter(|&n| picked[n] != default(n)).count();

    // Start over with every filter at its default, or the first one picked,
    // so the toolbar is mounted again and opens on its own when filtered.
    let reset = {
        let picked = picked.clone();
        let filtered = filtered.clone();
        let preset = preset.clone();
        move |is_preset: bool, is_filtered: bool| {
            let mut next = vec![0; 20];
            next[0] = usize::from(is_preset) + usize::from(is_filtered);
            picked.set(next);
            preset.set(is_preset);
            filtered.set(is_filtered);
        }
    };
    let on_preset = {
        let reset = reset.clone();
        let filtered = *filtered;
        Callback::from(move |on: bool| reset(on, filtered))
    };
    let on_filtered = {
        let preset = *preset;
        Callback::from(move |on: bool| reset(preset, on))
    };

    let controls = html! {
        <>
            <Select<Text> label="label" options={Text::OPTIONS} value={*label} on_change={bind(&label)} />
            <Select<usize> label="Filters" options={FILTERS} value={*filters} on_change={bind(&filters)} />
            <Toggle label="FilterField labels" value={*labelled} on_change={bind(&labelled)} />
            <Toggle label="A Switch among them" value={*switch} on_change={bind(&switch)} />
            <Toggle label="First filter preset to Mine" value={*preset} on_change={on_preset} />
            <Toggle label="Page opened filtered" value={*filtered} on_change={on_filtered} />
            <Toggle label="autofocus" value={*autofocus} on_change={bind(&autofocus)} />
        </>
    };

    let turn = {
        let picked = picked.clone();
        Callback::from(move |n: usize| {
            let mut next = (*picked).clone();
            next[n] = (next[n] + 1) % PICKS.len();
            picked.set(next);
        })
    };
    let filter = |n: usize| {
        let onclick = turn.reform(move |_: MouseEvent| n);
        let name = format!("Filter {}", n + 1);
        let text = if *labelled {
            PICKS[picked[n]].to_owned()
        } else {
            format!("{name}: {}", PICKS[picked[n]])
        };
        let button = html! {
            <button type="button" class={classes!(class::BUTTON, class::FILTER)} onclick={onclick}
                aria-label={format!("{name}: {}", PICKS[picked[n]])}
                title="Click to cycle options without shifting neighbouring filters">
                <span class={class::FILTER_TEXT}>{ text }</span>
            </button>
        };

        if *labelled {
            html! { <FilterField label={name}>{ button }</FilterField> }
        } else {
            button
        }
    };

    let item = if *labelled {
        "FilterField"
    } else {
        "filter button"
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("LibraryToolbar")
            .expr("value", "query.clone()")
            .text("label", &label.of("Search the library"))
            .text("testid", "showcase-search")
            .expr("on_input", "on_input")
            .expr_if(*filters > 0, "active", "active")
            .expr_if(*filters > 0, "filters_icon", "html! { <SlidersIcon /> }")
            .flag("autofocus", *autofocus)
            .line_if(*filters > 0, each("filters", "filter", *filters, item)),
    );

    let toolbar = match framework {
        Framework::Yew023 => html! {
                <LibraryToolbar key={format!("{}-{}", *preset, *filtered)}
                    value={(*value).clone()} label={label.of("Search the library")}
                    testid="showcase-search" on_input={bind(&value)} autofocus={*autofocus}
                    {active} filters_icon={sliders()}>
                    { for (0..*filters).map(filter) }
                    if *switch {
                        <FilterField label="Lapsed">
                            <Switch class={sockel_yew023::class::SELF_START} on={*switched}
                                on_change={bind(&switched)}>
                                { "Only those that have lapsed, or will before long" }
                            </Switch>
                        </FilterField>
                    }
                </LibraryToolbar>
        },
        Framework::Leptos08 => {
            let state = Shown {
                value: (*value).clone(),
                label: label.of("Search the library"),
                autofocus: *autofocus,
                filters: *filters,
                labelled: *labelled,
                switch: *switch,
                switched: *switched,
                picked: (*picked).clone(),
                active,
            };
            let (on_search, on_switch) = (bind(&value), bind(&switched));
            let on_event = Callback::from(move |asked| match asked {
                Asked::Search(text) => on_search.emit(text),
                Asked::Turn(n) => turn.emit(n),
                Asked::Switch(on) => on_switch.emit(on),
            });
            html! {
                <Island<Shown, Asked> key={format!("{}-{}", *preset, *filtered)} {state}
                    {on_event} view={leptos::library as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `LibraryToolbar` above searchable, filterable lists or tables. Pass \
                   the search `value`, accessible `label`, `testid` (which also derives \
                   `<testid>-filters` and `<testid>-filter-row`), and `on_input`, plus `active` \
                   for the count of non-default filters currently narrowing the list. Provide \
                   filter controls—wrapped in `FilterField` when you want a short label above \
                   each filter—as children, which share even columns, along with an optional \
                   `filters_icon` and `filters_label`; with no children, only the search field renders. By default \
                   the toolbar manages its own open state (opening automatically when `active > \
                   0`), or you can control it with `open` and `on_toggle`. Try searching and \
                   toggling filters below, then copy the generated Yew markup from the Code \
                   panel.") }
            </p>
            <Demo {controls} {code}>
                { toolbar }
                <p class={class::CONTROL_LABEL}>{ format!("Current search: {:?} · {active} active filter(s)", *value) }</p>
            </Demo>
        </Stack>
    }
}
