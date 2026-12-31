//! Terminal: a terminal's screen the app writes to as it runs
//! (`style/_terminal.scss`).

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

use avt::{Anchor, Position};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use yew::html::ImplicitClone;
use yew::prelude::*;

use crate::class;
use crate::l10n::{id, label, use_translator};
use crate::terminal_line::{self, Edit, History, Key, Line, Mods, Pasted, Room, Tab, columns};
use crate::terminal_screen::{Emulator, Run, Size, Work};
use crate::terminal_window::{Rows, Screen, Window, replace};
use crate::timer::Frame;

/// The work done in one animation frame: over a hundred kilobytes of ordinary
/// output in a few milliseconds, some tens for output made to be slow.
const FRAME: u64 = 5_000_000;

/// The most output that waits to be drawn, in bytes, and how much of it is
/// kept once there is more.
const WAITING: usize = 4 << 20;
const KEPT: usize = WAITING / 2;

/// Ends an escape sequence cut short, and the look of text before it.
const RESET: &str = "\x18\x1b[m";

/// A terminal an app writes to and a [`Terminal`] draws. Clones are the same
/// terminal, so one can be kept wherever output comes from, and written to
/// before the [`Terminal`] is mounted and after it is gone.
///
/// The text is what a program prints: ANSI escape sequences colour it and move
/// the cursor, `\r` goes back to the line's start, and lines end with `\r\n`,
/// as a bare `\n` only moves down.
///
/// Output is drawn in the next animation frame, however many writes it came
/// in. More than a frame has time for is drawn over the next ones, so a burst
/// is late rather than holding up the page. What waits, also while nothing is
/// mounted or the tab is hidden, is held to 4 MB: past that the oldest of it is
/// dropped, and at least about the last 2 MB are kept.
///
/// ```
/// use sockel_yew023::TerminalHandle;
///
/// let terminal = TerminalHandle::new(80, 24);
/// terminal.write("Building\r\n");
/// for percent in [10, 50, 100] {
///     terminal.write(&format!("\r\x1b[32m{percent:3}%\x1b[m"));
/// }
/// ```
#[derive(Clone)]
pub struct TerminalHandle(Rc<Shared>);

struct Shared {
    size: Size,
    state: RefCell<State>,
}

struct State {
    emulator: Option<Emulator>,
    /// Written and not yet fed to the emulator.
    waiting: String,
    views: Vec<Weak<View>>,
    /// The prompt while the app takes a line, none while it is busy.
    prompt: Option<Prompt>,
    /// The line last submitted, told with its output once the prompt is back.
    submitted: Option<Submitted>,
    heard: Heard,
    history: History,
    pasted: Pasted,
}

/// The prompt and the line typed after it.
struct Prompt {
    text: String,
    line: Line,
    /// Where it starts on the screen, while it is there.
    start: Option<Anchor>,
    /// Whether the screen shows the line as it is.
    drawn: bool,
    /// Whether the last key was a Tab that left candidates to list.
    tabbed: bool,
}

struct Submitted {
    line: String,
    /// Where its output starts, when it was written at once.
    output: Option<Anchor>,
}

/// What assistive technology was last told, and how many times it was told.
#[derive(Clone, Default, PartialEq)]
struct Heard {
    count: u64,
    text: AttrValue,
}

impl Prompt {
    fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            line: Line::default(),
            start: None,
            drawn: false,
            tabbed: false,
        }
    }

    /// Takes it off the screen, the cursor left where it started.
    fn erase(&mut self, terminal: &mut avt::Terminal) {
        self.drawn = false;
        if let Some(start) = self.start.take().and_then(|start| terminal.resolve(&start)) {
            move_to(terminal, start);
            terminal.feed("\x1b[J");
        }
    }

    /// Draws it again where the cursor is, as a shell's line editor does, so
    /// that the cursor is its caret and its rows wrap and scroll as output
    /// does.
    fn draw(&mut self, terminal: &mut avt::Terminal) {
        self.erase(terminal);
        let (cols, _) = terminal.size();
        // Past the last column the cursor waits to wrap.
        if terminal.cursor().col >= cols {
            terminal.feed("\r\n");
        }
        let start = terminal.anchor_at_cursor();
        terminal.feed(self.text.as_str());
        terminal.feed(self.line.before().as_str());
        let composing = self.line.composing();
        if !composing.is_empty() {
            terminal.feed(format!("\x1b[4m{composing}\x1b[24m").as_str());
        }
        let after = self.line.after();
        if !after.is_empty() {
            let caret = terminal.anchor_at_cursor();
            terminal.feed(after.as_str());
            if let Some(mut caret) = terminal.resolve(&caret) {
                // At a row's end, the caret is at the next one's start.
                if caret.col >= cols {
                    caret.col = 0;
                    caret.row = caret.row.saturating_add(1);
                }
                move_to(terminal, caret);
            }
        }
        self.start = Some(start);
        self.drawn = true;
    }
}

