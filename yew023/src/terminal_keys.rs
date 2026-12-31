//! What is typed into a terminal's unseen input, acted on at its prompt.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use web_sys::{HtmlTextAreaElement, InputEvent, KeyboardEvent};

use crate::terminal_handle::{PromptLine, TerminalHandle};
use crate::terminal_line::{self, Edit, Key, Mods};
use crate::timer::Frame;

/// Whether text on the page is selected.
pub(crate) fn selecting() -> bool {
    web_sys::window()
        .and_then(|window| window.get_selection().ok().flatten())
        .is_some_and(|selection| !selection.is_collapsed())
}

/// What the keys act on: a terminal's props.
pub(crate) trait Act: Clone + 'static {
    /// None once the terminal is gone.
    fn handle(&self) -> Option<TerminalHandle>;
    fn busy(&self) -> bool;
    fn submit(&self, line: String);
    fn interrupt(&self);
    /// The candidates for the word before the caret, if the app gives any.
    fn complete(&self, line: PromptLine) -> Option<Vec<String>>;
}

/// Acts on the keys typed, and feeds pasted lines to the prompt a frame
/// apart, so that an app can be busy with one before the next.
pub(crate) struct Keys<A> {
    act: RefCell<A>,
    /// Whether the last key was Escape, which lets a Tab after it move the
    /// focus on.
    escaped: Cell<bool>,
    /// The frame the next pasted line goes in.
    next: RefCell<Option<Frame>>,
    /// The frame that ran last, which may not be dropped inside its own
    /// callback.
    ran: RefCell<Option<Frame>>,
}

impl<A: Act> Keys<A> {
    pub(crate) fn new(act: A) -> Self {
        Self {
            act: RefCell::new(act),
            escaped: Cell::new(false),
            next: RefCell::new(None),
            ran: RefCell::new(None),
        }
    }

    pub(crate) fn set(&self, act: A) {
        *self.act.borrow_mut() = act;
    }

    fn act(&self) -> A {
        self.act.borrow().clone()
    }

    /// On `keydown`.
    pub(crate) fn pressed(self: &Rc<Self>, event: &KeyboardEvent) {
        if event.is_composing() || event.default_prevented() {
            return;
        }
        let name = event.key();
        let escaped = self.escaped.replace(name == "Escape");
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
        self.key(key);
    }

    /// On `beforeinput`: the edits of an on-screen keyboard, which has no keys.
    pub(crate) fn before(self: &Rc<Self>, event: &InputEvent) {
        if !event.is_composing()
            && let Some(key) = terminal_line::input(&event.input_type())
        {
            event.prevent_default();
            self.key(key);
        }
    }

    /// On `input`: takes what is typed out of `input`, once it is composed.
    pub(crate) fn typed(self: &Rc<Self>, input: &HtmlTextAreaElement, composing: bool) {
        if composing {
            self.key(Key::Edit(Edit::Compose(input.value())));
        } else {
            self.composed(input);
        }
    }

    /// On `compositionend`.
    pub(crate) fn composed(self: &Rc<Self>, input: &HtmlTextAreaElement) {
        let text = input.value();
        input.set_value("");
        self.key(Key::Edit(Edit::Insert(text)));
    }

    fn key(self: &Rc<Self>, key: Key) {
        let act = self.act();
        let Some(handle) = act.handle() else {
            return;
        };
        match key {
            Key::Cancel => {
                handle.flush();
                if act.busy() {
                    act.interrupt();
                } else {
                    handle.cancel();
                }
            }
            // Dropped until the prompt is back.
            _ if act.busy() => {}
            Key::Edit(Edit::Insert(text)) if handle.pasting() || text.contains(['\n', '\r']) => {
                handle.paste(&text);
                self.feed();
            }
            Key::Edit(edit) => handle.edit(edit),
            Key::Submit => {
                if let Some(line) = handle.submit() {
                    act.submit(line);
                }
            }
            Key::Older => handle.step(true),
            Key::Newer => handle.step(false),
            Key::Complete => {
                if let Some(line) = handle.completion()
                    && let Some(candidates) = act.complete(line)
                {
                    handle.complete(candidates);
                }
            }
            Key::ClearScreen => handle.clear(),
        }
    }

    /// Submits the next pasted line unless busy, and has the one after it
    /// wait for the next frame.
    fn feed(self: &Rc<Self>) {
        let act = self.act();
        let Some(handle) = act.handle() else {
            return;
        };
        if act.busy() {
            return;
        }
        if let Some(line) = handle.feed() {
            act.submit(line);
        }
        self.later();
    }

    /// Feeds the next pasted line in the next frame, if one waits.
    pub(crate) fn later(self: &Rc<Self>) {
        let pasting = self.act().handle().is_some_and(|handle| handle.pasting());
        if !pasting || self.next.borrow().is_some() {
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
