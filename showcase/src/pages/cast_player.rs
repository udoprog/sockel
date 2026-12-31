//! The CastPlayer page: a short recording made for it, played or still, in
//! its colours or the app's, in a frame or a narrow column, and beside a plain
//! one of the same run, played together.

use std::rc::Rc;
use std::time::Duration;

use yew::prelude::*;

use sockel_yew023::{
    Cast, CastPlayback, CastPlayer, CastPlayerHandle, Cluster, Gap, Notice, Stack, Tone,
    cast_player,
};

use super::leptos::cast_player as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{CodeCard, El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind, section_head};
use crate::framework::{Framework, Island, use_framework};

pub const GARDEN: &str = include_str!("garden.cast");

/// The same run without colours or a progress bar, and shorter.
pub const PLAIN: &str = include_str!("garden-plain.cast");

/// Times in the recording, in milliseconds.
const TIMES: &[(&str, Option<u64>)] = &[
    ("The end", None),
    ("The start", Some(0)),
    ("3.2 s", Some(3200)),
    ("6 s", Some(6000)),
];

const STARTS: &[(&str, u64)] = &[("The start", 0), ("3.2 s", 3200)];

const SPEEDS: &[(&str, f64)] = &[("1", 1.0), ("0.5", 0.5), ("2", 2.0), ("8", 8.0)];

const IDLE_LIMITS: &[(&str, Option<f64>)] = &[
    ("The recording's", None),
    ("0.1 s", Some(0.1)),
    ("10 s", Some(10.0)),
];

pub const TITLE: &str = "How the garden was planted";

/// What the page's controls set, times in milliseconds.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub at: Option<u64>,
    pub start: u64,
    pub speed: f64,
    pub idle_limit: Option<f64>,
    pub autoplay: bool,
    pub looped: bool,
    pub controls: bool,
    pub ignore_theme: bool,
    pub titled: bool,
}

/// What the controls of the players played together set.
#[derive(Clone, Copy, PartialEq)]
pub struct Both {
    pub controls: bool,
    pub plain: bool,
}

#[function_component]
pub fn CastPlayerPage() -> Html {
    let framework = use_framework();
    let at = use_state(|| Some(6000));
    let start = use_state(|| 0);
    let speed = use_state(|| 1.0);
    let idle_limit = use_state(|| None);
    let autoplay = use_state(|| false);
    let looped = use_state(|| false);
    let bar = use_state(|| true);
    let told = use_state(|| None::<String>);
    let theme = use_state(|| false);
    let titled = use_state(|| false);
    let narrow = use_state(|| false);
    let cast = use_memo((), |()| Cast::parse(GARDEN).map(Rc::new));

    let controls = html! {
        <>
            <Select<Option<u64>> label="at" options={TIMES} value={*at} on_change={bind(&at)} />
            <Select<u64> label="start" options={STARTS} value={*start} on_change={bind(&start)} />
            <Select<f64> label="speed" options={SPEEDS} value={*speed} on_change={bind(&speed)} />
            <Select<Option<f64>> label="idle_limit" options={IDLE_LIMITS} value={*idle_limit}
                on_change={bind(&idle_limit)} />
            <Toggle label="autoplay" value={*autoplay} on_change={bind(&autoplay)} />
            <Toggle label="looped" value={*looped} on_change={bind(&looped)} />
            <Toggle label="controls" value={*bar} on_change={bind(&bar)} />
            <Toggle label="the recording's theme" value={*theme} on_change={bind(&theme)} />
            <Toggle label="title" value={*titled} on_change={bind(&titled)} />
            <Toggle label="narrow container" value={*narrow} on_change={bind(&narrow)} />
        </>
    };

    let shared = match framework {
        Framework::Yew023 => "Rc",
        Framework::Leptos08 => "Arc",
    };
    let code = snippet_in(
        framework,
        &[format!(
            "let cast = {shared}::new(Cast::parse(include_str!(\"garden.cast\"))?);"
        )],
        El::new("CastPlayer")
            .expr("cast", "cast")
            .expr_if(
                at.is_some(),
                "at",
                format!("Duration::from_millis({})", at.unwrap_or_default()),
            )
            .expr_if(
                *start > 0,
                "start",
                format!("Duration::from_millis({})", *start),
            )
            .expr_if(*speed != 1.0, "speed", format!("{:?}", *speed))
            .expr_if(
                idle_limit.is_some(),
                "idle_limit",
                format!("{:?}", idle_limit.unwrap_or_default()),
            )
            .flag("autoplay", *autoplay)
            .flag("looped", *looped)
            .expr_if(!*bar, "controls", "false")
            .text_if(*titled, "title", TITLE)
            .flag("ignore_theme", !*theme),
    );

    let on_told = {
        let told = told.clone();
        Callback::from(move |playback: String| told.set(Some(playback)))
    };
    let state = Shown {
        at: *at,
        start: *start,
        speed: *speed,
        idle_limit: *idle_limit,
        autoplay: *autoplay,
        looped: *looped,
        controls: *bar,
        ignore_theme: !*theme,
        titled: *titled,
    };
    let shown = match (framework, &*cast) {
        (Framework::Yew023, Ok(cast)) => html! {
            <CastPlayer {cast} at={state.at.map(Duration::from_millis)}
                ignore_theme={state.ignore_theme} start={Duration::from_millis(state.start)}
                speed={state.speed} idle_limit={state.idle_limit} autoplay={state.autoplay}
                looped={state.looped} controls={state.controls}
                on_playback={on_told.reform(|playback: CastPlayback| format!("{playback:?}"))}
                title={state.titled.then_some(TITLE)} testid="cast-player" />
        },
        (Framework::Leptos08, Ok(_)) => html! {
            <Island<Shown, String> {state} on_event={on_told}
                view={leptos::player as fn(_, _) -> _} />
        },
        (_, Err(error)) => html! { <Notice tone={Tone::Danger}>{ error.to_string() }</Notice> },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `CastPlayer` to play a terminal session recorded by asciinema, its \
                   screen as text that can be selected. Enable the opt-in `cast-player` \
                   Cargo feature (not included in `full`), read the recording's text (asciicast \
                   version 1, 2 or 3) with `Cast::parse` and pass it in `cast`. The window has the \
                   size of the largest terminal in the recording, so it holds still while it \
                   plays, and its type shrinks to fit a narrow container. Until it is first played \
                   it shows its screen at `at`; `start`, `speed`, `idle_limit` and `looped` say how \
                   it plays. `autoplay` starts it by itself, but not for a user who asks for less \
                   motion, so leave the `controls` on for them: a button, a bar to seek \
                   in, and the time, which count pauses as they are played. From the keyboard, \
                   Space plays and pauses, the arrow keys go five seconds back and forward, and \
                   Home and End to the start and the end. A recording's own colours win \
                   over the app's `--terminal-*` ones unless `ignore_theme` is set.") }
            </p>
            <Demo {controls} {code}>
                <div class={narrow.then_some(class::WIDTH_MEDIUM)}>{ shown }</div>
                <span class={class::CONTROL_LABEL}>
                    { format!("cast_player() → \"{}\"", cast_player().to_string()) }
                </span>
                <span class={class::CONTROL_LABEL}>
                    { match &*told {
                        Some(playback) => format!("on_playback → {playback}"),
                        None => "on_playback → not played yet".to_owned(),
                    } }
                </span>
            </Demo>
            <Together />
        </Stack>
    }
}

