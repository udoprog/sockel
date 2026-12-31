//! The Terminal page: a small made-up program that writes to it live, redrawing
//! its progress in place, and one that writes far more than a frame's worth;
//! then a toy shell the visitor types commands into.

use wasm_bindgen::{JsCast, closure::Closure};
use yew::prelude::*;

use sockel_yew023::{
    ActionGroup, Button, Gap, PromptLine, Stack, Terminal, TerminalHandle, terminal,
};

use super::leptos::terminal as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

pub const TITLE: &str = "Planting the garden";

/// The time between two writes of the program, in milliseconds.
const TICK: i32 = 60;

/// A terminal of either framework's crate.
pub trait Screen: Clone + 'static {
    fn write(&self, text: &str);
    fn clear(&self);
}

impl Screen for TerminalHandle {
    fn write(&self, text: &str) {
        TerminalHandle::write(self, text);
    }

    fn clear(&self) {
        TerminalHandle::clear(self);
    }
}

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub titled: bool,
    pub job: Job,
}

/// What the page's buttons ask for, numbered so that each is another.
#[derive(Clone, Copy, PartialEq)]
pub enum Job {
    /// The program's output, all at once.
    Written,
    Run(usize),
    Burst(usize),
    Clear(usize),
}

impl Job {
    /// Does it in `terminal`, giving back what stops it.
    pub fn start<S: Screen>(self, terminal: &S) -> Option<impl FnOnce() + use<S>> {
        let pieces = program();
        if self == Self::Written {
            for piece in pieces {
                terminal.write(&piece);
            }
            return None;
        }
        terminal.clear();
        match self {
            Self::Run(_) => {
                let terminal = terminal.clone();
                Some(ticks(TICK, move |n| {
                    pieces.get(n).map(|piece| terminal.write(piece)).is_some()
                }))
            }
            Self::Burst(_) => {
                for n in 1..=20_000 {
                    terminal.write(&format!("\x1b[36m{n:>6}\x1b[m a line of its own write\r\n"));
                }
                None
            }
            Self::Written | Self::Clear(_) => None,
        }
    }
}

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
pub fn ticks(ms: i32, f: impl Fn(usize) -> bool + 'static) -> impl FnOnce() {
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
    let framework = use_framework();
    let titled = use_state(|| true);
    let narrow = use_state(|| false);
    let job = use_state(|| Job::Written);
    let asked = use_mut_ref(|| 0);
    let ask = |kind: fn(usize) -> Job| {
        let (job, asked) = (job.clone(), asked.clone());
        Callback::from(move |_: MouseEvent| {
            let mut asked = asked.borrow_mut();
            *asked += 1;
            job.set(kind(*asked));
        })
    };

    let controls = html! {
        <>
            <Toggle label="title" value={*titled} on_change={bind(&titled)} />
            <Toggle label="narrow container" value={*narrow} on_change={bind(&narrow)} />
        </>
    };
    let (made, handle) = match framework {
        Framework::Yew023 => (
            "let terminal = use_memo((), |()| TerminalHandle::new(52, 10));",
            "&*terminal",
        ),
        Framework::Leptos08 => ("let terminal = TerminalHandle::new(52, 10);", "terminal"),
    };
    let code = snippet_in(
        framework,
        &[
            made.to_owned(),
            "terminal.write(\"\\r\\x1b[32m50%\\x1b[m\");".to_owned(),
        ],
        El::new("Terminal")
            .expr("handle", handle)
            .text_if(*titled, "title", TITLE),
    );

    let shown = Shown {
        titled: *titled,
        job: *job,
    };
    let sample = match framework {
        Framework::Yew023 => html! { <Program {shown} /> },
        Framework::Leptos08 => html! {
            <Island<Shown, ()> state={shown} on_event={Callback::noop()}
                view={leptos::program as fn(_, _) -> _} />
        },
    };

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
                    { sample }
                </div>
                <ActionGroup>
                    <Button onclick={ask(Job::Run)}>{ "Run it" }</Button>
                    <Button onclick={ask(Job::Burst)}>{ "Write 20,000 lines" }</Button>
                    <Button onclick={ask(Job::Clear)}>{ "Clear" }</Button>
                </ActionGroup>
                <span class={class::CONTROL_LABEL}>
                    { format!("terminal() → \"{}\"", terminal().to_string()) }
                </span>
            </Demo>
            <Shell />
        </Stack>
    }
}

#[derive(Properties, PartialEq)]
struct ProgramProps {
    shown: Shown,
}

