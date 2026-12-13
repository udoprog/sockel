//! The CastPlayer page: a short recording made for it, at a time, in its
//! colours or the app's, in a frame or a narrow column.

use std::rc::Rc;
use std::time::Duration;

use yew::prelude::*;

use sockel::{Cast, CastPlayer, Gap, Notice, Stack, Tone, cast_player};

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

#[function_component]
pub fn CastPlayerPage() -> Html {
    let at = use_state(|| Some(6000));
    let theme = use_state(|| false);
    let titled = use_state(|| false);
    let narrow = use_state(|| false);
    let cast = use_memo((), |()| Cast::parse(GARDEN).map(Rc::new));

    let controls = html! {
        <>
            <Select<Option<u64>> label="at" options={TIMES} value={*at} on_change={bind(&at)} />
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
            .text_if(*titled, "title", "How the garden was planted")
            .flag("ignore_theme", !*theme),
    );

    let shown = match &*cast {
        Ok(cast) => html! {
            <CastPlayer {cast} at={(*at).map(Duration::from_millis)} ignore_theme={!*theme}
                title={titled.then_some("How the garden was planted")} testid="cast-player" />
        },
        Err(error) => html! { <Notice tone={Tone::Danger}>{ error.to_string() }</Notice> },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `CastPlayer` to show a terminal session recorded by asciinema: its \
                   screen at a time, as text that can be selected. Enable the opt-in `cast-player` \
                   Cargo feature (not included in `full`), read the recording's text (asciicast \
                   version 1, 2 or 3) with `Cast::parse` and pass it in `cast`. The window has the \
                   size of the largest terminal in the recording, so it holds still at every time, \
                   and its type shrinks to fit a narrow container. A recording's own colours win \
                   over the app's `--terminal-*` ones unless `ignore_theme` is set.") }
            </p>
            <Demo {controls} {code}>
                <div class={narrow.then_some(class::WIDTH_MEDIUM)}>{ shown }</div>
                <span class={class::CONTROL_LABEL}>
                    { format!("cast_player() → \"{}\"", cast_player().to_string()) }
                </span>
            </Demo>
        </Stack>
    }
}
