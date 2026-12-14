//! Terminal: a terminal's screen the app writes to as it runs
//! (`style/_terminal.scss`).

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

use yew::html::ImplicitClone;
use yew::prelude::*;

use crate::class;
use crate::l10n::{id, label, use_translator};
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
/// use sockel::TerminalHandle;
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
        }
        self.ask();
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

    /// Feeds the emulator what waits, as far as a frame's work goes. Whether
    /// some still waits.
    fn advance(&self) -> bool {
        let State {
            emulator, waiting, ..
        } = &mut *self.0.state.borrow_mut();
        let Some(emulator) = emulator else {
            return false;
        };
        emulator.work = Work(FRAME);
        *waiting = emulator.feed(waiting).to_owned();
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
/// can be selected. It only shows output: it takes no keys and keeps no lines
/// scrolled off. It has the size the handle was made with, so the page holds
/// still while the app writes, and its type shrinks to fit a narrower
/// container.
///
/// Assistive technology is not told of new output: say what matters, such as
/// that a run is over, in the app's own words.
#[function_component]
pub fn Terminal(props: &TerminalProps) -> Html {
    let phrases = use_translator();
    let TerminalProps { handle, title, .. } = props;
    let name = props.label.clone().or_else(|| title.clone());

    html! {
        <Window class={classes!(terminal(), props.class.clone())} size={handle.0.size} {title}
            label={label(&phrases, &name, id!("sockel-terminal-label"))} testid={&props.testid}>
            <Live {handle} />
        </Window>
    }
}

#[derive(Properties, PartialEq)]
struct LiveProps {
    handle: TerminalHandle,
}

enum LiveMsg {
    Written,
    Draw,
}

/// The screen, drawn once in an animation frame there is new output in.
struct Live {
    view: Rc<View>,
    rows: Rows,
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
            frame: None,
        };
        handle.advance();
        replace(&mut live.rows, handle.rows());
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
                replace(&mut self.rows, handle.rows())
            }
        }
    }

    fn changed(&mut self, ctx: &Context<Self>, _: &LiveProps) -> bool {
        *self = <Self as Component>::create(ctx);
        self.ask(ctx);
        true
    }

    fn view(&self, _: &Context<Self>) -> Html {
        html! { <Screen rows={&self.rows} /> }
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
}
