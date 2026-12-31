use std::cell::RefCell;

use leptos::prelude::*;
use send_wrapper::SendWrapper;
use sockel_leptos08::{PromptLine, Terminal, TerminalHandle};

use super::Fields;
use crate::pages::terminal::{
    GREETING, Screen, Shown, TITLE, commands, count, execute, history, remember,
};

impl Screen for TerminalHandle {
    fn write(&self, text: &str) {
        TerminalHandle::write(self, text);
    }

    fn clear(&self) {
        TerminalHandle::clear(self);
    }
}

/// The terminal the page's buttons write to.
pub fn program(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let terminal = TerminalHandle::new(52, 10);
    let job = set.get(|s| s.job);
    Effect::new({
        let terminal = terminal.clone();
        move |_| {
            if let Some(stop) = job.get().start(&terminal) {
                let stop = SendWrapper::new(stop);
                on_cleanup(move || stop.take()());
            }
        }
    });
    let title = set.get(|s| s.titled.then(|| TITLE.to_owned()));
    view! { <Terminal handle=terminal title testid="terminal" /> }.into_any()
}

type Stop = RefCell<Option<Box<dyn FnOnce()>>>;

/// A toy shell: the visitor types commands at the prompt and the app writes
/// their output.
pub fn shell(prompt: ArcRwSignal<&'static str>, _: Callback<()>) -> AnyView {
    let terminal = TerminalHandle::new(60, 12);
    terminal.write(GREETING);
    let busy = RwSignal::new(false);
    // The lines typed, kept by the app as it might keep them across visits.
    let lines = RwSignal::new(history());
    // Stops the count that is running.
    let stop = StoredValue::new(SendWrapper::new(Stop::default()));
    let set_stop = move |next| {
        let old = stop.try_with_value(|stop| stop.replace(next)).flatten();
        if let Some(old) = old {
            old();
        }
    };
    on_cleanup(move || set_stop(None));

    let on_submit = {
        let terminal = terminal.clone();
        move |line: String| {
            let now = remember(&lines.get_untracked(), &line);
            if let Some(to) = execute(&terminal, &line, &now) {
                busy.set(true);
                let done = move || _ = busy.try_set(false);
                set_stop(Some(Box::new(count(&terminal, to, done))));
            }
            lines.set(now);
        }
    };
    let on_interrupt = {
        let terminal = terminal.clone();
        move |()| {
            set_stop(None);
            terminal.write("^C\r\n");
            busy.set(false);
        }
    };
    let on_complete = |line: PromptLine| commands(line.before(), line.word());
    view! {
        <Terminal handle=terminal prompt=Signal::derive(move || prompt.get().to_owned()) busy
            on_submit on_interrupt history=lines on_complete title="Shell" testid="shell" />
    }
    .into_any()
}
