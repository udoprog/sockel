//! TextDiff: one file's unified diff, computed from its old and new text
//! (`style/_text-diff.scss`).

use std::ops::Range;

use similar::{Algorithm, DiffTag, capture_diff_slices, group_diff_ops};
use yew::prelude::*;

use crate::class;
use crate::l10n::{Args, Say, id, label, use_translator};
use crate::testid::with_testid;

/// The most context lines kept around a change, whatever is asked.
const MAX_CONTEXT: usize = 1_000;

#[derive(Properties, PartialEq)]
pub struct TextDiffProps {
    /// The text before the change; `None` where the file did not exist.
    #[prop_or_default]
    pub old: Option<AttrValue>,
    /// The text after the change; `None` where the file is gone.
    #[prop_or_default]
    pub new: Option<AttrValue>,
    /// Unchanged lines shown around each change.
    #[prop_or(3)]
    pub context: usize,
    /// The largest text, in bytes, that is diffed; a larger one says the diff
    /// is too large to show.
    #[prop_or(1 << 20)]
    pub max_bytes: usize,
    /// The most lines a text may have to be diffed.
    #[prop_or(10_000)]
    pub max_lines: usize,
    /// As tall as the diff, with no height of its own: for a diff inside a
    /// scroll of its own, such as a [`DiffView`](crate::DiffView)'s.
    #[prop_or_default]
    pub full: bool,
    /// The diff's accessible name, such as the file's path.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// The classes of a text diff's box.
pub fn text_diff() -> Classes {
    classes!(class::TEXT_DIFF)
}

/// One file's diff as unified hunks, computed from its `old` and `new` text:
/// line numbers on both sides, added and removed lines marked `+` and `-`,
/// and the unchanged lines between hunks counted rather than shown.
///
/// Binary text (holding a NUL), or text over `max_bytes` or `max_lines`, says
/// so in one line instead. The box scrolls within its height, at most
/// `--text-diff-max-height` (24rem); set `--text-diff-height` for a box that
/// keeps one height whatever the diff, or `full` for one as tall as the
/// diff.
#[function_component]
pub fn TextDiff(props: &TextDiffProps) -> Html {
    let phrases = use_translator();
    let limits = Limits {
        context: props.context,
        max_bytes: props.max_bytes,
        max_lines: props.max_lines,
    };
    let diff = use_memo(
        (props.old.clone(), props.new.clone(), limits),
        |(old, new, limits)| diff(old.as_deref(), new.as_deref(), *limits),
    );

    let message = |id| html! { <p class={class::TEXT_DIFF_MESSAGE}>{ phrases.say(id) }</p> };

    let body = match &*diff {
        Diff::Same => message(id!("sockel-text-diff-same")),
        Diff::Empty => message(id!("sockel-text-diff-empty")),
        Diff::Binary => message(id!("sockel-text-diff-binary")),
        Diff::TooLarge => message(id!("sockel-text-diff-too-large")),
        Diff::Changes {
            hunks,
            hidden_after,
        } => {
            let old = props.old.as_deref().unwrap_or_default();
            let new = props.new.as_deref().unwrap_or_default();
            let added = phrases.say(id!("sockel-text-diff-added"));
            let removed = phrases.say(id!("sockel-text-diff-removed"));
            let no_newline = phrases.say(id!("sockel-text-diff-no-newline"));

            let gap = |count: usize| {
                if count == 0 {
                    return Html::default();
                }
                let mut args = Args::new();
                args.set("count", count);
                html! {
                    <tr>
                        <td class={class::TEXT_DIFF_GAP} colspan="4">{ phrases.say_with(id!("sockel-text-diff-hidden"), &args) }</td>
                    </tr>
                }
            };

            let rows = hunks.iter().map(|hunk| {
                let lines = hunk.lines.iter().map(|line| {
                    let source = match line.kind {
                        Kind::Added => new,
                        Kind::Context | Kind::Removed => old,
                    };
                    let text = shown(source.get(line.range.clone()).unwrap_or_default());
                    let (modifier, mark, said) = match line.kind {
                        Kind::Context => (None, " ", None),
                        Kind::Added => (Some(class::ADDED), "+", Some(added.clone())),
                        Kind::Removed => (Some(class::REMOVED), "-", Some(removed.clone())),
                    };
                    let note = if line.newline {
                        Html::default()
                    } else {
                        html! {
                            <tr class={class::TEXT_DIFF_NOTE}>
                                <td class={class::TEXT_DIFF_NUM} colspan="3"></td>
                                <td class={class::TEXT_DIFF_TEXT}>{ format!("\\ {no_newline}") }</td>
                            </tr>
                        }
                    };
                    html! {
                        <>
                            <tr class={classes!(class::TEXT_DIFF_LINE, modifier)}>
                                <td class={class::TEXT_DIFF_NUM}>{ line.old.map(|n| n.to_string()) }</td>
                                <td class={class::TEXT_DIFF_NUM}>{ line.new.map(|n| n.to_string()) }</td>
                                <td class={class::TEXT_DIFF_MARK}>
                                    <span aria-hidden="true">{ mark }</span>
                                    if let Some(said) = said {
                                        <span class={class::VISUALLY_HIDDEN}>{ said }</span>
                                    }
                                </td>
                                <td class={class::TEXT_DIFF_TEXT}>{ text }</td>
                            </tr>
                            { note }
                        </>
                    }
                });

                html! {
                    <>
                        { gap(hunk.hidden) }
                        <tr>
                            <td class={class::TEXT_DIFF_HUNK} colspan="4">{ hunk.header() }</td>
                        </tr>
                        { for lines }
                    </>
                }
            });

            html! {
                <table class={class::TEXT_DIFF_TABLE}>
                    <tbody>
                        { for rows }
                        { gap(*hidden_after) }
                    </tbody>
                </table>
            }
        }
    };

    let name = label(&phrases, &props.label, id!("sockel-text-diff-label"));

    with_testid(
        html! {
            <div class={classes!(text_diff(), props.full.then_some(class::FULL), props.class.clone())} role="region"
                aria-label={name} tabindex="0">
                { body }
            </div>
        },
        props.testid.clone(),
    )
}

/// A line as shown: without its line ending.
fn shown(line: &str) -> &str {
    let line = line.strip_suffix('\n').unwrap_or(line);
    line.strip_suffix('\r').unwrap_or(line)
}

#[derive(Clone, Copy, PartialEq)]
struct Limits {
    context: usize,
    max_bytes: usize,
    max_lines: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Context,
    Added,
    Removed,
}

/// A line of a hunk: its numbers on each side, from 1, and its bytes in the
/// old text (context and removed) or the new (added), its ending included.
#[derive(Debug)]
struct Line {
    kind: Kind,
    old: Option<usize>,
    new: Option<usize>,
    range: Range<usize>,
    /// Whether it ends in a newline; only a text's last line may not.
    newline: bool,
}

#[derive(Debug)]
struct Hunk {
    /// Unchanged lines left out before it.
    hidden: usize,
    old: Range<usize>,
    new: Range<usize>,
    lines: Vec<Line>,
}

impl Hunk {
    /// `@@ -a,b +c,d @@`, where an empty side names the line before it.
    fn header(&self) -> String {
        fn side(range: &Range<usize>) -> String {
            let len = range.len();
            let start = if len == 0 {
                range.start
            } else {
                range.start.saturating_add(1)
            };
            format!("{start},{len}")
        }

        format!("@@ -{} +{} @@", side(&self.old), side(&self.new))
    }
}

#[derive(Debug)]
enum Diff {
    Same,
    /// A file added or removed with nothing in it.
    Empty,
    Binary,
    TooLarge,
    Changes {
        hunks: Vec<Hunk>,
        /// Unchanged lines left out after the last hunk.
        hidden_after: usize,
    },
}

/// Each line's bytes in `text`, its ending included.
fn lines(text: &str) -> Vec<Range<usize>> {
    let mut start = 0usize;
    text.split_inclusive('\n')
        .map(|line| {
            let end = start.saturating_add(line.len());
            let range = start..end;
            start = end;
            range
        })
        .collect()
}

fn diff(old: Option<&str>, new: Option<&str>, limits: Limits) -> Diff {
    let (old_text, new_text) = (old.unwrap_or_default(), new.unwrap_or_default());

    if old == new {
        return Diff::Same;
    }

    if old_text.contains('\0') || new_text.contains('\0') {
        return Diff::Binary;
    }

    if old_text.len().max(new_text.len()) > limits.max_bytes {
        return Diff::TooLarge;
    }

    let old_lines = lines(old_text);
    let new_lines = lines(new_text);

    if old_lines.len().max(new_lines.len()) > limits.max_lines {
        return Diff::TooLarge;
    }

    if old_lines.is_empty() && new_lines.is_empty() {
        return match (old, new) {
            (Some(_), Some(_)) => Diff::Same,
            _ => Diff::Empty,
        };
    }

    let slice = |text: &str, lines: &[Range<usize>]| -> Vec<String> {
        lines
            .iter()
            .map(|range| text.get(range.clone()).unwrap_or_default().to_owned())
            .collect()
    };
    let old_strs = slice(old_text, &old_lines);
    let new_strs = slice(new_text, &new_lines);

    let ops = capture_diff_slices(Algorithm::Myers, &old_strs, &new_strs);
    let groups = group_diff_ops(ops, limits.context.min(MAX_CONTEXT));

    let line = |kind: Kind, old: Option<usize>, new: Option<usize>| {
        let (lines, text, at) = match kind {
            Kind::Added => (&new_lines, new_text, new),
            Kind::Context | Kind::Removed => (&old_lines, old_text, old),
        };
        let range = at.and_then(|at| lines.get(at)).cloned().unwrap_or_default();
        let newline = text
            .get(range.clone())
            .is_none_or(|line| line.ends_with('\n'));
        Line {
            kind,
            old: old.map(|n| n.saturating_add(1)),
            new: new.map(|n| n.saturating_add(1)),
            range,
            newline,
        }
    };

    let mut hunks = Vec::with_capacity(groups.len());
    let mut old_end = 0usize;

    for group in groups {
        let (Some(first), Some(last)) = (group.first(), group.last()) else {
            continue;
        };
        let old = first.old_range().start..last.old_range().end;
        let new = first.new_range().start..last.new_range().end;
        let mut out = Vec::new();

        for op in &group {
            let (tag, olds, news) = op.as_tag_tuple();
            match tag {
                DiffTag::Equal => {
                    for (o, n) in olds.zip(news) {
                        out.push(line(Kind::Context, Some(o), Some(n)));
                    }
                }
                DiffTag::Delete | DiffTag::Insert | DiffTag::Replace => {
                    for o in olds {
                        out.push(line(Kind::Removed, Some(o), None));
                    }
                    for n in news {
                        out.push(line(Kind::Added, None, Some(n)));
                    }
                }
            }
        }

        let hidden = old.start.saturating_sub(old_end);
        old_end = old.end;
        hunks.push(Hunk {
            hidden,
            old,
            new,
            lines: out,
        });
    }

    Diff::Changes {
        hunks,
        hidden_after: old_lines.len().saturating_sub(old_end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits {
        context: 3,
        max_bytes: 1 << 20,
        max_lines: 10_000,
    };

    /// The diff as text: each hunk's gap, header and lines as
    /// `<old> <new> <mark><text>`, `$` ending a line without a newline.
    fn unified(old: Option<&str>, new: Option<&str>, limits: Limits) -> String {
        let diff = diff(old, new, limits);
        let Diff::Changes {
            hunks,
            hidden_after,
        } = diff
        else {
            return format!("{diff:?}");
        };
        let (old, new) = (old.unwrap_or_default(), new.unwrap_or_default());
        let num = |n: Option<usize>| n.map(|n| n.to_string()).unwrap_or("-".into());
        let mut out = String::new();
        for hunk in &hunks {
            if hunk.hidden > 0 {
                out.push_str(&format!("({} hidden)\n", hunk.hidden));
            }
            out.push_str(&hunk.header());
            out.push('\n');
            for line in &hunk.lines {
                let (mark, text) = match line.kind {
                    Kind::Context => (' ', old),
                    Kind::Added => ('+', new),
                    Kind::Removed => ('-', old),
                };
                let text = shown(&text[line.range.clone()]);
                let end = if line.newline { "" } else { "$" };
                out.push_str(&format!(
                    "{} {} {mark}{text}{end}\n",
                    num(line.old),
                    num(line.new)
                ));
            }
        }
        if hidden_after > 0 {
            out.push_str(&format!("({hidden_after} hidden)\n"));
        }
        out
    }

    fn numbered(lines: std::ops::RangeInclusive<usize>) -> String {
        lines.map(|n| format!("{n}\n")).collect()
    }

    #[test]
    fn its_classes() {
        let names = text_diff()
            .into_iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>();
        assert_eq!(names, [class::TEXT_DIFF]);
    }

    #[test]
    fn a_change_keeps_its_context() {
        let old = "a\nb\nc\n";
        let new = "a\nB\nc\n";
        assert_eq!(
            unified(Some(old), Some(new), LIMITS),
            "@@ -1,3 +1,3 @@\n1 1  a\n2 - -b\n- 2 +B\n3 3  c\n"
        );
    }

    #[test]
    fn long_unchanged_runs_are_hidden() {
        let old = numbered(1..=20);
        let new = old
            .replacen("2\n", "two\n", 1)
            .replace("18\n", "eighteen\n");
        assert_eq!(
            unified(Some(&old), Some(&new), LIMITS),
            "@@ -1,5 +1,5 @@\n\
             1 1  1\n2 - -2\n- 2 +two\n3 3  3\n4 4  4\n5 5  5\n\
             (9 hidden)\n\
             @@ -15,6 +15,6 @@\n\
             15 15  15\n16 16  16\n17 17  17\n18 - -18\n- 18 +eighteen\n19 19  19\n20 20  20\n"
        );
    }

    #[test]
    fn hidden_before_and_after() {
        let old = numbered(1..=20);
        let new = old.replace("10\n", "ten\n");
        assert_eq!(
            unified(
                Some(&old),
                Some(&new),
                Limits {
                    context: 1,
                    ..LIMITS
                }
            ),
            "(8 hidden)\n@@ -9,3 +9,3 @@\n9 9  9\n10 - -10\n- 10 +ten\n11 11  11\n(9 hidden)\n"
        );
    }

    #[test]
    fn close_changes_share_a_hunk() {
        let old = numbered(1..=10);
        let new = old.replace("3\n", "x\n").replace("7\n", "y\n");
        let text = unified(Some(&old), Some(&new), LIMITS);
        assert_eq!(text.matches("@@ -").count(), 1, "{text}");
        assert!(text.starts_with("@@ -1,10 +1,10 @@\n"), "{text}");
    }

    #[test]
    fn insertions_count_on_the_new_side() {
        let old = "a\nb\n";
        let new = "a\nx\ny\nb\n";
        assert_eq!(
            unified(
                Some(old),
                Some(new),
                Limits {
                    context: 0,
                    ..LIMITS
                }
            ),
            "(1 hidden)\n@@ -1,0 +2,2 @@\n- 2 +x\n- 3 +y\n(1 hidden)\n"
        );
    }

    #[test]
    fn an_added_file() {
        assert_eq!(
            unified(None, Some("a\nb\n"), LIMITS),
            "@@ -0,0 +1,2 @@\n- 1 +a\n- 2 +b\n"
        );
    }

    #[test]
    fn a_removed_file() {
        assert_eq!(
            unified(Some("a\n"), None, LIMITS),
            "@@ -1,1 +0,0 @@\n1 - -a\n"
        );
    }

    #[test]
    fn empty_files() {
        assert_eq!(unified(None, Some(""), LIMITS), "Empty");
        assert_eq!(unified(Some(""), None, LIMITS), "Empty");
        assert_eq!(unified(Some(""), Some(""), LIMITS), "Same");
        assert_eq!(unified(None, None, LIMITS), "Same");
        assert_eq!(
            unified(Some(""), Some("a\n"), LIMITS),
            "@@ -0,0 +1,1 @@\n- 1 +a\n"
        );
    }

    #[test]
    fn no_trailing_newline() {
        assert_eq!(
            unified(Some("a\nb"), Some("a\nb\n"), LIMITS),
            "@@ -1,2 +1,2 @@\n1 1  a\n2 - -b$\n- 2 +b\n"
        );
        assert_eq!(
            unified(Some("a\n"), Some("a\nb"), LIMITS),
            "@@ -1,1 +1,2 @@\n1 1  a\n- 2 +b$\n"
        );
    }

    #[test]
    fn crlf_endings_are_not_shown() {
        assert_eq!(
            unified(Some("a\r\n"), Some("b\r\n"), LIMITS),
            "@@ -1,1 +1,1 @@\n1 - -a\n- 1 +b\n"
        );
    }

    #[test]
    fn identical_texts_are_the_same() {
        assert_eq!(unified(Some("a\n"), Some("a\n"), LIMITS), "Same");
    }

    #[test]
    fn binary_and_too_large() {
        assert_eq!(unified(Some("a\0"), Some("b"), LIMITS), "Binary");
        assert_eq!(unified(None, Some("\0"), LIMITS), "Binary");
        let big = "x".repeat(11);
        assert_eq!(
            unified(
                None,
                Some(&big),
                Limits {
                    max_bytes: 10,
                    ..LIMITS
                }
            ),
            "TooLarge"
        );
        let many = numbered(1..=11);
        assert_eq!(
            unified(
                Some(&many),
                Some("1\n"),
                Limits {
                    max_lines: 10,
                    ..LIMITS
                }
            ),
            "TooLarge"
        );
    }

    #[test]
    fn huge_context_does_not_overflow() {
        let text = unified(
            Some("a\nb\n"),
            Some("a\nc\n"),
            Limits {
                context: usize::MAX,
                ..LIMITS
            },
        );
        assert_eq!(text, "@@ -1,2 +1,2 @@\n1 1  a\n2 - -b\n- 2 +c\n");
    }

    fn render(props: TextDiffProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<TextDiff>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props(old: Option<&'static str>, new: Option<&'static str>) -> TextDiffProps {
        yew::props!(TextDiffProps {
            old: old.map(AttrValue::from),
            new: new.map(AttrValue::from),
        })
    }

    #[test]
    fn renders_marked_lines() {
        let html = render(props(Some("a\nb"), Some("a\nc\n")));
        assert!(html.contains(class::TEXT_DIFF_TABLE), "{html}");
        assert!(html.contains("@@ -1,2 +1,2 @@"), "{html}");
        assert!(
            html.contains(&format!(
                "class=\"{} {}\"",
                class::TEXT_DIFF_LINE,
                class::ADDED
            )),
            "{html}"
        );
        assert!(
            html.contains(&format!(
                "class=\"{} {}\"",
                class::TEXT_DIFF_LINE,
                class::REMOVED
            )),
            "{html}"
        );
        assert!(html.contains(">Added</span>"), "{html}");
        assert!(html.contains(">Removed</span>"), "{html}");
        assert!(html.contains("\\ No newline at end of file"), "{html}");
        assert!(html.contains("aria-label=\"Diff\""), "{html}");
    }

    #[test]
    fn full_is_a_modifier() {
        let mut full = props(Some("a"), Some("b"));
        full.full = true;
        let html = render(full);
        assert!(
            html.contains(&format!("class=\"{} {}\"", class::TEXT_DIFF, class::FULL)),
            "{html}"
        );
    }

    #[test]
    fn renders_a_message_instead() {
        let html = render(props(Some("a"), Some("a")));
        assert!(html.contains(">No changes</p>"), "{html}");
        let html = render(props(Some("\0"), None));
        assert!(html.contains(">Binary file</p>"), "{html}");
    }
}
