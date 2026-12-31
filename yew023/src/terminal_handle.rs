//! A terminal an app writes to, apart from what draws it: its output, the
//! prompt after it and the line typed there.

use std::fmt;

use avt::{Anchor, Position};

use crate::Str;
use crate::held::{Held, Tell};
use crate::terminal_line::{Edit, History, Line, Pasted, Room, Tab, columns};
use crate::terminal_screen::{Emulator, Run, Size, Work};

/// The work done in one animation frame: over a hundred kilobytes of ordinary
/// output in a few milliseconds, some tens for output made to be slow.
const FRAME: u64 = 5_000_000;

/// The most output that waits to be drawn, in bytes, and how much of it is
/// kept once there is more.
const WAITING: usize = 4 << 20;
const KEPT: usize = WAITING / 2;

/// Ends an escape sequence cut short, and the look of text before it.
const RESET: &str = "\x18\x1b[m";

/// A terminal an app writes to and a [`Terminal`](crate::Terminal) draws. Clones are the same
/// terminal, so one can be kept wherever output comes from, and written to
/// before the `Terminal` is mounted and after it is gone.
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
#[doc = concat!("use ", this_crate!(), "::TerminalHandle;")]
///
/// let terminal = TerminalHandle::new(80, 24);
/// terminal.write("Building\r\n");
/// for percent in [10, 50, 100] {
///     terminal.write(&format!("\r\x1b[32m{percent:3}%\x1b[m"));
/// }
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct TerminalHandle {
    size: Size,
    state: Held<State>,
}

struct State {
    emulator: Option<Emulator>,
    /// Written and not yet fed to the emulator.
    waiting: String,
    views: Vec<Seat>,
    next_id: u64,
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
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Heard {
    pub count: u64,
    pub text: Str,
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

/// A mounted terminal, as the handle knows it.
struct Seat {
    id: u64,
    /// It will draw what is written until then, so it needs no telling.
    asked: bool,
    tell: Tell,
}

/// A mounted terminal's end of the handle, for as long as it keeps it.
pub(crate) struct View {
    handle: TerminalHandle,
    id: u64,
}

impl View {
    /// Whether it is about to draw again.
    pub(crate) fn set_asked(&self, asked: bool) {
        let views = &mut self.handle.state.lock().views;
        if let Some(seat) = views.iter_mut().find(|seat| seat.id == self.id) {
            seat.asked = asked;
        }
    }
}

impl Drop for View {
    fn drop(&mut self) {
        let seat = {
            let views = &mut self.handle.state.lock().views;
            let at = views.iter().position(|seat| seat.id == self.id);
            at.map(|at| views.remove(at))
        };
        // Not while it is locked, as it frees a callback.
        drop(seat);
    }
}

impl TerminalHandle {
    /// An empty terminal of `cols` columns and `rows` rows, each at least one
    /// and held to 1000 columns and 500 rows.
    pub fn new(cols: u16, rows: u16) -> Self {
        let size = Size::held(cols.into(), rows.into());
        Self {
            size,
            state: Held::new(State {
                emulator: Emulator::new(size, Work(0)),
                waiting: String::new(),
                views: Vec::new(),
                next_id: 0,
                prompt: None,
                submitted: None,
                heard: Heard::default(),
                history: History::default(),
                pasted: Pasted::default(),
            }),
        }
    }

    pub(crate) fn size(&self) -> Size {
        self.size
    }

    /// Writes `text` where the cursor is. It may end anywhere, also inside an
    /// escape sequence the next write goes on with.
    pub fn write(&self, text: &str) {
        if !text.is_empty() {
            push(&mut self.state.lock().waiting, text);
            self.ask();
        }
    }

    /// Empties the terminal for a new run, with its cursor, colours and modes
    /// as they were at first. Output still waiting to be drawn is dropped.
    pub fn clear(&self) {
        {
            let mut state = self.state.lock();
            state.emulator = Emulator::new(self.size, Work(0));
            state.waiting = String::new();
            if let Some(prompt) = &mut state.prompt {
                prompt.start = None;
                prompt.drawn = false;
            }
        }
        self.ask();
    }

    /// Shows the prompt `text` after the output, or takes it away.
    pub(crate) fn prompt(&self, text: Option<&str>) {
        {
            let State {
                emulator, prompt, ..
            } = &mut *self.state.lock();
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
            } = &mut *self.state.lock();
            let Some(prompt) = prompt else {
                return;
            };
            let room = Room {
                cols: self.size.cols,
                rows: self.size.rows,
                prompt: &prompt.text,
            };
            f(&mut prompt.line, history, room);
            prompt.drawn = false;
            prompt.tabbed = false;
        }
        self.ask();
    }

    /// Edits the line at the prompt, if there is one.
    pub(crate) fn edit(&self, edit: Edit) {
        self.change(|line, _, room| line.edit(edit, room));
    }

    /// Shows the line submitted before the one at the prompt, or after it.
    pub(crate) fn step(&self, older: bool) {
        self.change(|line, history, room| {
            if older {
                history.older(line, room);
            } else {
                history.newer(line, room);
            }
        });
    }

    /// Starts the history over with `lines`, oldest first.
    pub(crate) fn seed<'a>(&self, lines: impl IntoIterator<Item = &'a str>) {
        self.state.lock().history.seed(lines);
    }