impl Submitted {
    /// The line and its output, up to the prompt at `prompt`.
    fn said(self, terminal: &avt::Terminal, prompt: Option<Position>) -> String {
        let output = match (self.output, prompt) {
            (Some(output), Some(prompt)) => {
                let from = terminal
                    .resolve(&output)
                    .and_then(|from| usize::try_from(from.row).ok())
                    // Scrolled off: what is still on the screen.
                    .unwrap_or(0);
                text_between(terminal, from, prompt)
            }
            _ => String::new(),
        };
        [self.line.trim(), output.trim()]
            .into_iter()
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Writes `text` where the prompt is, which is drawn again after it. Where
/// the text's end is, when it was written at once.
fn above(
    emulator: &mut Option<Emulator>,
    waiting: &mut String,
    prompt: &mut Prompt,
    text: &str,
) -> Option<Anchor> {
    prompt.drawn = false;
    match emulator {
        // In the same place as it is drawn, so that what follows can be told
        // apart.
        Some(emulator) if waiting.is_empty() => {
            prompt.erase(&mut emulator.terminal);
            emulator.terminal.feed(text);
            Some(emulator.terminal.anchor_at_cursor())
        }
        _ => {
            push(waiting, text);
            None
        }
    }
}

fn move_to(terminal: &mut avt::Terminal, at: Position) {
    if let Ok(row) = usize::try_from(at.row) {
        let (row, col) = (row.saturating_add(1), at.col.saturating_add(1));
        terminal.feed(format!("\x1b[{row};{col}H").as_str());
    }
}

/// The text on the screen's rows from `from` to just before `to`.
fn text_between(terminal: &avt::Terminal, from: usize, to: Position) -> String {
    let Ok(last) = usize::try_from(to.row) else {
        return String::new();
    };
    let rows = terminal.screen().visible_rows().enumerate();
    let rows = rows.skip(from).take_while(|&(n, _)| n <= last);
    let rows: Vec<String> = rows
        .map(|(n, row)| {
            let cells = row.cells().iter().enumerate();
            let text: String = cells
                .filter(|&(col, cell)| cell.width() > 0 && (n < last || col < to.col))
                .map(|(_, cell)| cell.char())
                .collect();
            text.trim_end().to_owned()
        })
        .collect();
    rows.join("\n")
}

/// A mounted [`Terminal`]'s end of the handle, for as long as it keeps it.
struct View {
    /// It will draw what is written until then, so it needs no telling.
    asked: Cell<bool>,
    tell: Callback<()>,
}

impl TerminalHandle {
    /// An empty terminal of `cols` columns and `rows` rows, each at least one
    /// and held to 1000 columns and 500 rows.
    pub fn new(cols: u16, rows: u16) -> Self {
        let size = Size::held(cols.into(), rows.into());
        Self(Rc::new(Shared {
            size,
            state: RefCell::new(State {
                emulator: Emulator::new(size, Work(0)),
                waiting: String::new(),
                views: Vec::new(),
                prompt: None,
                submitted: None,
                heard: Heard::default(),
                history: History::default(),
                pasted: Pasted::default(),
            }),
        }))
    }

    /// Writes `text` where the cursor is. It may end anywhere, also inside an
    /// escape sequence the next write goes on with.
    pub fn write(&self, text: &str) {
        if !text.is_empty() {
            push(&mut self.0.state.borrow_mut().waiting, text);
            self.ask();
        }
    }

    /// Empties the terminal for a new run, with its cursor, colours and modes
    /// as they were at first. Output still waiting to be drawn is dropped.
    pub fn clear(&self) {
        {
            let mut state = self.0.state.borrow_mut();
            state.emulator = Emulator::new(self.0.size, Work(0));
            state.waiting = String::new();
            if let Some(prompt) = &mut state.prompt {
                prompt.start = None;
                prompt.drawn = false;
            }
        }
        self.ask();
    }

    /// Shows the prompt `text` after the output, or takes it away.
    fn prompt(&self, text: Option<&str>) {
        {
            let State {
                emulator, prompt, ..
            } = &mut *self.0.state.borrow_mut();
            match (prompt.as_mut(), text) {
                (Some(prompt), Some(text)) if prompt.text == text => return,
                (Some(prompt), Some(text)) => {
                    text.clone_into(&mut prompt.text);
                    prompt.drawn = false;
                }
                (None, Some(text)) => *prompt = Some(Prompt::new(text)),
                (None, None) => return,
                (Some(shown), None) => {
                    if let Some(emulator) = emulator {
                        shown.erase(&mut emulator.terminal);
                    }
                    *prompt = None;
                }
            }
        }
        self.ask();
    }

    /// Changes the line at the prompt with `f`, if there is one.
    fn change(&self, f: impl FnOnce(&mut Line, &mut History, Room<'_>)) {
        {
            let State {
                prompt, history, ..
            } = &mut *self.0.state.borrow_mut();
            let Some(prompt) = prompt else {
                return;
            };
            let room = Room {
                cols: self.0.size.cols,
                rows: self.0.size.rows,
                prompt: &prompt.text,
            };
            f(&mut prompt.line, history, room);
            prompt.drawn = false;
            prompt.tabbed = false;
        }
        self.ask();
    }

    /// Edits the line at the prompt, if there is one.
    fn edit(&self, edit: Edit) {
        self.change(|line, _, room| line.edit(edit, room));
    }

    /// Shows the line submitted before the one at the prompt, or after it.
    fn step(&self, older: bool) {
        self.change(|line, history, room| {
            if older {
                history.older(line, room);
            } else {
                history.newer(line, room);
            }
        });
    }

    /// Starts the history over with `lines`, oldest first.
    fn seed<'a>(&self, lines: impl IntoIterator<Item = &'a str>) {
        self.0.state.borrow_mut().history.seed(lines);
    }

    /// The line at the prompt, for completing it.
    fn completion(&self) -> Option<PromptLine> {
        let state = self.0.state.borrow();
        let line = &state.prompt.as_ref()?.line;
        Some(PromptLine::new(line.text(), line.caret()))
    }

    /// Completes the word before the caret from `candidates`; when a Tab
    /// before left them ambiguous, they are listed below the line.
    fn complete(&self, candidates: Vec<String>) {
        {
            let State {
                emulator,
                waiting,
                prompt,
                heard,
                ..
            } = &mut *self.0.state.borrow_mut();
            let Some(prompt) = prompt else {
                return;
            };
            let room = Room {
                cols: self.0.size.cols,
                rows: self.0.size.rows,
                prompt: &prompt.text,
            };
            let tab = prompt.line.complete(candidates, prompt.tabbed, room);
            prompt.drawn = false;
            prompt.tabbed = matches!(tab, Tab::Extended | Tab::Ambiguous | Tab::List(_));
            if let Tab::List(candidates) = tab {
                let shown: Vec<String> = candidates
                    .iter()
                    .map(|candidate| candidate.trim_end().to_owned())
                    .collect();
                let cols = usize::from(self.0.size.cols);
                let text = format!(
                    "{}{}\r\n{}",
                    prompt.text,
                    prompt.line.text(),
                    columns(&shown, cols)
                );
                above(emulator, waiting, prompt, &text);
                heard.count = heard.count.wrapping_add(1);
                heard.text = shown.join("\n").into();
            }
        }
        self.ask();
    }

    /// Takes in pasted text, whose lines are submitted one at a time.
    fn paste(&self, text: &str) {
        self.0.state.borrow_mut().pasted.add(text);
    }

    /// Whether pasted lines wait.
    fn pasting(&self) -> bool {
        !self.0.state.borrow().pasted.is_empty()
    }

    /// Drops the pasted lines that wait, as Ctrl+C does.
    fn flush(&self) {
        self.0.state.borrow_mut().pasted.clear();
    }

    /// Types the next pasted line at the prompt, and submits it if it is
    /// ended. The line submitted.
    fn feed(&self) -> Option<String> {
        let (text, ended) = {
            let mut state = self.0.state.borrow_mut();
            state.prompt.as_ref()?;
            state.pasted.next()?
        };
        self.edit(Edit::Insert(text));
        if ended { self.submit() } else { None }
    }

    /// Ends the line at the prompt: it is written after the prompt, the
    /// output to come after it, kept in the history, and the prompt starts
    /// over. The line ended.
    fn submit(&self) -> Option<String> {
        self.end_line("\r\n", true)
    }

    /// Drops the line at the prompt, as a shell does on Ctrl+C.
    fn cancel(&self) {
        self.end_line("^C\r\n", false);
    }

    fn end_line(&self, end: &str, submit: bool) -> Option<String> {
        let line = {
            let State {
                emulator,
                waiting,
                prompt,
                submitted,
                history,
                ..
            } = &mut *self.0.state.borrow_mut();
            let prompt = prompt.as_mut()?;
            let line = prompt.line.take();
            prompt.tabbed = false;
            let echo = format!("{}{line}{end}", prompt.text);
            let output = above(emulator, waiting, prompt, &echo);
            if submit {
                history.add(&line);
            } else {
                history.reset();
            }
            *submitted = submit.then(|| Submitted {
                line: line.clone(),
                output,
            });
            line
        };
        self.ask();
        Some(line)
    }

    fn heard(&self) -> Heard {
        self.0.state.borrow().heard.clone()
    }

    /// Has the views draw that are not about to.
    fn ask(&self) {
        let views: Vec<_> = self
            .0
            .state
            .borrow()
            .views
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|view| !view.asked.replace(true))
            .collect();
        for view in views {
            view.tell.emit(());
        }
    }

    /// A view that is asked already: it is told of nothing until it draws.
    fn view(&self, tell: Callback<()>) -> Rc<View> {
        let view = Rc::new(View {
            asked: Cell::new(true),
            tell,
        });
        let views = &mut self.0.state.borrow_mut().views;
        views.retain(|view| view.strong_count() > 0);
        views.push(Rc::downgrade(&view));
        view
    }

    /// Feeds the emulator what waits, as far as a frame's work goes, and
    /// then the prompt. Whether some still waits.
    fn advance(&self) -> bool {
        let State {
            emulator,
            waiting,
            prompt,
            submitted,
            heard,
            ..
        } = &mut *self.0.state.borrow_mut();
        let Some(emulator) = emulator else {
            return false;
        };
        if !waiting.is_empty() {
            // Output goes where the prompt was, which comes back after it.
            if let Some(prompt) = prompt {
                prompt.erase(&mut emulator.terminal);
            }
            emulator.work = Work(FRAME);
            *waiting = emulator.feed(waiting).to_owned();
        }
        if waiting.is_empty()
            && let Some(prompt) = prompt
            && !prompt.drawn
        {
            let terminal = &mut emulator.terminal;
            prompt.draw(terminal);
            if let Some(submitted) = submitted.take() {
                let start = prompt
                    .start
                    .as_ref()
                    .and_then(|start| terminal.resolve(start));
                let text = submitted.said(terminal, start);
                if !text.is_empty() {
                    heard.count = heard.count.wrapping_add(1);
                    heard.text = text.into();
                }
            }
        }
        !waiting.is_empty()
    }

    fn rows(&self) -> Vec<Vec<Run>> {
        let state = self.0.state.borrow();
        state
            .emulator
            .as_ref()
            .map_or_else(Vec::new, Emulator::rows)
    }
}

impl PartialEq for TerminalHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for TerminalHandle {}

impl ImplicitClone for TerminalHandle {}

impl fmt::Debug for TerminalHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Size { cols, rows } = self.0.size;
        f.debug_struct(stringify!(TerminalHandle))
            .field("cols", &cols)
            .field("rows", &rows)
            .finish_non_exhaustive()
    }
}

