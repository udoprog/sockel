//! The Terminal page: a small made-up program that writes to it live, redrawing
//! its progress in place, and one that writes far more than a frame's worth;
//! then a toy shell the visitor types commands into.

use wasm_bindgen::{JsCast, closure::Closure};
use yew::prelude::*;

use sockel_yew023::{
    ActionGroup, Button, Gap, PromptLine, Stack, Terminal, TerminalHandle, terminal,
};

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

/// Calls `f` with 0, 1, 2 and so on every `ms` until it returns false. What it
/// returns stops it.
fn ticks(ms: i32, f: impl Fn(usize) -> bool + 'static) -> impl FnOnce() {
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
            ms,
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
                ticks(TICK, move |n| {
                    pieces.get(n).map(|piece| handle.write(piece)).is_some()
                })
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
                   keeps no scrollback. Without a `prompt` it takes no keys and new output is not \
                   announced. The colours are the app's `--terminal-*` ones. To play a recording, \
                   use `CastPlayer`.") }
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
            <Shell />
        </Stack>
    }
}

const UNIX: &str = "\x1b[1;32mguest@garden\x1b[m:\x1b[1;34m~\x1b[m$ ";
const WINDOWS: &str = "C:\\Users\\guest> ";

const HELP: &str = "\x1b[1mecho\x1b[m TEXT    writes the text\r\n\
    \x1b[1mupper\x1b[m TEXT   writes it in capitals\r\n\
    \x1b[1mcount\x1b[m [N]    counts to N slowly (Ctrl+C stops it)\r\n\
    \x1b[1mhistory\x1b[m      the lines typed before (Up and Down)\r\n\
    \x1b[1mclear\x1b[m        empties the screen (or Ctrl+L)\r\n\
    \x1b[1mhelp\x1b[m         this; Tab completes a command\r\n";

const COMMANDS: [&str; 7] = ["clear", "cls", "count", "echo", "help", "history", "upper"];

/// The commands the word at the start of the line may be.
fn commands(line: PromptLine) -> Vec<String> {
    let word = line.word();
    if line.before().trim_start() != word {
        return Vec::new();
    }
    COMMANDS
        .iter()
        .filter(|command| command.starts_with(word))
        .map(|command| format!("{command} "))
        .collect()
}

