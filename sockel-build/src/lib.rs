//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/sockel-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/sockel)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/sockel-build.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/sockel-build)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-sockel--build-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/sockel-build)
//!
//! The build half of [sockel](https://docs.rs/sockel): compiles sockel's CSS and
//! an app's own Sass into one stylesheet, with a Rust constant for every class.
//!
//! Because markup names classes through constants, a misspelt or deleted class
//! is a compile error, and a test finds classes that are styled but never
//! written. See sockel's components on the
//! [documentation site](https://udoprog.github.io/sockel/).
//!
//! <br>
//!
//! ## Building the stylesheet
//!
//! Add sockel-build as a build dependency, and in `build.rs`:
//!
//! ```no_run
//! sockel_build::Config::new()
//!     .local("style/")
//!     .prefix("app-")
//!     .compile();
//! ```
//!
//! The app's Sass lives in `style/`, with an `_index.scss` that loads sockel's
//! tokens and mixins as `"sockel"`:
//!
//! ```scss
//! @use "sockel" as p;
//!
//! .app-sidebar {
//!     padding: var(--space-4);
//!
//!     @include p.below("phone") {
//!         padding: var(--space-2);
//!     }
//! }
//! ```
//!
//! The build writes `style.css` (sockel's CSS, then the app's) and `classes.rs`
//! to `OUT_DIR`, and reruns when the Sass changes. Every class the app defines
//! must start with the prefix, so it never collides with sockel's.
//!
//! `classes.rs` holds a constant per class, named without the prefix:
//!
//! ```
//! pub const SIDEBAR: &str = "app-sidebar";
//! ```
//!
//! The app includes both and passes the constants to sockel's `class` props:
//!
//! ```ignore
//! mod class {
//!     include!(concat!(env!("OUT_DIR"), "/classes.rs"));
//! }
//!
//! const STYLESHEET: &str = include_str!(concat!(env!("OUT_DIR"), "/style.css"));
//! ```
//!
//! and mounts it with `<sockel::Styles css={STYLESHEET} />`. `style.css` is a
//! plain stylesheet, so a bundler can link it as an asset instead (see
//! [sockel's getting started](https://docs.rs/sockel/latest/sockel/#getting-started)).
//!
//! <br>
//!
//! ## Finding dead classes
//!
//! A class the Sass defines and no Rust writes is dead weight.
//! [`assert_clean!`] finds them in a test, checking the stylesheet `build.rs`
//! compiled (with its features, settings and [`Config::prune`]) against the
//! Rust in `src/`:
//!
//! ```ignore
//! #[test]
//! fn every_styled_class_is_written() {
//!     sockel_build::assert_clean!();
//! }
//! ```
//!
//! [`Usage`]'s settings follow, for classes built at run time or sources
//! beside `src/`: `assert_clean!(.dynamic(["app-tone-*"]).source("manual.rs"))`.
//!
//! A class counts as written when the sources name its constant, or the class in
//! a string literal. The test also catches a class written without its prefix,
//! and a sockel class the build leaves out but the sources still use.
//!
//! <br>
//!
//! ## Keeping the stylesheet small
//!
//! The stylesheet only holds the CSS of the sockel features the app enables. On
//! top of that:
//!
//! - [`Config::prune`]
//!   drops sockel's rules for components the app's sources never reach.
//! - [`Config::css_budget`]
//!   fails the build when the stylesheet grows past a size.
//!
//! <br>
//!
//! ## How it finds sockel
//!
//! sockel's own build script tells every package that depends on it directly
//! which features it was built with and where its Sass is (Cargo's `links`
//! metadata). That is how the stylesheet always matches the sockel the app links.
//! A package that only reaches sockel through another crate finds it with
//! `cargo metadata` instead, or names it itself with [`Config::features`] and
//! [`Config::style`].
//!
//! The `links` key changes with each version that may break ([`LINKS`]), so
//! an app can move to a new sockel while a library it uses is still on the
//! old one: each package's stylesheet is built from the sockel it depends
//! on. sockel-build must be the same version as that sockel.
//!
//! <br>
//!
//! ## Libraries built on sockel
//!
//! A library that renders sockel's components needs nothing of its own. The
//! app names it with [`Usage::dependency`] in its [`Config::prune`], so its
//! components' rules are kept:
//!
//! ```no_run
//! sockel_build::Config::new()
//!     .local("style/")
//!     .prefix("app-")
//!     .prune(
//!         sockel_build::Usage::new()
//!             .source("src/")
//!             .dependency("evalite-sockel"),
//!     )
//!     .compile();
//! ```
//!
//! Its sources are read like the app's, so no hand-kept list of the classes
//! it writes is needed. Its own build script and tests find sockel through
//! `cargo metadata` when it does not depend on it directly.
//!
//! <br>
//!
//! ## Configuring sockel
//!
//! sockel's tokens are `!default` Sass variables. An app sets them in a Sass file
//! of its own, which [`Config::tokens`] reads, so the values are Sass with the
//! app's variables in scope:
//!
//! ```scss
//! // style/_sockel.scss
//! @use "vars" as v;
//!
//! $radius-lg: 12px;
//! $text-sm: v.$font-sm;
//! ```
//!
//! ```no_run
//! sockel_build::Config::new()
//!     .local("style/")
//!     .prefix("app-")
//!     .tokens("style/_sockel.scss")
//!     .omit(["tabs.nav", "badges.status"])
//!     .app_defines(["danger", "success"])
//!     .compile();
//! ```
//!
//! [`Config::with`] sets one variable from Rust, over the file's
//! (`.with("radius-lg", "12px")`). [`Config::omit`] leaves out whole parts
//! the app never uses (a component, a utility class), and
//! [`Config::app_defines`] the custom properties ([`APP_TOKENS`]) the app's
//! theme defines itself. Every variable, its default
//! and what it sets is on the
//! [configuration reference](https://udoprog.github.io/sockel/#reference).

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use sasso::Importer;

#[cfg(test)]
mod features;

/// sockel's sources in this repository.
#[cfg(test)]
const STYLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../style");

#[cfg(test)]
fn sockel() -> Config {
    Config::new().style(STYLE)
}

#[cfg(test)]
fn test_sources() -> Sources {
    Sources {
        style: STYLE.into(),
        index: None,
    }
}

mod metadata;
mod prune;
mod usage;
use usage::matches;
pub use usage::{Report, Usage};

/// sockel's Cargo features and the partials (`style/_<name>.scss`) each
/// adds to the stylesheet. Partials no feature names (tokens, hooks, the
/// utilities and what components share) are always in.
pub const FEATURES: &[(&str, &[&str])] = &[
    ("action-group", &["actions"]),
    ("badge", &["badges"]),
    ("button", &["buttons"]),
    ("card-grid", &["card-grid"]),
    ("checkbox", &["checkbox"]),
    ("chip", &["chip"]),
    ("chip-select", &[]),
    ("choice", &["choice"]),
    ("code-editor", &["code-editor"]),
    ("code-snippet", &["code-snippet"]),
    ("color-select", &["color-select"]),
    ("composer", &["composer"]),
    ("confirm", &["confirm"]),
    ("disclosure", &["disclosure"]),
    ("drop-zone", &["drop"]),
    ("field", &["fields"]),
    ("file-browser", &["file-browser"]),
    ("head", &["heads"]),
    ("icons", &["icons"]),
    ("input", &["inputs"]),
    ("l10n", &[]),
    ("lanes", &["lanes"]),
    ("layout", &["layout"]),
    ("library-toolbar", &[]),
    ("lightbox", &["lightbox"]),
    ("loadable", &[]),
    ("log-view", &["log-view"]),
    ("manual", &["manual"]),
    ("manual-loading", &[]),
    ("media", &["media"]),
    ("menu", &["menu"]),
    ("notice", &["notices"]),
    ("overlay", &["popover", "dialog"]),
    ("pager", &["pager"]),
    ("panel", &["panel"]),
    ("picker", &["picker", "filter-picker"]),
    ("property-list", &["property-list"]),
    ("quantity", &["quantity"]),
    ("reorder", &["reorder"]),
    ("rows", &["rows"]),
    ("save-bar", &["save-bar"]),
    ("search-select", &["search-select"]),
    ("seam", &["seam"]),
    ("select", &["listbox", "select"]),
    ("shell", &["shell"]),
    ("shortcuts", &["shortcuts"]),
    ("skeleton", &["skeleton"]),
    ("split-view", &["split-view"]),
    ("stepper", &["stepper"]),
    ("switch", &["switch"]),
    ("table", &["table"]),
    ("tabs", &["tabs"]),
    ("time", &["time"]),
    ("toast", &["toast"]),
    ("toasts", &["toasts"]),
    ("toggles", &["toggles"]),
    ("tooltip", &["tooltip"]),
];

/// The `$omit` parts (style/_tokens.scss) that are a feature's, each with
/// the features that read it: a subset of features leaves a part out when
/// none of them is on.
pub const FEATURE_PARTS: &[(&str, &[&str])] = &[
    ("skeleton.loadable", &["loadable"]),
    ("tokens.actions", &["rows"]),
    ("tokens.card-grid", &["card-grid"]),
    ("tokens.code-editor", &["code-editor", "code-snippet"]),
    ("tokens.color-select", &["color-select"]),
    ("tokens.drop", &["drop-zone"]),
    ("tokens.fields", &["field"]),
    ("tokens.filter-picker", &["picker"]),
    ("tokens.manual", &["manual"]),
    ("tokens.media", &["media"]),
    ("tokens.panel", &["panel"]),
    ("tokens.picker", &["picker", "search-select"]),
    ("tokens.seam", &["seam"]),
    ("tokens.table", &["table"]),
    ("tokens.toast", &["toasts"]),
    ("tokens.toggles", &["checkbox", "chip", "choice", "switch"]),
    ("tokens.tooltip", &["tooltip"]),
];

/// The parts `$omit` could name until 0.10 that a component's prop turns on
/// (`buttons.busy`: a Button's `busy`). They are always emitted: leaving one
/// out unstyled what a prop still asked for, and no test could tell.
/// [`Config::omit`] naming one is an [`Error::Setting`] saying so.
const PROP_PARTS: &[&str] = &[
    "buttons.bare",
    "buttons.busy",
    "buttons.fold",
    "buttons.fold-wide",
    "buttons.ghost",
    "buttons.touch",
    "disclosure.detail",
    "disclosure.heading",
    "drop.tall",
    "fields.busy",
    "fields.disabled",
    "fields.error",
    "fields.help",
    "fields.inputs",
    "fields.required",
    "heads.crumbs",
    "heads.trail",
    "inputs.busy",
    "inputs.disabled",
    "inputs.invalid",
    "inputs.mark",
    "inputs.small",
    "inputs.touch",
    "layout.card-compact",
    "layout.card-dense",
    "layout.card-link",
    "layout.flush",
    "layout.gap-hair",
    "layout.gap-loose",
    "layout.gap-medium",
    "layout.gap-none",
    "layout.gap-snug",
    "layout.gap-tight",
    "layout.gap-wide",
    "layout.lines",
    "layout.plain-list",
    "menu.current",
    "menu.danger",
    "menu.detail",
    "menu.disabled",
    "menu.marks",
    "menu.tight",
    "menu.widths",
    "notices.causes",
    "notices.flanked",
    "pager.compact",
    "pager.drop",
    "pager.edges",
    "pager.ranged",
    "pager.states",
    "pager.summary",
    "popover.match-anchor",
    "property-list.inline-edit",
    "select.filter",
    "select.sheet",
    "skeleton.row",
    "skeleton.short",
    "tabs.fill",
    "tabs.segmented",
    "tabs.stacked",
];

/// The tokens whose custom property sockel leaves out when set to `false`,
/// for an app that defines it itself: [`Config::app_defines`].
pub const APP_TOKENS: &[&str] = &[
    "card-border",
    "card-border-width",
    "danger",
    "field-bg",
    "field-border",
    "menu-item-icon-ink",
    "on-accent",
    "scrim",
    "success",
    "surface-raised",
    "warning",
];

