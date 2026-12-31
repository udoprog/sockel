//! TextDiff: one file's unified diff, computed from its old and new text
//! (`style/_text-diff.scss`).

use yew::prelude::*;

use crate::class;
use crate::l10n::{Args, Say, id, label, use_translator};
use crate::line_diff::{Diff, Kind, Limits, diff, shown};
use crate::testid::with_testid;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_classes() {
        let names = text_diff()
            .into_iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>();
        assert_eq!(names, [class::TEXT_DIFF]);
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