/// The terminal the page's buttons write to.
#[function_component]
fn Program(props: &ProgramProps) -> Html {
    let Shown { titled, job } = props.shown;
    let handle = use_memo((), |()| TerminalHandle::new(52, 10));
    use_effect_with(job, {
        let handle = handle.clone();
        move |job| {
            let stop = job.start(&*handle);
            move || {
                if let Some(stop) = stop {
                    stop();
                }
            }
        }
    });
    html! { <Terminal handle={&*handle} title={titled.then_some(TITLE)} testid="terminal" /> }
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

/// The commands `word` may be, at the start of a line which goes on to it as
/// `before`.
pub fn commands(before: &str, word: &str) -> Vec<String> {
    if before.trim_start() != word {
        return Vec::new();
    }
    COMMANDS
        .iter()
        .filter(|command| command.starts_with(word))
        .map(|command| format!("{command} "))
        .collect()
}

/// Does the command `line`, the last of `lines`. How far it is to count.
pub fn execute(terminal: &impl Screen, line: &str, lines: &[String]) -> Option<usize> {
    let line = line.trim();
    let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
    let rest = rest.trim();
    match command {
        "" => {}
        "help" => terminal.write(HELP),
        "echo" => terminal.write(&format!("{rest}\r\n")),
        "upper" => terminal.write(&format!("{}\r\n", rest.to_uppercase())),
        "clear" | "cls" => terminal.clear(),
        "history" => {
            for (n, line) in lines.iter().enumerate() {
                terminal.write(&format!("{:>4}  {line}\r\n", n + 1));
            }
        }
        "count" => return Some(rest.parse::<usize>().unwrap_or(5).clamp(1, 20)),
        command => terminal.write(&format!(
            "\x1b[31m{command}: command not found\x1b[m (try help)\r\n"
        )),
    }
    None
}

/// Counts to `to` slowly, and calls `done`. What it returns stops it.
pub fn count<S: Screen, F: Fn() + 'static>(
    terminal: &S,
    to: usize,
    done: F,
) -> impl FnOnce() + use<S, F> {
    let terminal = terminal.clone();
    ticks(400, move |n| {
        let n = n.saturating_add(1);
        terminal.write(&format!("{n}\r\n"));
        if n >= to {
            done();
        }
        n < to
    })
}

/// `lines` and then `line`, unless it is blank or as the one before.
pub fn remember(lines: &[String], line: &str) -> Vec<String> {
    let mut lines = lines.to_vec();
    if !line.trim().is_empty() && lines.last().is_none_or(|last| *last != line) {
        lines.push(line.to_owned());
    }
    lines
}

pub const GREETING: &str = "Type \x1b[1mhelp\x1b[m for the commands.\r\n";

pub fn history() -> Vec<String> {
    vec!["echo hello".to_owned()]
}

/// The section of a toy shell, whose commands the visitor types.
#[function_component]
fn Shell() -> Html {
    let framework = use_framework();
    let windows = use_state(|| false);
    let narrow = use_state(|| false);

    let prompt = if *windows { WINDOWS } else { UNIX };
    let controls = html! {
        <>
            <Toggle label="Windows prompt" value={*windows} on_change={bind(&windows)} />
            <Toggle label="narrow container" value={*narrow} on_change={bind(&narrow)} />
        </>
    };
    let el = El::new("Terminal");
    let given = if *windows { WINDOWS } else { "$ " };
    let (lets, el) = match framework {
        Framework::Yew023 => (
            [
                "let terminal = use_memo((), |()| TerminalHandle::new(60, 12));",
                "let busy = use_state(|| false);",
            ],
            el.expr("handle", "&*terminal")
                .text("prompt", given)
                .expr("on_submit", "on_submit")
                .expr("busy", "*busy")
                .expr("on_interrupt", "on_interrupt")
                .expr("history", "(*history).clone()")
                .expr("on_complete", "Callback::from(commands)"),
        ),
        Framework::Leptos08 => (
            [
                "let terminal = TerminalHandle::new(60, 12);",
                "let busy = RwSignal::new(false);",
            ],
            el.expr("handle", "terminal")
                .text("prompt", given)
                .expr("on_submit", "on_submit")
                .expr("busy", "busy")
                .expr("on_interrupt", "on_interrupt")
                .expr("history", "history")
                .expr("on_complete", "commands"),
        ),
    };
    let code = snippet_in(framework, &lets.map(str::to_owned), el);
    let sample = match framework {
        Framework::Yew023 => html! { <YewShell {prompt} /> },
        Framework::Leptos08 => html! {
            <Island<&'static str, ()> state={prompt} on_event={Callback::noop()}
                view={leptos::shell as fn(_, _) -> _} />
        },
    };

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
                <div class={narrow.then_some(class::WIDTH_MEDIUM)}>{ sample }</div>
            </Demo>
        </>
    }
}

#[derive(Properties, PartialEq)]
struct YewShellProps {
    prompt: &'static str,
}

/// A toy shell: the visitor types commands at the prompt and the app writes
/// their output.
#[function_component]
fn YewShell(props: &YewShellProps) -> Html {
    let busy = use_state(|| false);
    // The lines typed, kept by the app as it might keep them across visits.
    let lines = use_state(history);
    // Stops the count that is running.
    let stop = use_mut_ref(|| None::<Box<dyn FnOnce()>>);
    let handle = use_memo((), |()| {
        let handle = TerminalHandle::new(60, 12);
        handle.write(GREETING);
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
        let lines = lines.clone();
        Callback::from(move |line: String| {
            let now = remember(&lines, &line);
            if let Some(to) = execute(&handle, &line, &now) {
                busy.set(true);
                let busy = busy.clone();
                let counting = count(&handle, to, move || busy.set(false));
                if let Some(old) = stop.borrow_mut().replace(Box::new(counting)) {
                    old();
                }
            }
            lines.set(now);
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
    let on_complete = Callback::from(|line: PromptLine| commands(line.before(), line.word()));
    let history: Vec<AttrValue> = lines.iter().cloned().map(AttrValue::from).collect();

    html! {
        <Terminal handle={&*handle} prompt={props.prompt} busy={*busy} {on_submit} {on_interrupt}
            {history} {on_complete} title="Shell" testid="shell" />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_the_command() {
        assert_eq!(commands("co", "co"), ["count "]);
        assert_eq!(commands("  c", "c"), ["clear ", "cls ", "count "]);
        assert_eq!(commands("echo co", "co"), Vec::<String>::new());
    }
}
