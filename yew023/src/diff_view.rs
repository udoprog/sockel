//! DiffView: a list of changed paths, each with its kind and its text diff
//! (`style/_diff-view.scss`).

use std::rc::Rc;

use yew::prelude::*;

use crate::badge::Badge;
use crate::changes::{Change, change_keys};
use crate::class;
use crate::l10n::{Say, id, label, use_translator};
use crate::layout::{Cluster, Gap, Stack};
use crate::testid::with_testid;
use crate::text_diff::TextDiff;

#[derive(Properties, PartialEq)]
pub struct DiffViewProps {
    /// The changes, in the order shown.
    pub changes: Rc<[Change]>,
    /// Unchanged lines shown around each change in a text diff.
    #[prop_or(3)]
    pub context: usize,
    /// What it says with no changes; "No staged changes" unless set.
    #[prop_or_default]
    pub empty: Option<AttrValue>,
    /// The list's accessible name.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// The classes of a diff view's box.
pub fn diff_view() -> Classes {
    classes!(class::DIFF_VIEW)
}

/// Changed paths, one entry each: a badge of how it changed, its path (and
/// where it came from, for a rename), what changed besides its text, and its
/// [`TextDiff`] where it has text. Every entry is shown; none is folded away.
///
/// The box scrolls within its height, at most `--diff-view-max-height`
/// (32rem); set `--diff-view-height` for one that keeps its height however
/// many changes there are. Each diff inside grows to its full length, so
/// there is one scroll. Entries are keyed by path, so the browser keeps the
/// entry in view where it is when those above it change.
#[function_component]
pub fn DiffView(props: &DiffViewProps) -> Html {
    let phrases = use_translator();
    let name = label(&phrases, &props.label, id!("sockel-diff-view-label"));

    let body = if props.changes.is_empty() {
        let empty = label(&phrases, &props.empty, id!("sockel-diff-view-none"));
        html! { <p class={class::DIFF_VIEW_EMPTY}>{ empty }</p> }
    } else {
        let entries = change_keys(&props.changes).into_iter().zip(&*props.changes);
        let entries = entries.map(|(key, change)| {
            let details = change.details.iter().map(|(old, new)| {
                html! {
                    <p class={class::DIFF_VIEW_DETAIL}>{ format!("{old} → {new}") }</p>
                }
            });

            html! {
                <Stack tag="li" gap={Gap::Tight} flush=true class={class::DIFF_VIEW_ENTRY} {key}>
                    <Cluster gap={Gap::Tight} lines=true>
                        <Badge tone={change.kind.tone()}>{ phrases.say(change.kind.phrase()) }</Badge>
                        <span class={class::DIFF_VIEW_PATH}>
                            if let Some(from) = &change.from {
                                { format!("{from} → ") }
                            }
                            { change.path.clone() }
                        </span>
                    </Cluster>
                    { for details }
                    if change.has_text() {
                        <TextDiff old={change.old.clone()} new={change.new.clone()}
                            context={props.context} label={change.path.clone()} full=true />
                    }
                </Stack>
            }
        });

        html! {
            <Stack tag="ul" gap={Gap::Loose}>{ for entries }</Stack>
        }
    };

    with_testid(
        html! {
            <div class={classes!(diff_view(), props.class.clone())} role="region"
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
    use crate::ChangeKind;

    fn render(changes: Vec<Change>) -> String {
        let props = yew::props!(DiffViewProps {
            changes: Rc::from(changes),
        });
        futures::executor::block_on(
            yew::LocalServerRenderer::<DiffView>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn its_classes() {
        let names = diff_view()
            .into_iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>();
        assert_eq!(names, [class::DIFF_VIEW]);
    }

    #[test]
    fn says_when_empty() {
        let html = render(Vec::new());
        assert!(html.contains(">No staged changes</p>"), "{html}");
        assert!(!html.contains(class::DIFF_VIEW_ENTRY), "{html}");
    }

    #[test]
    fn renders_each_kind() {
        let html = render(vec![
            Change::new("src/lib.rs", ChangeKind::Modified)
                .old_text("a\n")
                .new_text("b\n"),
            Change::new("docs/guide.md", ChangeKind::Renamed).from("guide.md"),
            Change::new("run.sh", ChangeKind::Metadata).detail("100644", "100755"),
            Change::new("old.txt", ChangeKind::Removed),
        ]);
        assert_eq!(html.matches(class::DIFF_VIEW_ENTRY).count(), 4, "{html}");
        assert_eq!(
            html.matches("class=\"sockel-text-diff sockel-full\"")
                .count(),
            1,
            "{html}"
        );
        assert!(html.contains(">Modified</span>"), "{html}");
        assert!(html.contains("guide.md → docs/guide.md"), "{html}");
        assert!(html.contains("100644 → 100755"), "{html}");
        assert!(
            html.contains(&format!("{} {}", class::BADGE, class::DANGER)),
            "{html}"
        );
        assert!(html.contains("aria-label=\"src/lib.rs\""), "{html}");
    }

    #[test]
    fn a_rename_with_content_shows_both() {
        let html = render(vec![
            Change::new("b.rs", ChangeKind::Renamed)
                .from("a.rs")
                .old_text("x\n")
                .new_text("y\n"),
        ]);
        assert!(html.contains("a.rs → b.rs"), "{html}");
        assert!(html.contains("@@ -1,1 +1,1 @@"), "{html}");
    }
}
