use leptos::prelude::*;
use sockel_leptos08::{CodeSnippet, CodeSpan, CodeToken, Diagnostic, ErrorBox};
use sockel_yew023 as y;

use super::{Fields, Twin};
use crate::pages::code_editor::highlight;
use crate::pages::code_snippet::{LINE, Shown, marks};

fn token(token: y::CodeToken) -> CodeToken {
    match token {
        y::CodeToken::Keyword => CodeToken::Keyword,
        y::CodeToken::Member => CodeToken::Member,
        y::CodeToken::Type => CodeToken::Type,
        y::CodeToken::Function => CodeToken::Function,
        y::CodeToken::Number => CodeToken::Number,
        y::CodeToken::String => CodeToken::String,
        y::CodeToken::Comment => CodeToken::Comment,
        y::CodeToken::Operator => CodeToken::Operator,
        y::CodeToken::Punctuation => CodeToken::Punctuation,
        y::CodeToken::Error => CodeToken::Error,
        y::CodeToken::Class(class) => CodeToken::Class(class),
        _ => CodeToken::Name,
    }
}

fn spans(spans: Vec<y::CodeSpan>) -> Vec<CodeSpan> {
    let spans = spans.into_iter();
    spans
        .map(|span| CodeSpan::new(span.range, token(span.token)))
        .collect()
}

fn diagnostics(found: Vec<y::Diagnostic>) -> Vec<Diagnostic> {
    let found = found.into_iter();
    found
        .map(|d| Diagnostic::new(d.range, d.severity.twin(), d.message.to_string()))
        .collect()
}

pub fn snippet(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let highlighted = set.get(|s| s.spans);
    let marked = set.get(|s| s.marks);
    let inline = set.get(|s| s.inline);
    let in_error = set.get(|s| s.in_error);
    let highlighted = Signal::derive(move || match highlighted.get() {
        true => spans(highlight(LINE).0),
        false => Vec::new(),
    });
    let marked = Signal::derive(move || match marked.get() {
        true => diagnostics(marks()),
        false => Vec::new(),
    });
    // Which element it is is fixed once it is made.
    let shown = move || {
        let inline = inline.get();
        let snippet = move || {
            view! { <CodeSnippet code=LINE spans=highlighted marks=marked inline testid="code-snippet" /> }
        };
        if !in_error.get() {
            return snippet().into_any();
        }
        let message = if inline {
            "unknown name `shiping` in "
        } else {
            "unknown name `shiping`"
        };
        view! {
            <ErrorBox title="Could not check the expression">{message} {snippet()}</ErrorBox>
        }
        .into_any()
    };
    shown.into_any()
}