/// The section of two recordings of one run side by side, on one handle.
#[function_component]
fn Together() -> Html {
    let framework = use_framework();
    let both = use_state(|| false);
    let plain = use_state(|| true);
    let told = use_state(<[Option<String>; 2]>::default);

    let (made, handles, class) = match framework {
        Framework::Yew023 => (
            "let handle = use_state(CastPlayerHandle::new);",
            ["&*handle", "&*handle"],
            "classes!(class::GROW, class::BASIS_LG)",
        ),
        Framework::Leptos08 => (
            "let handle = CastPlayerHandle::new();",
            ["handle.clone()", "handle"],
            "[class::GROW, class::BASIS_LG].join(\" \")",
        ),
    };
    let [first, second] = handles;
    let code = snippet_in(
        framework,
        &[made.to_owned()],
        El::new("Cluster")
            .expr("align", "Align::Top")
            .child(
                El::new("CastPlayer")
                    .expr("cast", "live")
                    .expr("handle", first)
                    .expr("class", class),
            )
            .child(
                El::new("CastPlayer")
                    .expr("cast", "plain")
                    .expr("handle", second)
                    .expr("class", class)
                    .expr_if(!*both, "controls", "false"),
            ),
    );
    let on_event = {
        let told = told.clone();
        let latest = use_mut_ref(<[Option<String>; 2]>::default);
        Callback::from(move |(n, playback): (usize, String)| {
            let mut latest = latest.borrow_mut();
            if let Some(told) = latest.get_mut(n) {
                *told = Some(playback);
            }
            told.set(latest.clone());
        })
    };
    let state = Both {
        controls: *both,
        plain: *plain,
    };
    let players = match framework {
        Framework::Yew023 => html! { <Players {state} {on_event} /> },
        Framework::Leptos08 => html! {
            <Island<Both, (usize, String)> {state} {on_event}
                view={leptos::together as fn(_, _) -> _} />
        },
    };
    let said = |n: usize| told[n].as_deref().unwrap_or("not played yet").to_owned();

    html! {
        <>
            { section_head("cast-player", "Together") }
            <p class={class::PROSE}>
                { prose("Give players the same `CastPlayerHandle` in `handle` to play them \
                   together: playing, pausing or seeking in one does the same in all, so one with \
                   `controls` is enough. A shorter recording holds its last screen until the \
                   longest ends. Set `speed`, `start` and `looped` the same in each. One mounted \
                   later joins where the others are, and the others go on when one is gone.") }
            </p>
            <Cluster gap={Gap::Loose}>
                <Toggle label="controls on both" value={*both} on_change={bind(&both)} />
                <Toggle label="the plain one" value={*plain} on_change={bind(&plain)} />
            </Cluster>
            { players }
            <span class={class::CONTROL_LABEL}>
                { format!("on_playback → {}, {}", said(0), said(1)) }
            </span>
            <CodeCard {code} />
        </>
    }
}

#[derive(Properties, PartialEq)]
struct PlayersProps {
    state: Both,
    on_event: Callback<(usize, String)>,
}

#[function_component]
fn Players(props: &PlayersProps) -> Html {
    let Both { controls, plain } = props.state;
    let handle = use_state(CastPlayerHandle::new);
    let casts = use_memo((), |()| {
        [GARDEN, PLAIN].map(|text| Cast::parse(text).ok().map(Rc::new))
    });
    let players = casts.iter().enumerate().map(|(n, cast)| {
        let first = n == 0;
        let cast = cast.as_ref().filter(|_| first || plain)?;
        let on_playback = props
            .on_event
            .reform(move |playback: CastPlayback| (n, format!("{playback:?}")));
        Some(html! {
            <CastPlayer key={n} {cast} handle={&*handle} controls={first || controls} {on_playback}
                ignore_theme={true} class={classes!(sockel_yew023::class::GROW, sockel_yew023::class::BASIS_LG)}
                testid={if first { "cast-live" } else { "cast-plain" }} />
        })
    });
    html! { <Cluster align={sockel_yew023::Align::Top}>{ for players.flatten() }</Cluster> }
}
