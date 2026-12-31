//! The code a page's component is rendered with, as an adopter writes it:
//! built from the page's control state, highlighted, and shown under the
//! frames with a Copy button.

use std::fmt::{Debug, Write};

use wasm_bindgen::{JsCast, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use yew::prelude::*;

use crate::class;
use crate::framework::Framework;

use sockel_yew023::{Card, Cluster, Gap, Inset, Justify, Stack};

/// One element of a snippet: a component or tag, its props, its children.
pub struct El {
    name: String,
    props: Vec<(&'static str, String)>,
    children: Vec<Child>,
}

enum Child {
    Line(String),
    El(El),
}

impl El {
    /// `name` is a component or a tag; an empty one is a fragment.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            props: Vec::new(),
            children: Vec::new(),
        }
    }

    /// `name="value"`.
    pub fn text(mut self, name: &'static str, value: &str) -> Self {
        let quoted = format!("{value:?}");
        self.props.push((name, quoted));
        self
    }

    pub fn text_if(self, on: bool, name: &'static str, value: &str) -> Self {
        if on { self.text(name, value) } else { self }
    }

    /// `name={expr}`.
    pub fn expr(mut self, name: &'static str, expr: impl Into<String>) -> Self {
        self.props.push((name, format!("{{{}}}", expr.into())));
        self
    }

    pub fn expr_if(self, on: bool, name: &'static str, expr: impl Into<String>) -> Self {
        if on { self.expr(name, expr) } else { self }
    }

    /// `name=true`, when on.
    pub fn flag(mut self, name: &'static str, on: bool) -> Self {
        if on {
            self.props.push((name, "true".to_owned()));
        }
        self
    }

    /// `name={Type::Variant}`, unless the value is its type's default.
    pub fn variant<T: Debug + Default + PartialEq>(self, name: &'static str, value: T) -> Self {
        let ty = std::any::type_name::<T>().rsplit("::").next().unwrap_or("");
        self.expr_if(value != T::default(), name, format!("{ty}::{value:?}"))
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.children.push(Child::Line(line.into()));
        self
    }

    pub fn line_if(self, on: bool, line: impl Into<String>) -> Self {
        if on { self.line(line) } else { self }
    }

    pub fn child(mut self, el: El) -> Self {
        self.children.push(Child::El(el));
        self
    }

    /// One prop per line once there are more than two; self-closing
    /// without children.
    fn write(&self, out: &mut String, depth: usize, framework: Framework) {
        let pad = "    ".repeat(depth);
        let props = |sep: &str| -> String {
            self.props
                .iter()
                .map(|(name, value)| match framework {
                    Framework::Yew023 => format!("{sep}{name}={value}"),
                    Framework::Leptos08 => format!("{sep}{}", leptos_prop(&self.name, name, value)),
                })
                .collect()
        };
        let multiline = self.props.len() > 2;
        let open = if multiline {
            format!("{}\n{pad}", props(&format!("\n{pad}    ")))
        } else {
            props(" ")
        };

        if self.children.is_empty() {
            let space = if multiline { "" } else { " " };
            let _ = writeln!(out, "{pad}<{}{open}{space}/>", self.name);
            return;
        }

        let _ = writeln!(out, "{pad}<{}{open}>", self.name);
        for child in &self.children {
            match child {
                Child::Line(line) => {
                    let line = match framework {
                        Framework::Yew023 => line.clone(),
                        Framework::Leptos08 => leptos(line),
                    };
                    let _ = writeln!(out, "{pad}    {line}");
                }
                Child::El(el) => el.write(out, depth + 1, framework),
            }
        }
        let _ = writeln!(out, "{pad}</{}>", self.name);
    }
}

/// The string literal `text` starts with, if it has no escapes, and the rest.
fn literal(text: &str) -> Option<(&str, &str)> {
    let (inner, _) = text.strip_prefix('"')?.split_once(['"', '\\'])?;
    let (literal, rest) = text.split_at_checked(inner.len().checked_add(2)?)?;
    literal.ends_with('"').then_some((literal, rest))
}

