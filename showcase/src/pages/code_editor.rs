//! The CodeEditor page, with a toy highlighter, diagnostics and completions
//! for a small expression language.

use std::iter::Peekable;
use std::rc::Rc;
use std::str::CharIndices;

use yew::prelude::*;

use sockel_yew023::{
    Button, ButtonSize, Cluster, CodeEditor, CodeSpan, CodeToken, Completion, CompletionQuery,
    Completions, Diagnostic, Gap, InputSize, Severity, Stack, TextInput, code_editor,
    code_editor_compact, code_editor_insert,
};

use super::leptos::code as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const SAMPLE: &str = "// The price with tax, rounded.\nlet price = 120\nlet tax = rate(\"SE\")\nif price > 100 {\n\tround(price * tax)\n} else {\n\tprice + shiping\n}\n";

const KEYWORDS: &[&str] = &["let", "if", "else", "fn", "return", "true", "false"];
pub const FUNCTIONS: &[(&str, &str)] = &[
    ("rate", "the tax rate of a country"),
    ("round", "to the nearest whole number"),
    ("min", "the least of two"),
    ("max", "the greatest of two"),
];

const ROWS: &[(&str, u32)] = &[("2", 2), ("4", 4), ("8", 8)];

/// No size: the full editor; a size: one line in a row of inputs.
const SIZES: &[(&str, Option<InputSize>)] = &[
    ("none", None),
    ("regular", Some(InputSize::Regular)),
    ("small", Some(InputSize::Small)),
    ("touch", Some(InputSize::Touch)),
];

const LINE: &str = "round(price * rate(\"SE\"))";

/// Takes the chars `f` accepts, moving `end` past them.
fn eat(chars: &mut Peekable<CharIndices<'_>>, end: &mut usize, f: impl Fn(char) -> bool) {
    while let Some((i, c)) = chars.next_if(|&(_, c)| f(c)) {
        *end = i.saturating_add(c.len_utf8());
    }
}

/// The spans of `text`, and the names `let` binds.
pub fn highlight(text: &str) -> (Vec<CodeSpan>, Vec<String>) {
    let mut spans = Vec::new();
    let mut bound = Vec::new();
    let mut chars = text.char_indices().peekable();
    let mut after_let = false;
    let rest = |at: usize| text.get(at..).unwrap_or_default();

    while let Some((start, c)) = chars.next() {
        let mut end = start.saturating_add(c.len_utf8());

        let token = if c == '/' && rest(end).starts_with('/') {
            eat(&mut chars, &mut end, |c| c != '\n');
            CodeToken::Comment
        } else if c == '"' {
            eat(&mut chars, &mut end, |c| c != '"' && c != '\n');
            if chars.next_if(|&(_, c)| c == '"').is_some() {
                end = end.saturating_add(1);
                CodeToken::String
            } else {
                CodeToken::Error
            }
        } else if c.is_ascii_digit() {
            eat(&mut chars, &mut end, |c| c.is_ascii_digit() || c == '.');
            CodeToken::Number
        } else if c.is_alphabetic() || c == '_' {
            eat(&mut chars, &mut end, |c| c.is_alphanumeric() || c == '_');
            let word = text.get(start..end).unwrap_or_default();
            if after_let {
                bound.push(word.to_owned());
            }
            after_let = word == "let";
            if KEYWORDS.contains(&word) {
                CodeToken::Keyword
            } else if rest(end).starts_with('(') {
                CodeToken::Function
            } else {
                CodeToken::Name
            }
        } else if "+-*/<>=!&|".contains(c) {
            CodeToken::Operator
        } else if "(){}[],.;".contains(c) {
            CodeToken::Punctuation
        } else {
            continue;
        };

        spans.push(CodeSpan::new(start..end, token));
    }

    (spans, bound)
}

