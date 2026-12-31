//! Terminal: a terminal's screen the app writes to as it runs
//! (`style/_terminal.scss`).

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use leptos::attr::custom::custom_attribute;
use leptos::ev::{InputEvent, KeyboardEvent};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use crate::class;
use crate::held::Tell;
use crate::l10n::{id, use_phrases};
use crate::local::{Local, hold};
use crate::props::{get, own};
use crate::terminal_handle::{Heard, PromptLine, TerminalHandle, View};
use crate::terminal_keys::{Act, Keys, selecting};
use crate::terminal_rows::{Rows, replace, rows_of, window_style};
use crate::terminal_window::{Screen, Window};
use crate::timer::Frame;

/// A terminal's classes.
pub fn terminal() -> String {
    class::TERMINAL.to_owned()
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
#[component]
pub fn Terminal(
    /// The terminal drawn, which the app writes to.
    #[prop(into)]
    handle: Signal<TerminalHandle>,
    /// The title bar's text.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// The window's accessible name, else its title, else the catalog's.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// The prompt a line is typed after, such as `"$ "`, which may be
    /// coloured with ANSI escape sequences. Without it the terminal takes no
    /// keys.
    #[prop(into, optional)]
    prompt: MaybeProp<String>,
    /// A line typed at the prompt, once Enter is pressed. The prompt and the
    /// line are written to the terminal first, so its output follows them.
    #[prop(into, optional)]
    on_submit: Option<Callback<String>>,
    /// While the app works on a line: the prompt is gone and what is typed
    /// is dropped.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// Ctrl+C while busy, to stop the work.
    #[prop(into, optional)]
    on_interrupt: Option<Callback<()>>,
    /// Lines submitted before, oldest first, which Up and Down step through,
    /// such as those an app kept from `on_submit` to keep them across
    /// visits. Given, the history starts over with them, and again when they
    /// change.
    #[prop(into, optional)]
    history: Signal<Vec<String>>,
    /// The candidates for the word before the caret, when Tab is pressed.
    /// A candidate may end with a space, to go on to the next word as a shell
    /// does after a command but not after a directory. Without it, Tab does
    /// nothing.
    #[prop(into, optional)]
    on_complete: Option<Callback<PromptLine, Vec<String>>>,
    /// The accessible name of the input a line is typed in, else the
    /// catalog's.
    #[prop(into, optional)]
    input_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let node = NodeRef::<html::Textarea>::new();
    // The line at the prompt goes with its terminal, so only another one is a
    // change.
    let handle = Memo::new(move |_| handle.try_get());
    let prompted = Memo::new(move |_| own(prompt).is_some());
    let prompted = move || prompted.try_get().unwrap_or_default();

    let click = move |_| {
        // Not while text is selected, which focusing would lose.
        if untrack(prompted)
            && !selecting()
            && let Some(input) = node.try_get_untracked().flatten()
        {
            _ = input.focus();
        }
    };
    let name = MaybeProp::derive(move || own(label).or_else(|| own(title)));
    let label = phrases.label(name, id!("sockel-terminal-label"));
    let input_label = phrases.label(input_label, id!("sockel-terminal-input-label"));
    let style = Signal::derive(move || {
        let handle = handle.try_get().flatten();
        handle.map_or_else(String::new, |handle| window_style(handle.size(), None))
    });
    let act = Props {
        handle,
        busy,
        on_submit,
        on_interrupt,
        on_complete,
    };
    let input = move || {
        view! { <Input act prompt history label=input_label node /> }
    };

    view! {
        <Window class=Signal::derive(move || classes!(terminal(), own(class))) style title label
            testid on_click=click>
            {live(handle, prompted)}
            {move || prompted().then(input)}
        </Window>
    }
}

/// The input keys are typed in, unseen over the window: what is typed is
/// taken out of it at once, and drawn at the prompt.
#[component]
fn Input(
    act: Props,
    prompt: MaybeProp<String>,
    history: Signal<Vec<String>>,
    label: Signal<String>,
    node: NodeRef<html::Textarea>,
) -> impl IntoView {
    let Props { handle, busy, .. } = act;
    let handle = move || handle.try_get().flatten();
    let keys = Local::new(|| Rc::new(Keys::new(act)));

    // Gone, it takes the prompt with it. Only then: the line typed is kept
    // when the prompt's text changes.
    Effect::new(move |_| {
        if let Some(handle) = handle() {
            on_cleanup(move || handle.prompt(None));
        }
    });
    Effect::new(move |_| {
        let (prompt, busy) = (own(prompt), get(busy));
        if let Some(handle) = handle() {
            handle.prompt(prompt.as_deref().filter(|_| !busy));
        }
        if !busy && let Some(keys) = keys.get() {
            // Pasted lines that waited go on.
            keys.later();
        }
    });
    let history = Memo::new(move |_| get(history));
    Effect::new(move |_| {
        let history = history.try_get().unwrap_or_default();
        if let Some(handle) = handle()
            && !history.is_empty()
        {
            handle.seed(history.iter().map(String::as_str));
        }
    });

    let keydown = move |e: KeyboardEvent| {
        if let Some(keys) = keys.get() {
            keys.pressed(&e);
        }
    };
    let before = move |e: InputEvent| {
        if let Some(keys) = keys.get() {
            keys.before(&e);
        }
    };
    let typed = move |composing: bool| {
        if let Some(keys) = keys.get()
            && let Some(input) = node.try_get_untracked().flatten()
        {
            keys.typed(&input, composing);
        }
    };

    view! {
        <textarea node_ref=node class=class::TERMINAL_INPUT aria-label=move || get(label) rows="1"
            autocapitalize="off" autocomplete="off" spellcheck="false"
            on:keydown=keydown on:beforeinput=before
            on:input=move |e| typed(e.unchecked_ref::<InputEvent>().is_composing())
            on:compositionend=move |_| typed(false)
            {..custom_attribute("autocorrect", "off")}></textarea>
    }
}

/// What the keys act on, as it is when they do.
#[derive(Clone, Copy)]
struct Props {
    handle: Memo<Option<TerminalHandle>>,
    busy: Signal<bool>,
    on_submit: Option<Callback<String>>,
    on_interrupt: Option<Callback<()>>,
    on_complete: Option<Callback<PromptLine, Vec<String>>>,
}

impl Act for Props {
    fn handle(&self) -> Option<TerminalHandle> {
        self.handle.try_get_untracked().flatten()
    }

    fn busy(&self) -> bool {
        self.busy.try_get_untracked().unwrap_or_default()
    }

    fn submit(&self, line: String) {
        if let Some(on_submit) = self.on_submit {
            on_submit.try_run(line);
        }
    }

    fn interrupt(&self) {
        if let Some(on_interrupt) = self.on_interrupt {
            on_interrupt.try_run(());
        }
    }

    fn complete(&self, line: PromptLine) -> Option<Vec<String>> {
        self.on_complete?.try_run(line)
    }
}

/// The screen, drawn once in an animation frame there is new output in, and
/// with a prompt what assistive technology is told.
fn live(
    handle: Memo<Option<TerminalHandle>>,
    prompted: impl Fn() -> bool + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let first = handle.try_get_untracked().flatten().map(|handle| {
        handle.advance();
        (rows_of(handle.rows()), handle.heard())
    });
    let (rows, heard) = first.unwrap_or_default();
    let (rows, heard) = (RwSignal::new(rows), RwSignal::new(heard));

    Effect::new(move |before: Option<()>| {
        let Some(handle) = handle.try_get().flatten() else {
            return;
        };
        let drawing = Rc::new_cyclic(|drawing: &Weak<Drawing>| {
            let drawing = drawing.clone();
            Drawing {
                view: handle.view(Tell::new(move || {
                    if let Some(drawing) = drawing.upgrade() {
                        drawing.ask();
                    }
                })),
                handle,
                rows,
                heard,
                frame: RefCell::new(None),
            }
        });
        if before.is_some() {
            drawing.draw();
        } else {
            drawing.ask();
        }
        hold(drawing);
    });

    let told = move || {
        let heard = heard.try_get().unwrap_or_default();
        Some(heard).filter(|heard| heard.count > 0)
    };
    // A new element each time, so the same text is told again, and for another
    // handle, whose count may be the same.
    let told = move || {
        view! {
            <div class=class::VISUALLY_HIDDEN aria-live="polite">
                <For each=told key=|heard| (heard.count, heard.text.clone()) let:heard>
                    <p>{heard.text}</p>
                </For>
            </div>
        }
    };
    view! {
        <Screen rows />
        {move || prompted().then(told)}
    }
}

/// A mounted terminal's drawing of what is written.
struct Drawing {
    handle: TerminalHandle,
    view: View,
    rows: RwSignal<Rows>,
    heard: RwSignal<Heard>,
    frame: RefCell<Option<Frame>>,
}

impl Drawing {
    fn ask(self: &Rc<Self>) {
        let drawing = Rc::downgrade(self);
        let frame = Frame::start(move || {
            // Drawing drops the frame, which may not be inside its callback.
            spawn_local(async move {
                if let Some(drawing) = drawing.upgrade() {
                    drawing.draw();
                }
            });
        });
        let old = self.frame.replace(frame);
        drop(old);
    }

    fn draw(self: &Rc<Self>) {
        let more = self.handle.advance();
        self.view.set_asked(more);
        if more {
            self.ask();
        }
        let heard = self.handle.heard();
        if self
            .heard
            .try_get_untracked()
            .is_some_and(|was| was != heard)
        {
            self.heard.try_set(heard);
        }
        let mut rows = self.rows.try_get_untracked().unwrap_or_default();
        if replace(&mut rows, self.handle.rows()) {
            self.rows.try_set(rows);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_classes() {
        assert_eq!(terminal(), class::TERMINAL);
    }

    #[test]
    fn a_handle_goes_to_any_thread() {
        let handle = TerminalHandle::new(10, 1);
        let written = handle.clone();
        std::thread::spawn(move || written.write("hello\x1b[?25l"))
            .join()
            .unwrap();
        handle.advance();
        assert_eq!(handle.rows()[0][0].text, "hello");
    }

    #[test]
    fn a_write_from_another_thread_leaves_the_view_to_the_next() {
        let handle = TerminalHandle::new(10, 1);
        let told = Rc::new(std::cell::Cell::new(0));
        let view = handle.view({
            let told = told.clone();
            Tell::new(move || told.set(told.get() + 1))
        });
        view.set_asked(handle.advance());

        let written = handle.clone();
        std::thread::spawn(move || written.write("one"))
            .join()
            .unwrap();
        assert_eq!(told.get(), 0);
        handle.write(" two");
        assert_eq!(told.get(), 1);
        handle.advance();
        assert_eq!(handle.rows()[0][0].text, "one two");
    }
}