/// Yew's markup, or the Rust around it, as it is written for Leptos: slots
/// are functions, lists are collected and text needs no braces.
fn leptos(text: &str) -> String {
    let text = text
        .replace("html! {", "|| view! {")
        .replace("onclick=", "on_click=")
        .replace("use_node_ref()", "ElementRef::new()");
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some((before, braced)) = rest.split_once('{') {
        out.push_str(before);
        let inner = braced.trim_start();
        let spaced = braced.starts_with(' ');
        let markup = out.trim_end().is_empty() || out.trim_end().ends_with(['>', '{', '}']);
        let slot = out.ends_with("|| view! ");
        let tag = out.rsplit_once('<').map_or("", |(_, tag)| tag);
        let attribute = tag.starts_with(char::is_uppercase) && !tag.contains('>');

        if let Some((name, left)) = inner.split_once('}').filter(|_| attribute && !spaced)
            && out.ends_with(' ')
            && name.chars().all(word)
        {
            out.push_str(name);
            rest = left;
        } else if let Some(list) = inner.strip_prefix("for ").filter(|_| markup)
            && let Some((list, left)) = list.split_once(" }")
        {
            out.push_str(&format!("{{{list}.collect_view()}}"));
            rest = left;
        } else if let Some((text, after)) = literal(inner).filter(|_| spaced && (markup || slot))
            && let Some(left) = after.strip_prefix(" }")
        {
            if slot && let Some(function) = out.strip_suffix("view! ") {
                out = function.to_owned();
            }
            out.push_str(text);
            rest = left;
        } else {
            let after = inner.trim_start_matches(word);
            let name = inner.strip_suffix(after).unwrap_or_default();
            let lone = spaced && markup && !name.is_empty();
            match after.strip_prefix(" }").filter(|_| lone) {
                Some(left) => {
                    out.push_str(&format!("{{{name}}}"));
                    rest = left;
                }
                None => {
                    out.push('{');
                    rest = braced;
                }
            }
        }
    }
    out.push_str(rest);
    out
}

/// The slots which may come and go, and so take a `ViewFn` or a signal of one
/// but no plain closure.
const VIEW_FNS: &[(&str, &str)] = &[
    ("Composer", "send_icon"),
    ("Field", "hint"),
    ("Fieldset", "hint"),
    ("FormRow", "hint"),
    ("InlineEdit", "display"),
    ("SplitView", "detail"),
    ("Table", "bulk"),
    ("Table", "empty"),
];

/// A prop of the component or tag `el` as `view!` has it: without braces
/// around a name or a literal, and a component's by its name alone when it is
/// given a variable of that name. Its signals and callbacks are `Copy`, and it
/// takes a value where Yew wants an `Option`.
fn leptos_prop(el: &str, name: &str, value: &str) -> String {
    let component = el.starts_with(char::is_uppercase);
    let name = match name {
        "onclick" if component => "on_click",
        "onclick" => "on:click",
        name => name,
    };
    let inner = value.strip_prefix('{').and_then(|v| v.strip_suffix('}'));
    let Some(mut inner) = inner else {
        return format!("{name}={value}");
    };
    while let Some(some) = inner
        .strip_prefix("Some(")
        .and_then(|v| v.strip_suffix(')'))
    {
        inner = some;
    }
    let inner = inner.strip_suffix(".into()").unwrap_or(inner);
    let inner = inner
        .strip_prefix("AttrValue::from(")
        .and_then(|v| v.strip_suffix(')'))
        .unwrap_or(inner);
    let inner = inner.strip_prefix('*').unwrap_or(inner);
    let inner = match inner.strip_suffix(".clone()") {
        Some(own) if own == name && !matches!(own, "id" | "handle") => own,
        _ => inner,
    };
    let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | ':' | '.' | '-');
    if inner == name && component {
        name.to_owned()
    } else if literal(inner).is_some_and(|(_, rest)| rest.is_empty()) || inner.chars().all(word) {
        format!("{name}={inner}")
    } else {
        let inner = leptos(inner);
        if inner.starts_with("|| ") && VIEW_FNS.contains(&(el, name)) {
            format!("{name}={{ViewFn::from({inner})}}")
        } else {
            format!("{name}={{{inner}}}")
        }
    }
}

/// A snippet: any `let`s, then `html! { root }`.
pub fn snippet(lets: &[String], root: El) -> AttrValue {
    snippet_in(Framework::Yew023, lets, root)
}

