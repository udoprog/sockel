//! Terminal: a terminal's screen the app writes to as it runs
//! (`style/_terminal.scss`).

use wasm_bindgen::JsCast;
use yew::html::ImplicitClone;
use yew::prelude::*;

use crate::class;
use crate::held::Tell;
use crate::l10n::{id, label, use_translator};
use crate::listener::Listener;
use crate::terminal_handle::{Heard, PromptLine, TerminalHandle, View};
use crate::terminal_keys::{Act, Keys, selecting};
use crate::terminal_rows::{Rows, replace};
use crate::terminal_window::{Screen, Window};
use crate::timer::Frame;

impl ImplicitClone for TerminalHandle {}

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
        <Window class={classes!(terminal(), props.class.clone())} size={handle.size()} {title}
            label={label(&phrases, &name, id!("sockel-terminal-label"))} testid={&props.testid}
            {onclick}>
            <Live {handle} heard={prompt.is_some()} />
            { input }
        </Window>
    }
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

    let act = Props {
        handle: handle.clone(),
        busy: *busy,
        on_submit: props.on_submit.clone(),
        on_interrupt: props.on_interrupt.clone(),
        on_complete: props.on_complete.clone(),
    };
    let keys = use_memo((), {
        let act = act.clone();
        |()| Keys::new(act)
    });
    keys.set(act);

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
                    move |_: web_sys::Event| keys.composed(&input)
                };
                let before = move |event: web_sys::Event| {
                    if let Some(event) = event.dyn_ref::<InputEvent>() {
                        keys.before(event);
                    }
                };
                [
                    Listener::active(input.clone().into(), "compositionend", false, ended),
                    Listener::active(input.into(), "beforeinput", false, before),
                ]
            });
            move || drop(listeners)
        }
    });

    let onkeydown = {
        let keys = keys.clone();
        move |event: KeyboardEvent| keys.pressed(&event)
    };
    let oninput = {
        let node = node.clone();
        move |event: InputEvent| {
            if let Some(input) = node.cast::<web_sys::HtmlTextAreaElement>() {
                keys.typed(&input, event.is_composing());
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
struct Props {
    handle: TerminalHandle,
    busy: bool,
    on_submit: Callback<String>,
    on_interrupt: Callback<()>,
    on_complete: Option<Callback<PromptLine, Vec<String>>>,
}

impl Act for Props {
    fn handle(&self) -> Option<TerminalHandle> {
        Some(self.handle.clone())
    }

    fn busy(&self) -> bool {
        self.busy
    }

    fn submit(&self, line: String) {
        self.on_submit.emit(line);
    }

    fn interrupt(&self) {
        self.on_interrupt.emit(());
    }

    fn complete(&self, line: PromptLine) -> Option<Vec<String>> {
        Some(self.on_complete.as_ref()?.emit(line))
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
    view: View,
    rows: Rows,
    heard: Heard,
    frame: Option<Frame>,
}

impl Component for Live {
    type Message = LiveMsg;
    type Properties = LiveProps;

    fn create(ctx: &Context<Self>) -> Self {
        let handle = &ctx.props().handle;
        let link = ctx.link().clone();
        let mut live = Self {
            view: handle.view(Tell::new(move || link.send_message(LiveMsg::Written))),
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
                self.view.set_asked(more);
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
}
