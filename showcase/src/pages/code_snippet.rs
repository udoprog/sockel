//! The CodeSnippet page: one line of the CodeEditor page's toy language,
//! highlighted by its highlighter, with marks, alone, in an ErrorBox or
//! inline.

use std::rc::Rc;

use yew::prelude::*;

use sockel_yew023::{
    CodeSnippet, CodeSpan, Diagnostic, ErrorBox, Gap, Severity, Stack, code_snippet,
};

use super::code_editor::highlight;
use super::leptos::code as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

pub const LINE: &str = "let total = round(price * rate(\"SE\")) + shiping + handling_for_the_selected_region_and_carrier(order)";

/// The marks on [`LINE`], as a checker would report them.
pub fn marks() -> Vec<Diagnostic> {
    let at = |word: &str| {
        let start = LINE.find(word).unwrap_or(0);
        start..start + word.len()
    };

    vec![
        Diagnostic::new(at("shiping"), Severity::Error, "unknown name `shiping`"),
        Diagnostic::new(
            at("rate(\"SE\")"),
            Severity::Info,
            "looked up once per order",
        ),
        Diagnostic::new(
            at("handling_for_the_selected_region_and_carrier"),
            Severity::Warning,
            "deprecated: use `handling(order)`",
        ),
    ]
}

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub spans: bool,
    pub marks: bool,
    pub inline: bool,
    pub in_error: bool,
}

#[function_component]
pub fn CodeSnippetPage() -> Html {
    let framework = use_framework();
    let spans = use_state(|| true);
    let marked = use_state(|| true);
    let inline = use_state(|| false);
    let in_error = use_state(|| true);

    let controls = html! {
        <>
            <Toggle label="spans" value={*spans} on_change={bind(&spans)} />
            <Toggle label="marks" value={*marked} on_change={bind(&marked)} />
            <Toggle label="inline" value={*inline} on_change={bind(&inline)} />
            <Toggle label="in ErrorBox" value={*in_error} on_change={bind(&in_error)} />
        </>
    };

    let el = El::new("CodeSnippet")
        .expr("code", "line")
        .expr_if(*spans, "spans", "highlight(line)")
        .expr_if(*marked, "marks", "check(line)")
        .flag("inline", *inline);
    let code = if *in_error {
        snippet_in(
            framework,
            &[],
            El::new("ErrorBox")
                .text("title", "Could not check the expression")
                .line("\"unknown name `shiping`\"")
                .child(el),
        )
    } else {
        snippet_in(framework, &[], el)
    };

    let sample = match framework {
        Framework::Yew023 => {
            let highlighted = if *spans {
                Rc::<[CodeSpan]>::from(highlight(LINE).0)
            } else {
                Rc::from([])
            };
            let found = if *marked {
                Rc::<[Diagnostic]>::from(marks())
            } else {
                Rc::from([])
            };
            let shown = html! {
                <CodeSnippet code={LINE} spans={highlighted} marks={found} inline={*inline}
                    testid="code-snippet" />
            };
            if *in_error {
                html! {
                    <ErrorBox title="Could not check the expression">
                        { if *inline { "unknown name `shiping` in " } else { "unknown name `shiping`" } }
                        { shown }
                    </ErrorBox>
                }
            } else {
                shown
            }
        }
        Framework::Leptos08 => {
            let state = Shown {
                spans: *spans,
                marks: *marked,
                inline: *inline,
                in_error: *in_error,
            };
            html! {
                <Island<Shown, ()> {state} on_event={Callback::noop()}
                    view={leptos::snippet as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `CodeSnippet` to display read-only source code with syntax \
                   highlighting and diagnostic underlines, either as a horizontally scrolling \
                   block or inline inside a sentence or table cell. Pass the source text in \
                   `code`, optional token ranges in `spans` (using the same `CodeSpan` type as \
                   `CodeEditor`), and diagnostic ranges in `marks` so each underlined span shows \
                   its message as a tooltip. Set `inline` to render a `<code>` element instead of \
                   a `<pre>` block, or place a block snippet directly inside an `ErrorBox` to \
                   point at the offending expression. Toggle the controls below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                <span class={class::CONTROL_LABEL}>
                    { format!("code_snippet({}) → \"{}\"", *inline, code_snippet(*inline).to_string()) }
                </span>
            </Demo>
        </Stack>
    }
}
