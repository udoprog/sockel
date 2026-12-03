//! Every class sockel styles is written by its own sources or the showcase's,
//! or is a hook an adopter's markup writes.

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Utilities and hooks documented in the Sass for an app's own markup.
const ADOPTER_HOOKS: [&str; 12] = [
    "sockel-basis-lg",
    "sockel-basis-md",
    "sockel-basis-sm",
    "sockel-dense",
    "sockel-grow",
    "sockel-head-end",
    "sockel-inset",
    "sockel-library-page",
    "sockel-push-end",
    "sockel-reading",
    "sockel-self-start",
    "sockel-start",
];

/// The words (identifiers and string literals' text) of every Rust file
/// under `dir`, outside `#[cfg(test)]` items.
fn words(dir: &Path, words: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path: PathBuf = entry.unwrap().path();
        if path.is_dir() {
            self::words(&path, words);
            continue;
        }
        if path.extension().is_none_or(|ext| ext != "rs") || path.ends_with("src/class.rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let source = source.split("#[cfg(test)]").next().unwrap_or_default();
        let split = source.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
        words.extend(split.filter(|word| !word.is_empty()).map(str::to_owned));
    }
}

#[test]
fn every_styled_class_is_written() {
    let showcase = Path::new(support::ROOT).join("showcase/src");

    // The showcase is not part of the published package, and without its
    // sources the classes only it writes would read as unused.
    if !showcase.is_dir() {
        eprintln!("skipping: {} is missing", showcase.display());
        return;
    }

    let mut written = BTreeSet::new();
    words(&Path::new(support::ROOT).join("src"), &mut written);
    words(&showcase, &mut written);
    let unused: Vec<_> = support::class_constants()
        .into_iter()
        .filter(|(name, class)| {
            !written.contains(name)
                && !written.contains(class)
                && !ADOPTER_HOOKS.contains(&class.as_str())
        })
        .map(|(name, class)| format!("{name} (.{class})"))
        .collect();
    assert!(unused.is_empty(), "written by no source: {unused:#?}");
}
