//! The CastPlayer page: a short recording made for it, played or still, in
//! its colours or the app's, in a frame or a narrow column.

use std::rc::Rc;
use std::time::Duration;

use yew::prelude::*;

use sockel::{Cast, CastPlayback, CastPlayer, Gap, Notice, Stack, Tone, cast_player};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::{Demo, Select, Toggle, bind};

const GARDEN: &str = include_str!("garden.cast");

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

#[function_component]
pub fn CastPlayerPage() -> Html {
    let at = use_state(|| Some(6000));
    let start = use_state(|| 0);
    let speed = use_state(|| 1.0);
    let idle_limit = use_state(|| None);
    let autoplay = use_state(|| false);
    let looped = use_state(|| false);
    let bar = use_state(|| true);
    let told = use_state(|| None::<CastPlayback>);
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

    let code = snippet(
        &["let cast = Rc::new(Cast::parse(include_str!(\"garden.cast\"))?);".to_owned()],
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
            .text_if(*titled, "title", "How the garden was planted")
            .flag("ignore_theme", !*theme),
    );

    let on_playback = {
        let told = told.clone();
        Callback::from(move |playback| told.set(Some(playback)))
    };
    let shown = match &*cast {
        Ok(cast) => html! {
            <CastPlayer {cast} at={(*at).map(Duration::from_millis)} ignore_theme={!*theme}
                start={Duration::from_millis(*start)} speed={*speed} idle_limit={*idle_limit}
                autoplay={*autoplay} looped={*looped} controls={*bar} {on_playback}
                title={titled.then_some("How the garden was planted")} testid="cast-player" />
        },
        Err(error) => html! { <Notice tone={Tone::Danger}>{ error.to_string() }</Notice> },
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
                    { match *told {
                        Some(playback) => format!("on_playback → {playback:?}"),
                        None => "on_playback → not played yet".to_owned(),
                    } }
                </span>
            </Demo>
        </Stack>
    }
}