/// A toy shell: the visitor types commands at the prompt and the app writes
/// their output.
#[function_component]
fn Shell() -> Html {
    let windows = use_state(|| false);
    let narrow = use_state(|| false);
    let busy = use_state(|| false);
    // The lines typed, kept by the app as it might keep them across visits.
    let history = use_state(|| vec![AttrValue::from("echo hello")]);
    // Stops the count that is running.
    let stop = use_mut_ref(|| None::<Box<dyn FnOnce()>>);
    let handle = use_memo((), |()| {
        let handle = TerminalHandle::new(60, 12);
        handle.write("Type \x1b[1mhelp\x1b[m for the commands.\r\n");
        handle
    });

    use_effect_with((), {
        let stop = stop.clone();
        move |()| {
            move || {
                if let Some(stop) = stop.borrow_mut().take() {
                    stop();
                }
            }
        }
    });

    let on_submit = {
        let (handle, busy, stop) = ((*handle).clone(), busy.clone(), stop.clone());
        let history = history.clone();
        Callback::from(move |line: String| {
            let mut lines = (*history).clone();
            if !line.trim().is_empty() && lines.last().is_none_or(|last| *last != line) {
                lines.push(line.clone().into());
            }
            let line = line.trim();
            let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
            let rest = rest.trim();
            match command {
                "" => {}
                "help" => handle.write(HELP),
                "echo" => handle.write(&format!("{rest}\r\n")),
                "upper" => handle.write(&format!("{}\r\n", rest.to_uppercase())),
                "clear" | "cls" => handle.clear(),
                "history" => {
                    for (n, line) in lines.iter().enumerate() {
                        handle.write(&format!("{:>4}  {line}\r\n", n + 1));
                    }
                }
                "count" => {
                    let to = rest.parse::<usize>().unwrap_or(5).clamp(1, 20);
                    busy.set(true);
                    let (handle, busy) = (handle.clone(), busy.clone());
                    let count = ticks(400, move |n| {
                        let n = n.saturating_add(1);
                        handle.write(&format!("{n}\r\n"));
                        if n >= to {
                            busy.set(false);
                        }
                        n < to
                    });
                    if let Some(old) = stop.borrow_mut().replace(Box::new(count)) {
                        old();
                    }
                }
                command => handle.write(&format!(
                    "\x1b[31m{command}: command not found\x1b[m (try help)\r\n"
                )),
            }
            history.set(lines);
        })
    };
    let on_interrupt = {
        let (handle, busy, stop) = ((*handle).clone(), busy.clone(), stop.clone());
        Callback::from(move |()| {
            if let Some(stop) = stop.borrow_mut().take() {
                stop();
            }
            handle.write("^C\r\n");
            busy.set(false);
        })
    };

    let prompt = if *windows { WINDOWS } else { UNIX };
    let controls = html! {
        <>
            <Toggle label="Windows prompt" value={*windows} on_change={bind(&windows)} />
            <Toggle label="narrow container" value={*narrow} on_change={bind(&narrow)} />
        </>
    };
    let code = snippet(
        &[
            "let terminal = use_memo((), |()| TerminalHandle::new(60, 12));".to_owned(),
            "let busy = use_state(|| false);".to_owned(),
        ],
        El::new("Terminal")
            .expr("handle", "&*terminal")
            .text("prompt", if *windows { WINDOWS } else { "$ " })
            .expr("on_submit", "on_submit")
            .expr("busy", "*busy")
            .expr("on_interrupt", "on_interrupt")
            .expr("history", "(*history).clone()")
            .expr("on_complete", "Callback::from(commands)"),
    );

    html! {
        <>
            <p class={class::PROSE}>
                { prose("Give it a `prompt` and it takes a line typed after it, as a shell does: \
                   clicking it focuses it, and on a phone the on-screen keyboard comes up. The \
                   line is edited with the arrow keys, Home and End, Backspace and Delete, and \
                   Ctrl+A, E, U, K and W, and holds what fits on the screen. Enter writes the \
                   prompt and the line to the terminal and passes the line to `on_submit`, where \
                   the app writes its output; the prompt comes back after it. While `busy`, \
                   there is no prompt, typing is dropped, and Ctrl+C calls `on_interrupt`; \
                   otherwise Ctrl+C drops the line. Up and Down step through the lines submitted \
                   before, which `history` can give, such as those the app kept from an earlier \
                   visit. Tab asks `on_complete` for the candidates for the word before the \
                   caret, given a `PromptLine`: one replaces the word, several extend it as far \
                   as they agree, and a second Tab lists them below the line. As Tab stays in the \
                   terminal, Escape and then Tab moves the focus on, and Shift+Tab moves it back. \
                   Ctrl+L clears the screen and keeps the line. Pasted lines are submitted one at \
                   a time, each waiting while `busy`. Each submitted line is announced politely \
                   with its output, as far as it is on the screen once the prompt is back, and so \
                   are listed candidates. The input is labelled from the catalog, or by \
                   `input_label`. Try `help`, `co` and Tab, `count 10`, or a command that does \
                   not exist.") }
            </p>
            <Demo {controls} {code}>
                <div class={narrow.then_some(class::WIDTH_MEDIUM)}>
                    <Terminal handle={&*handle} {prompt} busy={*busy} {on_submit} {on_interrupt}
                        history={(*history).clone()} on_complete={Callback::from(commands)}
                        title="Shell" testid="shell" />
                </div>
            </Demo>
        </>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_the_command() {
        assert_eq!(commands(PromptLine::new("co", 2)), ["count "]);
        assert_eq!(
            commands(PromptLine::new("  c x", 3)),
            ["clear ", "cls ", "count "]
        );
        assert_eq!(
            commands(PromptLine::new("echo co", 7)),
            Vec::<String>::new()
        );
    }
}
