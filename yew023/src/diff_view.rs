//! DiffView: a list of changed paths, each with its kind and its text diff
//! (`style/_diff-view.scss`).

use std::collections::HashMap;
use std::rc::Rc;

use yew::prelude::*;

use crate::badge::Badge;
use crate::class;
use crate::l10n::{Say, id, label, use_translator};
use crate::layout::{Cluster, Gap, Stack};
use crate::testid::with_testid;
use crate::text_diff::TextDiff;
use crate::tone::Tone;

/// How a path changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChangeKind {
    Added,
    Removed,
    Modified,
    /// Renamed or moved, from the change's [`Change::from`].
    Renamed,
    /// A file became a symlink, a directory or the like.
    TypeChanged,
    /// Only its metadata changed, such as its mode or a symlink's target.
    Metadata,
}

impl ChangeKind {
    fn tone(self) -> Tone {
        match self {
            ChangeKind::Added => Tone::Success,
            ChangeKind::Removed => Tone::Danger,
            ChangeKind::Modified => Tone::Accent,
            ChangeKind::Renamed | ChangeKind::TypeChanged => Tone::Warning,
            ChangeKind::Metadata => Tone::Neutral,
        }
    }

    fn phrase(self) -> crate::l10n::Id {
        match self {
            ChangeKind::Added => id!("sockel-diff-view-added"),
            ChangeKind::Removed => id!("sockel-diff-view-removed"),
            ChangeKind::Modified => id!("sockel-diff-view-modified"),
            ChangeKind::Renamed => id!("sockel-diff-view-renamed"),
            ChangeKind::TypeChanged => id!("sockel-diff-view-type-changed"),
            ChangeKind::Metadata => id!("sockel-diff-view-metadata"),
        }
    }
}

/// One changed path of a [`DiffView`], built with [`Change::new`] and its
/// setters.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Change {
    /// The path as the app formats it; the new one of a rename.
    pub path: AttrValue,
    pub kind: ChangeKind,
    /// The path before a rename or move.
    pub from: Option<AttrValue>,
    /// The text before the change, `None` where it had none.
    pub old: Option<AttrValue>,
    /// The text after the change, `None` where it has none.
    pub new: Option<AttrValue>,
    /// What changed besides the text, each `old → new`: a type (`file`,
    /// `symlink`), a mode, a symlink's target.
    pub details: Vec<(AttrValue, AttrValue)>,
}

impl Change {
    #[must_use]
    pub fn new(path: impl Into<AttrValue>, kind: ChangeKind) -> Self {
        Self {
            path: path.into(),
            kind,
            from: None,
            old: None,
            new: None,
            details: Vec::new(),
        }
    }

    /// The path it was renamed or moved from.
    #[must_use]
    pub fn from(mut self, from: impl Into<AttrValue>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Its text before the change, shown as a [`TextDiff`] with
    /// [`Change::new_text`]; leave both out for a change with no text.
    #[must_use]
    pub fn old_text(mut self, old: impl Into<AttrValue>) -> Self {
        self.old = Some(old.into());
        self
    }

    /// Its text after the change.
    #[must_use]
    pub fn new_text(mut self, new: impl Into<AttrValue>) -> Self {
        self.new = Some(new.into());
        self
    }

    /// Adds a change besides the text, shown as `old → new`.
    #[must_use]
    pub fn detail(mut self, old: impl Into<AttrValue>, new: impl Into<AttrValue>) -> Self {
        self.details.push((old.into(), new.into()));
        self
    }

    fn has_text(&self) -> bool {
        self.old.is_some() || self.new.is_some()
    }
}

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
        let mut seen = HashMap::<&str, usize>::new();
        let entries = props.changes.iter().map(|change| {
            let count = seen.entry(change.path.as_str()).or_default();
            let key = match *count {
                0 => change.path.to_string(),
                n => format!("{}\u{0}{n}", change.path),
            };
            *count = count.saturating_add(1);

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
