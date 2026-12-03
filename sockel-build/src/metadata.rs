//! Finds packages in the build graph through `cargo metadata`, read with a
//! small JSON reader so sockel-build takes no dependency for it.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Error, FEATURES};

/// `cargo metadata` of the package at `manifest_dir` (or of the current
/// directory), run to find `what`.
fn metadata(manifest_dir: Option<&Path>, what: &str) -> Result<Json, Error> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command.args(["metadata", "--format-version", "1"]);
    if let Some(dir) = manifest_dir {
        command.arg("--manifest-path").arg(dir.join("Cargo.toml"));
    }
    // A build script builds for `TARGET`; packages only other platforms
    // use need not be downloaded to answer.
    if let Some(target) = std::env::var_os("TARGET") {
        command.arg("--filter-platform").arg(target);
    }
    let output = command
        .output()
        .map_err(|error| failed(format!("run `cargo metadata` to find {what}: {error}")))?;
    if !output.status.success() {
        return Err(failed(format!(
            "`cargo metadata` failed while finding {what}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Parser::new(&text)
        .document()
        .ok_or_else(|| failed("`cargo metadata` printed JSON sockel-build cannot read".into()))
}

/// The source directory of each package named `name` in the build graph of
/// the package at `manifest_dir` (or of the current directory): the
/// directory of its library's root file. Every version of the package found
/// is returned.
pub(crate) fn sources(manifest_dir: Option<&Path>, name: &str) -> Result<Vec<PathBuf>, Error> {
    let json = metadata(manifest_dir, &format!("dependency {name}"))?;
    package_sources(&json, name)
}

/// sockel's style directory and the [`FEATURES`] it is built with, in the
/// build graph of the package at `manifest_dir`: for a build that does not
/// get them from sockel's `links` metadata. In a workspace the features are
/// those of every member together, so they may be more than the package's.
pub(crate) fn sockel(manifest_dir: Option<&Path>) -> Result<(PathBuf, Vec<String>), Error> {
    let json = metadata(manifest_dir, "sockel")?;
    let manifest = manifest_dir.map(|dir| dir.join("Cargo.toml"));
    sockel_package(&json, manifest.as_deref())
}

/// The sockel the package at `manifest` reaches, of the ones in the graph:
/// with two versions in it, the nearest, so one it depends on directly.
fn sockel_package(json: &Json, manifest: Option<&Path>) -> Result<(PathBuf, Vec<String>), Error> {
    let packages = json.get("packages").map(Json::array).unwrap_or_default();
    let nodes = json
        .get("resolve")
        .and_then(|resolve| resolve.get("nodes"))
        .map(Json::array)
        .unwrap_or_default();
    let sockels: Vec<&Json> = packages
        .iter()
        .filter(|package| package.get("name").and_then(Json::str) == Some("sockel"))
        .collect();
    let root = manifest.and_then(|manifest| {
        packages.iter().find(|package| {
            package
                .get("manifest_path")
                .and_then(Json::str)
                .is_some_and(|path| Path::new(path) == manifest)
        })
    });
    let package = match (sockels.as_slice(), root) {
        ([one], _) => *one,
        (_, Some(root)) => {
            let ids: Vec<&str> = sockels
                .iter()
                .filter_map(|package| package.get("id")?.str())
                .collect();
            let id = root
                .get("id")
                .and_then(Json::str)
                .and_then(|root| nearest(nodes, root, &ids))
                .ok_or(Error::NoStyle)?;
            sockels
                .iter()
                .find(|package| package.get("id").and_then(Json::str) == Some(id))
                .copied()
                .ok_or(Error::NoStyle)?
        }
        _ => return Err(Error::NoStyle),
    };
    let id = package.get("id").and_then(Json::str);
    let style = package
        .get("manifest_path")
        .and_then(Json::str)
        .and_then(|path| Path::new(path).parent())
        .map(|dir| dir.join("style"))
        .ok_or(Error::NoStyle)?;
    let node = nodes
        .iter()
        .find(|node| node.get("id").and_then(Json::str) == id)
        .ok_or(Error::NoStyle)?;
    let features = node
        .get("features")
        .map(Json::array)
        .unwrap_or_default()
        .iter()
        .filter_map(Json::str)
        .filter(|name| FEATURES.iter().any(|(feature, _)| feature == name))
        .map(str::to_owned)
        .collect();
    Ok((style, features))
}

/// The first of `targets` a breadth-first walk of the resolve graph meets
/// from `root`, or `None` when two are met at the same depth.
fn nearest<'a>(nodes: &'a [Json], root: &'a str, targets: &[&str]) -> Option<&'a str> {
    let deps = |id: &str| {
        nodes
            .iter()
            .find(|node| node.get("id").and_then(Json::str) == Some(id))
            .and_then(|node| node.get("dependencies"))
            .map(Json::array)
            .unwrap_or_default()
            .iter()
            .filter_map(Json::str)
    };
    let mut seen = vec![root];
    let mut level = vec![root];
    while !level.is_empty() {
        let mut next = Vec::new();
        for id in level {
            for dep in deps(id) {
                if !seen.contains(&dep) {
                    seen.push(dep);
                    next.push(dep);
                }
            }
        }
        let mut found = next.iter().filter(|id| targets.contains(id));
        match (found.next(), found.next()) {
            (Some(id), None) => return Some(id),
            (Some(_), Some(_)) => return None,
            _ => {}
        }
        level = next;
    }
    None
}

fn package_sources(json: &Json, name: &str) -> Result<Vec<PathBuf>, Error> {
    let mut dirs = Vec::new();
    let mut found = false;
    for package in json.get("packages").map(Json::array).unwrap_or_default() {
        if package.get("name").and_then(Json::str) != Some(name) {
            continue;
        }
        found = true;
        let lib = package
            .get("targets")
            .map(Json::array)
            .unwrap_or_default()
            .iter()
            .find(|target| {
                target
                    .get("kind")
                    .map(Json::array)
                    .unwrap_or_default()
                    .iter()
                    .any(|kind| matches!(kind.str(), Some("lib" | "rlib" | "dylib")))
            })
            .and_then(|target| target.get("src_path")?.str());
        let Some(dir) = lib.and_then(|path| Path::new(path).parent()) else {
            return Err(failed(format!(
                "dependency {name} has no library whose sources Usage::dependency can read"
            )));
        };
        if !dirs.iter().any(|known: &PathBuf| known == dir) {
            dirs.push(dir.to_owned());
        }
    }
    if !found {
        return Err(failed(format!(
            "Usage::dependency: no package named {name} in the build graph"
        )));
    }
    Ok(dirs)
}

fn failed(message: String) -> Error {
    Error::Io(io::Error::new(io::ErrorKind::NotFound, message))
}

#[derive(Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number,
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn array(&self) -> &[Json] {
        match self {
            Json::Array(items) => items,
            _ => &[],
        }
    }

    fn str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }
}

struct Parser<'a> {
    rest: &'a str,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self { rest: text }
    }

    fn document(mut self) -> Option<Json> {
        let value = self.value(0)?;
        self.skip_space();
        self.rest.is_empty().then_some(value)
    }

    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\n', '\r']);
    }

    fn eat(&mut self, token: &str) -> bool {
        self.skip_space();
        match self.rest.strip_prefix(token) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > 128 {
            return None;
        }
        let depth = depth.checked_add(1)?;
        self.skip_space();
        match self.rest.as_bytes().first()? {
            b'{' => {
                self.eat("{");
                let mut fields = Vec::new();
                if self.eat("}") {
                    return Some(Json::Object(fields));
                }
                loop {
                    self.skip_space();
                    let key = self.string()?;
                    if !self.eat(":") {
                        return None;
                    }
                    fields.push((key, self.value(depth)?));
                    if self.eat("}") {
                        return Some(Json::Object(fields));
                    }
                    if !self.eat(",") {
                        return None;
                    }
                }
            }
            b'[' => {
                self.eat("[");
                let mut items = Vec::new();
                if self.eat("]") {
                    return Some(Json::Array(items));
                }
                loop {
                    items.push(self.value(depth)?);
                    if self.eat("]") {
                        return Some(Json::Array(items));
                    }
                    if !self.eat(",") {
                        return None;
                    }
                }
            }
            b'"' => self.string().map(Json::String),
            b't' => self.eat("true").then_some(Json::Bool(true)),
            b'f' => self.eat("false").then_some(Json::Bool(false)),
            b'n' => self.eat("null").then_some(Json::Null),
            b'-' | b'0'..=b'9' => {
                self.rest = self.rest.trim_start_matches(|c: char| {
                    matches!(c, '-' | '+' | '.' | 'e' | 'E' | '0'..='9')
                });
                Some(Json::Number)
            }
            _ => None,
        }
    }

    fn string(&mut self) -> Option<String> {
        self.rest = self.rest.strip_prefix('"')?;
        let mut out = String::new();
        loop {
            let at = self.rest.find(['"', '\\'])?;
            let (text, rest) = self.rest.split_at_checked(at)?;
            out.push_str(text);
            let mut chars = rest.chars();
            let quote = chars.next()? == '"';
            if quote {
                self.rest = chars.as_str();
                return Some(out);
            }
            let c = chars.next()?;
            self.rest = chars.as_str();
            out.push(match c {
                '"' => '"',
                '\\' => '\\',
                '/' => '/',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                'u' => {
                    let high = self.hex()?;
                    if (0xd800..0xdc00).contains(&high) {
                        self.rest = self.rest.strip_prefix("\\u")?;
                        let low = self.hex()?;
                        if !(0xdc00..0xe000).contains(&low) {
                            return None;
                        }
                        let code = 0x10000u32.checked_add((high & 0x3ff) << 10 | (low & 0x3ff))?;
                        char::from_u32(code)?
                    } else {
                        char::from_u32(high)?
                    }
                }
                _ => return None,
            });
        }
    }

    fn hex(&mut self) -> Option<u32> {
        let digits = self.rest.get(..4)?;
        let value = u32::from_str_radix(digits, 16).ok()?;
        self.rest = self.rest.get(4..)?;
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_json() {
        let json = Parser::new(
            r#" {"a": [1, -2.5e3, true, false, null], "b": "x\"\\\u00e9\ud83d\ude00\n", "c": {}} "#,
        )
        .document()
        .unwrap();
        assert_eq!(json.get("a").unwrap().array().len(), 5);
        assert_eq!(json.get("b").unwrap().str(), Some("x\"\\é😀\n"));
        assert_eq!(json.get("c"), Some(&Json::Object(Vec::new())));
        assert!(Parser::new("[1,]").document().is_none());
        assert!(Parser::new("{\"a\" 1}").document().is_none());
        assert!(Parser::new("\"\\ud800\"").document().is_none());
        assert!(Parser::new("[1] 2").document().is_none());
    }

    #[test]
    fn finds_a_package_s_library_directory() {
        let json = Parser::new(
            r#"{"packages": [
                {"name": "other", "targets": [{"kind": ["lib"], "src_path": "/o/src/lib.rs"}]},
                {"name": "dep", "targets": [
                    {"kind": ["bin"], "src_path": "/d/src/main.rs"},
                    {"kind": ["lib"], "src_path": "/d/src/lib.rs"}
                ]},
                {"name": "bin-only", "targets": [{"kind": ["bin"], "src_path": "/b/main.rs"}]}
            ]}"#,
        )
        .document()
        .unwrap();
        assert_eq!(
            package_sources(&json, "dep").unwrap(),
            [PathBuf::from("/d/src")]
        );
        assert!(package_sources(&json, "missing").is_err());
        assert!(package_sources(&json, "bin-only").is_err());
    }

    #[test]
    fn finds_sockel_s_style_and_features() {
        let json = Parser::new(
            r#"{"packages": [
                {"name": "app", "id": "app 0.1.0", "manifest_path": "/a/Cargo.toml"},
                {"name": "sockel", "id": "sockel 0.10.1", "manifest_path": "/s/Cargo.toml"}
            ], "resolve": {"nodes": [
                {"id": "app 0.1.0", "features": ["layout"]},
                {"id": "sockel 0.10.1", "features": ["button", "default", "full", "icons"]}
            ]}}"#,
        )
        .document()
        .unwrap();
        let (style, features) = sockel_package(&json, None).unwrap();
        assert_eq!(style, Path::new("/s/style"));
        assert_eq!(features, ["button", "icons"]);
        let none = Parser::new(r#"{"packages": []}"#).document().unwrap();
        assert!(matches!(sockel_package(&none, None), Err(Error::NoStyle)));
    }

    #[test]
    fn finds_the_nearest_of_two_sockels() {
        let json = Parser::new(
            r#"{"packages": [
                {"name": "app", "id": "app", "manifest_path": "/a/Cargo.toml"},
                {"name": "lib", "id": "lib", "manifest_path": "/l/Cargo.toml"},
                {"name": "sockel", "id": "sockel 0.4", "manifest_path": "/s4/Cargo.toml"},
                {"name": "sockel", "id": "sockel 0.10", "manifest_path": "/s10/Cargo.toml"}
            ], "resolve": {"nodes": [
                {"id": "app", "dependencies": ["lib", "sockel 0.10"], "features": []},
                {"id": "lib", "dependencies": ["sockel 0.4"], "features": []},
                {"id": "sockel 0.4", "dependencies": [], "features": ["icons"]},
                {"id": "sockel 0.10", "dependencies": [], "features": ["button"]}
            ]}}"#,
        )
        .document()
        .unwrap();
        let app = sockel_package(&json, Some(Path::new("/a/Cargo.toml"))).unwrap();
        assert_eq!(
            app,
            (PathBuf::from("/s10/style"), vec!["button".to_owned()])
        );
        let lib = sockel_package(&json, Some(Path::new("/l/Cargo.toml"))).unwrap();
        assert_eq!(lib, (PathBuf::from("/s4/style"), vec!["icons".to_owned()]));
        assert!(matches!(sockel_package(&json, None), Err(Error::NoStyle)));
    }

    #[test]
    fn finds_sockel_from_a_package_depending_on_it() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixture");
        let (style, features) = sockel(Some(&fixture)).unwrap();
        let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join("../style");
        assert_eq!(
            style.canonicalize().unwrap(),
            expected.canonicalize().unwrap()
        );
        assert!(features.iter().any(|name| name == "layout"), "{features:?}");
    }
}
