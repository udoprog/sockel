//! Public enums and public data structs stay `#[non_exhaustive]`, so adding
//! a variant or a field is not a breaking change.

mod support;

use std::path::{Path, PathBuf};

/// Items that must stay exhaustive, by name, with the reason.
const EXHAUSTIVE: [&str; 0] = [];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The attribute and doc lines directly above line `at`, joined.
fn header(lines: &[&str], at: usize) -> String {
    let mut start = at;
    while start > 0 {
        let above = lines[start - 1].trim_end();
        if above.is_empty() || above.ends_with(['}', ';', '{']) {
            break;
        }
        start -= 1;
    }
    lines[start..at].join("\n")
}

/// Whether line `at` is inside a top-level `class_options! { .. }`, whose
/// macro adds the attribute itself.
fn in_class_options(lines: &[&str], at: usize) -> bool {
    lines[..at]
        .iter()
        .rev()
        .find(|line| !line.is_empty() && !line.starts_with(' '))
        .is_some_and(|line| line.starts_with("class_options!"))
}

/// Whether the braced struct body opening on line `at` has a `pub` field.
fn has_pub_field(lines: &[&str], at: usize) -> bool {
    let indent = lines[at].len() - lines[at].trim_start().len();
    if !lines[at].trim_end().ends_with('{') {
        return false;
    }
    for line in &lines[at + 1..] {
        let this = line.len() - line.trim_start().len();
        if this <= indent && line.trim_start().starts_with('}') {
            return false;
        }
        if this == indent + 4 && line.trim_start().starts_with("pub ") {
            return true;
        }
    }
    false
}

#[test]
fn public_types_are_non_exhaustive() {
    let mut files = Vec::new();
    for dir in ["../core/src", "../leptos08/src", "../yew023/src"] {
        sources(&Path::new(support::ROOT).join(dir), &mut files);
    }
    assert!(!files.is_empty());

    let mut missing = Vec::new();
    for path in files {
        let source = std::fs::read_to_string(&path).unwrap();
        let source = source.split("#[cfg(test)]").next().unwrap_or_default();
        let lines: Vec<&str> = source.lines().collect();

        for (at, line) in lines.iter().enumerate() {
            let line = line.trim_start();
            if in_class_options(&lines, at) {
                continue;
            }
            let name = if let Some(rest) = line.strip_prefix("pub enum ") {
                rest
            } else if let Some(rest) = line.strip_prefix("pub struct ") {
                if !has_pub_field(&lines, at) {
                    continue;
                }
                rest
            } else {
                continue;
            };

            let name = name
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or_default();
            let header = header(&lines, at);

            // Props structs are built by `html!`, which needs every field.
            if header.contains("Properties") || EXHAUSTIVE.contains(&name) {
                continue;
            }

            if !header.contains("#[non_exhaustive]") {
                missing.push(format!("{}: {name}", path.display()));
            }
        }
    }

    assert!(
        missing.is_empty(),
        "mark these `#[non_exhaustive]` (or list them in EXHAUSTIVE with a reason): {missing:#?}"
    );
}