/// Adds `text` to what waits, dropping the oldest of both where it is too much.
/// It drops half at a time, so that a full queue does not move at each write.
fn push(waiting: &mut String, text: &str) {
    if waiting.len().saturating_add(text.len()) <= WAITING {
        waiting.push_str(text);
        return;
    }
    let mut kept = String::from(RESET);
    match KEPT.checked_sub(text.len()) {
        Some(room) => {
            kept.push_str(latest(waiting, room));
            kept.push_str(text);
        }
        None => kept.push_str(latest(text, KEPT)),
    }
    *waiting = kept;
}

/// The end of `text`, at most `most` bytes of it, from a line's end or an
/// escape sequence's start if there is one.
fn latest(text: &str, most: usize) -> &str {
    let from = text.len().saturating_sub(most);
    let end = (from..=text.len())
        .find_map(|from| text.get(from..))
        .unwrap_or_default();
    end.find(['\n', '\r', '\x1b'])
        .and_then(|from| end.get(from..))
        .unwrap_or(end)
}

/// The line at a [`Terminal`]'s prompt when Tab is pressed, for the app to
/// give the candidates for the word before the caret.
///
/// ```
/// use sockel_yew023::PromptLine;
///
/// let line = PromptLine::new("cat do x", 6);
/// assert_eq!(line.before(), "cat do");
/// assert_eq!(line.word(), "do");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PromptLine {
    pub line: String,
    /// Where the caret is, in chars from the line's start.
    pub caret: usize,
}

impl PromptLine {
    /// The line `line` with the caret `caret` chars into it, held to its end.
    /// For testing a completion function.
    pub fn new(line: impl Into<String>, caret: usize) -> Self {
        let line = line.into();
        let caret = caret.min(line.chars().count());
        Self { line, caret }
    }

    /// The line up to the caret.
    pub fn before(&self) -> &str {
        let end = self
            .line
            .char_indices()
            .nth(self.caret)
            .map_or(self.line.len(), |(at, _)| at);
        self.line.get(..end).unwrap_or(&self.line)
    }

    /// The word before the caret, from the whitespace before it: what a
    /// candidate replaces.
    pub fn word(&self) -> &str {
        let before = self.before();
        before.rsplit(char::is_whitespace).next().unwrap_or(before)
    }
}