/// A warning for each unknown name, an error for each unclosed string and
/// an unbalanced bracket.
pub fn check(text: &str, spans: &[CodeSpan], bound: &[String]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut depth = 0u32;

    for span in spans {
        let word = text.get(span.range.clone()).unwrap_or_default();
        match span.token {
            CodeToken::Name if !bound.iter().any(|b| b == word) => out.push(Diagnostic::new(
                span.range.clone(),
                Severity::Warning,
                format!("unknown name `{word}`"),
            )),
            CodeToken::Function if !FUNCTIONS.iter().any(|(f, _)| *f == word) => {
                out.push(Diagnostic::new(
                    span.range.clone(),
                    Severity::Info,
                    format!("`{word}` is not a built-in function"),
                ))
            }
            CodeToken::Error => out.push(Diagnostic::new(
                span.range.clone(),
                Severity::Error,
                "unclosed string",
            )),
            CodeToken::Punctuation if "({[".contains(word) => depth = depth.saturating_add(1),
            CodeToken::Punctuation if ")}]".contains(word) => match depth.checked_sub(1) {
                Some(less) => depth = less,
                None => out.push(Diagnostic::new(
                    span.range.clone(),
                    Severity::Error,
                    "nothing to close",
                )),
            },
            _ => {}
        }
    }

    if depth > 0 {
        out.push(Diagnostic::new(
            text.len()..text.len(),
            Severity::Error,
            "a bracket is left open",
        ));
    }

    out
}

/// The words starting with the one before the cursor.
pub fn complete(query: CompletionQuery, bound: &[String]) -> Option<Rc<Completions>> {
    let before = query.text.get(..query.cursor)?;
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric() || *c == '_')
        .last()
        .map_or(query.cursor, |(i, _)| i);
    let word = before.get(start..)?;

    if word.is_empty() && !query.forced {
        return None;
    }

    let after = query.text.get(query.cursor..)?;
    let head = before.get(..start)?;
    let names = bound
        .iter()
        .map(|b| (b.as_str(), "a name"))
        .chain(FUNCTIONS.iter().copied())
        .chain(KEYWORDS.iter().map(|k| (*k, "a keyword")));
    let mut seen = Vec::new();

    let items = names
        .filter(|(name, _)| name.starts_with(word) && *name != word)
        .filter(|(name, _)| {
            let new = !seen.contains(name);
            seen.push(*name);
            new
        })
        .map(|(name, detail)| {
            let call = FUNCTIONS.iter().any(|(f, _)| *f == name);
            let insert = if call {
                format!("{name}()")
            } else {
                name.to_owned()
            };
            let at = start
                .saturating_add(name.len())
                .saturating_add(usize::from(call));
            Completion::new(name.to_owned(), format!("{head}{insert}{after}"), at..at)
                .detail(detail)
        })
        .collect::<Vec<_>>();

    Some(Rc::new(Completions::new(start, items)))
}

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub text: String,
    pub diagnostics: bool,
    pub completions: bool,
    pub readonly: bool,
    pub rows: u32,
    pub size: Option<InputSize>,
    pub name: String,
    pub kind: String,
}

/// What the editor and the inputs beside it told.
pub enum Told {
    Text(String),
    Name(String),
    Kind(String),
}