/// A [`snippet`] in a framework's markup, an element's props and text written
/// as is usual there.
pub fn snippet_in(framework: Framework, lets: &[String], root: El) -> AttrValue {
    let mut out = String::new();
    for line in lets {
        let line = match framework {
            Framework::Yew023 => line.clone(),
            Framework::Leptos08 => leptos(line),
        };
        let _ = writeln!(out, "{line}");
    }
    if !lets.is_empty() {
        out.push('\n');
    }
    let _ = writeln!(out, "{} {{", framework.markup());
    root.write(&mut out, 1, framework);
    out.push('}');
    out.into()
}

/// `{ for name.iter().map(each) } // N things`, the line for a list of
/// children.
pub fn each(list: &str, each: &str, count: usize, thing: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{{ for {list}.iter().map({each}) }} // {count} {thing}{plural}")
}

/// [`each`] in a framework's markup.
pub fn each_in(framework: Framework, list: &str, item: &str, count: usize, thing: &str) -> String {
    match framework {
        Framework::Yew023 => each(list, item, count, thing),
        Framework::Leptos08 => {
            let plural = if count == 1 { "" } else { "s" };
            format!("{{{list}.iter().map({item}).collect_view()}} // {count} {thing}{plural}")
        }
    }
}

/// `{ "text" }`.
pub fn text_node(text: &str) -> String {
    format!("{{ {text:?} }}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Str,
    Comment,
    Keyword,
    Tag,
    Attr,
    Type,
    Number,
    Punct,
}

impl Kind {
    fn class(self) -> &'static str {
        match self {
            Kind::Str => class::CODE_STRING,
            Kind::Comment => class::CODE_COMMENT,
            Kind::Keyword => class::CODE_KEYWORD,
            Kind::Tag => class::CODE_TAG,
            Kind::Attr => class::CODE_ATTR,
            Kind::Type => class::CODE_TYPE,
            Kind::Number => class::CODE_NUMBER,
            Kind::Punct => class::CODE_PUNCT,
        }
    }
}

const KEYWORDS: &[&str] = &[
    "let", "move", "for", "in", "if", "else", "fn", "use", "true", "false", "Some", "None",
];

const PUNCT: &[char] = &[
    '<', '>', '{', '}', '/', '=', '(', ')', '|', ',', '.', ';', '!', '&', '[', ']', ':',
];

/// Rust, `html!` and `view!` source cut into tokens: each piece of `src` in order,
/// with its kind (`None` for whitespace and plain names).
pub fn tokens(src: &str) -> Vec<(Option<Kind>, &str)> {
    let mut out = Vec::new();
    let mut plain = 0;
    let mut i = 0;
    let word = |c: char| c.is_alphanumeric() || c == '_';

    while i < src.len() {
        let rest = &src[i..];
        let c = rest.chars().next().unwrap_or_default();

        let found = if c == '"' {
            let mut end = 1;
            let mut escaped = false;
            for (at, ch) in rest.char_indices().skip(1) {
                end = at + ch.len_utf8();
                match ch {
                    '\\' if !escaped => escaped = true,
                    '"' if !escaped => break,
                    _ => escaped = false,
                }
            }
            Some((Kind::Str, end))
        } else if rest.starts_with("//") {
            Some((Kind::Comment, rest.find('\n').unwrap_or(rest.len())))
        } else if c.is_ascii_digit() && !src[..i].ends_with(word) {
            Some((
                Kind::Number,
                rest.find(|c: char| !word(c)).unwrap_or(rest.len()),
            ))
        } else if word(c) && !src[..i].ends_with(word) {
            let len = rest.find(|c: char| !word(c)).unwrap_or(rest.len());
            let name = &rest[..len];
            let after = &rest[len..];
            if matches!(name, "html" | "view") && after.starts_with('!') {
                Some((Kind::Keyword, len + 1))
            } else if KEYWORDS.contains(&name) {
                Some((Kind::Keyword, len))
            } else if src[..i].ends_with('<') || src[..i].ends_with("</") {
                Some((Kind::Tag, len))
            } else if after.starts_with('=') && !after.starts_with("==") {
                Some((Kind::Attr, len))
            } else if c.is_uppercase() {
                Some((Kind::Type, len))
            } else {
                i += len;
                continue;
            }
        } else if PUNCT.contains(&c) {
            Some((
                Kind::Punct,
                rest.find(|c| !PUNCT.contains(&c)).unwrap_or(rest.len()),
            ))
        } else {
            None
        };

        match found {
            Some((kind, len)) => {
                if plain < i {
                    out.push((None, &src[plain..i]));
                }
                // A tag name follows `<` or `</`: end the punctuation there.
                let len = if kind == Kind::Punct {
                    rest[..len]
                        .find('<')
                        .map(|at| at + 1 + usize::from(rest[at + 1..len].starts_with('/')))
                        .unwrap_or(len)
                } else {
                    len
                };
                out.push((Some(kind), &rest[..len]));
                i += len;
                plain = i;
            }
            None => i += c.len_utf8(),
        }
    }

    if plain < src.len() {
        out.push((None, &src[plain..]));
    }
    out
}