#[derive(Properties, PartialEq)]
pub struct TerminalProps {
    /// The terminal drawn, which the app writes to.
    pub handle: TerminalHandle,
    /// The title bar's text.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// The window's accessible name, else its title, else the catalog's.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// The prompt a line is typed after, such as `"$ "`, which may be
    /// coloured with ANSI escape sequences. Without it the terminal takes no
    /// keys.
    #[prop_or_default]
    pub prompt: Option<AttrValue>,
    /// A line typed at the prompt, once Enter is pressed. The prompt and the
    /// line are written to the terminal first, so its output follows them.
    #[prop_or_default]
    pub on_submit: Callback<String>,
    /// While the app works on a line: the prompt is gone and what is typed
    /// is dropped.
    #[prop_or_default]
    pub busy: bool,
    /// Ctrl+C while busy, to stop the work.
    #[prop_or_default]
    pub on_interrupt: Callback<()>,
    /// Lines submitted before, oldest first, which Up and Down step through,
    /// such as those an app kept from `on_submit` to keep them across
    /// visits. Given, the history starts over with them, and again when they
    /// change.
    #[prop_or_default]
    pub history: Vec<AttrValue>,
    /// The candidates for the word before the caret, when Tab is pressed.
    /// A candidate may end with a space, to go on to the next word as a shell
    /// does after a command but not after a directory. Without it, Tab does
    /// nothing.
    #[prop_or_default]
    pub on_complete: Option<Callback<PromptLine, Vec<String>>>,
    /// The accessible name of the input a line is typed in, else the
    /// catalog's.
    #[prop_or_default]
    pub input_label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A terminal's classes.
pub fn terminal() -> Classes {
    classes!(class::TERMINAL)
}

/// A terminal's window over the screen of a [`TerminalHandle`], as text that
/// can be selected. It keeps no lines scrolled off. It has the size the handle
/// was made with, so the page holds still while the app writes, and its type
/// shrinks to fit a narrower container.
///
/// Given a `prompt`, it takes a line typed after it, as a shell does: clicking
/// it focuses it, and an on-screen keyboard comes up on a phone. The line is
/// edited with Left and Right, Home and End, Backspace and Delete, Ctrl+A, E,
/// U, K and W, and Alt+Backspace; Enter submits it and Ctrl+C drops it, or
/// stops the work while `busy`. The line holds what fits on the screen with
/// the prompt. Up and Down step through the lines submitted before (the last
/// 500, blank lines and repeats left out). Tab completes the word before the
/// caret from `on_complete`'s candidates: one replaces it, several extend it
/// as far as they agree, and a second Tab lists them below the line. Ctrl+L
/// clears the screen. Pasted lines are submitted one at a time, each waiting
/// while `busy`, and the last is left to edit unless a line break ends it.
///
/// As Tab stays in the terminal, Escape and then Tab moves the focus on, and
/// Shift+Tab moves it back.
///
/// Output-only, assistive technology is not told of it: say what matters,
/// such as that a run is over, in the app's own words. With a prompt, each
/// submitted line is told politely together with its output, as far as it is
/// on the screen once the prompt is back.
#[function_component]
pub fn Terminal(props: &TerminalProps) -> Html {
    let phrases = use_translator();
    let node = use_node_ref();
    let TerminalProps {
        handle,
        title,
        prompt,
        ..
    } = props;
    let name = props.label.clone().or_else(|| title.clone());

    let onclick = prompt.is_some().then(|| {
        let node = node.clone();
        Callback::from(move |_: MouseEvent| {
            // Not while text is selected, which focusing would lose.
            if !selecting()
                && let Some(input) = node.cast::<web_sys::HtmlElement>()
            {
                _ = input.focus();
            }
        })
    });
    let input = prompt.as_ref().map(|prompt| {
        html! {
            <Input {handle} {prompt} busy={props.busy} on_submit={&props.on_submit}
                on_interrupt={&props.on_interrupt} history={props.history.clone()}
                on_complete={props.on_complete.clone()} {node}
                label={label(&phrases, &props.input_label, id!("sockel-terminal-input-label"))} />
        }
    });

    html! {
        <Window class={classes!(terminal(), props.class.clone())} size={handle.0.size} {title}
            label={label(&phrases, &name, id!("sockel-terminal-label"))} testid={&props.testid}
            {onclick}>
            <Live {handle} heard={prompt.is_some()} />
            { input }
        </Window>
    }
}

/// Whether text on the page is selected.
fn selecting() -> bool {
    web_sys::window()
        .and_then(|window| window.get_selection().ok().flatten())
        .is_some_and(|selection| !selection.is_collapsed())
}

#[derive(Properties, PartialEq)]
struct InputProps {
    handle: TerminalHandle,
    prompt: AttrValue,
    busy: bool,
    on_submit: Callback<String>,
    on_interrupt: Callback<()>,
    history: Vec<AttrValue>,
    on_complete: Option<Callback<PromptLine, Vec<String>>>,
    label: AttrValue,
    node: NodeRef,
}

/// The input keys are typed in, unseen over the window: what is typed is
/// taken out of it at once, and drawn at the prompt.
#[function_component]
fn Input(props: &InputProps) -> Html {
    let InputProps {
        handle,
        prompt,
        busy,
        node,
        ..
    } = props;

    let act = Act {
        handle: handle.clone(),
        busy: *busy,
        on_submit: props.on_submit.clone(),
        on_interrupt: props.on_interrupt.clone(),
        on_complete: props.on_complete.clone(),
    };
    let keys = use_memo((), {
        let act = act.clone();
        |()| Keys {
            act: RefCell::new(act),
            next: RefCell::new(None),
            ran: RefCell::new(None),
        }
    });
    *keys.act.borrow_mut() = act;

    // Gone, it takes the prompt with it. Only then: the line typed is kept
    // when the prompt's text changes.
    use_effect_with(handle.clone(), |handle| {
        let handle = handle.clone();
        move || handle.prompt(None)
    });
    use_effect_with((handle.clone(), prompt.clone(), *busy), {
        let keys = keys.clone();
        move |(handle, prompt, busy)| {
            handle.prompt((!busy).then_some(prompt.as_str()));
            if !busy {
                // Pasted lines that waited go on.
                keys.later();
            }
        }
    });
    use_effect_with(
        (handle.clone(), props.history.clone()),
        |(handle, history)| {
            if !history.is_empty() {
                handle.seed(history.iter().map(AttrValue::as_str));
            }
        },
    );

    // Events yew has no listener for.
    use_effect_with(node.clone(), {
        let keys = keys.clone();
        move |node| {
            let input = node.cast::<web_sys::HtmlTextAreaElement>();
            let listeners = input.map(|input| {
                let ended = {
                    let (input, keys) = (input.clone(), keys.clone());
                    move |_: web_sys::Event| {
                        let text = input.value();
                        input.set_value("");
                        keys.key(Key::Edit(Edit::Insert(text)));
                    }
                };
                let before = move |event: web_sys::Event| {
                    let Some(event) = event.dyn_ref::<InputEvent>() else {
                        return;
                    };
                    if !event.is_composing()
                        && let Some(key) = terminal_line::input(&event.input_type())
                    {
                        event.prevent_default();
                        keys.key(key);
                    }
                };
                [
                    Listener::new(&input, "compositionend", ended),
                    Listener::new(&input, "beforeinput", before),
                ]
            });
            move || drop(listeners)
        }
    });

    // Escape lets the Tab after it move the focus on.
    let escaped = use_mut_ref(|| false);
    let onkeydown = {
        let keys = keys.clone();
        move |event: KeyboardEvent| {
            if event.is_composing() || event.default_prevented() {
                return;
            }
            let name = event.key();
            let escaped = std::mem::replace(&mut *escaped.borrow_mut(), name == "Escape");
            let mods = Mods {
                ctrl: event.ctrl_key(),
                alt: event.alt_key(),
                meta: event.meta_key(),
                shift: event.shift_key(),
            };
            let Some(key) = terminal_line::key(&name, &event.code(), mods) else {
                return;
            };
            // Ctrl+C copies what is selected.
            if (key == Key::Cancel && selecting()) || (key == Key::Complete && escaped) {
                return;
            }
            event.prevent_default();
            keys.key(key);
        }
    };
    let oninput = {
        let node = node.clone();
        move |event: InputEvent| {
            let Some(input) = node.cast::<web_sys::HtmlTextAreaElement>() else {
                return;
            };
            let text = input.value();
            if event.is_composing() {
                keys.key(Key::Edit(Edit::Compose(text)));
            } else {
                input.set_value("");
                keys.key(Key::Edit(Edit::Insert(text)));
            }
        }
    };

    html! {
        <textarea ref={node} class={class::TERMINAL_INPUT} aria-label={&props.label} rows="1"
            autocapitalize="off" autocomplete="off" autocorrect="off" spellcheck="false"
            {onkeydown} {oninput} />
    }
}

/// What the keys act on: the latest props.
#[derive(Clone)]
struct Act {
    handle: TerminalHandle,
    busy: bool,
    on_submit: Callback<String>,
    on_interrupt: Callback<()>,
    on_complete: Option<Callback<PromptLine, Vec<String>>>,
}

/// Acts on the keys typed, and feeds pasted lines to the prompt a frame
/// apart, so that an app can be busy with one before the next.
struct Keys {
    act: RefCell<Act>,
    /// The frame the next pasted line goes in.
    next: RefCell<Option<Frame>>,
    /// The frame that ran last, which may not be dropped inside its own
    /// callback.
    ran: RefCell<Option<Frame>>,
}

impl Keys {
    fn act(&self) -> Act {
        self.act.borrow().clone()
    }