    /// The line at the prompt, for completing it.
    pub(crate) fn completion(&self) -> Option<PromptLine> {
        let state = self.state.lock();
        let line = &state.prompt.as_ref()?.line;
        Some(PromptLine::new(line.text(), line.caret()))
    }

    /// Completes the word before the caret from `candidates`; when a Tab
    /// before left them ambiguous, they are listed below the line.
    pub(crate) fn complete(&self, candidates: Vec<String>) {
        {
            let State {
                emulator,
                waiting,
                prompt,
                heard,
                ..
            } = &mut *self.state.lock();
            let Some(prompt) = prompt else {
                return;
            };
            let room = Room {
                cols: self.size.cols,
                rows: self.size.rows,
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
                let cols = usize::from(self.size.cols);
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
    pub(crate) fn paste(&self, text: &str) {
        self.state.lock().pasted.add(text);
    }

    /// Whether pasted lines wait.
    pub(crate) fn pasting(&self) -> bool {
        !self.state.lock().pasted.is_empty()
    }

    /// Drops the pasted lines that wait, as Ctrl+C does.
    pub(crate) fn flush(&self) {
        self.state.lock().pasted.clear();
    }

    /// Types the next pasted line at the prompt, and submits it if it is
    /// ended. The line submitted.
    pub(crate) fn feed(&self) -> Option<String> {
        let (text, ended) = {
            let mut state = self.state.lock();
            state.prompt.as_ref()?;
            state.pasted.next()?
        };
        self.edit(Edit::Insert(text));
        if ended { self.submit() } else { None }
    }

    /// Ends the line at the prompt: it is written after the prompt, the
    /// output to come after it, kept in the history, and the prompt starts
    /// over. The line ended.
    pub(crate) fn submit(&self) -> Option<String> {
        self.end_line("\r\n", true)
    }

    /// Drops the line at the prompt, as a shell does on Ctrl+C.
    pub(crate) fn cancel(&self) {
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
            } = &mut *self.state.lock();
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

    pub(crate) fn heard(&self) -> Heard {
        self.state.lock().heard.clone()
    }

    /// Has the views draw that are not about to.
    fn ask(&self) {
        let tells: Vec<_> = self
            .state
            .lock()
            .views
            .iter_mut()
            .filter_map(|seat| {
                // One this cannot tell is told by the next write that can.
                if seat.asked || !seat.tell.reaches() {
                    return None;
                }
                seat.asked = true;
                Some(seat.tell.clone())
            })
            .collect();
        for tell in tells {
            tell.now();
        }
    }

    /// A view that is asked already: it is told of nothing until it draws.
    pub(crate) fn view(&self, tell: Tell) -> View {
        let state = &mut *self.state.lock();
        let id = state.next_id;
        state.next_id = id.wrapping_add(1);
        state.views.push(Seat {
            id,
            asked: true,
            tell,
        });
        View {
            handle: self.clone(),
            id,
        }
    }

    /// Feeds the emulator what waits, as far as a frame's work goes, and
    /// then the prompt. Whether some still waits.
    pub(crate) fn advance(&self) -> bool {
        let State {
            emulator,
            waiting,
            prompt,
            submitted,
            heard,
            ..
        } = &mut *self.state.lock();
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

    pub(crate) fn rows(&self) -> Vec<Vec<Run>> {
        let state = self.state.lock();
        state
            .emulator
            .as_ref()
            .map_or_else(Vec::new, Emulator::rows)
    }
}

impl fmt::Debug for TerminalHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Size { cols, rows } = self.size;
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

/// The line at a [`Terminal`](crate::Terminal)'s prompt when Tab is pressed, for the app to
/// give the candidates for the word before the caret.
///
/// ```
#[doc = concat!("use ", this_crate!(), "::PromptLine;")]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal_screen::tests::text;

    /// The rows once all that waits is drawn, and the frames that took.
    fn drawn(handle: &TerminalHandle) -> (Vec<Vec<Run>>, usize) {
        let mut frames = 1;
        while handle.advance() {
            frames += 1;
        }
        (handle.rows(), frames)
    }

    #[test]
    fn its_size_is_bounded() {
        let size = |cols, rows| TerminalHandle::new(cols, rows).size;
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
        let waiting = |handle: &TerminalHandle| handle.state.lock().waiting.len();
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
        let state = handle.state.lock();
        let cursor = state.emulator.as_ref().unwrap().terminal.cursor();
        (rows, (cursor.col, cursor.row))
    }

    fn typing(handle: &TerminalHandle, text: &str) {
        handle.edit(Edit::Insert(text.to_owned()));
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
        let told = std::rc::Rc::new(std::cell::Cell::new(0));
        let view = handle.view({
            let told = told.clone();
            Tell::new(move || told.set(told.get() + 1))
        });
        handle.write("before it draws");
        assert_eq!(told.get(), 0);

        for n in 1..=3 {
            view.set_asked(handle.advance());
            handle.write("a");
            handle.write("b");
            handle.clear();
            assert_eq!(told.get(), n);
        }

        // Once it is gone nothing is told, and writing goes on.
        view.set_asked(false);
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