pub fn highlight(src: &str) -> Html {
    tokens(src)
        .into_iter()
        .map(|(kind, text)| match kind {
            Some(kind) => html! { <span class={kind.class()}>{ text.to_owned() }</span> },
            None => html! { { text.to_owned() } },
        })
        .collect()
}

fn copy(text: &str, copied: UseStateHandle<bool>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let written = window.navigator().clipboard().write_text(text);

    wasm_bindgen_futures::spawn_local(async move {
        if JsFuture::from(written).await.is_err() {
            return;
        }
        copied.set(true);
        let reset = Closure::once_into_js(move || copied.set(false));
        let _ = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(reset.unchecked_ref(), 1500);
    });
}

#[derive(Properties, PartialEq)]
pub struct CodeCardProps {
    pub code: AttrValue,
}

/// The snippet, highlighted, in a card with a Copy button that keeps its
/// width as its label changes; long lines scroll inside it.
#[function_component]
pub fn CodeCard(props: &CodeCardProps) -> Html {
    let copied = use_state(|| false);
    let onclick = {
        let code = props.code.clone();
        let copied = copied.clone();
        Callback::from(move |_: MouseEvent| copy(&code, copied.clone()))
    };
    let label = |text: &'static str, on: bool| {
        html! { <span class={classes!(class::SWAP_ITEM, (!on).then_some(class::OFF))}>{ text }</span> }
    };

    html! {
        <Card inset={Inset::Compact}>
            <Stack gap={Gap::Snug}>
                <Cluster justify={Justify::Between}>
                    <span class={class::CONTROL_LABEL}>{ "Code" }</span>
                    <button type="button" class={classes!(class::BUTTON, class::SMALL)} {onclick}>
                        <span class={class::SWAP} aria-live="polite">
                            { label("Copy", !*copied) }
                            { label("Copied", *copied) }
                        </span>
                    </button>
                </Cluster>
                <pre class={classes!(class::CODE, sockel_yew023::class::SCROLL_AREA)}>
                    <code>{ highlight(&props.code) }</code>
                </pre>
            </Stack>
        </Card>
    }
}

#[cfg(test)]
mod tests {
    use super::{El, Kind, each, leptos, snippet, snippet_in, tokens};
    use crate::framework::Framework;

    use sockel_yew023::Gap;

    fn kinds(src: &str) -> Vec<(Option<Kind>, &str)> {
        tokens(src)
            .into_iter()
            .filter(|(_, t)| !t.trim().is_empty())
            .collect()
    }