    fn key(self: &Rc<Self>, key: Key) {
        let Act {
            handle,
            busy,
            on_submit,
            on_interrupt,
            on_complete,
        } = self.act();
        match key {
            Key::Cancel => {
                handle.flush();
                if busy {
                    on_interrupt.emit(());
                } else {
                    handle.cancel();
                }
            }
            // Dropped until the prompt is back.
            _ if busy => {}
            Key::Edit(Edit::Insert(text)) if handle.pasting() || text.contains(['\n', '\r']) => {
                handle.paste(&text);
                self.feed();
            }
            Key::Edit(edit) => handle.edit(edit),
            Key::Submit => {
                if let Some(line) = handle.submit() {
                    on_submit.emit(line);
                }
            }
            Key::Older => handle.step(true),
            Key::Newer => handle.step(false),
            Key::Complete => {
                if let Some(on_complete) = on_complete
                    && let Some(line) = handle.completion()
                {
                    handle.complete(on_complete.emit(line));
                }
            }
            Key::ClearScreen => handle.clear(),
        }
    }

    /// Submits the next pasted line unless busy, and has the one after it
    /// wait for the next frame.
    fn feed(self: &Rc<Self>) {
        let Act {
            handle,
            busy,
            on_submit,
            ..
        } = self.act();
        if busy {
            return;
        }
        if let Some(line) = handle.feed() {
            on_submit.emit(line);
        }
        self.later();
    }

    /// Feeds the next pasted line in the next frame, if one waits.
    fn later(self: &Rc<Self>) {
        if !self.act.borrow().handle.pasting() || self.next.borrow().is_some() {
            return;
        }
        let keys = Rc::downgrade(self);
        let frame = Frame::start(move || {
            if let Some(keys) = keys.upgrade() {
                let ran = keys.next.borrow_mut().take();
                *keys.ran.borrow_mut() = ran;
                keys.feed();
            }
        });
        *self.next.borrow_mut() = frame;
    }
}

/// A listener on an element, removed when dropped.
struct Listener {
    target: web_sys::EventTarget,
    kind: &'static str,
    closure: Closure<dyn Fn(web_sys::Event)>,
}

impl Listener {
    fn new(
        target: &web_sys::EventTarget,
        kind: &'static str,
        f: impl Fn(web_sys::Event) + 'static,
    ) -> Option<Self> {
        let closure = Closure::<dyn Fn(web_sys::Event)>::new(f);
        target
            .add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref())
            .ok()?;
        Some(Self {
            target: target.clone(),
            kind,
            closure,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        _ = self
            .target
            .remove_event_listener_with_callback(self.kind, self.closure.as_ref().unchecked_ref());
    }
}

#[derive(Properties, PartialEq)]
struct LiveProps {
    handle: TerminalHandle,
    /// Whether submitted lines and their output are told.
    heard: bool,
}

enum LiveMsg {
    Written,
    Draw,
}

/// The screen, drawn once in an animation frame there is new output in.
struct Live {
    view: Rc<View>,
    rows: Rows,
    heard: Heard,
    frame: Option<Frame>,
}

impl Component for Live {
    type Message = LiveMsg;
    type Properties = LiveProps;

    fn create(ctx: &Context<Self>) -> Self {
        let handle = &ctx.props().handle;
        let mut live = Self {
            view: handle.view(ctx.link().callback(|()| LiveMsg::Written)),
            rows: Rows::default(),
            heard: Heard::default(),
            frame: None,
        };
        handle.advance();
        replace(&mut live.rows, handle.rows());
        live.heard = handle.heard();
        live
    }

