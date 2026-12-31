//! The hunks of a unified diff, computed from a file's old and new text.

use std::ops::Range;

use similar::{Algorithm, DiffTag, capture_diff_slices, group_diff_ops};

/// The most context lines kept around a change, whatever is asked.
const MAX_CONTEXT: usize = 1_000;

/// A line as shown: without its line ending.
pub(crate) fn shown(line: &str) -> &str {
    let line = line.strip_suffix('\n').unwrap_or(line);
    line.strip_suffix('\r').unwrap_or(line)
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Limits {
    pub(crate) context: usize,
    pub(crate) max_bytes: usize,
    pub(crate) max_lines: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Context,
    Added,
    Removed,
}

/// A line of a hunk: its numbers on each side, from 1, and its bytes in the
/// old text (context and removed) or the new (added), its ending included.
#[derive(Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) kind: Kind,
    pub(crate) old: Option<usize>,
    pub(crate) new: Option<usize>,
    pub(crate) range: Range<usize>,
    /// Whether it ends in a newline; only a text's last line may not.
    pub(crate) newline: bool,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Hunk {
    /// Unchanged lines left out before it.
    pub(crate) hidden: usize,
    pub(crate) old: Range<usize>,
    pub(crate) new: Range<usize>,
    pub(crate) lines: Vec<Line>,
}

impl Hunk {
    /// `@@ -a,b +c,d @@`, where an empty side names the line before it.
    pub(crate) fn header(&self) -> String {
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

#[derive(Debug, PartialEq)]
pub(crate) enum Diff {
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

pub(crate) fn diff(old: Option<&str>, new: Option<&str>, limits: Limits) -> Diff {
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
}
