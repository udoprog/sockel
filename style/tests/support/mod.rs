//! sockel's Sass compiled as trug compiles it for an app: `pkg:sockel-style`,
//! `pkg:sockel-style/features` and the partials `[package.metadata.trug.gate]`
//! leaves out, with sasso, the compiler trug uses.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use sasso::{CanonicalUrl, CanonicalizeContext, FsImporter, Importer, ImporterError};
use sasso::{ImporterResult, Syntax};

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The crates of components, one per framework, by folder. They are not part
/// of the published package.
pub const FRAMEWORKS: [&str; 2] = ["leptos08", "yew023"];

/// Each framework's sources.
pub fn sources() -> Vec<PathBuf> {
    let dir = |name| Path::new(ROOT).join("..").join(name).join("src");
    FRAMEWORKS.into_iter().map(dir).collect()
}

pub fn style() -> PathBuf {
    Path::new(ROOT).join("scss")
}

fn section(name: &str) -> BTreeMap<String, String> {
    section_of(include_str!("../../Cargo.toml"), name)
}

fn section_of(manifest: &str, name: &str) -> BTreeMap<String, String> {
    let manifest = format!("\n{manifest}");
    let section = manifest.split(&format!("\n{name}\n")).nth(1).unwrap();
    section
        .lines()
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once(" = "))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

/// sockel's `[features]`, each with the features it names.
pub fn cargo_features() -> BTreeMap<String, Vec<String>> {
    features_of(include_str!("../../Cargo.toml"))
}

/// The `[features]` of a package's `manifest`.
pub fn features_of(manifest: &str) -> BTreeMap<String, Vec<String>> {
    section_of(manifest, "[features]")
        .into_iter()
        .map(|(name, deps)| {
            let deps = deps.trim_matches(['[', ']']).split(", ");
            let deps = deps.filter(|dep| !dep.is_empty());
            let deps = deps.map(|dep| dep.trim_matches('"').to_owned()).collect();
            (name, deps)
        })
        .collect()
}

/// `[package.metadata.trug.gate]`: each partial and the feature it is built under.
pub fn trug_gate() -> BTreeMap<String, String> {
    section("[package.metadata.trug.gate]")
        .into_iter()
        .map(|(partial, feature)| (partial, feature.trim_matches('"').to_owned()))
        .collect()
}

/// `[package.metadata.trug.icon-sets]`: each named icon set and its folder.
pub fn icon_sets() -> BTreeMap<String, String> {
    section("[package.metadata.trug.icon-sets]")
        .into_iter()
        .map(|(set, folder)| (set, folder.trim_matches('"').to_owned()))
        .collect()
}

/// The package's `include` list.
pub fn package_include() -> Vec<String> {
    let include = section("[package]").remove("include").unwrap();
    let include = include.trim_matches(['[', ']']).split(", ");
    include
        .map(|path| path.trim_matches('"').to_owned())
        .collect()
}

/// `name` and every feature it turns on.
pub fn closure(name: &str) -> BTreeSet<String> {
    let features = cargo_features();
    let mut found = BTreeSet::new();
    let mut todo = vec![name.to_owned()];
    while let Some(name) = todo.pop() {
        if found.insert(name.clone()) {
            let deps = features[&name].iter();
            todo.extend(
                deps.filter(|dep| !dep.starts_with("dep:") && !dep.contains('/'))
                    .cloned(),
            );
        }
    }
    found
}

/// sockel's Sass under a set of enabled features.
pub struct Sockel {
    features: BTreeSet<String>,
    off: BTreeSet<PathBuf>,
}

impl Sockel {
    /// The default features, as an app that picks none builds it.
    pub fn new() -> Self {
        Self::features(closure("default"))
    }

    pub fn features(features: BTreeSet<String>) -> Self {
        let off = trug_gate()
            .into_iter()
            .filter(|(_, feature)| !features.contains(feature))
            .map(|(partial, _)| style().join(format!("_{partial}.scss")))
            .collect();
        Self { features, off }
    }

    /// Compiles `source`, a stylesheet in `tests/`, so relative URLs and
    /// `pkg:sockel-style` both resolve.
    pub fn compile(&self, source: &str) -> Result<String, sasso::Error> {
        let url = Path::new(ROOT).join("tests/probe.scss");
        let url = url.to_string_lossy();
        let options = sasso::Options::new().with_importer(self).with_url(&url);
        sasso::compile(source, &options)
    }