    #[test]
    fn each_token_kind_gets_its_class() {
        let src = "html! { <Stack gap={Gap::Loose} flush=true label=\"a \\\"b\\\"\" n={3}>{ x } // two\n</Stack> }";
        assert_eq!(
            kinds(src),
            vec![
                (Some(Kind::Keyword), "html!"),
                (Some(Kind::Punct), "{"),
                (Some(Kind::Punct), "<"),
                (Some(Kind::Tag), "Stack"),
                (Some(Kind::Attr), "gap"),
                (Some(Kind::Punct), "={"),
                (Some(Kind::Type), "Gap"),
                (Some(Kind::Punct), "::"),
                (Some(Kind::Type), "Loose"),
                (Some(Kind::Punct), "}"),
                (Some(Kind::Attr), "flush"),
                (Some(Kind::Punct), "="),
                (Some(Kind::Keyword), "true"),
                (Some(Kind::Attr), "label"),
                (Some(Kind::Punct), "="),
                (Some(Kind::Str), "\"a \\\"b\\\"\""),
                (Some(Kind::Attr), "n"),
                (Some(Kind::Punct), "={"),
                (Some(Kind::Number), "3"),
                (Some(Kind::Punct), "}>{"),
                (None, " x "),
                (Some(Kind::Punct), "}"),
                (Some(Kind::Comment), "// two"),
                (Some(Kind::Punct), "</"),
                (Some(Kind::Tag), "Stack"),
                (Some(Kind::Punct), ">"),
                (Some(Kind::Punct), "}"),
            ]
            .into_iter()
            .filter(|(_, t)| !t.trim().is_empty())
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn tokens_round_trip_the_text() {
        let src = "let a = b(\"<&>\", 'c'); // é\nhtml! { <a href=\"#\">{ \"x\" }</a> }";
        let joined: String = tokens(src).into_iter().map(|(_, t)| t).collect();
        assert_eq!(joined, src);
    }

    #[test]
    fn yew_markup_is_written_for_leptos() {
        for (yew, want) in [
            ("{ \"Save\" }", "\"Save\""),
            ("{ body }", "{body}"),
            ("<p>{ \"a\" }</p>", "<p>\"a\"</p>"),
            (
                "{ for rows.iter().map(row) } // 3 rows",
                "{rows.iter().map(row).collect_view()} // 3 rows",
            ),
            ("html! { \"Menu\" }", "|| \"Menu\""),
            (
                "html! { <Button onclick={done}>{ \"Done\" }</Button> }",
                "|| view! { <Button on_click={done}>\"Done\"</Button> }",
            ),
            ("|| view! { { \"a\" } }", "|| view! { \"a\" }"),
            (
                "if a { \"b\" } else { \"c\" }",
                "if a { \"b\" } else { \"c\" }",
            ),
            (
                "html! { <Nav label=\"a\" {items} {on_select} /> }",
                "|| view! { <Nav label=\"a\" items on_select /> }",
            ),
            ("{ \"a \\\"b\\\"\" }", "{ \"a \\\"b\\\"\" }"),
        ] {
            assert_eq!(leptos(yew), want, "{yew}");
        }
    }

    #[test]
    fn props_are_written_for_leptos() {
        let field = El::new("input").expr("id", "id").expr("onclick", "pick");
        let menu = El::new("Menu")
            .expr("text", "html! { \"File\" }")
            .expr("open", "*open")
            .expr("on_toggle", "on_toggle.clone()")
            .expr("onclick", "pick")
            .expr("tip", "Some(\"Files\".into())")
            .child(field);
        assert_eq!(
            snippet_in(Framework::Leptos08, &[], menu).as_str(),
            "view! {\n    <Menu\n        text={|| \"File\"}\n        open\n        on_toggle\n        \
             on_click=pick\n        tip=\"Files\"\n    >\n        \
             <input id=id on:click=pick />\n    </Menu>\n}"
        );
    }

    #[test]
    fn a_slot_which_comes_and_goes_is_given_a_view_fn() {
        let hint = |name| {
            let field = El::new(name).expr("hint", "html! { \"Why\" }");
            snippet_in(Framework::Leptos08, &[], field)
        };
        assert_eq!(
            hint("Field").as_str(),
            "view! {\n    <Field hint={ViewFn::from(|| \"Why\")} />\n}"
        );
        assert_eq!(
            hint("EmptyState").as_str(),
            "view! {\n    <EmptyState hint={|| \"Why\"} />\n}"
        );
    }

    #[test]
    fn defaults_are_left_out_and_no_children_self_closes() {
        let code = snippet(
            &[],
            El::new("Stack")
                .variant("gap", Gap::Normal)
                .flag("flush", false),
        );
        assert_eq!(code, "html! {\n    <Stack />\n}");

        let code = snippet(&[], El::new("Stack").variant("gap", Gap::Loose));
        assert_eq!(code, "html! {\n    <Stack gap={Gap::Loose} />\n}");
    }

    #[test]
    fn more_than_two_props_go_one_per_line() {
        let code = snippet(
            &[],
            El::new("Cluster")
                .variant("gap", Gap::Wide)
                .flag("inline", true)
                .text("tag", "ul")
                .line(each("items", "item", 1, "item")),
        );
        assert_eq!(
            code,
            "html! {\n    <Cluster\n        gap={Gap::Wide}\n        inline=true\n        tag=\"ul\"\n    >\n        { for items.iter().map(item) } // 1 item\n    </Cluster>\n}"
        );

        let code = snippet(
            &[],
            El::new("Toolbar")
                .text("label", "a")
                .flag("boxed", true)
                .flag("small", true),
        );
        assert_eq!(
            code,
            "html! {\n    <Toolbar\n        label=\"a\"\n        boxed=true\n        small=true\n    />\n}"
        );
    }
}
