use leptos::html::Textarea;
use leptos::prelude::*;
use sockel_leptos08::{
    Button, ButtonSize, Cluster, CodeEditor, CodeEditorProps, CodeSnippet, CodeSpan, CodeToken,
    Completion, CompletionQuery, Completions, Diagnostic, ErrorBox, TextInput, code_editor_insert,
};
use sockel_yew023 as y;

use super::{Fields, Twin};
use crate::pages::code_editor::{
    FUNCTIONS, Shown as Edited, Told, check, complete as complete_word, highlight,
};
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

fn complete(query: CompletionQuery, bound: &[String]) -> Option<Completions> {
    let query = y::CompletionQuery::new(query.text, query.cursor, query.forced);
    let found = complete_word(query, bound)?;
    let items = found.items.iter().map(|item| {
        let label = item.label.to_string();
        let completion = Completion::new(label, item.text.clone(), item.select.clone());
        match &item.detail {
            Some(detail) => completion.detail(detail.to_string()),
            None => completion,
        }
    });
    Some(Completions::new(found.start, items.collect()))
}

/// The editor, in a row of inputs with a size, over buttons which put a name
/// at its cursor.
pub fn editor(state: ArcRwSignal<Edited>, on: Callback<Told>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text.clone());
    let checked = set.get(|s| s.diagnostics);
    let readonly = set.get(|s| s.readonly);
    let completes = set.get(|s| s.completions);
    let size = set.get(|s| s.size.map(Twin::twin));
    let compact = set.get(|s| s.size.is_some());
    let input_size = Signal::derive(move || size.get().unwrap_or_default());
    let bound = Memo::new(move |_| highlight(&text.get()).1);
    let highlighted = Memo::new(move |_| spans(highlight(&text.get()).0));
    let found = Memo::new(move |_| {
        let text = text.get();
        let (spans, bound) = highlight(&text);
        match checked.get() {
            true => diagnostics(check(&text, &spans, &bound)),
            false => Vec::new(),
        }
    });
    let area = NodeRef::<Textarea>::new();
    let editor = move || {
        let mut props = CodeEditorProps::builder()
            .value(text)
            .on_input(move |text| on.run(Told::Text(text)))
            .label("Expression")
            .spans(highlighted)
            .diagnostics(found)
            .rows(set.get(|s| s.rows))
            .size(size)
            .readonly(readonly)
            .class(Signal::derive(move || {
                compact.get().then(|| {
                    let class = [y::class::GROW, y::class::BASIS_LG];
                    class.join(" ")
                })
            }))
            .testid("code-editor")
            .node_ref(area)
            .build();
        props.complete = completes.get().then(|| {
            Callback::new(move |query| bound.with_untracked(|bound| complete(query, bound)))
        });
        CodeEditor(props)
    };
    let input = move |value,
                      told: fn(String) -> Told,
                      label: &'static str,
                      testid: &'static str| {
        view! {
            <TextInput value on_input=move |text| on.run(told(text)) label testid size=input_size
                class=[y::class::GROW, y::class::BASIS_SM].join(" ") />
        }
    };
    let row = move || {
        if !compact.get() {
            return editor.into_any();
        }
        let name = set.get(|s| s.name.clone());
        let kind = set.get(|s| s.kind.clone());
        view! {
            <Cluster nowrap=true>
                {input(name, Told::Name, "Name", "code-editor-row-name")}
                {input(kind, Told::Kind, "Type", "code-editor-row-type")}
                {editor}
            </Cluster>
        }
        .into_any()
    };
    let insert = move |name: String| {
        let label = format!("Insert {name}");
        let testid = format!("code-editor-insert-{name}");
        view! {
            <Button size=ButtonSize::Small disabled=readonly testid=testid
                on_click=move |_| { code_editor_insert(area, &name); }>
                {label}
            </Button>
        }
    };
    let inserts = move || {
        let names = bound.get().into_iter();
        let names = names.chain(FUNCTIONS.iter().map(|(name, _)| (*name).to_owned()));
        names.map(insert).collect_view()
    };
    view! {
        {row}
        <Cluster>{inserts}</Cluster>
    }
    .into_any()
}