/// sockel's `links` key: one per version that may break (`sockel_0_10`),
/// so a build graph can hold two of them.
pub const LINKS: &str = concat!(
    "sockel_",
    env!("CARGO_PKG_VERSION_MAJOR"),
    "_",
    env!("CARGO_PKG_VERSION_MINOR")
);

/// The features sockel was built with, comma-separated, as a `build.rs` of a
/// package depending on sockel directly sees them (sockel's [`LINKS`]
/// metadata, `DEP_SOCKEL_0_10_FEATURES`).
pub const FEATURES_VAR: &str = concat!(
    "DEP_SOCKEL_",
    env!("CARGO_PKG_VERSION_MAJOR"),
    "_",
    env!("CARGO_PKG_VERSION_MINOR"),
    "_FEATURES"
);

/// The directory of sockel's Sass sources (`style/` in its package), as a
/// `build.rs` of a package depending on sockel directly sees it.
pub const STYLE_VAR: &str = concat!(
    "DEP_SOCKEL_",
    env!("CARGO_PKG_VERSION_MAJOR"),
    "_",
    env!("CARGO_PKG_VERSION_MINOR"),
    "_STYLE"
);

/// The variable [`Config::compile`] sets to sockel's style directory for
/// the package's own crates, so its tests can pass it to [`Config::style`].
pub const TEST_STYLE_VAR: &str = "SOCKEL_STYLE";

/// The variable [`Config::compile`] sets for the package's own crates to
/// the file describing the build, which [`Config::from_build`] reads.
pub const BUILD_VAR: &str = "SOCKEL_BUILD";

/// The first line of the file [`BUILD_VAR`] names.
const BUILD_HEADER: &str = "sockel-build 1";

/// Styles each hook class of `_hooks.scss`, so its class is found like any other.
const HOOKS_PROBE: &str =
    "@use \"sockel/hooks\";\n@each $class in hooks.$classes { .#{$class} { --hook: 0; } }\n";

/// The rule [`Config::tokens`]' probe lists the file's variables in.
const TOKENS_PROBE: &str = "sockel-build-tokens";

/// The namespace [`Config::tokens`]' file is loaded under.
const TOKENS_NAMESPACE: &str = "sockel-tokens";

/// The directory sockel's sources are served under.
const ROOT: &str = "sockel";

/// What sasso starts a stylesheet with when it holds non-ASCII text.
const CHARSET: &str = "@charset \"UTF-8\";\n";

/// sockel's sources at `sockel` and `sockel/...`, the disk at absolute paths
/// and relative to a file on disk: a project's files are always loaded by
/// absolute path, so nothing else on disk can stand in for sockel's sources.
#[derive(Debug)]
struct Sources {
    style: PathBuf,
    /// Stands in for `_index.scss`: the index of a subset of features.
    index: Option<String>,
}

impl Sources {
    fn disk(
        url: &str,
        ctx: &sasso::CanonicalizeContext<'_>,
    ) -> Result<Option<sasso::CanonicalUrl>, sasso::ImporterError> {
        sasso::FsImporter::new(Vec::new()).canonicalize(url, ctx)
    }

    /// `url`'s file in sockel's style directory.
    fn sockel(&self, url: &str) -> Result<Option<sasso::CanonicalUrl>, sasso::ImporterError> {
        let rest = match url.strip_prefix(ROOT) {
            Some("") => "_index.scss",
            Some(rest) => match rest.strip_prefix('/') {
                Some(rest) => rest,
                None => return Ok(None),
            },
            None => return Ok(None),
        };
        // Resolves `rest` relative to a file in the style directory.
        let anchor = sasso::CanonicalUrl::new(self.style.join("_").to_string_lossy());
        let ctx = sasso::CanonicalizeContext {
            from_import: false,
            containing_url: Some(&anchor),
        };
        Self::disk(rest, &ctx)
    }

    fn is_index(&self, canonical: &sasso::CanonicalUrl) -> bool {
        let index = self.style.join("_index.scss");
        let ctx = sasso::CanonicalizeContext {
            from_import: false,
            containing_url: None,
        };
        matches!(Self::disk(&index.to_string_lossy(), &ctx), Ok(Some(found)) if found == *canonical)
    }
}

impl Importer for Sources {
    fn canonicalize(
        &self,
        url: &str,
        ctx: &sasso::CanonicalizeContext<'_>,
    ) -> Result<Option<sasso::CanonicalUrl>, sasso::ImporterError> {
        if (Path::new(url).is_absolute() || ctx.containing_url.is_some())
            && let Some(found) = Self::disk(url, ctx)?
        {
            return Ok(Some(found));
        }
        self.sockel(url)
    }