    /// Compiles `source` as [`Sockel::compile`] does, with the messages of
    /// the `@warn`s it ran into.
    pub fn compile_warned(&self, source: &str) -> Result<(String, Vec<String>), sasso::Error> {
        let warnings = Rc::new(RefCell::new(Vec::new()));
        let seen = warnings.clone();
        let handler = Rc::new(move |event: &sasso::WarnEvent<'_>| {
            seen.borrow_mut().push(event.message.to_owned());
        });
        let url = Path::new(ROOT).join("tests/probe.scss");
        let url = url.to_string_lossy();
        let options = sasso::Options::new()
            .with_importer(self)
            .with_url(&url)
            .with_warn_handler(handler);
        let css = sasso::compile(source, &options)?;
        Ok((css, warnings.take()))
    }

    /// Compiles the file at `path`, relative to the package.
    pub fn compile_file(&self, path: &str) -> Result<String, sasso::Error> {
        let path = Path::new(ROOT).join(path);
        let source = std::fs::read_to_string(&path).unwrap();
        let url = path.to_string_lossy();
        let options = sasso::Options::new().with_importer(self).with_url(&url);
        sasso::compile(&source, &options)
    }

    /// sockel's stylesheet as an app's `@use "pkg:sockel-style";` emits it.
    pub fn css(&self) -> String {
        self.compile("@use \"pkg:sockel-style\" as p;\n").unwrap()
    }

    fn disk(
        url: &str,
        ctx: &CanonicalizeContext<'_>,
    ) -> Result<Option<CanonicalUrl>, ImporterError> {
        FsImporter::new(Vec::new()).canonicalize(url, ctx)
    }
}

impl Importer for Sockel {
    fn canonicalize(
        &self,
        url: &str,
        ctx: &CanonicalizeContext<'_>,
    ) -> Result<Option<CanonicalUrl>, ImporterError> {
        let Some(rest) = url.strip_prefix("pkg:sockel-style") else {
            return Self::disk(url, ctx);
        };
        let rest = match rest {
            "" => "_index.scss",
            "/features" => return Ok(Some(CanonicalUrl::new("pkg:sockel-style/features"))),
            rest => rest.strip_prefix('/').unwrap(),
        };
        let anchor = CanonicalUrl::new(style().join("_").to_string_lossy());
        let ctx = CanonicalizeContext {
            from_import: false,
            containing_url: Some(&anchor),
        };
        Self::disk(rest, &ctx)
    }

    fn load(&self, canonical: &CanonicalUrl) -> Result<Option<ImporterResult>, ImporterError> {
        let contents = if canonical.as_str() == "pkg:sockel-style/features" {
            let entries = self.features.iter().map(|f| format!("\"{f}\": true"));
            format!("$features: ({});\n", entries.collect::<Vec<_>>().join(", "))
        } else if self.off.contains(Path::new(canonical.as_str())) {
            String::new()
        } else {
            return FsImporter::new(Vec::new()).load(canonical);
        };
        Ok(Some(ImporterResult {
            contents,
            syntax: Syntax::Scss,
            source_map_url: None,
        }))
    }
}

/// The declarations of every top-level rule whose selector is `selector`.
pub fn declarations(css: &str, selector: &str) -> Vec<String> {
    let head = format!("{selector} {{");
    let start = css
        .find(&head)
        .unwrap_or_else(|| panic!("no rule {selector} in {css}"));
    let top = format!("\n{head}\n");
    let rest = css[start + head.len()..].match_indices(&top);
    let starts = rest.map(|(at, _)| start + head.len() + at + top.len() - 1);
    std::iter::once(start + head.len())
        .chain(starts)
        .flat_map(|at| {
            let body = &css[at..];
            body[..body.find('}').unwrap()].split(';')
        })
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

/// The body of the first rule whose selector is `selector`.
pub fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let from = css
        .find(&format!("{selector} {{"))
        .unwrap_or_else(|| panic!("no rule {selector}"));
    let body = &css[from..];
    &body[..body.find('}').unwrap()]
}

/// The classes `css`'s selectors name.
pub fn class_names(css: &str) -> BTreeSet<String> {
    let mut classes = BTreeSet::new();
    let mut prelude = String::new();
    let mut chars = css.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = '\0';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            '"' | '\'' => {
                let mut escaped = false;
                for next in chars.by_ref() {
                    match next {
                        _ if escaped => escaped = false,
                        '\\' => escaped = true,
                        _ if next == c => break,
                        _ => {}
                    }
                }
                prelude.push(' ');
            }
            '{' => {
                if !prelude.trim_start().starts_with('@') {
                    selector_classes(&prelude, &mut classes);
                }
                prelude.clear();
            }
            ';' | '}' => prelude.clear(),
            c => prelude.push(c),
        }
    }
    classes
}

fn selector_classes(selector: &str, classes: &mut BTreeSet<String>) {
    let mut rest = selector;
    while let Some(dot) = rest.find('.') {
        rest = &rest[dot + 1..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(rest.len());
        let class = &rest[..end];
        if class
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '-')
        {
            classes.insert(class.to_owned());
        }
        rest = &rest[end..];
    }
}

/// `src/class.rs`'s constants, by name, with their classes.
pub fn class_constants() -> BTreeMap<String, String> {
    let source = std::fs::read_to_string(Path::new(ROOT).join("src/class.rs")).unwrap();
    source
        .lines()
        .filter_map(|line| line.strip_prefix("pub const "))
        .map(|rest| {
            let (name, value) = rest.split_once(": &str = ").unwrap();
            let value = value.trim_end_matches(';').trim_matches('"');
            (name.to_owned(), value.to_owned())
        })
        .collect()
}
