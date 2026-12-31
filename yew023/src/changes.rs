//! The changed paths a DiffView lists.

use std::collections::HashMap;

use crate::l10n::{Id, id};
use crate::{Str, Tone};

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
    pub(crate) fn tone(self) -> Tone {
        match self {
            ChangeKind::Added => Tone::Success,
            ChangeKind::Removed => Tone::Danger,
            ChangeKind::Modified => Tone::Accent,
            ChangeKind::Renamed | ChangeKind::TypeChanged => Tone::Warning,
            ChangeKind::Metadata => Tone::Neutral,
        }
    }

    pub(crate) fn phrase(self) -> Id {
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

/// One changed path of a [`DiffView`](crate::DiffView), built with [`Change::new`] and its
/// setters.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Change {
    /// The path as the app formats it; the new one of a rename.
    pub path: Str,
    pub kind: ChangeKind,
    /// The path before a rename or move.
    pub from: Option<Str>,
    /// The text before the change, `None` where it had none.
    pub old: Option<Str>,
    /// The text after the change, `None` where it has none.
    pub new: Option<Str>,
    /// What changed besides the text, each `old → new`: a type (`file`,
    /// `symlink`), a mode, a symlink's target.
    pub details: Vec<(Str, Str)>,
}

impl Change {
    #[must_use]
    pub fn new(path: impl Into<Str>, kind: ChangeKind) -> Self {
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
    pub fn from(mut self, from: impl Into<Str>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Its text before the change, shown as a [`TextDiff`](crate::TextDiff) with
    /// [`Change::new_text`]; leave both out for a change with no text.
    #[must_use]
    pub fn old_text(mut self, old: impl Into<Str>) -> Self {
        self.old = Some(old.into());
        self
    }

    /// Its text after the change.
    #[must_use]
    pub fn new_text(mut self, new: impl Into<Str>) -> Self {
        self.new = Some(new.into());
        self
    }

    /// Adds a change besides the text, shown as `old → new`.
    #[must_use]
    pub fn detail(mut self, old: impl Into<Str>, new: impl Into<Str>) -> Self {
        self.details.push((old.into(), new.into()));
        self
    }

    pub(crate) fn has_text(&self) -> bool {
        self.old.is_some() || self.new.is_some()
    }
}

/// A key for each of `changes`: its path, numbered where one is there twice.
pub(crate) fn change_keys(changes: &[Change]) -> Vec<String> {
    let mut seen = HashMap::<&str, usize>::new();
    changes
        .iter()
        .map(|change| {
            let count = seen.entry(change.path.as_str()).or_default();
            let key = match *count {
                0 => change.path.to_string(),
                n => format!("{}\u{0}{n}", change.path),
            };
            *count = count.saturating_add(1);
            key
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_there_twice_has_two_keys() {
        let change = |path: &str| Change::new(path.to_owned(), ChangeKind::Modified);
        assert_eq!(
            change_keys(&[change("a"), change("b"), change("a")]),
            ["a", "b", "a\u{0}1"]
        );
    }
}
