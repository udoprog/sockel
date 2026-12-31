//! The Manual page: a small trug-manual manual, its pages routed by the
//! address (`#Manual/<route>`), so its links work here.

use std::sync::OnceLock;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use yew::prelude::*;

use sockel_yew023::l10n::Translator;
use sockel_yew023::{Gap, LoadState, Manual, Stack, manual, manual_title};

use super::leptos::manual as leptos;
use super::reference::prose;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, bind};
use crate::framework::{Framework, Island, use_framework};
use crate::{class, glue};

const PREFIX: &str = "#Manual/";

const JSON: &str = r##"{
    "prefix": "#Manual/",
    "pages": [
        {"route": "", "path": "README.md", "title": "Contents", "heading": true,
         "html": "<h1 id=\"the-manual\">The manual</h1>\n<p>Start with <a href=\"#Manual/installing\">Installing</a>, then read the <a href=\"#Manual/reference/\">reference</a>.</p>\n<h2 id=\"learning\">Learning</h2>\n<ul><li><a href=\"#Manual/installing\">Installing</a></li></ul>\n<h2 id=\"reference\">Reference</h2>\n<ul><li><a href=\"#Manual/reference/\">Reference</a></li></ul>",
         "blob": "https://github.com/udoprog/sockel/blob/main/README.md"},
        {"route": "installing", "path": "installing.md", "title": "Installing", "heading": false,
         "html": "<p>Add it with cargo:</p>\n<pre><code>cargo add sockel --features manual\n</code></pre>\n<p>trug-manual's sockel-core feature makes its manuals a <code>ManualSource</code>.</p>\n<blockquote><p>It is not in <code>full</code>.</p></blockquote>",
         "blob": "https://github.com/udoprog/sockel/blob/main/Cargo.toml"},
        {"route": "reference/", "path": "reference/README.md", "title": "Reference", "heading": true,
         "html": "<h1 id=\"reference\">Reference</h1>\n<table><thead><tr><th>prop</th><th>what</th></tr></thead><tbody><tr><td><code>manual</code></td><td>the manual, once the app has it</td></tr><tr><td><code>route</code></td><td>the current page</td></tr></tbody></table>\n<h2 id=\"props\">Props</h2>\n<p>See <a href=\"#Manual/reference/props\">Props</a>.</p>",
         "blob": null},
        {"route": "reference/props", "path": "reference/props.md", "title": "Props", "heading": true,
         "html": "<h1 id=\"props\">Props</h1>\n<p><code>state</code> overrides what <code>manual</code> implies.</p>",
         "blob": null}
    ],
    "navigation": [
        {"title": "Learning", "items": [
            {"route": "installing", "label": "Installing", "children": []}
        ]},
        {"title": "Reference", "items": [
            {"route": "reference/", "label": "Reference", "children": [
                {"route": "reference/props", "label": "Props", "children": []}
            ]}
        ]}
    ]
}"##;

const ROUTES: &[(&str, &str)] = &[
    ("Contents", ""),
    ("Installing", "installing"),
    ("Reference", "reference/"),
    ("Props (nested)", "reference/props"),
    ("Missing", "missing"),
];

const STATES: &[(&str, LoadState)] = &[
    ("Ready", LoadState::Ready),
    ("Loading", LoadState::Loading),
    ("Error", LoadState::Error),
];

/// The manual as `trug_manual::include!()` gives it: decoded once, `&'static`.
pub fn sample() -> Option<&'static glue::Manual> {
    static MANUAL: OnceLock<Option<glue::Manual>> = OnceLock::new();
    MANUAL
        .get_or_init(|| trug_manual::Manual::from_json(JSON).ok().map(glue::Manual))
        .as_ref()
}

/// The manual's route in the address, `""` when it names none.
fn hash_route() -> String {
    if cfg!(not(target_arch = "wasm32")) {
        return String::new();
    }
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .and_then(|hash| hash.strip_prefix(PREFIX).map(str::to_owned))
        .unwrap_or_default()
}

/// What the page's controls and the address set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub route: String,
    pub state: Option<LoadState>,
    pub error_cause: Option<&'static str>,
}

#[function_component]
pub fn ManualPage() -> Html {
    let framework = use_framework();
    let state = use_state(|| LoadState::Ready);
    let translator = use_context::<Translator>();
    let route = use_state(hash_route);
    {
        let route = route.clone();
        use_effect_with((), move |()| {
            let listener = Closure::<dyn Fn()>::new(move || route.set(hash_route()));
            let window = web_sys::window();
            if let Some(window) = &window {
                let _ = window.add_event_listener_with_callback(
                    "hashchange",
                    listener.as_ref().unchecked_ref(),
                );
            }
            move || {
                if let Some(window) = window {
                    let _ = window.remove_event_listener_with_callback(
                        "hashchange",
                        listener.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }
    let route = (*route).clone();

    let on_route = Callback::from(|route: &'static str| {
        if let Some(window) = web_sys::window() {
            let _ = window.location().set_hash(&format!("{PREFIX}{route}"));
        }
    });
    let route_value = ROUTES
        .iter()
        .find(|(_, r)| *r == route)
        .map_or("missing", |(_, r)| *r);

    let controls = html! {
        <>
            <Select<&'static str> label="Page" options={ROUTES} value={route_value} on_change={on_route} />
            <Select<LoadState> label="state" options={STATES} value={*state} on_change={bind(&state)} />
        </>
    };

    let ready = *state == LoadState::Ready;
    let shown = ready.then(sample).flatten();
    let title = manual_title(
        translator.as_ref(),
        shown.map(|m| m as &dyn sockel_yew023::ManualSource),
        &route,
        "sockel",
    );
    let code = snippet_in(
        framework,
        &[],
        El::new("Manual")
            .expr(
                "manual",
                match framework {
                    Framework::Yew023 => "trug_manual::include!()",
                    Framework::Leptos08 => "ManualRef::from(trug_manual::include!())",
                },
            )
            .text("route", &route)
            .expr_if(
                !ready,
                "state",
                match framework {
                    Framework::Yew023 => format!("Some(LoadState::{:?})", *state),
                    Framework::Leptos08 => format!("LoadState::{:?}", *state),
                },
            ),
    );
    let load_state = (!ready).then_some(*state);
    let error_cause = (*state == LoadState::Error).then_some("offline");
    let sample = match framework {
        Framework::Yew023 => html! {
            <Manual manual={shown} route={route.clone()} state={load_state}
                error_cause={error_cause.map(AttrValue::Static)} />
        },
        Framework::Leptos08 => {
            let state = Shown {
                route: route.clone(),
                state: load_state,
                error_cause,
            };
            html! {
                <Island<Shown, ()> {state} on_event={Callback::noop()}
                    view={leptos::manual as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Enable the opt-in `manual` Cargo feature (not included in `full`) to render \
                   a manual: any `ManualSource`, such as a documentation bundle produced by \
                   `trug-manual`. Pass the manual in `manual` (for example from \
                   `trug_manual::include!()`) and the active page path \
                   in `route`; your app remains in charge of URL routing and heading scroll \
                   behaviour. With the `manual-loading` feature enabled, you can also pass `state`, \
                   `error_cause`, and `on_retry` for asynchronously fetched manuals, and use \
                   `manual_title` to format the browser tab title. Switch pages or states with the \
                   controls below, and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("manual() → \"{}\"; manual_title(…) → \"{title}\"", manual().to_string()) }
                </code>
                { sample }
            </Demo>
        </Stack>
    }
}
