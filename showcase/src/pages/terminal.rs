//! The Terminal page: a small made-up program that writes to it live, redrawing
//! its progress in place, and one that writes far more than a frame's worth.

use wasm_bindgen::{JsCast, closure::Closure};
use yew::prelude::*;

use sockel::{ActionGroup, Button, Gap, Stack, Terminal, TerminalHandle, terminal};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::{Demo, Toggle, bind};

const TITLE: &str = "Planting the garden";

/// The time between two writes of the program, in milliseconds.
const TICK: i32 = 60;

/// What the program writes, a piece at a time.
fn program() -> Vec<String> {
    let mut out = vec!["\x1b[1m$ garden plant --all\x1b[m\r\n".to_owned()];

    for (name, colour, steps) in [("beans", 32, 20), ("carrots", 33, 14), ("lavender", 35, 26)] {
        for step in 0..=steps {
            let done = 24 * step / steps;
            // The line is written over, from its start.
            out.push(format!(
                "\r  {name:<10}\x1b[{colour}m{}\x1b[2m{}\x1b[m {:>3}%",
                "█".repeat(done),
                "░".repeat(24 - done),
                100 * step / steps,
            ));
        }
        out.push("  \x1b[32mplanted\x1b[m\r\n".to_owned());
    }
    out.push("\x1b[33mwarning\x1b[m: frost is expected on Thursday\r\n".to_owned());
    out.push("\r\n\x1b[1;32mDone\x1b[m: 3 beds planted\r\n".to_owned());
    out
}

/// Calls `f` with 0, 1, 2 and so on every [`TICK`] until it returns false.
/// What it returns stops it.
fn ticks(f: impl Fn(usize) -> bool + 'static) -> impl FnOnce() {
    let id = std::rc::Rc::new(std::cell::Cell::new(0));
    let stop = |id: i32| {
        if let Some(window) = web_sys::window() {
            window.clear_interval_with_handle(id);
        }
    };
    let mut n = 0;
    let tick = Closure::<dyn FnMut()>::new({
        let id = id.clone();
        move || {
            if !f(n) {
                stop(id.get());
            }
            n += 1;
        }
    });
    if let Some(window) = web_sys::window()
        && let Ok(started) = window.set_interval_with_callback_and_timeout_and_arguments_0(
            tick.as_ref().unchecked_ref(),
            TICK,
        )
    {
        id.set(started);
    }
    move || {
        stop(id.get());
        drop(tick);
    }
}

#[function_component]
pub fn TerminalPage() -> Html {
    let titled = use_state(|| true);
    let narrow = use_state(|| false);
    // The run that is on, none of them 0.
    let run = use_state(|| 0);
    let handle = use_memo((), |()| {
        let handle = TerminalHandle::new(52, 10);
        for piece in program() {
            handle.write(&piece);
        }
        handle
    });

    use_effect_with(*run, {
        let handle = (*handle).clone();
        move |&run| {
            let stop = (run > 0).then(|| {
                let pieces = program();
                handle.clear();
                ticks(move |n| pieces.get(n).map(|piece| handle.write(piece)).is_some())
            });
            move || {
                if let Some(stop) = stop {
                    stop();
                }
            }
        }
    });

    let start = {
        let run = run.clone();
        Callback::from(move |_: MouseEvent| run.set(*run + 1))
    };
    let burst = {
        let (run, handle) = (run.clone(), handle.clone());
        Callback::from(move |_: MouseEvent| {
            run.set(0);
            handle.clear();
            for n in 1..=20_000 {
                handle.write(&format!("\x1b[36m{n:>6}\x1b[m a line of its own write\r\n"));
            }
        })
    };
    let clear = {
        let handle = handle.clone();
        Callback::from(move |_: MouseEvent| {
            run.set(0);
            handle.clear();
        })
    };

    let controls = html! {
        <>
            <Toggle label="title" value={*titled} on_change={bind(&titled)} />
            <Toggle label="narrow container" value={*narrow} on_change={bind(&narrow)} />
        </>
    };
    let code = snippet(
        &[
            "let terminal = use_memo((), |()| TerminalHandle::new(52, 10));".to_owned(),
            "terminal.write(\"\\r\\x1b[32m50%\\x1b[m\");".to_owned(),
        ],
        El::new("Terminal")
            .expr("handle", "&*terminal")
            .text_if(*titled, "title", TITLE),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Terminal` to show what a program writes while it runs in the app, its \
                   screen as text that can be selected. Enable the opt-in `terminal` Cargo feature \
                   (not included in `full`), make a `TerminalHandle` with a size in columns and \
                   rows, keep it wherever output comes from, and pass it in `handle`. `write` takes \
                   text with ANSI escape sequences, whole or in pieces; end lines with `\\r\\n`, as a \
                   bare `\\n` only moves down. `clear` empties it for a new run. It can be written to \
                   before it is mounted and after it is gone. The window has the size the handle \
                   was made with and its type shrinks to fit a narrow container. It draws once a \
                   frame, and output with more work in it than a frame has time for is drawn over \
                   the next ones; of output that still waits past 4 MB, the oldest is dropped. It \
                   takes no keys and keeps no scrollback, and new output is not announced. The \
                   colours are the app's `--terminal-*` ones. To play a recording, use \
                   `CastPlayer`.") }
            </p>
            <Demo {controls} {code}>
                <div class={narrow.then_some(class::WIDTH_MEDIUM)}>
                    <Terminal handle={&*handle} title={titled.then_some(TITLE)} testid="terminal" />
                </div>
                <ActionGroup>
                    <Button onclick={start}>{ "Run it" }</Button>
                    <Button onclick={burst}>{ "Write 20,000 lines" }</Button>
                    <Button onclick={clear}>{ "Clear" }</Button>
                </ActionGroup>
                <span class={class::CONTROL_LABEL}>
                    { format!("terminal() → \"{}\"", terminal().to_string()) }
                </span>
            </Demo>
        </Stack>
    }
}