    fn load(
        &self,
        canonical: &sasso::CanonicalUrl,
    ) -> Result<Option<sasso::ImporterResult>, sasso::ImporterError> {
        match &self.index {
            Some(index) if self.is_index(canonical) => Ok(Some(sasso::ImporterResult {
                contents: index.clone(),
                syntax: sasso::Syntax::Scss,
                source_map_url: None,
            })),
            _ => sasso::FsImporter::new(Vec::new()).load(canonical),
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Sass(sasso::Error),
    Io(io::Error),
    /// A class whose name makes no Rust identifier.
    Name(String),
    /// Two classes that make the same constant.
    Collision(String, String),
    /// Local styles without [`Config::prefix`].
    NoPrefix,
    /// A local class without the project's prefix.
    Unprefixed {
        class: String,
        prefix: String,
    },
    /// A local directory with no `_index.scss` or `index.scss`.
    NoIndex(PathBuf),
    /// sockel's CSS did not come out first and unchanged.
    NotVerbatim,
    /// A name [`FEATURES`] does not list.
    Feature(String),
    /// No [`Config::style`], no [`STYLE_VAR`] and no sockel in the build graph.
    NoStyle,
    /// A file [`Config::from_build`] cannot read.
    Build(String),
    /// The stylesheet is larger than [`Config::css_budget`].
    OverBudget {
        size: usize,
        budget: usize,
    },
    /// A setting sockel cannot take, such as an unknown [`Config::omit`]
    /// part or a token set in a way another setting replaces.
    Setting(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Sass(error) => write!(f, "compile Sass: {error}"),
            Error::Io(error) => write!(f, "{error}"),
            Error::Name(class) => write!(f, "class .{class} makes no constant name"),
            Error::Collision(a, b) => write!(f, "classes .{a} and .{b} make the same constant"),
            Error::NoPrefix => write!(
                f,
                "local styles need a prefix: Config::prefix(\"<project>-\")"
            ),
            Error::Unprefixed { class, prefix } => write!(
                f,
                "local class .{class} is neither sockel's nor prefixed `{prefix}`"
            ),
            Error::NoIndex(dir) => {
                write!(f, "{} has no _index.scss or index.scss", dir.display())
            }
            Error::NotVerbatim => write!(f, "sockel's CSS did not come first and unchanged"),
            Error::Feature(name) => write!(f, "sockel has no feature `{name}`"),
            Error::OverBudget { size, budget } => write!(
                f,
                "the stylesheet is {size} bytes, over the budget of {budget}"
            ),
            Error::NoStyle => write!(
                f,
                "sockel's style directory is unknown: no {STYLE_VAR}, and `cargo metadata` \
                 finds no one sockel nearest the package; use Config::style"
            ),
            Error::Build(message) => write!(f, "{BUILD_VAR}: {message}"),
            Error::Setting(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<sasso::Error> for Error {
    fn from(error: sasso::Error) -> Self {
        Error::Sass(error)
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

/// A build's settings.
#[derive(Clone, Debug, Default)]
pub struct Config {
    out_dir: Option<PathBuf>,
    style: Option<PathBuf>,
    local: Option<PathBuf>,
    prefix: Option<String>,
    with: Vec<(String, String)>,
    tokens: Option<PathBuf>,
    omit: Vec<String>,
    app_defines: Vec<String>,
    modules: Vec<(PathBuf, String)>,
    features: Option<Vec<String>>,
    foreign: Vec<String>,
    layer: Option<String>,
    layer_order: Vec<String>,
    css_budget: Option<usize>,
    prune: Option<Usage>,
}

/// What [`Config::prune`] drops.
#[derive(Default)]
pub(crate) struct Pruned {
    classes: Vec<String>,
    rules: usize,
    bytes: usize,
}

/// A build's results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// The app's one stylesheet: sockel's CSS (in [`Config::layer`]'s layer,
    /// after [`Config::layer_order`]'s statement), then the local styles' CSS.
    pub css: String,
    /// sockel's classes: every class its selectors name and every hook class, sorted.
    pub sockel_classes: Vec<String>,
    /// The local styles' own classes (each with the prefix), sorted.
    pub local_classes: Vec<String>,
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    /// Where [`Config::write`] puts its files, instead of `OUT_DIR`.
    pub fn out_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.out_dir = Some(dir.into());
        self
    }

    /// sockel's Sass sources, instead of [`STYLE_VAR`]'s directory: in a test
    /// `env!("SOCKEL_STYLE")` ([`TEST_STYLE_VAR`]), set by the package's
    /// `build.rs`.
    pub fn style(mut self, dir: impl Into<PathBuf>) -> Self {
        self.style = Some(dir.into());
        self
    }

    /// The project's own Sass: `dir/_index.scss` (or `index.scss`), which can
    /// `@use "sockel" as p;` for sockel's tokens and mixins. A relative
    /// `dir` is taken from the current directory, a `build.rs`'s package root.
    pub fn local(mut self, dir: impl Into<PathBuf>) -> Self {
        self.local = Some(dir.into());
        self
    }

    /// The prefix every local class must start with (`"army-"`).
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Local classes a dependency's markup writes (`"auth-*"`, a trailing `*`
    /// is a prefix): styled without the prefix, and given no constant.
    pub fn foreign<S: Into<String>>(mut self, classes: impl IntoIterator<Item = S>) -> Self {
        self.foreign.extend(classes.into_iter().map(Into::into));
        self
    }

    /// Sets a sockel token (`"text-md"` or `"$text-md"`) to a Sass value
    /// (`"1.0625rem"`), as `@use "sockel" with (...)` would, over
    /// [`Config::tokens`]' value. Only values change; the classes stay the
    /// same. `"null"` is a build error: Sass reads it as unset, so the
    /// default would stay. `$omit` is [`Config::omit`]'s, and `"false"` for
    /// an [`APP_TOKENS`] token is [`Config::app_defines`]'.
    pub fn with(mut self, variable: impl AsRef<str>, value: impl Into<String>) -> Self {
        let name = variable.as_ref().trim_start_matches('$').to_owned();
        self.with.push((name, value.into()));
        self
    }

    /// Takes sockel's token values from a Sass file of the app's, as
    /// [`Config::with`] would: each variable it declares sets sockel's of the
    /// same name, so the values are Sass, with comments and the app's own
    /// variables in scope. Private (`$-name`) variables are its own. The file
    /// emits no CSS and does not load sockel. A relative `path` is taken from
    /// the current directory, as [`Config::local`]'s.
    ///
    /// ```scss
    /// @use "vars" as v;
    ///
    /// $radius-lg: 12px;
    /// $text-sm: v.$font-sm;
    /// // Primary buttons in the app's brand colour.
    /// $button-colours: (
    ///     "primary": (fill: v.$brand, ink: white),
    /// );
    /// ```
    pub fn tokens(mut self, path: impl Into<PathBuf>) -> Self {
        self.tokens = Some(path.into());
        self
    }

    /// Leaves these optional parts out of sockel's CSS (`"tabs.nav"`), the
    /// parts the
    /// [configuration reference](https://udoprog.github.io/sockel/#reference/parts-config-omit-can-name)
    /// lists. Each is a whole component or class the app names itself, never
    /// a style one of a component's props turns on: those are always
    /// emitted. An unknown part, or one its feature already leaves out, is a
    /// build error.
    ///
    /// To drop every rule the app's sources never reach, without naming
    /// them, use [`Config::prune`] instead.
    pub fn omit<S: Into<String>>(mut self, parts: impl IntoIterator<Item = S>) -> Self {
        self.omit.extend(parts.into_iter().map(Into::into));
        self
    }

    /// Leaves out the custom properties of these [`APP_TOKENS`] (`"danger"`
    /// for `--danger`), for an app whose theme defines them itself.
    pub fn app_defines<S: Into<String>>(mut self, tokens: impl IntoIterator<Item = S>) -> Self {
        let names = tokens.into_iter().map(Into::into);
        self.app_defines
            .extend(names.map(|name: String| name.trim_start_matches('$').to_owned()));
        self
    }

    /// Loads a local Sass module before sockel (`@use "path" as namespace`),
    /// so [`Config::with`]'s values can name its variables (`v.$font-sm`)
    /// instead of restating them. The module must emit no CSS. A relative
    /// `path` is taken from the current directory, as [`Config::local`]'s.
    pub fn with_module(mut self, path: impl Into<PathBuf>, namespace: impl Into<String>) -> Self {
        self.modules.push((path.into(), namespace.into()));
        self
    }

    /// Builds sockel's CSS from only these [`FEATURES`] (each with the
    /// features it depends on already in), instead of all of them, and
    /// leaves out the [`FEATURE_PARTS`] none of them reads. Without it, the
    /// features are [`FEATURES_VAR`]'s when it is set (in the `build.rs` of
    /// a package depending on sockel directly), so the app's stylesheet has
    /// sockel's subset, and all of them otherwise.
    pub fn features<I>(mut self, features: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        self.features = Some(features.into_iter().map(Into::into).collect());
        self
    }

    /// The config with sockel's style directory (absolute) and features
    /// filled in: set ones first, then [`STYLE_VAR`] and [`FEATURES_VAR`],
    /// then sockel's package in `cargo metadata`. Features left `None` are
    /// all of them.
    fn resolved(&self) -> Result<Config, Error> {
        let mut config = self.clone();
        if config.features.is_none()
            && let Ok(list) = std::env::var(FEATURES_VAR)
        {
            let names = list.split(',').filter(|name| !name.is_empty());
            config.features = Some(names.map(str::to_owned).collect());
        }
        let style = match (&self.style, std::env::var_os(STYLE_VAR)) {
            (Some(dir), _) => dir.clone(),
            (None, Some(dir)) => PathBuf::from(dir),
            (None, None) => {
                let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
                let (dir, features) = metadata::sockel(manifest_dir.as_deref())?;
                config.features.get_or_insert(features);
                dir
            }
        };
        config.style = Some(std::path::absolute(style)?);
        Ok(config)
    }

    /// The style directory of a [resolved](Config::resolved) config.
    fn style_dir(&self) -> Result<&Path, Error> {
        self.style.as_deref().ok_or(Error::NoStyle)
    }

    /// `_index.scss` without the `@use` of each partial whose feature is off.
    fn index(style: &Path, enabled: Option<&[String]>) -> Result<Option<String>, Error> {
        let Some(enabled) = enabled else {
            return Ok(None);
        };
        if let Some(unknown) = enabled
            .iter()
            .find(|name| !FEATURES.iter().any(|(feature, _)| feature == name))
        {
            return Err(Error::Feature(unknown.clone()));
        }
        let off = |partial: &str| {
            FEATURES.iter().any(|(feature, partials)| {
                partials.contains(&partial) && !enabled.iter().any(|name| name == feature)
            })
        };
        let index = std::fs::read_to_string(style.join("_index.scss"))?;
        let lines = index.lines().filter(|line| {
            let partial = line
                .strip_prefix("@use \"")
                .and_then(|rest| rest.strip_suffix("\";"));
            !partial.is_some_and(off)
        });
        Ok(Some(lines.map(|line| format!("{line}\n")).collect()))
    }

    /// The variables [`Config::tokens`]' file declares.
    fn token_names(&self, options: &sasso::Options<'_>) -> Result<Vec<String>, Error> {
        let Some(path) = &self.tokens else {
            return Ok(Vec::new());
        };
        let path = sass_string(&std::path::absolute(path)?);
        let probe = format!(
            "@use \"sass:meta\";\n@use \"{path}\" as tokens;\n\
             {TOKENS_PROBE} {{ @each $name, $_ in meta.module-variables(\"tokens\") {{ #{{$name}}: 0; }} }}\n"
        );
        let css = sasso::compile(&probe, options)?;
        let Some((_, block)) = css.split_once(&format!("{TOKENS_PROBE} {{")) else {
            return Ok(Vec::new());
        };
        let block = block.split('}').next().unwrap_or_default();
        let names = block
            .lines()
            .filter_map(|line| line.trim().strip_suffix(": 0;"));
        Ok(names.map(str::to_owned).collect())
    }

    /// The `@use "sockel" with (...)` (and the modules its values name) for
    /// the settings, `tokens` the names [`Config::tokens`]' file declares.
    fn sockel_use(&self, enabled: Option<&[String]>, tokens: &[String]) -> Result<String, Error> {
        let setting = |message: String| Err(Error::Setting(message));
        for (name, value) in &self.with {
            let value = value.trim();
            if value == "null" {
                return setting(format!(
                    "Config::with(\"{name}\", \"null\") has no effect: Sass treats a null \
                     configuration as unset, so ${name} keeps its default; leave the part \
                     out with Config::omit, or give a real value"
                ));
            }
            if APP_TOKENS.contains(&name.as_str()) && value == "false" {
                return setting(format!(
                    "Config::with(\"{name}\", \"false\"): use Config::app_defines([\"{name}\"])"
                ));
            }
        }
        for name in self.with.iter().map(|(name, _)| name).chain(tokens) {
            match name.as_str() {
                "omit" => return setting("set $omit with Config::omit([..])".to_owned()),
                "features" => {
                    return setting("set sockel's features with Config::features([..])".to_owned());
                }
                _ => {}
            }
        }
        for name in &self.app_defines {
            if !APP_TOKENS.contains(&name.as_str()) {
                return setting(format!(
                    "Config::app_defines: ${name} is not one of sockel's APP_TOKENS"
                ));
            }
            if self.with.iter().any(|(with, _)| with == name) {
                return setting(format!(
                    "${name} is set by both Config::with and Config::app_defines"
                ));
            }
        }
        let on =
            |feature: &&str| enabled.is_none_or(|enabled| enabled.iter().any(|e| e == *feature));
        let folded: Vec<&str> = FEATURE_PARTS
            .iter()
            .filter(|(_, features)| !features.iter().any(on))
            .map(|(part, _)| *part)
            .collect();
        for part in &self.omit {
            let name =
                |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-';
            if part.is_empty() || !part.chars().all(name) {
                return setting(format!("Config::omit: no part {part:?}"));
            }
            if PROP_PARTS.contains(&part.as_str()) {
                return setting(format!(
                    "Config::omit: {part} is a style a component's prop turns on, so it is \
                     always emitted; drop it from the list, and use Config::prune to leave \
                     out the rules of components the app never uses"
                ));
            }
            if folded.contains(&part.as_str()) {
                return setting(format!(
                    "Config::omit: {part} is already left out, its feature is off"
                ));
            }
        }

        let mut head = String::new();
        for (path, namespace) in &self.modules {
            let path = sass_string(&std::path::absolute(path)?);
            head.push_str(&format!("@use \"{path}\" as {namespace};\n"));
        }
        let mut pairs = Vec::new();
        if let Some(path) = &self.tokens {
            let path = sass_string(&std::path::absolute(path)?);
            head.push_str(&format!("@use \"{path}\" as {TOKENS_NAMESPACE};\n"));
            let set = |name: &String| {
                self.with.iter().any(|(with, _)| with == name) || self.app_defines.contains(name)
            };
            for name in tokens.iter().filter(|name| !set(name)) {
                pairs.push(format!("${name}: {TOKENS_NAMESPACE}.${name}"));
            }
        }
        pairs.extend(
            self.with
                .iter()
                .map(|(name, value)| format!("${name}: {value}")),
        );
        pairs.extend(
            self.app_defines
                .iter()
                .map(|name| format!("${name}: false")),
        );
        let omit: Vec<_> = self
            .omit
            .iter()
            .map(String::as_str)
            .chain(folded)
            .map(|part| format!("\"{part}\""))
            .collect();
        if !omit.is_empty() {
            pairs.push(format!("$omit: ({},)", omit.join(", ")));
        }
        if pairs.is_empty() {
            return Ok(format!("{head}@use \"sockel\";\n"));
        }
        Ok(format!(
            "{head}@use \"sockel\" with ({});\n",
            pairs.join(", ")
        ))
    }

    /// Every class of sockel's enabled features, nothing omitted.
    fn all_classes(options: &sasso::Options<'_>) -> Result<Vec<String>, Error> {
        let mut classes = class_names(&sasso::compile("@use \"sockel\";\n", options)?);
        classes.sort();
        Ok(classes)
    }

    /// Puts sockel's CSS in the cascade layer `name` (`@layer name { ... }`),
    /// for an app whose own styles are in layers: unlayered, sockel's rules
    /// would win over every one of them.
    pub fn layer(mut self, name: impl Into<String>) -> Self {
        self.layer = Some(name.into());
        self
    }

    /// Declares the app's cascade layers in this order (`@layer a, b;`)
    /// before sockel's CSS, so a layer the app puts below
    /// [`Config::layer`]'s comes first.
    pub fn layer_order<I>(mut self, names: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        self.layer_order = names.into_iter().map(Into::into).collect();
        self
    }

    /// sockel's CSS as it starts the stylesheet: in its layer, after the
    /// layer order.
    fn layered(&self, sockel_css: &str) -> String {
        // `@charset` only counts as the stylesheet's first rule.
        let (mut css, sockel_css) = match sockel_css.strip_prefix(CHARSET) {
            Some(rest) => (CHARSET.to_owned(), rest),
            None => (String::new(), sockel_css),
        };
        if !self.layer_order.is_empty() {
            css.push_str(&format!("@layer {};\n", self.layer_order.join(", ")));
        }
        match &self.layer {
            Some(name) => {
                css.push_str(&format!("@layer {name} {{\n{sockel_css}"));
                if !sockel_css.ends_with('\n') {
                    css.push('\n');
                }
                css.push_str("}\n");
            }
            None => css.push_str(sockel_css),
        }
        css
    }

    /// Fails the build with [`Error::OverBudget`] when the stylesheet is
    /// over `bytes` (plain, uncompressed). [`Report::css_bytes`] is its size.
    pub fn css_budget(mut self, bytes: usize) -> Self {
        self.css_budget = Some(bytes);
        self
    }

    fn within_budget(&self, css: &str) -> Result<(), Error> {
        match self.css_budget {
            Some(budget) if css.len() > budget => Err(Error::OverBudget {
                size: css.len(),
                budget,
            }),
            _ => Ok(()),
        }
    }

    /// Drops sockel's rules for classes `usage`'s sources never reach: not
    /// written by them, nor by a sockel component they use. sockel's Rust is
    /// read from beside its style directory.
    ///
    /// Name every crate that renders sockel's components in `usage`, a
    /// library with [`Usage::dependency`], or their rules go.
    /// [`Report::pruned`] lists what was dropped.
    pub fn prune(mut self, usage: Usage) -> Self {
        self.prune = Some(usage);
        self
    }

    /// sockel's CSS without the rules [`Config::prune`] drops.
    fn pruned<'a>(
        &self,
        style: &Path,
        sockel_css: &'a str,
        classes: &[String],
    ) -> Result<(std::borrow::Cow<'a, str>, Pruned), Error> {
        let Some(usage) = &self.prune else {
            return Ok((sockel_css.into(), Pruned::default()));
        };
        let unused = usage.unreached(&style.join("../src"), classes)?;
        let (css, rules) = prune::prune(sockel_css, &unused);
        let pruned = Pruned {
            classes: unused.into_iter().collect(),
            rules,
            bytes: sockel_css.len() - css.len(),
        };
        Ok((css.into(), pruned))
    }

    pub fn build(&self) -> Result<Output, Error> {
        Ok(self.build_with(false)?.0)
    }

    /// [`Config::build`], and with `omitted` the sockel classes the build
    /// leaves out that the app's local Sass does not style itself.
    pub(crate) fn build_with(&self, omitted: bool) -> Result<(Output, Vec<String>, Pruned), Error> {
        let config = self.resolved()?;
        config.build_resolved(omitted)
    }

    fn build_resolved(&self, omitted: bool) -> Result<(Output, Vec<String>, Pruned), Error> {
        let enabled = self.features.clone();
        let style = self.style_dir()?.to_owned();
        let sources = Sources {
            index: Self::index(&style, enabled.as_deref())?,
            style: style.clone(),
        };
        let options = sasso::Options::new().with_importer(&sources);
        let sockel_use = self.sockel_use(enabled.as_deref(), &self.token_names(&options)?)?;
        let sockel_css = sasso::compile(&sockel_use, &options)?;
        let hooks = sasso::compile(HOOKS_PROBE, &options)?;
        let mut sockel_classes = class_names(&sockel_css);
        sockel_classes.extend(class_names(&hooks));
        sockel_classes.sort();
        sockel_classes.dedup();
        let (kept, pruned) = self.pruned(&style, &sockel_css, &sockel_classes)?;

        let Some(dir) = &self.local else {
            let omitted = if omitted {
                Self::left_out(&options, &sockel_classes, &[])?
            } else {
                Vec::new()
            };
            let css = self.layered(&kept);
            self.within_budget(&css)?;
            let output = Output {
                css,
                sockel_classes,
                local_classes: Vec::new(),
            };
            return Ok((output, omitted, pruned));
        };
        let prefix = self.prefix.as_deref().ok_or(Error::NoPrefix)?;
        let index = local_index(dir)?;
        // One compilation, sockel first, so a local `@use "sockel"` reuses
        // the module loaded here and emits nothing again. `as *`: the default
        // namespace (`index`) can clash with a module's, and a Windows path
        // has no `/` to take one from.
        let entry = format!("{sockel_use}@use \"{}\" as *;\n", sass_string(&index));
        let whole = sasso::compile(&entry, &options)?;
        let local_css = whole.strip_prefix(&sockel_css).ok_or(Error::NotVerbatim)?;
        let css = format!("{}{local_css}", self.layered(&kept));
        self.within_budget(&css)?;
        let mut unconfigured = None;
        let mut local_classes = Vec::new();
        let local_all = class_names(local_css);
        for class in local_all.iter().cloned() {
            if sockel_classes.binary_search(&class).is_ok()
                || self.foreign.iter().any(|pattern| matches(pattern, &class))
            {
                continue;
            }
            if matches!(class.strip_prefix(prefix), Some(rest) if !rest.is_empty()) {
                local_classes.push(class);
                continue;
            }
            // A sockel class `$omit` leaves out, which the app styles itself.
            if class.starts_with("sockel-") {
                let all = match &mut unconfigured {
                    Some(all) => all,
                    None => unconfigured.insert(Self::all_classes(&options)?),
                };
                if all.binary_search(&class).is_ok() {
                    continue;
                }
            }
            return Err(Error::Unprefixed {
                class,
                prefix: prefix.to_owned(),
            });
        }
        let omitted = if omitted {
            Self::left_out(&options, &sockel_classes, &local_all)?
        } else {
            Vec::new()
        };
        let output = Output {
            css,
            sockel_classes,
            local_classes,
        };
        Ok((output, omitted, pruned))
    }

    /// The classes of sockel's enabled features that the build omits and
    /// `styled` does not define.
    fn left_out(
        options: &sasso::Options<'_>,
        built: &[String],
        styled: &[String],
    ) -> Result<Vec<String>, Error> {
        let mut all = Self::all_classes(options)?;
        all.retain(|class| built.binary_search(class).is_err() && !styled.contains(class));
        Ok(all)
    }

    /// Builds and writes `style.css` (the whole stylesheet) and `classes.rs`:
    /// sockel's constants, or with local styles only the local ones, each
    /// named without its prefix (`sockel-stack` is `STACK`, `army-sidebar`
    /// is `SIDEBAR`).
    pub fn write(&self) -> Result<Output, Error> {
        self.resolved()?.write_resolved()
    }

    fn write_resolved(&self) -> Result<Output, Error> {
        let output = self.build_resolved(false)?.0;
        let dir = self.write_dir()?;
        let classes = match (&self.local, &self.prefix) {
            (Some(_), Some(prefix)) => prefixed_classes_rs(&output.local_classes, prefix)?,
            _ => prefixed_classes_rs(&output.sockel_classes, "sockel-")?,
        };
        std::fs::write(dir.join("style.css"), &output.css)?;
        std::fs::write(dir.join("classes.rs"), classes)?;
        Ok(output)
    }

    fn write_dir(&self) -> Result<PathBuf, Error> {
        match &self.out_dir {
            Some(dir) => Ok(dir.clone()),
            None => std::env::var_os("OUT_DIR")
                .map(PathBuf::from)
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::NotFound, "OUT_DIR is not set").into()
                }),
        }
    }

    /// [`Config::write`] for a `build.rs`: reruns when `build.rs`, a local
    /// file or one of sockel's changes, and panics with the error. For the
    /// package's tests it sets [`TEST_STYLE_VAR`], and [`BUILD_VAR`] to a
    /// file describing this build for [`Config::from_build`] and
    /// [`assert_clean!`].
    pub fn compile(&self) -> Output {
        let fail = |error: &dyn fmt::Display| -> ! { panic!("sockel-build: {error}") };
        println!("cargo:rerun-if-changed=build.rs");
        let mut config = self.resolved().unwrap_or_else(|error| fail(&error));
        let style = config
            .style_dir()
            .unwrap_or_else(|error| fail(&error))
            .to_owned();
        let files = config
            .tokens
            .iter()
            .chain(config.modules.iter().map(|(path, _)| path));
        for path in files {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        let mut dirs = vec![style.clone()];
        dirs.extend(config.local.iter().cloned());
        if let Some(usage) = &mut config.prune {
            dirs.push(style.join("../src"));
            *usage = usage.resolved().unwrap_or_else(|error| fail(&error));
            dirs.extend(usage.sources().unwrap_or_else(|error| fail(&error)));
        }
        for dir in dirs {
            for path in local_files(&dir).unwrap_or_else(|error| fail(&error)) {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
        println!("cargo:rustc-env={TEST_STYLE_VAR}={}", style.display());
        let output = config.write_resolved().unwrap_or_else(|error| fail(&error));
        let file = config
            .write_dir()
            .map(|dir| dir.join("sockel-build.txt"))
            .unwrap_or_else(|error| fail(&error));
        config.save(&file).unwrap_or_else(|error| fail(&error));
        println!("cargo:rustc-env={BUILD_VAR}={}", file.display());
        output
    }

    /// Writes the [resolved](Config::resolved) config to `path`, every path
    /// in it absolute, for [`Config::from_build`].
    fn save(&self, path: &Path) -> Result<(), Error> {
        let mut out = format!("{BUILD_HEADER}\n");
        let mut line = |fields: &[&str]| {
            let fields: Vec<_> = fields.iter().map(|field| escape(field)).collect();
            out.push_str(&fields.join("\t"));
            out.push('\n');
        };
        let absolute = |path: &Path| -> Result<String, Error> {
            Ok(std::path::absolute(path)?.to_string_lossy().into_owned())
        };
        if let Some(style) = &self.style {
            line(&["style", &absolute(style)?]);
        }
        if let Some(features) = &self.features {
            let mut fields = vec!["features"];
            fields.extend(features.iter().map(String::as_str));
            line(&fields);
        }
        if let Some(local) = &self.local {
            line(&["local", &absolute(local)?]);
        }
        if let Some(prefix) = &self.prefix {
            line(&["prefix", prefix]);
        }
        for (name, value) in &self.with {
            line(&["with", name, value]);
        }
        if let Some(tokens) = &self.tokens {
            line(&["tokens", &absolute(tokens)?]);
        }
        if !self.omit.is_empty() {
            let mut fields = vec!["omit"];
            fields.extend(self.omit.iter().map(String::as_str));
            line(&fields);
        }
        if !self.app_defines.is_empty() {
            let mut fields = vec!["app-defines"];
            fields.extend(self.app_defines.iter().map(String::as_str));
            line(&fields);
        }
        for (path, namespace) in &self.modules {
            line(&["module", &absolute(path)?, namespace]);
        }
        for pattern in &self.foreign {
            line(&["foreign", pattern]);
        }
        if let Some(layer) = &self.layer {
            line(&["layer", layer]);
        }
        if !self.layer_order.is_empty() {
            let mut fields = vec!["layer-order"];
            fields.extend(self.layer_order.iter().map(String::as_str));
            line(&fields);
        }
        if let Some(budget) = self.css_budget {
            line(&["css-budget", &budget.to_string()]);
        }
        if let Some(usage) = &self.prune {
            for (key, values) in usage.saved()? {
                let mut fields = vec![key];
                fields.extend(values.iter().map(String::as_str));
                line(&fields);
            }
        }
        std::fs::write(path, out)?;
        Ok(())
    }

    /// The config a `build.rs` ran [`Config::compile`] with, from the file
    /// it names in [`BUILD_VAR`]: `Config::from_build(env!("SOCKEL_BUILD"))`
    /// in the package's tests. Its sockel style directory and features are
    /// the ones the build used, its paths absolute, and a
    /// [`Config::prune`]'s dependencies already found.
    pub fn from_build(path: impl AsRef<Path>) -> Result<Config, Error> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)?;
        let mut lines = text.lines();
        if lines.next() != Some(BUILD_HEADER) {
            return Err(Error::Build(format!(
                "{} was not written by this sockel-build",
                path.display()
            )));
        }
        let mut config = Config::new();
        let mut usage: Option<Usage> = None;
        for line in lines {
            let fields: Vec<String> = line.split('\t').map(unescape).collect();
            let Some((key, values)) = fields.split_first() else {
                continue;
            };
            let one = || match values {
                [value] => Ok(value.clone()),
                _ => Err(Error::Build(format!("`{key}` takes one value: {line}"))),
            };
            match key.as_str() {
                "style" => config.style = Some(one()?.into()),
                "features" => config.features = Some(values.to_vec()),
                "local" => config.local = Some(one()?.into()),
                "prefix" => config.prefix = Some(one()?),
                "with" | "module" => {
                    let [first, second] = values else {
                        return Err(Error::Build(format!("`{key}` takes two values: {line}")));
                    };
                    if key == "with" {
                        config.with.push((first.clone(), second.clone()));
                    } else {
                        config.modules.push((first.into(), second.clone()));
                    }
                }
                "tokens" => config.tokens = Some(one()?.into()),
                "omit" => config.omit = values.to_vec(),
                "app-defines" => config.app_defines = values.to_vec(),
                "foreign" => config.foreign.push(one()?),
                "layer" => config.layer = Some(one()?),
                "layer-order" => config.layer_order = values.to_vec(),
                "css-budget" => {
                    let budget = one()?;
                    let budget = budget
                        .parse()
                        .map_err(|_| Error::Build(format!("not a size: {budget}")))?;
                    config.css_budget = Some(budget);
                }
                key => match usage.get_or_insert_with(Usage::new).load(key, values) {
                    true => {}
                    false => return Err(Error::Build(format!("unknown line: {line}"))),
                },
            }
        }
        config.prune = usage;
        Ok(config)
    }
}

/// `field` with `\\`, tab, newline and carriage return escaped, so it fits
/// on one tab-separated line.
fn escape(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    for c in field.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out
}

fn unescape(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(c) => out.push(c),
            None => out.push('\\'),
        }
    }
    out
}