    fn rendered(&mut self, ctx: &Context<Self>, first: bool) {
        // Not in `create`, which also runs on a server.
        if first {
            self.ask(ctx);
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: LiveMsg) -> bool {
        match msg {
            LiveMsg::Written => {
                self.ask(ctx);
                false
            }
            LiveMsg::Draw => {
                let handle = &ctx.props().handle;
                self.frame = None;
                let more = handle.advance();
                self.view.asked.set(more);
                if more {
                    self.ask(ctx);
                }
                let heard = handle.heard();
                let told = heard != self.heard;
                self.heard = heard;
                replace(&mut self.rows, handle.rows()) || told
            }
        }
    }

    fn changed(&mut self, ctx: &Context<Self>, _: &LiveProps) -> bool {
        *self = <Self as Component>::create(ctx);
        self.ask(ctx);
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let screen = html! { <Screen rows={&self.rows} /> };
        if !ctx.props().heard {
            return screen;
        }
        let Heard { count, text } = &self.heard;
        html! {
            <>
                { screen }
                <div class={class::VISUALLY_HIDDEN} aria-live="polite">
                    // A new element each time, so the same text is told again.
                    if *count > 0 {
                        <p key={*count}>{ text }</p>
                    }
                </div>
            </>
        }
    }
}

impl Live {
    fn ask(&mut self, ctx: &Context<Self>) {
        let link = ctx.link().clone();
        self.frame = Frame::start(move || link.send_message(LiveMsg::Draw));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal_screen::tests::text;

    fn render(props: TerminalProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Terminal>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props(handle: &TerminalHandle) -> TerminalProps {
        TerminalProps {
            handle: handle.clone(),
            title: None,
            label: None,
            prompt: None,
            on_submit: Callback::noop(),
            busy: false,
            on_interrupt: Callback::noop(),
            history: Vec::new(),
            on_complete: None,
            input_label: None,
            class: Classes::new(),
            testid: None,
        }
    }

    /// The rows once all that waits is drawn, and the frames that took.
    fn drawn(handle: &TerminalHandle) -> (Vec<Vec<Run>>, usize) {
        let mut frames = 1;
        while handle.advance() {
            frames += 1;
        }
        (handle.rows(), frames)
    }

    #[test]
    fn its_classes() {
        assert_eq!(terminal().to_string(), class::TERMINAL);
    }

    #[test]
    fn what_is_written_before_it_is_mounted_shows() {
        let handle = TerminalHandle::new(12, 2);
        handle.write("a\x1b[1;31mb\x1b[m\r\n");
        handle.clone().write("<c>\x1b[?25l");
        let html = render(TerminalProps {
            title: Some("Build".into()),
            class: Classes::from("app-wide"),
            testid: Some("terminal".into()),
            ..props(&handle)
        });
        assert_eq!(
            html,
            "<div role=\"group\" aria-label=\"Build\" \
             style=\"--terminal-cols: 12; --terminal-rows: 2\" \
             class=\"sockel-terminal app-wide\" data-testid=\"terminal\">\
             <div class=\"sockel-terminal-window\">\
             <div class=\"sockel-terminal-bar\">\
             <span class=\"sockel-terminal-title\">Build</span></div>\
             <div class=\"sockel-terminal-screen\">\
             <div class=\"sockel-terminal-row\">a\
             <span style=\"color: var(--terminal-1)\" \
             class=\"sockel-terminal-run sockel-bold\">b</span></div>\
             <div class=\"sockel-terminal-row\">&lt;c&gt;</div></div></div></div>"
        );
    }

    #[test]
    fn its_name() {
        let handle = TerminalHandle::new(12, 2);
        let html = render(props(&handle));
        assert!(html.contains("aria-label=\"Terminal\""), "{html}");
        let html = render(TerminalProps {
            title: Some("Build".into()),
            label: Some("The build's output".into()),
            ..props(&handle)
        });
        assert!(html.contains("aria-label=\"The build's output\""), "{html}");
        assert!(html.contains(">Build</span>"), "{html}");
    }

    #[test]
    fn its_size_is_bounded() {
        let size = |cols, rows| TerminalHandle::new(cols, rows).0.size;
        assert_eq!(size(0, 0), Size { cols: 1, rows: 1 });
        assert_eq!(size(u16::MAX, u16::MAX), Size::MOST);
        assert_eq!(drawn(&TerminalHandle::new(0, 0)).0.len(), 1);
    }

    #[test]
    fn pieces_give_the_rows_of_the_whole() {
        let output = "one\r\n\x1b[1;38;2;1;2;3mtwo 日本\x1b[m e\u{301}\r\n\
             10%\r\x1b[32m100%\x1b[K\x1b]0;title\x1b\\\x1b[2;3Hx\x1b[?25l";
        let whole = TerminalHandle::new(10, 4);
        whole.write(output);
        let whole = drawn(&whole).0;

        for draws in [false, true] {
            let pieces = TerminalHandle::new(10, 4);
            for c in output.chars() {
                pieces.write(c.encode_utf8(&mut [0; 4]));
                if draws {
                    pieces.advance();
                }
            }
            assert_eq!(drawn(&pieces).0, whole);
        }
    }

    #[test]
    fn clearing_starts_over() {
        let handle = TerminalHandle::new(10, 3);
        let empty = drawn(&handle).0;
        // Modes and a sequence cut short go too, and what is not drawn yet.
        handle.write("\x1b[?25l\x1b[2;3r\x1b[31mred\x1b[4");
        handle.advance();
        handle.write("waiting");
        handle.clear();
        assert_eq!(drawn(&handle).0, empty);
        handle.write("2mnew");
        assert_eq!(text(&drawn(&handle).0), ["2mnew ", "", ""]);
    }

    /// Output that takes many frames is all drawn, a frame's work at a time,
    /// for as long as the terminal lives.
    #[test]
    fn each_frame_has_work_of_its_own() {
        let handle = TerminalHandle::new(80, 24);
        for round in 0..3 {
            for line in 0..40_000 {
                handle.write(&format!("round {round} line {line}\r\n"));
            }
            let (rows, frames) = drawn(&handle);
            assert!(frames > 3, "{frames}");
            assert_eq!(text(&rows)[22], format!("round {round} line 39999"));
        }

        let handle = TerminalHandle::new(1000, 500);
        handle.write(&"\x1b[999Bx\x1b[2J\x1b[999S".repeat(1_000));
        handle.write("\x1b[Hdone");
        let (rows, frames) = drawn(&handle);
        assert!(frames > 100, "{frames}");
        assert_eq!(text(&rows)[0], "done ");
    }

    #[test]
    fn what_waits_is_bounded_and_the_newest_is_kept() {
        let waiting = |handle: &TerminalHandle| handle.0.state.borrow().waiting.len();
        let handle = TerminalHandle::new(40, 3);
        // The sequence it was in the middle of does not eat what follows.
        handle.write("\x1b]0;title");
        handle.advance();
        for n in 0..400_000 {
            handle.write(&format!("\x1b[31mline {n}\x1b[m\r\n"));
            assert!(waiting(&handle) <= WAITING);
        }
        assert!(waiting(&handle) >= KEPT);
        assert_eq!(text(&drawn(&handle).0), ["line 399998", "line 399999", " "]);

        // One write that is too much alone, with nowhere good to cut it.
        handle.clear();
        handle.write(&"日".repeat(WAITING));
        assert!((KEPT..=WAITING).contains(&waiting(&handle)));
        handle.write("\r\nend");
        assert_eq!(text(&drawn(&handle).0)[2], "end ");
    }

    #[test]
    fn the_latest_starts_at_a_line_or_a_sequence() {
        assert_eq!(latest("one\r\ntwo\r\nthree", 8), "\r\nthree");
        assert_eq!(latest("one \x1b[31mred", 10), "\x1b[31mred");
        assert_eq!(latest("日本", 4), "本");
        assert_eq!(latest("日本", 1), "");
        assert_eq!(latest("all", 9), "all");
    }

    /// The screen's text once all that waits is drawn, and where the cursor
    /// is, as (column, row).
    fn screen(handle: &TerminalHandle) -> (Vec<String>, (usize, usize)) {
        let rows = text(&drawn(handle).0);
        let state = handle.0.state.borrow();
        let cursor = state.emulator.as_ref().unwrap().terminal.cursor();
        (rows, (cursor.col, cursor.row))
    }

    fn typing(handle: &TerminalHandle, text: &str) {
        handle.edit(Edit::Insert(text.to_owned()));
    }

    #[test]
    fn with_a_prompt_it_takes_input() {
        let handle = TerminalHandle::new(16, 3);
        handle.prompt(Some("$ "));
        let html = render(TerminalProps {
            prompt: Some("$ ".into()),
            ..props(&handle)
        });
        assert!(
            html.contains(&format!(
                "<textarea aria-label=\"Command\" rows=\"1\" autocapitalize=\"off\" \
                 autocomplete=\"off\" autocorrect=\"off\" spellcheck=\"false\" \
                 class=\"{}\"></textarea>",
                class::TERMINAL_INPUT
            )),
            "{html}"
        );
        assert!(
            html.contains("<div class=\"sockel-terminal-row\">$"),
            "{html}"
        );
        assert!(
            html.contains("<div aria-live=\"polite\" class=\"sockel-visually-hidden\"></div>"),
            "{html}"
        );
        let html = render(TerminalProps {
            prompt: Some("$ ".into()),
            input_label: Some("Shell".into()),
            ..props(&handle)
        });
        assert!(html.contains("aria-label=\"Shell\" rows"), "{html}");
    }

    #[test]
    fn the_prompt_follows_the_output() {
        let handle = TerminalHandle::new(16, 3);
        handle.write("hello\r\n");
        handle.prompt(Some("$ "));
        typing(&handle, "ls");
        // The cursor is a cell of its own.
        assert_eq!(
            screen(&handle),
            (vec!["hello".into(), "$ ls ".into(), "".into()], (4, 1))
        );

        // Output written while it is shown goes before it.
        handle.write("news\r\n");
        assert_eq!(screen(&handle).0, ["hello", "news", "$ ls "]);
        // Output not ending a line is gone on with by the prompt, as in a shell.
        handle.write("tail");
        assert_eq!(screen(&handle).0, ["hello", "news", "tail$ ls "]);

        // Taken away, and back.
        handle.prompt(None);
        assert_eq!(
            screen(&handle),
            (vec!["hello".into(), "news".into(), "tail ".into()], (4, 2))
        );
        typing(&handle, "dropped");
        handle.prompt(Some("> "));
        assert_eq!(screen(&handle).0, ["hello", "news", "tail>  "]);
    }

    #[test]
    fn the_cursor_is_the_caret() {
        let handle = TerminalHandle::new(10, 4);
        handle.prompt(Some("$ "));
        typing(&handle, "abcdefghij");
        assert_eq!(
            screen(&handle),
            (
                vec!["$ abcdefgh".into(), "ij ".into(), "".into(), "".into()],
                (2, 1)
            )
        );
        for _ in 0..3 {
            handle.edit(Edit::Left);
        }
        assert_eq!(screen(&handle).1, (9, 0));
        // At a row's end, the caret is at the next one's start.
        handle.edit(Edit::Right);
        assert_eq!(screen(&handle).1, (0, 1));
        handle.edit(Edit::Home);
        handle.edit(Edit::Delete);
        assert_eq!(
            screen(&handle),
            (
                vec!["$ bcdefghi".into(), "j".into(), "".into(), "".into()],
                (2, 0)
            )
        );
        // A composition is drawn at the caret, underlined.
        handle.edit(Edit::Compose("日本".to_owned()));
        assert_eq!(
            screen(&handle),
            (
                vec!["$ 日本bcde".into(), "fghij".into(), "".into(), "".into()],
                (6, 0)
            )
        );
        let rows = drawn(&handle).0;
        assert!(rows[0][1].look.underline, "{:?}", rows[0]);
    }

    #[test]
    fn a_long_line_scrolls_and_shrinks_back() {
        let handle = TerminalHandle::new(5, 3);
        handle.write("one\r\ntwo\r\n");
        handle.prompt(Some("$ "));
        typing(&handle, "abcdefghijklmnop");
        // Two rows of the three, one kept for where the prompt starts.
        assert_eq!(
            screen(&handle),
            (vec!["two".into(), "$ abc".into(), "defgh".into()], (5, 2))
        );
        handle.edit(Edit::KillStart);
        assert_eq!(
            screen(&handle),
            (vec!["two".into(), "$  ".into(), "".into()], (2, 1))
        );
    }

    #[test]
    fn submitting_writes_the_line_and_its_output_follows() {
        let handle = TerminalHandle::new(20, 4);
        handle.prompt(Some("$ "));
        typing(&handle, "echo hi");
        drawn(&handle);
        assert_eq!(handle.submit().as_deref(), Some("echo hi"));
        handle.write("hi\r\n");
        assert_eq!(
            screen(&handle),
            (
                vec!["$ echo hi".into(), "hi".into(), "$  ".into(), "".into()],
                (2, 2)
            )
        );
        assert_eq!(handle.heard().text, "echo hi\nhi");
        assert_eq!(handle.heard().count, 1);

        // Busy, there is no prompt and no line.
        typing(&handle, "sleep");
        assert_eq!(handle.submit().as_deref(), Some("sleep"));
        handle.prompt(None);
        typing(&handle, "lost");
        assert_eq!(handle.submit(), None);
        handle.write("z");
        assert_eq!(screen(&handle).0, ["$ echo hi", "hi", "$ sleep", "z "]);
        handle.write("\r\n");
        handle.prompt(Some("$ "));
        assert_eq!(screen(&handle).0, ["hi", "$ sleep", "z", "$  "]);
        assert_eq!(handle.heard().text, "sleep\nz");
        assert_eq!(handle.heard().count, 2);

        // The same again is told again; an empty line with nothing is not told.
        typing(&handle, "sleep");
        handle.submit();
        handle.write("z\r\n");
        drawn(&handle);
        assert_eq!(handle.heard().count, 3);
        handle.submit();
        drawn(&handle);
        assert_eq!(handle.heard().count, 3);
    }

    #[test]
    fn output_scrolled_off_is_not_told() {
        let handle = TerminalHandle::new(20, 3);
        handle.prompt(Some("$ "));
        typing(&handle, "count");
        drawn(&handle);
        handle.submit();
        handle.write("1\r\n2\r\n3\r\n4\r\n");
        assert_eq!(screen(&handle).0, ["3", "4", "$  "]);
        assert_eq!(handle.heard().text, "count\n3\n4");

        // Nor what a clear took.
        typing(&handle, "clear");
        handle.submit();
        handle.clear();
        assert_eq!(screen(&handle).0, ["$  ", "", ""]);
        assert_eq!(handle.heard().text, "clear");
    }

    #[test]
    fn a_line_submitted_before_output_is_drawn_follows_it() {
        let handle = TerminalHandle::new(20, 4);
        handle.prompt(Some("$ "));
        handle.write("late\r\n");
        typing(&handle, "x");
        handle.submit();
        handle.write("out\r\n");
        assert_eq!(screen(&handle).0, ["late", "$ x", "out", "$  "]);
        assert_eq!(handle.heard().text, "x");
    }

    #[test]
    fn cancelling_drops_the_line() {
        let handle = TerminalHandle::new(20, 3);
        handle.prompt(Some("$ "));
        typing(&handle, "rm -r");
        drawn(&handle);
        handle.cancel();
        assert_eq!(
            screen(&handle),
            (vec!["$ rm -r^C".into(), "$  ".into(), "".into()], (2, 1))
        );
        assert_eq!(handle.heard().count, 0);
    }

    #[test]
    fn clearing_keeps_the_line() {
        let handle = TerminalHandle::new(10, 3);
        handle.write("a\r\nb\r\n");
        handle.prompt(Some("$ "));
        typing(&handle, "ab");
        handle.edit(Edit::Left);
        drawn(&handle);
        handle.clear();
        assert_eq!(
            screen(&handle),
            (vec!["$ ab".into(), "".into(), "".into()], (3, 0))
        );
    }

    #[test]
    fn a_view_is_told_once_until_it_draws() {
        let handle = TerminalHandle::new(10, 3);
        let told = Rc::new(Cell::new(0));
        let view = handle.view({
            let told = told.clone();
            Callback::from(move |()| told.set(told.get() + 1))
        });
        handle.write("before it draws");
        assert_eq!(told.get(), 0);

        for n in 1..=3 {
            view.asked.set(handle.advance());
            handle.write("a");
            handle.write("b");
            handle.clear();
            assert_eq!(told.get(), n);
        }

        // Once it is gone nothing is told, and writing goes on.
        view.asked.set(false);
        drop(view);
        handle.write("c");
        assert_eq!(told.get(), 3);
        assert_eq!(text(&drawn(&handle).0)[0], "c ");
    }

    #[test]
    fn a_new_prompt_keeps_the_line() {
        let handle = TerminalHandle::new(16, 2);
        handle.prompt(Some("$ "));
        typing(&handle, "ls");
        drawn(&handle);
        handle.prompt(Some("\x1b[32m~\x1b[m$ "));
        assert_eq!(screen(&handle), (vec!["~$ ls ".into(), "".into()], (5, 0)));
    }

    #[test]
    fn up_and_down_step_through_the_lines_submitted() {
        let handle = TerminalHandle::new(20, 3);
        handle.prompt(Some("$ "));
        for line in ["one", "two", "two", " "] {
            typing(&handle, line);
            handle.submit();
        }
        typing(&handle, "thr");
        handle.step(true);
        assert_eq!(
            screen(&handle),
            (vec!["$ two".into(), "$".into(), "$ two ".into()], (5, 2))
        );
        handle.step(true);
        handle.step(true);
        assert_eq!(screen(&handle).0[2], "$ one ");
        handle.step(false);
        handle.step(false);
        assert_eq!(screen(&handle).0[2], "$ thr ");

        // Ctrl+C forgets where it was, and the line being typed.
        handle.step(true);
        handle.cancel();
        handle.step(false);
        assert_eq!(screen(&handle).0[1..], ["$ two^C", "$  "]);

        // Seeded, it starts over with the lines given.
        handle.seed(["ls", "pwd"]);
        handle.step(true);
        handle.step(true);
        assert_eq!(screen(&handle).0[2], "$ ls ");
    }

    #[test]
    fn tab_completes_and_then_lists_the_candidates() {
        let handle = TerminalHandle::new(24, 5);
        handle.prompt(Some("$ "));
        assert_eq!(handle.completion(), Some(PromptLine::new("", 0)));
        typing(&handle, "cd d x");
        for _ in 0..2 {
            handle.edit(Edit::Left);
        }
        assert_eq!(handle.completion(), Some(PromptLine::new("cd d x", 4)));
        let candidates = || {
            vec![
                "docs/".to_owned(),
                "downloads/".to_owned(),
                "dots ".to_owned(),
            ]
        };
        handle.complete(candidates());
        assert_eq!(
            screen(&handle),
            (
                vec![
                    "$ cd do x".into(),
                    "".into(),
                    "".into(),
                    "".into(),
                    "".into()
                ],
                (7, 0)
            )
        );

        // Again, they are listed below the line, and told.
        handle.complete(candidates());
        assert_eq!(
            screen(&handle),
            (
                vec![
                    "$ cd do x".into(),
                    "docs/       dots".into(),
                    "downloads/".into(),
                    "$ cd do x".into(),
                    "".into()
                ],
                (7, 3)
            )
        );
        assert_eq!(handle.heard().text, "docs/\ndownloads/\ndots");

        // A key between two Tabs starts over.
        typing(&handle, "w");
        let ambiguous = || vec!["down/".to_owned(), "dow/".to_owned()];
        handle.complete(ambiguous());
        handle.edit(Edit::Right);
        handle.edit(Edit::Left);
        handle.complete(ambiguous());
        assert_eq!(screen(&handle).0[3], "$ cd dow x");
        handle.edit(Edit::Backspace);
        handle.complete(vec!["docs/".to_owned()]);
        assert_eq!(screen(&handle).0[3], "$ cd docs/ x");

        // Without a prompt there is nothing to complete.
        handle.prompt(None);
        assert_eq!(handle.completion(), None);
        handle.complete(candidates());
    }

    #[test]
    fn pasted_lines_are_submitted_in_turn() {
        let handle = TerminalHandle::new(20, 5);
        handle.prompt(Some("$ "));
        typing(&handle, "echo ");
        handle.paste("a\r\nls\rpw");
        assert!(handle.pasting());
        assert_eq!(handle.feed().as_deref(), Some("echo a"));
        // While busy, the rest waits.
        handle.prompt(None);
        assert_eq!(handle.feed(), None);
        assert!(handle.pasting());
        handle.prompt(Some("$ "));
        assert_eq!(handle.feed().as_deref(), Some("ls"));
        // The last line, not ended, is left to edit.
        assert_eq!(handle.feed(), None);
        assert!(!handle.pasting());
        assert_eq!(
            screen(&handle),
            (
                vec![
                    "$ echo a".into(),
                    "$ ls".into(),
                    "$ pw ".into(),
                    "".into(),
                    "".into()
                ],
                (4, 2)
            )
        );

        handle.paste("x\ny\n");
        handle.flush();
        assert!(!handle.pasting());
        assert_eq!(handle.feed(), None);
    }
}
