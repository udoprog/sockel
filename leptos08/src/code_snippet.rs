//! CodeSnippet: code shown as written, never wrapped, with the app's
//! highlighting and marked spans underlined as CodeEditor underlines
//! diagnostics (`style/_code-snippet.scss`). A block scrolls sideways; an
//! inline one sits in a line of text or a table cell.

use leptos::prelude::*;

use crate::class;
use crate::code::{CodeSpan, Diagnostic, snippet_parts};
use crate::props::{own, tagged};

/// The classes of a code snippet: `code-snippet`, and `inline` for one in
/// the text around it.
pub fn code_snippet(inline: bool) -> String {
    classes!(class::CODE_SNIPPET, inline.then_some(class::INLINE))
}

/// Code shown as written, `spans` highlighted and `marks` underlined: a
/// `<pre>` scrolling sideways, or an `inline` `<code>`.
#[component]
pub fn CodeSnippet(
    /// The code, one line or more.
    #[prop(into)]
    code: Signal<String>,
    /// The highlighted spans of `code`, in order and not overlapping.
    #[prop(into, optional)]
    spans: Signal<Vec<CodeSpan>>,
    /// Underlined in their severity, their messages the mark's tooltip.
    #[prop(into, optional)]
    marks: Signal<Vec<Diagnostic>>,
    /// A `<code>` in the text around it rather than a `<pre>` block.
    #[prop(optional)]
    inline: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let parts = move || {
        code.try_with(|code| {
            spans.try_with(|spans| marks.try_with(|marks| snippet_parts(code, spans, marks)))
        })
        .flatten()
        .flatten()
        .unwrap_or_default()
    };
    let shown = move || {
        let parts = parts().into_iter().map(|part| {
            let empty = part.text.is_empty();
            let text = highlighted(part.text, part.token);
            let Some((severity, title)) = part.mark else {
                return text;
            };
            let class = classes!(
                class::CODE_SNIPPET_MARK,
                empty.then_some(class::CODE_SNIPPET_EMPTY_MARK),
                severity.class()
            );
            view! { <span class=class title=title>{text}</span> }.into_any()
        });
        parts.collect_view()
    };
    tagged(
        if inline { "code" } else { "pre" },
        move || classes!(code_snippet(inline), own(class)),
        testid,
        Some(Box::new(move || shown.into_any())),
    )
}

/// A piece of the code, in the class of its span.
pub(crate) fn highlighted(text: String, token: Option<&'static str>) -> AnyView {
    match token {
        Some(class) => view! { <span class=class>{text}</span> }.into_any(),
        // Leptos writes an empty text as a space on a server.
        None => (!text.is_empty()).then_some(text).into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_classes() {
        assert_eq!(code_snippet(false), class::CODE_SNIPPET);
        assert_eq!(
            code_snippet(true),
            [class::CODE_SNIPPET, class::INLINE].join(" ")
        );
    }
}