/// Checks the stylesheet the package's `build.rs` compiles, in a test: every
/// class it styles is written by the package's `src/`. Expands to
/// [`Usage::new`]`().source(".../src")`, then any [`Usage`] calls given,
/// then [`Usage::assert_build`] with [`BUILD_VAR`]:
///
/// ```ignore
/// #[test]
/// fn every_styled_class_is_written() {
///     sockel_build::assert_clean!(.dynamic(["app-tone-*"]));
/// }
/// ```
#[macro_export]
macro_rules! assert_clean {
    ($($usage:tt)*) => {
        $crate::Usage::new()
            .source(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))
            $($usage)*
            .assert_build(env!("SOCKEL_BUILD"))
    };
}

fn local_index(dir: &Path) -> Result<PathBuf, Error> {
    let dir = std::path::absolute(dir)?;
    ["_index.scss", "index.scss"]
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.is_file())
        .ok_or(Error::NoIndex(dir))
}

/// `dir` and everything under it, directories included (so an added file
/// reruns the build too), sorted.
pub fn local_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = vec![dir.to_path_buf()];
    let mut next = 0;
    while let Some(path) = found.get(next).cloned() {
        next += 1;
        if path.is_dir() {
            for entry in std::fs::read_dir(&path)? {
                found.push(entry?.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

fn sass_string(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

/// A class's constant: upper case, `-` as `_` (`page-head-title` is
/// `PAGE_HEAD_TITLE`).
pub fn const_name(class: &str) -> Result<String, Error> {
    let name: String = class
        .chars()
        .map(|c| match c {
            '-' => Some('_'),
            c if c.is_ascii_alphanumeric() || c == '_' => Some(c.to_ascii_uppercase()),
            _ => None,
        })
        .collect::<Option<_>>()
        .ok_or_else(|| Error::Name(class.to_owned()))?;
    match name.chars().next() {
        Some(first) if (first.is_ascii_alphabetic() || first == '_') && name != "_" => Ok(name),
        _ => Err(Error::Name(class.to_owned())),
    }
}

/// The Rust source of one `pub const` per class, its value the class.
pub fn classes_rs(classes: &[String]) -> Result<String, Error> {
    let mut consts = BTreeMap::new();
    for class in classes {
        let name = const_name(class)?;
        if let Some(other) = consts.insert(name, class) {
            return Err(Error::Collision(other.clone(), class.clone()));
        }
    }
    Ok(consts_rs(consts))
}

/// [`classes_rs`] for local classes: each constant named without `prefix`.
pub fn prefixed_classes_rs(classes: &[String], prefix: &str) -> Result<String, Error> {
    let mut consts = BTreeMap::new();
    for class in classes {
        let name = class
            .strip_prefix(prefix)
            .ok_or_else(|| Error::Unprefixed {
                class: class.clone(),
                prefix: prefix.to_owned(),
            })
            .and_then(const_name)?;
        if let Some(other) = consts.insert(name, class) {
            return Err(Error::Collision(other.clone(), class.clone()));
        }
    }
    Ok(consts_rs(consts))
}

fn consts_rs(consts: BTreeMap<String, &String>) -> String {
    consts
        .into_iter()
        .map(|(name, class)| format!("/// `.{class}`\npub const {name}: &str = \"{class}\";\n"))
        .collect()
}

/// The classes a stylesheet's selectors name, sorted and once each; at-rule
/// preludes, declarations, strings and comments are skipped.
pub fn class_names(css: &str) -> Vec<String> {
    let mut classes = std::collections::BTreeSet::new();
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
    classes.into_iter().collect()
}

fn selector_classes(selector: &str, classes: &mut std::collections::BTreeSet<String>) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_fails_a_larger_sheet() {
        let size = sockel().build().unwrap().css.len();
        assert!(sockel().css_budget(size).build().is_ok());
        match sockel().css_budget(size - 1).build() {
            Err(Error::OverBudget {
                size: found,
                budget,
            }) => {
                assert_eq!((found, budget), (size, size - 1));
            }
            other => panic!("expected OverBudget, got {other:?}"),
        }
        let message = sockel().css_budget(1).build().unwrap_err().to_string();
        assert!(message.contains("over the budget of 1"), "{message}");
    }

    #[test]
    fn compiles_sockel_s_sources() {
        let output = sockel().build().unwrap();
        assert!(output.css.contains(".sockel-stack {"));
        for class in ["sockel-page-head-title", "sockel-crumb", "sockel-trailing"] {
            assert!(
                output.sockel_classes.iter().any(|found| found == class),
                "{class}"
            );
        }
        assert!(!output.css.contains("crumb {"));
        let style = Path::new(env!("CARGO_MANIFEST_DIR")).join("../style/_index.scss");
        let source = std::fs::read_to_string(&style).unwrap();
        let fs = sasso::FsImporter::new(Vec::new());
        let url = style.to_string_lossy();
        let options = sasso::Options::new().with_importer(&fs).with_url(&url);
        let on_disk = sasso::compile(&source, &options).unwrap();
        assert_eq!(output.css, on_disk);
    }

    #[test]
    fn configures_token_values_not_classes() {
        let plain = sockel().build().unwrap();
        let config = sockel()
            .with("$text-md", "1.0625rem")
            .with("radius-lg", "12px");
        for output in [
            config.build().unwrap(),
            config
                .clone()
                .local(fixture("fixture/style"))
                .prefix("fixture-")
                .build()
                .unwrap(),
        ] {
            assert!(
                output.css.contains("--text-md: 1.0625rem"),
                "{}",
                output.css
            );
            assert!(output.css.contains("--radius-lg: 12px"));
            assert!(!output.css.contains("--text-md: 0.875rem"));
            assert_eq!(output.sockel_classes, plain.sockel_classes);
        }
    }

    #[test]
    fn a_trail_mark_replaces_the_separator_character() {
        let plain = sockel().build().unwrap();
        assert!(plain.css.contains("content: \"\u{203a}\""));
        assert!(!plain.css.contains("mask:"));
        let marked = sockel()
            .with("$head-trail-mark", "url(chevron.svg)")
            .build()
            .unwrap();
        assert!(
            marked
                .css
                .contains("mask: url(chevron.svg) center/contain no-repeat")
        );
        assert!(!marked.css.contains("content: \"\u{203a}\""));
    }

    #[test]
    fn rejects_a_null_token_value() {
        let error = sockel()
            .with("text-md", "1rem")
            .with("$card-border-width", " null ")
            .build()
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("$card-border-width"), "{message}");
        assert!(message.contains("Config::omit"), "{message}");
    }

    #[test]
    fn uses_the_local_index_without_a_namespace() {
        // `index` is the local `_index.scss`'s default namespace; on Windows
        // its absolute path makes none at all.
        sockel()
            .with_module(fixture("tests/module/_vars.scss"), "index")
            .local(fixture("fixture/style"))
            .prefix("fixture-")
            .build()
            .unwrap();
    }

    #[test]
    fn names_a_local_module_in_token_values() {
        let plain = sockel().build().unwrap();
        let config = sockel()
            .with_module(fixture("tests/module/_vars.scss"), "v")
            .with("text-md", "v.$text-md");
        for output in [
            config.build().unwrap(),
            config
                .clone()
                .local(fixture("fixture/style"))
                .prefix("fixture-")
                .build()
                .unwrap(),
        ] {
            assert!(
                output.css.contains("--text-md: 1.0625rem"),
                "{}",
                output.css
            );
            assert_eq!(output.sockel_classes, plain.sockel_classes);
        }
    }

    #[test]
    fn finds_the_classes_of_selectors_only() {
        let css = "/* .comment */\n@media (width < 40rem) { .a-b > .c:not(.d) { width: 0.5rem; } }\n\
                   .e[data-x=\".f\"], .e.g { background: url(x.png); }\n:root { --x: 1.5; }";
        assert_eq!(class_names(css), ["a-b", "c", "d", "e", "g"]);
    }

    #[test]
    fn names_a_constant_after_its_class() {
        assert_eq!(const_name("page-head-title").unwrap(), "PAGE_HEAD_TITLE");
        assert_eq!(const_name("stack").unwrap(), "STACK");
        assert!(const_name("a:b").is_err());
        assert!(const_name("-").is_err());
        let classes = ["a-b".to_owned(), "a_b".to_owned()];
        assert!(matches!(classes_rs(&classes), Err(Error::Collision(..))));
        assert_eq!(
            classes_rs(&["stack".to_owned()]).unwrap(),
            "/// `.stack`\npub const STACK: &str = \"stack\";\n"
        );
    }

    /// The declarations of `selector`'s rules in `css`, one per line,
    /// trimmed: those of its first rule, and of the top-level rules after it
    /// that Sass splits off around nested rules.
    fn declarations(css: &str, selector: &str) -> Vec<String> {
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

    fn compile_probe(probe: &str) -> Result<String, sasso::Error> {
        let sources = test_sources();
        let options = sasso::Options::new().with_importer(&sources);
        sasso::compile(&format!("@use \"sockel\" as p;\n{probe}"), &options)
    }

    #[test]
    fn the_jitter_mixins_emit_their_rules() {
        let css = compile_probe(
            ".x-ring { @include p.focus-ring; }\n\
             .x-border { @include p.reserved-border; }\n\
             .x-numeric { @include p.numeric; }\n\
             .x-scroll { @include p.scroll-area; }\n\
             .x-truncate { @include p.truncate; }\n\
             .x-clamp { @include p.clamp(3); }\n\
             .x-hidden { @include p.visually-hidden; }\n\
             .x-phone { @include p.phone-only; }\n\
             .x-desktop { @include p.desktop-only; }\n\
             .x-bg { @include p.current; }\n\
             .x-color { @include p.current(color); }\n\
             .x-line { @include p.current(underline); }\n",
        )
        .unwrap();
        let probe = &css[css.find(".x-ring").unwrap()..];

        assert_eq!(
            declarations(probe, ".x-ring:focus-visible"),
            [
                "outline: var(--focus-ring-width) solid var(--focus-ring-color)",
                "outline-offset: var(--focus-ring-offset)"
            ]
        );
        assert_eq!(
            declarations(probe, ".x-border"),
            ["border: var(--space-px) solid transparent"]
        );
        assert_eq!(
            declarations(probe, ".x-numeric"),
            ["font-variant-numeric: tabular-nums"]
        );
        assert!(declarations(probe, ".x-scroll").contains(&"scrollbar-gutter: stable".to_owned()));
        assert!(declarations(probe, ".x-scroll").contains(&"overflow: auto".to_owned()));
        assert!(declarations(probe, ".x-truncate").contains(&"text-overflow: ellipsis".to_owned()));
        assert!(declarations(probe, ".x-clamp").contains(&"-webkit-line-clamp: 3".to_owned()));
        assert!(declarations(probe, ".x-hidden").contains(&"clip-path: inset(50%)".to_owned()));
        assert!(probe.contains("@media (width >= 40rem) {\n  .x-phone {\n    display: none;"));
        assert!(probe.contains("@media (width < 40rem) {\n  .x-desktop {\n    display: none;"));
        let current = "[aria-current]:not([aria-current=false]), ";
        let also = "[aria-checked=true], .x-bg[aria-pressed=true]";
        assert_eq!(
            declarations(
                probe,
                &format!(".x-bg{current}.x-bg[aria-selected=true], .x-bg{also}")
            ),
            ["background: var(--accent)", "color: var(--on-accent)"]
        );
        assert_eq!(
            declarations(
                probe,
                &format!(
                    ".x-color{current}.x-color[aria-selected=true], .x-color[aria-checked=true], .x-color[aria-pressed=true]"
                )
            ),
            ["color: var(--accent)"]
        );
        assert!(
            !probe.contains("font-weight"),
            "a current item keeps its weight"
        );
        assert!(compile_probe(".x { @include p.current(bold); }").is_err());
    }

    #[test]
    fn the_recipe_mixins_are_their_classes_rules() {
        let css = compile_probe(
            ".x-stack { @include p.stack; }\n\
             .x-cluster { @include p.cluster; }\n\
             .x-line { @include p.cluster($wrap: false); }\n\
             .x-card { @include p.card; }\n\
             .x-field { @include p.field; }\n\
             .x-label { @include p.field-label; }\n\
             .x-button { @include p.button; }\n\
             .x-input { @include p.input; }\n\
             .x-primary { @include p.button(primary); }\n",
        )
        .unwrap();
        let (sockel, probe) = css.split_at(css.find(".x-stack").unwrap());
        for (probe_rule, class) in [
            (".x-stack", ".sockel-stack"),
            (".x-cluster", ".sockel-cluster"),
            (".x-card", ".sockel-card"),
            (".x-field", ".sockel-field"),
            (".x-label", ".sockel-field-label"),
            (".x-button", ".sockel-button"),
            (".x-input", ".sockel-input"),
            (".x-button:hover", ".sockel-button:hover"),
            (
                ".x-button:disabled, .x-button[aria-disabled=true]",
                ".sockel-button:disabled, .sockel-button[aria-disabled=true]",
            ),
        ] {
            assert_eq!(
                declarations(probe, probe_rule),
                declarations(sockel, class),
                "{class}"
            );
        }
        assert!(declarations(probe, ".x-line").contains(&"flex-wrap: nowrap".to_owned()));
        let primary = declarations(probe, ".x-primary");
        assert!(primary.contains(&"--button-fill: var(--accent)".to_owned()));
        assert!(primary.contains(&"--button-height: var(--control-height)".to_owned()));
        assert!(primary.contains(&"height: var(--button-height)".to_owned()));
        assert!(compile_probe(".x { @include p.button(loud); }").is_err());
    }

    #[test]
    fn the_colour_contract_defaults_and_configures() {
        let plain = sockel().build().unwrap();
        let root = declarations(&plain.css, ":root");
        for token in [
            "--danger: color-mix(in srgb, #d92d20 70%, var(--text))",
            "--on-accent: var(--bg)",
            "--surface-raised: var(--surface)",
            "--field-border: var(--border)",
            "--field-bg: var(--surface)",
            "--card-border: var(--border)",
            "--card-border-width: var(--space-px)",
            "--band-chrome-ground: var(--surface)",
            "--band-search-text: var(--text-sm)",
            "--action-overlay-radius: var(--radius-sm)",
            "--action-overlay-padding: var(--space-3) var(--space-2)",
            "--panel-border: var(--border)",
            "--panel-tint-text: var(--text)",
            "--menu-item-icon-ink: currentColor",
            "--focus-ring-color: var(--accent)",
        ] {
            assert!(root.iter().any(|line| line == token), "{token} in {root:?}");
        }
        for token in [
            "--success",
            "--warning",
            "--scrim",
            "--layer-sticky",
            "--layer-overlay",
            "--layer-toast",
            "--layer-tooltip",
        ] {
            assert!(
                root.iter()
                    .any(|line| line.starts_with(&format!("{token}: "))),
                "{token}"
            );
        }
        let tuned = sockel().with("danger", "#c00").build().unwrap();
        assert!(declarations(&tuned.css, ":root").contains(&"--danger: #c00".to_owned()));
    }

    #[test]
    fn a_button_takes_its_padding_and_primary_weight_from_settings() {
        let plain = sockel().build().unwrap();
        assert!(
            declarations(&plain.css, ".sockel-button")
                .contains(&"padding-inline: var(--button-pad-x, var(--space-3))".to_owned())
        );
        assert!(
            !declarations(&plain.css, ".sockel-button.sockel-primary")
                .iter()
                .any(|line| line.starts_with("font-weight"))
        );
        let tuned = sockel()
            .with("button-padding", "var(--space-4)")
            .with("button-padding-small", "var(--space-3)")
            .with("button-primary-weight", "600")
            .build()
            .unwrap();
        assert!(
            declarations(&tuned.css, ".sockel-button")
                .contains(&"padding-inline: var(--button-pad-x, var(--space-4))".to_owned())
        );
        assert!(
            declarations(&tuned.css, ".sockel-button.sockel-small")
                .contains(&"padding-inline: var(--button-pad-x, var(--space-3))".to_owned())
        );
        assert!(
            declarations(&tuned.css, ".sockel-button.sockel-primary")
                .contains(&"font-weight: 600".to_owned())
        );
    }

    #[test]
    fn a_dialog_takes_its_padding_body_gap_and_shadow_from_settings() {
        let plain = sockel().build().unwrap();
        assert!(
            declarations(&plain.css, ".sockel-dialog")
                .contains(&"--dialog-pad: var(--space-5)".to_owned())
        );
        assert!(
            declarations(&plain.css, ".sockel-dialog")
                .contains(&"box-shadow: var(--shadow-1)".to_owned())
        );
        let body_gap = |css: &str| {
            css.match_indices(".sockel-dialog-body {")
                .flat_map(|(at, _)| declarations(&css[at..], ".sockel-dialog-body"))
                .find(|line| line.starts_with("gap"))
        };
        assert_eq!(body_gap(&plain.css), None);
        let tuned = sockel()
            .with("dialog-padding", "var(--space-6)")
            .with("dialog-padding-phone", "var(--space-4)")
            .with("dialog-body-gap", "var(--space-4)")
            .with("dialog-shadow", "var(--shadow-2)")
            .build()
            .unwrap();
        assert!(
            declarations(&tuned.css, ".sockel-dialog")
                .contains(&"--dialog-pad: var(--space-6)".to_owned())
        );
        assert!(
            declarations(&tuned.css, ".sockel-dialog.sockel-sheet")
                .contains(&"--dialog-pad: var(--space-4)".to_owned())
        );
        assert_eq!(body_gap(&tuned.css).as_deref(), Some("gap: var(--space-4)"));
        assert!(
            declarations(&tuned.css, ".sockel-dialog")
                .contains(&"box-shadow: var(--shadow-2)".to_owned())
        );
    }

    #[test]
    fn a_dialog_head_and_body_take_their_padding_rule_and_title_from_settings() {
        let plain = sockel().build().unwrap();
        let head = declarations(&plain.css, ".sockel-dialog-head");
        assert!(
            head.contains(&"padding: var(--space-3) var(--space-3) 0 var(--dialog-pad)".to_owned())
        );
        assert!(
            !head
                .iter()
                .any(|l| l.starts_with("border-bottom") || l.starts_with("--section-title-size"))
        );
        assert!(
            !plain
                .css
                .contains(".sockel-dialog-head > .sockel-head-heading")
        );
        let tuned = sockel()
            .with("dialog-head-padding", "var(--space-3) var(--space-4)")
            .with("dialog-head-rule", "1px solid var(--border)")
            .with("dialog-body-padding", "0")
            .with("dialog-title-size", "var(--text-sm)")
            .with("dialog-title-weight", "500")
            .build()
            .unwrap();
        let head = declarations(&tuned.css, ".sockel-dialog-head");
        assert!(head.contains(&"padding: var(--space-3) var(--space-4)".to_owned()));
        assert!(head.contains(&"border-bottom: 1px solid var(--border)".to_owned()));
        assert!(head.contains(&"--section-title-size: var(--text-sm)".to_owned()));
        assert!(declarations(&tuned.css, ".sockel-dialog-body").contains(&"padding: 0".to_owned()));
        assert!(
            declarations(
                &tuned.css,
                ".sockel-dialog-head > .sockel-head-heading > .sockel-section-head-title"
            )
            .contains(&"font-weight: 500".to_owned())
        );
    }

    #[test]
    fn a_menu_and_its_rows_take_their_look_from_settings() {
        let plain = sockel().build().unwrap();
        let menu = declarations(&plain.css, ".sockel-menu");
        assert!(menu.contains(&"background: var(--surface-raised)".to_owned()));
        assert!(!menu.iter().any(|l| l.starts_with("font-size")));
        let tuned = sockel()
            .with("menu-edge", "var(--edge)")
            .with("menu-ground", "var(--ground)")
            .with("menu-shadow", "var(--lift)")
            .with("menu-padding", "6px")
            .with("menu-text", "13px")
            .with("menu-item-height", "28px")
            .with("menu-item-padding", "0 8px")
            .with("menu-item-gap", "8px")
            .with("menu-item-radius", "4px")
            .with("menu-item-hover-fill", "var(--hover)")
            .build()
            .unwrap();
        let menu = declarations(&tuned.css, ".sockel-menu");
        for line in [
            "border-color: var(--edge)",
            "padding: 6px",
            "background: var(--ground)",
            "box-shadow: var(--lift)",
            "font-size: 13px",
        ] {
            assert!(menu.contains(&line.to_owned()), "{line} in {menu:?}");
        }
        let item = declarations(&tuned.css, ".sockel-menu-item");
        for line in [
            "gap: 8px",
            "min-height: 28px",
            "padding: 0 8px",
            "border-radius: 4px",
        ] {
            assert!(item.contains(&line.to_owned()), "{line} in {item:?}");
        }
        assert!(tuned.css.contains("background: var(--hover)"));
    }

    #[test]
    fn a_menu_separator_heading_and_note_take_their_look_from_settings() {
        let plain = sockel().build().unwrap();
        let note = declarations(&plain.css, ".sockel-menu-note");
        assert_eq!(note.iter().filter(|l| l.starts_with("padding")).count(), 1);
        let tuned = sockel()
            .with("menu-separator-margin", "2px")
            .with("menu-separator-edge", "var(--rule)")
            .with("menu-heading-padding", "8px 12px 2px")
            .with("menu-heading-text", "11px")
            .with("menu-heading-ink", "var(--label)")
            .with("menu-heading-weight", "700")
            .with("menu-note-padding", "4px 12px")
            .with("menu-note-text", "12px")
            .with("menu-note-ink", "var(--hint)")
            .build()
            .unwrap();
        for (selector, lines) in [
            (
                ".sockel-menu-separator",
                &["margin-block: 2px", "border-top-color: var(--rule)"][..],
            ),
            (
                ".sockel-menu-heading",
                &[
                    "padding: 8px 12px 2px",
                    "font-size: 11px",
                    "color: var(--label)",
                    "font-weight: 700",
                ],
            ),
            (
                ".sockel-menu-note",
                &["padding: 4px 12px", "font-size: 12px", "color: var(--hint)"],
            ),
        ] {
            let found = declarations(&tuned.css, selector);
            for line in lines {
                assert!(found.contains(&line.to_string()), "{line} in {found:?}");
            }
        }
    }

    #[test]
    fn a_pager_takes_its_look_from_settings() {
        let tuned = sockel()
            .with("pager-gap", "2px")
            .with("pager-button-radius", "999px")
            .with("pager-button-ink", "var(--muted)")
            .with("pager-button-text", "14px")
            .with("pager-button-hover-fill", "var(--hover)")
            .with("pager-button-hover-ink", "var(--text)")
            .with("pager-current-fill", "var(--chosen)")
            .with("pager-current-ink", "var(--on-chosen)")
            .with("pager-step-ink", "var(--text)")
            .with("pager-phone-height", "44px")
            .build()
            .unwrap();
        assert!(declarations(&tuned.css, ".sockel-pager").contains(&"gap: 2px".to_owned()));
        let button = declarations(&tuned.css, ".sockel-pager-button");
        for line in [
            "border-radius: 999px",
            "color: var(--muted)",
            "font-size: 14px",
        ] {
            assert!(button.contains(&line.to_owned()), "{line} in {button:?}");
        }
        let hover = declarations(&tuned.css, ".sockel-pager-button:hover:not(:disabled)");
        assert!(
            hover.contains(&"color: var(--text)".to_owned()),
            "{hover:?}"
        );
        assert!(tuned.css.contains("background: var(--chosen)"));
        assert!(tuned.css.contains("--control-height: 44px"));
        let mark = declarations(&tuned.css, ".sockel-pager-mark");
        assert!(mark.contains(&"color: var(--text)".to_owned()), "{mark:?}");
    }

    #[test]
    fn a_skeleton_takes_its_look_from_settings() {
        let plain = sockel().build().unwrap();
        assert!(
            !declarations(&plain.css, ".sockel-skeleton")
                .iter()
                .any(|l| l.starts_with("box-shadow"))
        );
        let tuned = sockel()
            .with("skeleton-fill", "var(--glass)")
            .with("skeleton-edge", "var(--soft)")
            .with("skeleton-radius", "0")
            .with("skeleton-line-height", "24px")
            .with("skeleton-line-inset", "0")
            .with("skeleton-phone-height", "44px")
            .build()
            .unwrap();
        let block = declarations(&tuned.css, ".sockel-skeleton");
        for line in [
            "border-radius: 0",
            "background-color: var(--glass)",
            "box-shadow: inset 0 0 0 1px var(--soft)",
        ] {
            assert!(block.contains(&line.to_owned()), "{line} in {block:?}");
        }
        let line = declarations(&tuned.css, ".sockel-skeleton.sockel-line");
        for decl in ["--skeleton-height: 24px", "--skeleton-inset: 0"] {
            assert!(line.contains(&decl.to_owned()), "{decl} in {line:?}");
        }
        assert!(tuned.css.contains("--skeleton-height: 44px"));
    }

    #[test]
    fn a_pick_row_takes_its_look_from_settings() {
        let tuned = sockel()
            .with("pick-row-height", "36px")
            .with("pick-row-padding", "0 6px")
            .with("pick-row-gap", "8px")
            .with("pick-row-radius", "8px")
            .with("pick-row-text", "13px")
            .with("pick-row-hover-fill", "var(--hover)")
            .with("pick-row-detail-ink", "var(--hint)")
            .with("pick-row-detail-text", "11px")
            .build()
            .unwrap();
        let row = declarations(&tuned.css, ".sockel-pick-row");
        for line in [
            "gap: 8px",
            "min-height: 36px",
            "padding: 0 6px",
            "border-radius: 8px",
            "font-size: 13px",
        ] {
            assert!(row.contains(&line.to_owned()), "{line} in {row:?}");
        }
        assert!(tuned.css.contains("--pick-fill: var(--hover)"));
        let detail = declarations(&tuned.css, ".sockel-pick-row-detail");
        for line in ["color: var(--hint)", "font-size: 11px"] {
            assert!(detail.contains(&line.to_owned()), "{line} in {detail:?}");
        }
    }

    #[test]
    fn a_selection_bar_takes_its_look_from_settings() {
        let plain = sockel().build().unwrap();
        let bar = declarations(&plain.css, ".sockel-selection-bar");
        assert!(bar.contains(&"border-top: var(--space-px) solid var(--border)".to_owned()));
        assert!(!bar.iter().any(|l| l.starts_with("background")));
        let tuned = sockel()
            .with("selection-bar-ground", "var(--tint)")
            .with("selection-bar-rule", "none")
            .with("selection-bar-padding", "3px")
            .with("selection-bar-min-height", "0")
            .with("selection-bar-radius", "8px")
            .with("selection-bar-margin", "0 0 4px")
            .with("selection-bar-text", "13px")
            .with("selection-bar-inset-margin", "0 6px 6px")
            .with("selection-bar-count-ink", "var(--ink)")
            .with("selection-bar-count-weight", "500")
            .with("selection-bar-count-padding", "10px")
            .build()
            .unwrap();
        let bar = declarations(&tuned.css, ".sockel-selection-bar");
        for line in [
            "min-height: 0",
            "margin: 0 0 4px",
            "padding: 3px",
            "border-top: none",
            "border-radius: 8px",
            "background: var(--tint)",
            "font-size: 13px",
        ] {
            assert!(bar.contains(&line.to_owned()), "{line} in {bar:?}");
        }
        assert!(tuned.css.contains("margin: 0 6px 6px"));
        let count = declarations(&tuned.css, ".sockel-selection-bar-count");
        for line in [
            "padding-inline-start: 10px",
            "color: var(--ink)",
            "font-weight: 500",
        ] {
            assert!(count.contains(&line.to_owned()), "{line} in {count:?}");
        }
    }

    #[test]
    fn a_menu_rows_edge_is_a_border_unless_set() {
        // The focus rule of its own, not the one it shares with hover.
        let focus_of = |css: &str| {
            let at = css.find("\n.sockel-menu-item:focus-visible {").unwrap();
            declarations(&css[at..], ".sockel-menu-item:focus-visible")
        };
        let plain = sockel().build().unwrap();
        let focus = focus_of(&plain.css);
        assert!(focus.contains(&"outline: none".to_owned()), "{focus:?}");
        let row = declarations(&plain.css, ".sockel-menu-item");
        assert!(!row.contains(&"border-width: 0".to_owned()));
        let tuned = sockel().with("menu-item-edge", "outline").build().unwrap();
        let row = declarations(&tuned.css, ".sockel-menu-item");
        assert!(row.contains(&"border-width: 0".to_owned()), "{row:?}");
        let focus = focus_of(&tuned.css);
        assert!(
            focus.contains(&"outline-offset: calc(-1 * var(--space-px))".to_owned()),
            "{focus:?}"
        );
    }

    #[test]
    fn a_buttons_line_height_is_a_setting() {
        let plain = sockel().build().unwrap();
        let base = declarations(&plain.css, ".sockel-button");
        assert!(base.contains(&"line-height: 1".to_owned()));
        let tuned = sockel()
            .with("button-line-height", "inherit")
            .build()
            .unwrap();
        let base = declarations(&tuned.css, ".sockel-button");
        assert!(
            base.contains(&"line-height: inherit".to_owned()),
            "{base:?}"
        );
    }

    #[test]
    fn a_switch_takes_its_fill_thumb_and_inset_from_settings() {
        let plain = sockel().build().unwrap();
        let switch = declarations(&plain.css, ".sockel-switch");
        assert!(switch.contains(&"--switch-fill: var(--surface)".to_owned()));
        let track = declarations(&plain.css, ".sockel-switch-track");
        assert!(track.contains(&"padding: var(--space-px)".to_owned()));
        let tuned = sockel()
            .with("switch-fill", "var(--sunken)")
            .with("switch-on-thumb", "#fff")
            .with("switch-thumb-inset", "3px")
            .build()
            .unwrap();
        let switch = declarations(&tuned.css, ".sockel-switch");
        assert!(
            switch.contains(&"--switch-fill: var(--sunken)".to_owned()),
            "{switch:?}"
        );
        assert!(tuned.css.contains("--switch-thumb: #fff"));
        let track = declarations(&tuned.css, ".sockel-switch-track");
        assert!(
            track.contains(&"padding: calc(3px - var(--space-px))".to_owned()),
            "{track:?}"
        );
        let thumb = declarations(&tuned.css, ".sockel-switch-thumb");
        assert!(
            thumb.contains(&"width: calc(var(--switch-height) - 2 * 3px)".to_owned()),
            "{thumb:?}"
        );
    }

    #[test]
    fn a_selection_bar_count_wraps_only_when_set() {
        let plain = sockel().build().unwrap();
        let count = declarations(&plain.css, ".sockel-selection-bar-count");
        assert!(count.contains(&"white-space: nowrap".to_owned()));
        let tuned = sockel()
            .with("selection-bar-count-wrap", "true")
            .build()
            .unwrap();
        let count = declarations(&tuned.css, ".sockel-selection-bar-count");
        for line in ["flex: 1 1 0", "white-space: normal", "overflow: visible"] {
            assert!(count.contains(&line.to_owned()), "{line} in {count:?}");
        }
    }

    #[test]
    fn only_a_sticky_table_keeps_its_scrollbar_room_and_paints_its_head() {
        let css = sockel().build().unwrap().css;
        let wrap = declarations(&css, ".sockel-table-wrap");
        assert!(wrap.contains(&"overflow: auto".to_owned()), "{wrap:?}");
        assert!(
            !wrap.iter().any(|d| d.starts_with("scrollbar-gutter")),
            "{wrap:?}"
        );
        let sticky = declarations(&css, ".sockel-table-wrap.sockel-sticky");
        assert!(
            sticky.contains(&"scrollbar-gutter: stable".to_owned()),
            "{sticky:?}"
        );

        // The last background of a rule is the one that holds.
        let background = |selector: &str| {
            declarations(&css, selector)
                .into_iter()
                .rfind(|d| d.starts_with("background:"))
        };
        let transparent = Some("background: transparent".to_owned());
        assert_eq!(background(".sockel-table-head-cell"), transparent);
        assert_eq!(background(".sockel-sort-header"), transparent);
        assert_eq!(
            background(".sockel-table-wrap.sockel-sticky .sockel-sort-header"),
            Some("background: var(--surface)".to_owned())
        );
        // Framed outranks sticky (one more class), so its band holds on both.
        assert_eq!(
            background(".sockel-table-frame.sockel-framed .sockel-table-wrap .sockel-sort-header"),
            Some("background: color-mix(in srgb, var(--text) 3%, var(--surface))".to_owned())
        );
        for head in [".sockel-table-head-cell", ".sockel-sort-header"] {
            assert!(css.contains(&format!(".sockel-table-wrap.sockel-sticky {head}")));
            assert!(css.contains(&format!(
                ".sockel-table-frame.sockel-framed .sockel-table-wrap {head}"
            )));
        }
    }

    #[test]
    fn a_menu_keeps_its_scrollbar_room_unless_set() {
        let plain = sockel().build().unwrap();
        let menu = declarations(&plain.css, ".sockel-menu");
        assert!(menu.contains(&"scrollbar-gutter: stable".to_owned()));
        assert!(!menu.contains(&"scrollbar-gutter: auto".to_owned()));
        let tuned = sockel().with("menu-scroll-gutter", "auto").build().unwrap();
        let menu = declarations(&tuned.css, ".sockel-menu");
        assert!(
            menu.contains(&"scrollbar-gutter: auto".to_owned()),
            "{menu:?}"
        );
    }

    #[test]
    fn a_button_takes_its_look_and_colours_per_variant_from_settings() {
        let plain = sockel().build().unwrap();
        let base = declarations(&plain.css, ".sockel-button");
        assert!(base.contains(&"border-radius: var(--radius-inner, var(--radius-sm))".to_owned()));
        assert!(
            !base
                .iter()
                .any(|line| line.starts_with("gap") || line.starts_with("transition"))
        );
        assert!(!plain.css.contains(":where(:active"));
        assert!(
            !declarations(&plain.css, ".sockel-button.sockel-danger")
                .iter()
                .any(|line| line.starts_with("--button-fill"))
        );

        let tuned = sockel()
            .with("button-radius", "3px")
            .with("button-gap", "4px")
            .with("button-transition", "background-color 80ms ease")
            .with("button-press-shade", "rgba(0, 0, 0, 0.2)")
            .with(
                "button-colours",
                "(secondary: (fill: var(--raised), hover-fill: var(--raised-high), hover-ink: var(--text-high)), danger: (edge: var(--border)))",
            )
            .build()
            .unwrap();
        let base = declarations(&tuned.css, ".sockel-button");
        for line in [
            "border-radius: 3px",
            "gap: 4px",
            "transition: background-color 80ms ease",
            "--button-fill: var(--raised)",
            "--button-hover-fill: var(--raised-high)",
            "--button-hover-ink: var(--text-high)",
        ] {
            assert!(base.contains(&line.to_owned()), "{line} in {base:?}");
        }
        assert!(
            declarations(&tuned.css, ".sockel-button.sockel-danger")
                .contains(&"--button-edge: var(--border)".to_owned())
        );
        assert!(
            tuned.css.contains(
                "background-image: linear-gradient(rgba(0, 0, 0, 0.2), rgba(0, 0, 0, 0.2))"
            )
        );

        assert!(
            sockel()
                .with("button-colours", "(secondary: (glow: red))")
                .build()
                .is_err()
        );
    }

    #[test]
    fn a_button_colour_setting_replaces_sockel_s_in_place() {
        let tuned = sockel()
            .with(
                "button-colours",
                "(danger: (fill: var(--danger-bg), edge: transparent))",
            )
            .build()
            .unwrap();
        let danger = declarations(&tuned.css, ".sockel-button.sockel-danger");
        assert_eq!(
            danger,
            [
                "--button-ink: var(--danger)",
                "--button-edge: transparent",
                "--button-hover-edge: var(--text)",
                "--button-fill: var(--danger-bg)",
            ]
        );
    }

    #[test]
    fn omitted_parts_are_left_out() {
        let plain = sockel().build().unwrap();
        let lean = sockel()
            .omit(["layout.toolbar", "menu.context", "tokens.seam"])
            .build()
            .unwrap();
        for part in [".sockel-toolbar", ".sockel-context-target", "--seam-grip:"] {
            assert!(plain.css.contains(part), "{part}");
            assert!(!lean.css.contains(part), "{part}");
        }
        assert!(lean.css.len() < plain.css.len());
        assert!(sockel().omit(["seam"]).build().is_err());
        assert!(sockel().omit(["\"seam\""]).build().is_err());
        let error = sockel().with("omit", r#"("seam",)"#).build().unwrap_err();
        assert!(error.to_string().contains("Config::omit"), "{error}");
    }

    #[test]
    fn a_part_a_prop_turns_on_cannot_be_omitted() {
        for part in PROP_PARTS {
            let error = sockel().omit([*part]).build().unwrap_err();
            assert!(matches!(error, Error::Setting(_)), "{part}: {error}");
            let message = error.to_string();
            assert!(message.contains(part), "{message}");
            assert!(message.contains("Config::prune"), "{message}");
        }
    }

    #[test]
    fn an_omit_of_a_part_its_feature_left_out_is_an_error() {
        let config = sockel().features(["button"]).omit(["tokens.seam"]);
        let error = config.build().unwrap_err();
        assert!(error.to_string().contains("tokens.seam"), "{error}");
        assert!(
            sockel()
                .features(["button", "seam"])
                .omit(["tokens.seam"])
                .build()
                .is_ok()
        );
    }

    #[test]
    fn takes_token_values_from_a_sass_file() {
        let plain = sockel().build().unwrap();
        let config = sockel().tokens(fixture("tests/tokens/_sockel.scss"));
        let output = config.build().unwrap();
        assert!(output.css.contains("--radius-lg: 12px"), "{}", output.css);
        assert!(output.css.contains("--text-md: 1.0625rem"));
        assert!(output.css.contains("rebeccapurple"));
        assert!(plain.css.contains("--danger:"));
        assert!(!output.css.contains("--danger:"));
        assert!(!output.css.contains("--base"));
        assert_eq!(output.sockel_classes, plain.sockel_classes);
        let local = config
            .clone()
            .local(fixture("fixture/style"))
            .prefix("fixture-")
            .build()
            .unwrap();
        assert!(local.css.starts_with(&output.css));
        let over = config
            .clone()
            .with("radius-lg", "10px")
            .app_defines(["danger"])
            .build()
            .unwrap();
        assert!(over.css.contains("--radius-lg: 10px"));
        assert!(!over.css.contains("--danger:"));
    }

    #[test]
    fn a_token_file_cannot_set_omit() {
        let dir = std::env::temp_dir().join(format!("sockel-build-omit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("_sockel.scss");
        std::fs::write(&file, "$omit: (\"tabs.nav\",);\n").unwrap();
        let error = sockel().tokens(&file).build().unwrap_err().to_string();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(error.contains("Config::omit"), "{error}");
    }

    #[test]
    fn an_app_defined_token_leaves_out_its_property() {
        let plain = sockel().build().unwrap();
        let output = sockel()
            .app_defines(APP_TOKENS.iter().copied())
            .build()
            .unwrap();
        let root = |css: &str| declarations(css, ":root");
        let (plain, output) = (root(&plain.css), root(&output.css));
        for token in APP_TOKENS {
            let property = format!("--{token}:");
            assert!(
                plain.iter().any(|line| line.starts_with(&property)),
                "{token}"
            );
            assert!(
                !output.iter().any(|line| line.starts_with(&property)),
                "{token}"
            );
        }
        let error = sockel().app_defines(["text-md"]).build().unwrap_err();
        assert!(error.to_string().contains("APP_TOKENS"), "{error}");
        let error = sockel().with("danger", "false").build().unwrap_err();
        assert!(error.to_string().contains("app_defines"), "{error}");
        assert!(sockel().with("dialog-centred", "false").build().is_ok());
    }

    #[test]
    fn a_popover_takes_its_padding_and_shadow_from_settings() {
        let plain = sockel().build().unwrap();
        assert!(
            declarations(&plain.css, ".sockel-popover-body")
                .contains(&"padding: var(--space-3)".to_owned())
        );
        assert!(
            declarations(&plain.css, ".sockel-popover")
                .contains(&"box-shadow: var(--shadow-1)".to_owned())
        );
        let tuned = sockel()
            .with("popover-padding", "var(--space-3) var(--space-4)")
            .with("popover-shadow", "var(--shadow-2)")
            .build()
            .unwrap();
        assert!(
            declarations(&tuned.css, ".sockel-popover-body")
                .contains(&"padding: var(--space-3) var(--space-4)".to_owned())
        );
        assert!(
            declarations(&tuned.css, ".sockel-popover")
                .contains(&"box-shadow: var(--shadow-2)".to_owned())
        );
    }

    #[test]
    fn a_dialog_shares_the_overlay_level_and_its_old_variable_still_compiles() {
        let plain = sockel().build().unwrap();
        assert!(
            declarations(&plain.css, ".sockel-dialog-layer")
                .contains(&"z-index: var(--layer-overlay)".to_owned())
        );
        assert!(!plain.css.contains("--layer-dialog"));
        assert!(sockel().with("layer-dialog", "250").build().is_ok());
    }

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
    }

    #[test]
    fn a_saved_build_reads_back_the_same() {
        let config = sockel()
            .features(["button", "layout"])
            .local(fixture("fixture/style"))
            .prefix("fixture-")
            .with("radius-lg", "12px")
            .with("text-md", "\n\tv.$text-md")
            .with_module(fixture("tests/module/_vars.scss"), "v")
            .tokens(fixture("tests/tokens/_sockel.scss"))
            .omit(["tabs.nav", "layout.toolbar"])
            .app_defines(["scrim"])
            .foreign(["auth-*"])
            .layer("sockel")
            .layer_order(["reset", "sockel"])
            .css_budget(1_000_000)
            .prune(
                Usage::new()
                    .source(fixture("fixture/src"))
                    .dynamic(["fixture-tone-*"])
                    .one_file_per_component(),
            );
        let dir = std::env::temp_dir().join(format!("sockel-build-saved-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("sockel-build.txt");
        config.resolved().unwrap().save(&file).unwrap();
        let read = Config::from_build(&file).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(read.with, config.with);
        assert_eq!(read.omit, config.omit);
        assert_eq!(read.app_defines, config.app_defines);
        assert_eq!(read.tokens, config.tokens);
        assert_eq!(read.features, config.features);
        assert_eq!(read.layer_order, config.layer_order);
        let usage = read.prune.as_ref().unwrap();
        assert_eq!(usage.sources().unwrap(), [fixture("fixture/src")]);
        assert!(usage.one_file_per_component);
        assert_eq!(read.build().unwrap(), config.build().unwrap());
    }

    #[test]
    fn escapes_fields_onto_one_line() {
        let field = "a\\b\tc\nd\re\\";
        assert_eq!(escape(field), "a\\\\b\\tc\\nd\\re\\\\");
        assert_eq!(unescape(&escape(field)), field);
    }

    #[test]
    fn a_build_file_from_elsewhere_is_an_error() {
        let dir = std::env::temp_dir().join(format!("sockel-build-other-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("sockel-build.txt");
        std::fs::write(&file, "something else\n").unwrap();
        let error = Config::from_build(&file).unwrap_err().to_string();
        std::fs::write(&file, format!("{BUILD_HEADER}\nwhat\tever\n")).unwrap();
        let unknown = Config::from_build(&file).unwrap_err().to_string();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(
            error.contains("not written by this sockel-build"),
            "{error}"
        );
        assert!(unknown.contains("unknown line"), "{unknown}");
    }

    #[test]
    fn puts_sockel_first_and_verbatim_then_the_local_styles() {
        let base = sockel().build().unwrap();
        let output = sockel()
            .local(fixture("fixture/style"))
            .prefix("fixture-")
            .build()
            .unwrap();
        let local = output.css.strip_prefix(&base.css).unwrap();
        assert_eq!(output.sockel_classes, base.sockel_classes);
        assert_eq!(output.css.matches(".sockel-stack {").count(), 1);
        assert!(local.contains(".fixture-panel {"));
        assert!(local.contains("var(--space-2)"));
        assert!(local.contains("@media (width < 40rem)"));
        assert_eq!(
            output.local_classes,
            ["fixture-panel", "fixture-panel-title"]
        );
    }

    #[test]
    fn keeps_the_charset_first_when_layered() {
        let css = sockel()
            .layer("sockel")
            .layer_order(["a", "sockel"])
            .layered("@charset \"UTF-8\";\n.x { content: \"é\"; }\n");
        assert_eq!(
            css,
            "@charset \"UTF-8\";\n@layer a, sockel;\n@layer sockel {\n.x { content: \"é\"; }\n}\n"
        );
    }

    #[test]
    fn puts_sockel_in_a_layer_after_the_layer_order() {
        let base = sockel().build().unwrap();
        let output = sockel()
            .local(fixture("fixture/style"))
            .prefix("fixture-")
            .layer("sockel")
            .layer_order(["reset", "sockel", "app"])
            .build()
            .unwrap();
        let (charset, body) = match base.css.strip_prefix(CHARSET) {
            Some(body) => (CHARSET, body),
            None => ("", base.css.as_str()),
        };
        let wrapped = format!("{charset}@layer reset, sockel, app;\n@layer sockel {{\n{body}");
        let rest = output.css.strip_prefix(&wrapped).unwrap();
        assert!(rest.trim_start().starts_with('}'));
        assert!(rest.contains(".fixture-panel {"));
        assert_eq!(output.sockel_classes, base.sockel_classes);
        assert_eq!(
            output.local_classes,
            ["fixture-panel", "fixture-panel-title"]
        );
        assert_eq!(
            sockel().layer_order(["a"]).build().unwrap().css,
            format!("{charset}@layer a;\n{body}")
        );
    }

    #[test]
    fn names_local_constants_without_the_prefix() {
        let dir = std::env::temp_dir().join(format!("sockel-build-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        sockel()
            .local(fixture("fixture/style"))
            .prefix("fixture-")
            .out_dir(&dir)
            .write()
            .unwrap();
        let classes = std::fs::read_to_string(dir.join("classes.rs")).unwrap();
        let css = std::fs::read_to_string(dir.join("style.css")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            classes,
            "/// `.fixture-panel`\npub const PANEL: &str = \"fixture-panel\";\n\
             /// `.fixture-panel-title`\npub const PANEL_TITLE: &str = \"fixture-panel-title\";\n"
        );
        assert!(css.contains(".fixture-panel"));
    }

    #[test]
    fn refuses_an_unprefixed_local_class() {
        let error = sockel()
            .local(fixture("tests/unprefixed"))
            .prefix("fixture-")
            .build()
            .unwrap_err();
        assert!(
            matches!(&error, Error::Unprefixed { class, .. } if class == "panel"),
            "{error}"
        );
        let error = sockel().local(fixture("fixture/style")).build();
        assert!(matches!(error, Err(Error::NoPrefix)));
    }

    #[test]
    fn allows_an_omitted_sockel_class() {
        let output = sockel()
            .local(fixture("tests/omitted"))
            .prefix("fixture-")
            .omit(["heads.label"])
            .build()
            .unwrap();
        assert!(!output.sockel_classes.contains(&"sockel-label".to_owned()));
        assert_eq!(output.local_classes, ["fixture-ok"]);
        let error = sockel()
            .local(fixture("tests/misspelt"))
            .prefix("fixture-")
            .omit(["heads.label"])
            .build()
            .unwrap_err();
        assert!(
            matches!(&error, Error::Unprefixed { class, .. } if class == "sockel-lable"),
            "{error}"
        );
    }

    #[test]
    fn allows_a_foreign_local_class() {
        let output = sockel()
            .local(fixture("tests/unprefixed"))
            .prefix("fixture-")
            .foreign(["pan*"])
            .build()
            .unwrap();
        assert_eq!(output.local_classes, ["fixture-ok"]);
        assert!(output.css.contains(".panel"));
    }

    #[test]
    fn lists_every_local_file() {
        let dir = fixture("fixture/style");
        let files = local_files(&dir).unwrap();
        assert_eq!(
            files,
            [
                dir.clone(),
                dir.join("_index.scss"),
                dir.join("_panel.scss")
            ]
        );
    }
}