#[function_component]
pub fn CodeEditorPage() -> Html {
    let framework = use_framework();
    let text = use_state(|| AttrValue::from(SAMPLE));
    let diagnostics = use_state(|| true);
    let completions = use_state(|| true);
    let readonly = use_state(|| false);
    let rows = use_state(|| 4u32);
    let size = use_state(|| None::<InputSize>);
    let line = use_state(|| AttrValue::from(LINE));
    let name = use_state(|| AttrValue::from("total"));
    let kind = use_state(|| AttrValue::from("number"));
    let editor = use_node_ref();

    let controls = html! {
        <>
            <Toggle label="diagnostics" value={*diagnostics} on_change={bind(&diagnostics)} />
            <Toggle label="complete" value={*completions} on_change={bind(&completions)} />
            <Toggle label="readonly" value={*readonly} on_change={bind(&readonly)} />
            <Select<u32> label="rows" options={ROWS} value={*rows} on_change={bind(&rows)} />
            <Select<Option<InputSize>> label="size" options={SIZES} value={*size} on_change={bind(&size)} />
        </>
    };
    let compact = *size;
    let size_expr = compact.map(|s| format!("InputSize::{s:?}"));
    let el = El::new("CodeEditor");
    let el = match framework {
        Framework::Yew023 => el
            .expr("value", "(*text).clone()")
            .expr("on_input", "set_text"),
        Framework::Leptos08 => el
            .expr("value", "text")
            .expr("on_input", "move |value| text.set(value)"),
    };
    let el = el.text("label", "Expression");
    let (spans, found, asked, node_ref) = match framework {
        Framework::Yew023 => (
            "(*spans).clone()",
            "(*diagnostics).clone()",
            "Some(complete)",
            "editor.clone()",
        ),
        Framework::Leptos08 => ("spans", "diagnostics", "complete", "editor"),
    };
    let el = el
        .expr("spans", spans)
        .expr_if(*diagnostics, "diagnostics", found)
        .expr_if(*completions, "complete", asked)
        .expr_if(*rows != 4 && compact.is_none(), "rows", rows.to_string())
        .expr_if(compact.is_some(), "size", size_expr.unwrap_or_default())
        .flag("readonly", *readonly)
        .expr("node_ref", node_ref);
    let lets: &[&str] = match framework {
        Framework::Yew023 => &[
            "// set_text does text.set(value.into()): passing it on is an Rc clone.",
            "let text = use_state(AttrValue::default);",
            "// Highlighted and checked once per edit, not once per render.",
            "let spans = use_memo((*text).clone(), |text| Rc::<[CodeSpan]>::from(highlight(text)));",
            "let diagnostics = use_memo((*text).clone(), |text| Rc::<[Diagnostic]>::from(check(text)));",
        ],
        Framework::Leptos08 => &[
            "let text = RwSignal::new(String::new());",
            "// Highlighted and checked once per edit.",
            "let spans = Memo::new(move |_| text.with(|text| highlight(text)));",
            "let diagnostics = Memo::new(move |_| text.with(|text| check(text)));",
            "let editor = NodeRef::new();",
        ],
    };
    let lets: Vec<_> = lets.iter().map(|line| (*line).to_owned()).collect();
    let code = snippet_in(framework, &lets, el);

    // Highlighted and checked once per edit: the toggles re-render the
    // page without touching the text.
    let shown = if compact.is_some() {
        (*line).clone()
    } else {
        (*text).clone()
    };
    let highlighted = use_memo(shown.clone(), |text| {
        let (spans, bound) = highlight(text);
        (Rc::<[CodeSpan]>::from(spans), Rc::<[String]>::from(bound))
    });
    let (spans, bound) = (*highlighted).clone();
    let found = use_memo((shown.clone(), *diagnostics), {
        let spans = spans.clone();
        let bound = bound.clone();
        move |(text, on)| -> Rc<[Diagnostic]> {
            if *on {
                check(text, &spans, &bound).into()
            } else {
                Rc::from([])
            }
        }
    });
    let found = (*found).clone();
    let count = |s: Severity| found.iter().filter(|d| d.severity == s).count();
    let (errors, warnings, notes) = (
        count(Severity::Error),
        count(Severity::Warning),
        count(Severity::Info),
    );
    let invalid = errors > 0;
    let complete = completions.then(|| {
        let bound = bound.clone();
        Callback::from(move |query: CompletionQuery| complete(query, &bound))
    });
    let on_input = {
        let (text, line) = (text.clone(), line.clone());
        Callback::from(move |value: String| match compact {
            Some(_) => line.set(value.into()),
            None => text.set(value.into()),
        })
    };
    let state = Shown {
        text: shown.to_string(),
        diagnostics: *diagnostics,
        completions: *completions,
        readonly: *readonly,
        rows: *rows,
        size: compact,
        name: name.to_string(),
        kind: kind.to_string(),
    };
    let on_event = {
        let (on_input, name, kind) = (on_input.clone(), name.clone(), kind.clone());
        Callback::from(move |told: Told| match told {
            Told::Text(text) => on_input.emit(text),
            Told::Name(text) => name.set(text.into()),
            Told::Kind(text) => kind.set(text.into()),
        })
    };
    let value = shown;
    // A press on a name puts it at the cursor, as a list of names beside
    // the editor would.
    let inserts = bound
        .iter()
        .map(String::as_str)
        .chain(FUNCTIONS.iter().map(|(f, _)| *f))
        .map(|name| {
            let (editor, name) = (editor.clone(), name.to_owned());
            let label = format!("Insert {name}");
            let testid = format!("code-editor-insert-{name}");
            let onclick = Callback::from(move |_: MouseEvent| {
                code_editor_insert(&editor, &name);
            });
            html! {
                <Button size={ButtonSize::Small} disabled={*readonly} {onclick} {testid}>{ label }</Button>
            }
        })
        .collect::<Html>();

    let editor_html = html! {
        <CodeEditor {value} {on_input} label="Expression" {spans}
            diagnostics={found} {complete} size={compact}
            class={classes!(compact.map(|_| [sockel_yew023::class::GROW, sockel_yew023::class::BASIS_LG]))}
            rows={*rows} readonly={*readonly} testid="code-editor" node_ref={editor.clone()} />
    };
    let about = match compact {
        Some(size) => format!(
            "{errors} errors, {warnings} warnings, {notes} notes. Compact single-line mode: Enter does not insert a newline (so an ancestor's onkeydown can handle it), Tab moves focus, and Ctrl+Space opens completions. code_editor_compact(InputSize::{size:?}, {invalid}) → \"{}\"",
            code_editor_compact(size, invalid).to_string(),
        ),
        None => format!(
            "{errors} errors, {warnings} warnings, {notes} notes. Press Tab or Shift+Tab to indent, Enter to keep indentation, and Ctrl+Space for completions. code_editor({invalid}) → \"{}\"",
            code_editor(invalid).to_string(),
        ),
    };
    let input = |state: &UseStateHandle<AttrValue>, label: &'static str, testid: &'static str| {
        let state = state.clone();
        let value = (*state).clone();
        let on_input = Callback::from(move |v: String| state.set(v.into()));
        html! {
            <TextInput {value} {on_input} {label} {testid}
                size={compact.unwrap_or_default()}
                class={classes!(sockel_yew023::class::GROW, sockel_yew023::class::BASIS_SM)} />
        }
    };

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                if compact.is_some() {
                    <Cluster nowrap=true>
                        { input(&name, "Name", "code-editor-row-name") }
                        { input(&kind, "Type", "code-editor-row-type") }
                        { editor_html }
                    </Cluster>
                } else {
                    { editor_html }
                }
                <Cluster>{ inserts }</Cluster>
            </>
        },
        Framework::Leptos08 => html! {
            <Island<Shown, Told> {state} {on_event} view={leptos::editor as fn(_, _) -> _} />
        },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `CodeEditor` for editing expressions, scripts, or configuration with \
                   language-agnostic syntax highlighting, inline diagnostics, and cursor-anchored \
                   completions. Supply `value`, `on_input`, and memoised `spans` (`Rc<[CodeSpan]>`) \
                   plus optional `diagnostics` (`Rc<[Diagnostic]>`) and a `complete` callback \
                   (triggered while typing or with Ctrl+Space); offsets are UTF-8 byte indices \
                   (use `char_to_byte` if your analyser counts characters). In multi-line mode \
                   (sized by `rows`, default `4`), Tab and Shift+Tab indent and Enter preserves \
                   indentation while keeping native browser undo; set `size` (`Some(InputSize)`) \
                   for a single-line compact editor without a gutter that aligns with `TextInput`s \
                   in a row. Pass `node_ref` to insert text programmatically at the caret with \
                   `code_editor_insert`, as the buttons below demonstrate. Try the controls below \
                   and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { sample }
                <span class={class::CONTROL_LABEL}>{ about }</span>
            </Demo>
        </Stack>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_highlights_and_checks() {
        let (spans, bound) = highlight(SAMPLE);
        assert_eq!(bound, ["price", "tax"]);
        assert_eq!(spans[0].token, CodeToken::Comment);
        let found = check(SAMPLE, &spans, &bound);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(&SAMPLE[found[0].range.clone()], "shiping");
    }

    #[test]
    fn completes_the_word_at_the_cursor() {
        let query = CompletionQuery::new("let price = 1\npr", 16, false);
        let got = complete(query, &["price".into()]).unwrap();
        assert_eq!(got.start, 14);
        assert_eq!(got.items[0].text, "let price = 1\nprice");
    }
}
