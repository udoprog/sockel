//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/sockel-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/sockel)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/sockel-yew023.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/sockel-yew023)
//! [<img alt="site" src="https://img.shields.io/badge/site-sockel--yew023-e78ac3?style=for-the-badge" height="20">](https://udoprog.github.io/sockel/)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-sockel--yew023-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/sockel-yew023)
//!
//! [Yew] components that hold still.
//!
//! A button turning busy, a count gaining a digit, a field showing its error, a
//! menu opening: in most UIs each of these nudges the layout around it. With
//! sockel none of them does. Every component reserves the room its widest state
//! needs, and overlays float in a layer of their own, so an app's pages never
//! jitter.
//!
//! **[See every component live on the documentation site](https://udoprog.github.io/sockel/)**:
//! each one has controls for its props, the code that renders it, and a probe
//! that checks nothing moves.
//!
//! - **Styled out of the box.** Every component ships its Sass, and its variants
//!   are props, so markup and styles never drift apart.
//! - **Typed classes.** Your Sass and sockel's compile into one stylesheet, with a
//!   Rust constant per class: a misspelt class does not compile.
//! - **Pay for what you render.** Each component is a Cargo feature that gates
//!   its Rust and its CSS together.
//! - **Your colours.** sockel brings no palette. It reads seven colours from the
//!   app and derives the rest, in light or dark.
//! - **Translated.** No English in the code: every word comes from a catalog the
//!   app can extend.
//!
//! <br>
//!
//! ## Getting started
//!
//! sockel has a crate per framework, as each framework's macros name its own
//! crate: this is `sockel-yew023`, for Yew 0.23, and [`sockel-leptos08`] has
//! most of the components for Leptos 0.8. The `sockel` crate is deprecated: it
//! re-exports `sockel-yew023`.
//!
//! An app depends on `sockel-yew023`, and [trug] builds it: trug compiles the app's
//! Sass with sockel's into one stylesheet, links it in the page, and writes a
//! Rust constant per class of the app's own. The blocks below are the files of
//! a complete app. sockel builds on Rust 1.88 or later, and needs trug 0.4.0 or
//! later.
//!
//! In `Cargo.toml`, pick the features the app renders (or leave out
//! `default-features` and `features` to get all of them):
//!
//! <!-- check: Cargo.toml -->
//! ```toml
//! [dependencies]
//! sockel-yew023 = { version = "0.26", default-features = false, features = ["button", "layout", "overlay"] }
//! yew = { version = "0.23", features = ["csr"] }
//! ```
//!
//! `index.html` names the crate and the stylesheet, which trug compiles before
//! cargo and links as a hashed asset:
//!
//! <!-- check: index.html -->
//! ```html
//! <!DOCTYPE html>
//! <html>
//!     <head>
//!         <link data-trug rel="rust" href="Cargo.toml" />
//!         <link data-trug rel="scss" href="style/_index.scss" />
//!     </head>
//!     <body></body>
//! </html>
//! ```
//!
//! `style/_sockel.scss` is sockel's configuration: it forwards `pkg:sockel-yew023`,
//! with any settings the app changes (see [Colours and
//! configuration](#colours-and-configuration)):
//!
//! <!-- check: style/_sockel.scss -->
//! ```scss
//! @forward "pkg:sockel-yew023" with ($radius-lg: 12px);
//! ```
//!
//! The app's `style/_index.scss` loads it first, so sockel's CSS comes before
//! the app's own, and its tokens and mixins are `p`. It also sets the colours
//! sockel reads:
//!
//! <!-- check: style/_index.scss -->
//! ```scss
//! @use "sockel" as p;
//!
//! :root {
//!     --bg: #fafafa;
//!     --surface: #fff;
//!     --text: #1d1d1f;
//!     --muted: #6e6e73;
//!     --border: #d2d2d7;
//!     --accent: #0a66c2;
//!     --shadow-1: 0 1px 2px rgb(0 0 0 / 0.08);
//! }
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
//! `Trug.toml` names the file trug writes the app's class constants to, and the
//! prefix every class of the app's own starts with:
//!
//! <!-- check: Trug.toml -->
//! ```toml
//! [style]
//! classes = "src/style.rs"
//! prefix = "app-"
//! ```
//!
//! `trug build` writes `src/style.rs`, which is committed. The app uses it as its
//! `class` module, and wraps itself in an [`OverlayHost`] so menus and dialogs
//! have somewhere to float (an overlay of the app's own renders there with
//! [`use_overlays`]`().portal(..)`, and [`place`] or [`place_fit`] put it beside
//! its anchor):
//!
//! <!-- check: src/main.rs -->
//! ```rust,ignore
//! use yew::prelude::*;
//!
//! #[path = "style.rs"]
//! mod class;
//!
//! #[function_component]
//! fn App() -> Html {
//!     html! {
//!         <sockel_yew023::OverlayHost>
//!             <sockel_yew023::Stack class={classes!(sockel_yew023::class::CARD, class::SIDEBAR)}>
//!                 <sockel_yew023::Button>{ "Save" }</sockel_yew023::Button>
//!             </sockel_yew023::Stack>
//!         </sockel_yew023::OverlayHost>
//!     }
//! }
//!
//! fn main() {
//!     yew::Renderer::<App>::new().render();
//! }
//! ```
//!
//! Finally, `trug check`, run in CI, fails when the Sass defines a class no Rust
//! code writes, when the Rust writes a class the build leaves out, and when a
//! class of the app's own lacks its prefix.
//!
//! An app on sockel 0.10 or earlier built its stylesheet with `sockel-build`;
//! the [migrating page](https://udoprog.github.io/sockel/#migrating/trug) says
//! what each of its settings becomes.
//!
//! <br>
//!
//! ## Nothing moves
//!
//! The idea sockel is built around is that a page holds still while its state
//! changes. A component never grows or shrinks because it turned busy, showed an
//! error or got a longer number: it reserves room for its widest state up front.
//! Borders are always there and only change colour, focus is an outline rather
//! than a border, numbers use figures of one width, and anything that floats
//! (menus, popovers, dialogs, toasts) sits in a layer above the page instead of
//! pushing it aside.
//!
//! Every component's page on the [documentation
//! site](https://udoprog.github.io/sockel/) runs a probe that steps through its
//! states and reports anything that moved.
//!
//! The same rules are available for the app's own markup as Sass mixins, and
//! most as utility classes: `numeric`, `reserve-ch`, `truncate`, `clamp`,
//! `scroll-area`, `focus-ring`, `visually-hidden` and more. There are also
//! mixins with the exact rules of sockel's components (`card`, `button`,
//! `input`, `stack`, ...), for markup sockel does not render, such as a
//! dependency's sign-in form (the [mixins
//! reference](https://udoprog.github.io/sockel/#mixins) lists every one, with
//! its arguments):
//!
//! ```scss
//! @use "sockel" as p;
//!
//! .auth-card {
//!     @include p.card;
//! }
//! ```
//!
//! <br>
//!
//! ## Your classes, checked by the compiler
//!
//! trug compiles sockel's CSS and the app's Sass into one stylesheet. For every
//! class the app defines it writes a constant, named without the prefix:
//! `.app-sidebar` becomes `class::SIDEBAR`. sockel's own classes are in
//! [`class`]. Since markup names classes through constants, a typo or a deleted
//! class is a compile error rather than an unstyled element.
//!
//! Every class the app defines must start with its prefix (`app-`), so it never
//! collides with sockel's `sockel-` classes. sockel's classes are stable, so the
//! app may also refine them (`.sockel-card.app-sidebar`).
//!
//! `trug check` covers the other direction: a class that is styled but never
//! written is dead weight, and the check fails on it. So does a sockel class
//! the app writes whose rules its features or `$omit` leave out.
//!
//! <br>
//!
//! ## Pay for what you render
//!
//! Every component, or family of components that only work together, is a Cargo
//! feature. `full`, the default, enables them all but `terminal` and
//! `cast-player`, which add a terminal emulator, `diff`, which adds a diff
//! algorithm, and `manual` and `manual-loading`, which add the manual's CSS. A
//! feature gates a component's Rust and its CSS together, so a component whose
//! feature is off does not compile, rather than rendering unstyled. Each feature brings in the features
//! it needs; the [features
//! reference](https://udoprog.github.io/sockel/#features) lists them all. `l10n`,
//! in `full`, reads the components' words from the app's translator (see
//! [Translations](#translations)); without it they are English, and their message
//! ids are left out. `manual` renders a manual the app already has, any
//! [`ManualSource`], such as one `trug_manual::include!()` gives with
//! trug-manual's sockel-core feature; `manual-loading` adds its loading, error and
//! retry views, for one fetched at run time.
//!
//! The stylesheet follows the features: trug emits only the CSS of the features
//! Cargo enables for the app. So the way to leave out a component the app never
//! renders is to leave out its feature. Within the features that are on,
//! `$omit` leaves out whole parts the app never uses, such as a utility class or
//! a component it styles itself:
//!
//! ```scss
//! @forward "pkg:sockel-yew023" with ($omit: ("utilities.mono", "shell.bottom-nav"));
//! ```
//!
//! A style a component's prop turns on is not a part: it is always emitted, so a
//! prop never renders unstyled. A part the app reaches through a component
//! (`badges.pill` for a [`Pill`]) is not checked, so list only parts the app has
//! no use for. trug's `[style] prune` instead drops every rule the app's sources
//! never reach, with no list to keep. The parts `$omit` can name are listed on
//! the [configuration
//! reference](https://udoprog.github.io/sockel/#reference/parts-omit-can-name).
//!
//! <br>
//!
//! ## Colours and configuration
//!
//! sockel supplies no colours. The app sets seven custom properties, `--bg`,
//! `--surface`, `--text`, `--muted`, `--border`, `--accent` and `--shadow-1`, and
//! sockel derives the rest from them (danger, success, field borders, the dialog
//! scrim and so on). The status colours are mixed toward `--text`, so they keep
//! their contrast on light and dark backgrounds alike.
//!
//! The one thing sockel itself picks by theme is which of a [`BrandLogo`]'s
//! files to show. It follows `prefers-color-scheme`, unless the app sets
//! `data-theme="light"` or `data-theme="dark"` on `:root`, as an app with a
//! theme toggle does.
//!
//! sockel's scales (type sizes, spacing, radii, control heights) are custom
//! properties too, which the app can override in its own CSS, at the root or for
//! part of the page:
//!
//! ```css
//! .dense {
//!     --control-height: 2rem;
//! }
//! ```
//!
//! Every value is also a `!default` Sass variable, which the app's
//! `style/_sockel.scss` sets. This changes values, never class names, and a value
//! may name the app's own variables:
//!
//! ```scss
//! @use "vars" as v;
//!
//! @forward "pkg:sockel-yew023" with (
//!     $text-md: v.$font-md,
//!     $radius-lg: 12px,
//!     $danger: false,
//! );
//! ```
//!
//! `false` leaves out a colour the app's theme defines itself. `$layer: sockel`
//! puts sockel's rules in a cascade layer, whose order the app names
//! (`@layer reset, sockel, app;`) in a file it loads before `_sockel.scss`.
//!
//! Every variable, its default and what it sets is listed on the
//! [configuration reference](https://udoprog.github.io/sockel/#reference),
//! generated from sockel's Sass.
//!
//! <br>
//!
//! ## Translations
//!
//! Every word a component shows or announces is a message with an id, such as
//! `sockel-save-bar-save`, in sockel's catalogs: English and Swedish, in
//! Fluent, as [`l10n::SOURCES`]. Without anything else, components say the
//! English, compiled in.
//!
//! With the `l10n` feature (in `full`), components first ask the
//! [`l10n::Translator`] the app provides with `ContextProvider<Translator>`.
//! A translator wraps any [`l10n::Translate`], so sockel works with any
//! translation engine: [phrasebook] implements it behind a feature, and loads
//! [`l10n::SOURCES`] into a catalog of its own. An engine of the app's own
//! takes a few lines:
//!
//! ```rust
//! use sockel_yew023::l10n::{Message, Text, Translate, Translator};
//! use yew::prelude::*;
//!
//! #[derive(PartialEq)]
//! struct Swedish;
//!
//! impl Translate for Swedish {
//!     fn translate(&self, message: &Message<'_>) -> Option<Text> {
//!         (message.id() == "sockel-save-bar-save").then(|| "Spara".into())
//!     }
//! }
//!
//! # let app = Html::default();
//! let _ = html! {
//!     <ContextProvider<Translator> context={Translator::new(Swedish)}>
//!         { app }
//!     </ContextProvider<Translator>>
//! };
//! ```
//!
//! The app can reword any of sockel's messages by defining the same id in its
//! own catalog, and translate them into another language; [`l10n::ids`] lists
//! the ids its features say. Label props (`close_label` and the like)
//! override a single use. Without `l10n`, the message ids are left out of the
//! build and a provided translator changes nothing.
//!
//! <br>
//!
//! ## Odds and ends
//!
//! - **Upgrading.** What a breaking release changes, and what to write instead,
//!   is on the [migrating page](https://udoprog.github.io/sockel/#migrating).
//! - **Cursors.** A disabled control, or a busy one ignoring clicks, shows the
//!   plain arrow: its dimmed look or spinner is the signal. App markup gets the
//!   same from the `inert-cursor` mixin.
//! - **Test ids.** Every component takes a `testid` prop, written to
//!   `data-testid`. Set `SOCKEL_TEST_ID_ATTR` in the build environment to use
//!   another attribute name.
//! - **Props.** Props are built with `html!`, never as a struct literal, so a
//!   release can add a prop with a default without breaking anyone. Markup of
//!   one's own takes a component's classes from its class options, such as
//!   [`ButtonFace`]: `ButtonFace::default().variant(ButtonVariant::Primary).classes()`.
//! - **Data.** What an app hands a component, such as a [`PickerOption`] or a
//!   [`TabItem`], is built with `new` and the required fields, then a setter per
//!   optional one: `TabItem::new("inbox", "Inbox").icon(icon).disabled(true)`.
//!   None can be built as a struct literal, so a release can add a field without
//!   breaking anyone; the fields stay readable.
//! - **Icons.** sockel ships an icon set in `icons/` for [trug-icons] to bundle:
//!   the app lists the ones it wants under `sets = { sockel-style = ["x-mark"] }` and
//!   renders each with [`MaskIcon`], in the text's colour. Another brand's
//!   logo, which may not be recoloured, is a [`BrandLogo`] of its owner's files.
//!   sockel ships GitHub's as the named set `github`, kept apart in
//!   [`brands/`](https://github.com/udoprog/sockel/tree/main/style/brands) under
//!   GitHub's terms rather than sockel's license: grant
//!   `read = ["icons/*.svg", "pkg:sockel-style/brands/github/*.svg"]` (trug-icons
//!   lists the app's `icons` folder even when there is none), list the files
//!   under `sets = { "sockel-style:github" = ["github-invertocat-black",
//!   "github-invertocat-white"] }` and pass
//!   `style::Icon::GithubInvertocatBlack.url()` as the `src`, never to a
//!   `MaskIcon`. An `<img>` resolves that relative URL against the page, so
//!   the app's `index.html` needs `<base data-trug-public-url href="/">`.
//!
//! <br>
//!
//! ## Stability
//!
//! sockel follows semantic versioning, judged on what a component *means*,
//! never on how it looks. Until 1.0, a major release below is the next 0.x
//! and a minor one a patch.
//!
//! - **Guaranteed:** what each component is and does. A `Dialog` is a modal
//!   dialog, a `Select` picks one option, and a component keeps its size as its
//!   content and state change. Sizes, colours, spacing, motion and defaults may
//!   change in any release, so an app may look different after an upgrade.
//! - **Props** are built with `html!` only, never as a struct literal. A new
//!   prop with a default is a minor release; removing, renaming or requiring a
//!   prop, or changing its type, is a major one.
//! - **Enums and data structs** are `#[non_exhaustive]`. Class options and data
//!   structs are built with `new()` or `default()` and setters. New variants,
//!   fields and setters arrive in minor releases.
//! - **CSS and Sass:** class names in [`class`], the app's colour properties,
//!   the documented custom properties, the `data-theme` attribute on `:root`,
//!   Sass variable names, `$omit` part names
//!   and the mixins and functions `pkg:sockel-yew023` forwards are stable. Their values
//!   are not, nor is the markup inside a component or which inner element
//!   carries a part's class. Other Sass paths, such as `pkg:sockel-style/tokens`, are
//!   not API.
//! - **Translations:** message ids (`sockel-*`) are stable; their wording is
//!   not.
//! - **Features** are never removed or renamed in a minor release, and `full`
//!   only grows.
//! - **Dependencies:** a new yew 0.x is a major release. Raising the minimum
//!   Rust or trug version is a minor one.
//! - **Integrations:** the types a translation engine or a manual format
//!   implements, such as [`l10n::Translate`] and [`ManualSource`], live in
//!   [sockel-core], which sockel re-exports and which has a version of its
//!   own. An integration depends on sockel-core alone. The `cast-player`, `diff`,
//!   `l10n`, `manual`, `manual-loading` and `terminal` features are covered
//!   like every other.
//!
//! <br>
//!
//! ## Working on sockel
//!
//! The documentation site is built from `showcase/` and served locally with
//! [trug]:
//!
//! ```sh
//! cd showcase
//! trug serve --port 8095
//! ```
//!
//! A new component lands with its page in `showcase/src/pages/mod.rs`, or
//! `cargo test --workspace` fails. Before sending a change, run:
//!
//! ```sh
//! cargo fmt --check
//! cargo clippy --workspace --all-targets -- -D warnings
//! cargo test --workspace
//! (cd style && trug check)
//! (cd showcase && trug check)
//! bash scripts/check-features.sh
//! bash scripts/check-packaged.sh
//! ```
//!
//! `trug check` in `style/` checks [`class`] against sockel's Sass,
//! both ways.
//!
//! [Yew]: https://yew.rs
//! [phrasebook]: https://docs.rs/phrasebook
//! [sockel-core]: https://docs.rs/sockel-core
//! [trug]: https://crates.io/crates/trug
//! [trug-icons]: https://docs.rs/trug-icons
//! [`sockel-leptos08`]: https://docs.rs/sockel-leptos08

// A subset of features leaves some of the shared helpers unused.
#![cfg_attr(not(feature = "full"), allow(dead_code, unused_imports))]
// No panics in runtime code; `clippy.toml` exempts tests where clippy can.
#![deny(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::unwrap_used
)]
#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects, clippy::string_slice))]

pub mod class;

#[macro_use]
mod options;

/// This crate's name, in the examples of what the frameworks' crates share.
#[allow(unused_macros)]
macro_rules! this_crate {
    () => {
        "sockel_yew023"
    };
}

pub mod l10n;

mod breakpoint;
mod field_context;
mod frame;
mod ids;
mod media;
mod navigate;
mod test_attr;
#[allow(dead_code)]
mod testid;
mod tone;

pub use breakpoint::use_breakpoint;
pub use field_context::{FieldContext, use_field};
pub use media::{BREAKPOINTS, above_query, breakpoint};
pub use navigate::{Navigate, NavigateRequest, plain_click, use_navigate};
pub use tone::Tone;

#[cfg(feature = "action-group")]
mod action_group;
#[cfg(feature = "confirm")]
mod answer;
#[cfg(feature = "badge")]
mod badge;
#[cfg(feature = "shell")]
mod bar_room;
#[cfg(feature = "shortcuts")]
mod bindings;
#[cfg(feature = "brand-logo")]
mod brand_logo;
#[cfg(feature = "button")]
mod button;
#[cfg(feature = "card-grid")]
mod card_grid;
#[cfg(feature = "cast-player")]
mod cast;
#[cfg(feature = "cast-player")]
mod cast_playback;
#[cfg(feature = "cast-player")]
mod cast_player;
#[cfg(feature = "cast-player")]
mod cast_screen;
#[cfg(feature = "cast-player")]
mod cast_state;
#[cfg(feature = "diff")]
mod changes;
#[cfg(feature = "checkbox")]
mod checkbox;
#[cfg(feature = "chip")]
mod chip;
#[cfg(feature = "chip-select")]
mod chip_select;
#[cfg(feature = "choice")]
mod choice;
#[cfg(feature = "shortcuts")]
mod chord;
#[cfg(feature = "time")]
mod clock;
#[cfg(feature = "code-snippet")]
mod code;
#[cfg(feature = "code-editor")]
mod code_edit;
#[cfg(feature = "code-editor")]
mod code_editor;
#[cfg(feature = "code-snippet")]
mod code_snippet;
#[cfg(feature = "color-select")]
mod color_keys;
#[cfg(feature = "color-select")]
mod color_select;
#[cfg(feature = "composer")]
mod compose;
#[cfg(feature = "composer")]
mod composer;
#[cfg(feature = "confirm")]
mod confirm;
#[cfg(feature = "overlay")]
mod dialog;
#[cfg(feature = "diff")]
mod diff_view;
#[cfg(feature = "disclosure")]
mod disclosure;
#[cfg(feature = "seam")]
mod divider;
#[cfg(feature = "drop-zone")]
mod drop_files;
#[cfg(feature = "drop-zone")]
mod drop_zone;
#[cfg(feature = "property-list")]
mod edit_keys;
#[cfg(feature = "notice")]
mod empty_state;
#[cfg(feature = "notice")]
mod error_box;
#[cfg(feature = "field")]
mod field;
#[cfg(feature = "file-browser")]
mod file_browser;
#[cfg(feature = "picker")]
mod filter_picker;
#[cfg(feature = "overlay")]
mod follow;
#[cfg(feature = "head")]
mod head;
#[cfg(feature = "terminal")]
mod held;
#[cfg(feature = "button")]
mod icon_button;
#[cfg(feature = "icons")]
mod icons;
#[cfg(feature = "media")]
mod image;
#[cfg(feature = "input")]
mod input;
#[cfg(feature = "lanes")]
mod lane_cells;
#[cfg(feature = "lanes")]
mod lanes;
#[cfg(feature = "overlay")]
mod layer;
#[cfg(feature = "layout")]
mod layout;
#[cfg(feature = "overlay")]
mod leaving;
#[cfg(feature = "library-toolbar")]
mod library_toolbar;
#[cfg(feature = "lightbox")]
mod lightbox;
#[cfg(feature = "diff")]
mod line_diff;
#[cfg(feature = "select")]
mod listbox;
#[cfg(feature = "select")]
mod listbox_keys;
#[cfg(any(feature = "log-view", feature = "overlay", feature = "terminal"))]
mod listener;
#[cfg(feature = "file-browser")]
mod listing;
#[cfg(feature = "loadable")]
mod loadable;
#[cfg(feature = "log-view")]
mod log_scroll;
#[cfg(feature = "log-view")]
mod log_view;
#[cfg(feature = "manual")]
mod manual;
#[cfg(feature = "mask-icon")]
mod mask_icon;
#[cfg(feature = "menu")]
mod menu;
#[cfg(feature = "menu")]
mod menu_keys;
#[cfg(feature = "overlay")]
mod modal;
#[cfg(feature = "tabs")]
mod nav_list;
#[cfg(feature = "notice")]
mod notice;
#[cfg(feature = "stepper")]
mod numbers;
#[cfg(feature = "checkbox")]
mod option_card;
#[cfg(any(feature = "shell", feature = "tabs"))]
mod overflow;
#[cfg(feature = "overlay")]
mod overlay;
#[cfg(feature = "pager")]
mod pager;
#[cfg(feature = "pager")]
mod pager_slots;
#[cfg(feature = "panel")]
mod panel;
#[cfg(feature = "picker")]
mod picker;
#[cfg(feature = "picker")]
mod picker_fit;
#[cfg(feature = "picker")]
mod picker_keys;
#[cfg(feature = "overlay")]
mod placement;
#[cfg(feature = "overlay")]
mod popover;
#[cfg(feature = "overlay")]
mod popup;
#[cfg(feature = "property-list")]
mod property_list;
#[cfg(feature = "quantity")]
mod quantity;
#[cfg(feature = "reorder")]
mod reorder;
#[cfg(feature = "reorder")]
mod reorder_drag;
#[cfg(feature = "reorder")]
mod reorder_text;
#[cfg(feature = "reorder")]
mod reorder_tree;
mod roving;
#[cfg(feature = "rows")]
mod rows;
#[cfg(feature = "save-bar")]
mod save_bar;
#[cfg(feature = "seam")]
mod seam;
#[cfg(feature = "search-select")]
mod search_keys;
#[cfg(feature = "search-select")]
mod search_select;
#[cfg(feature = "input")]
mod secret_draft;
#[cfg(feature = "input")]
mod secret_input;
#[cfg(feature = "select")]
mod select;
#[cfg(feature = "rows")]
mod selection;
#[cfg(feature = "shell")]
mod shell;
#[cfg(feature = "shortcuts")]
mod shortcuts;
mod size;
#[cfg(feature = "skeleton")]
mod skeleton;
#[cfg(feature = "reorder")]
mod slide;
#[cfg(feature = "table")]
mod sort_header;
#[cfg(feature = "skeleton")]
mod spinner;
#[cfg(feature = "split-view")]
mod split_view;
#[cfg(feature = "badge")]
mod status;
#[cfg(feature = "stepper")]
mod stepper;
#[cfg(feature = "switch")]
mod switch;
#[cfg(feature = "tabs")]
mod tab_row;
#[cfg(feature = "table")]
mod table;
#[cfg(feature = "tabs")]
mod tabs;
#[cfg(feature = "terminal")]
mod terminal;
#[cfg(feature = "terminal")]
mod terminal_handle;
#[cfg(feature = "terminal")]
mod terminal_keys;
#[cfg(feature = "terminal")]
mod terminal_line;
#[cfg(feature = "terminal")]
mod terminal_rows;
#[cfg(feature = "terminal")]
mod terminal_screen;
#[cfg(feature = "terminal")]
mod terminal_window;
#[cfg(feature = "diff")]
mod text_diff;
#[cfg(feature = "time")]
mod time;
mod timeout;
mod timer;
#[cfg(feature = "tooltip")]
mod tips;
#[cfg(feature = "toasts")]
mod toast;
#[cfg(feature = "tooltip")]
mod tooltip;
#[cfg(feature = "reorder")]
mod tree_drag;
#[cfg(feature = "reorder")]
mod tree_slide;
#[cfg(feature = "toasts")]
mod undo_key;
#[cfg(feature = "quantity")]
mod units;
#[cfg(feature = "save-bar")]
mod unsaved;
#[cfg(feature = "lightbox")]
mod viewer;
#[cfg(any(feature = "drop-zone", feature = "reorder"))]
mod window_listener;

#[cfg(feature = "action-group")]
pub use action_group::{ActionGroup, ActionGroupBox, ActionGroupProps};
#[cfg(feature = "confirm")]
pub use answer::Answer;
#[cfg(feature = "badge")]
pub use badge::{
    Badge, BadgeFace, BadgeProps, Count, CountProps, Dot, DotProps, Pill, PillFace, PillProps,
    count, count_text, dot,
};
#[cfg(feature = "shortcuts")]
pub use bindings::{Shortcut, shortcut_applies};
#[cfg(feature = "brand-logo")]
pub use brand_logo::{BrandLogo, BrandLogoProps, Theme};
#[cfg(feature = "button")]
pub use button::{Button, ButtonFace, ButtonProps, ButtonSize, ButtonVariant};
#[cfg(feature = "card-grid")]
pub use card_grid::{CardGrid, CardGridProps, GridSize, card_grid};
#[cfg(feature = "cast-player")]
pub use cast::{Cast, CastError, CastErrorKind};
#[cfg(feature = "cast-player")]
pub use cast_playback::CastPlayback;
#[cfg(feature = "cast-player")]
pub use cast_player::{CastPlayer, CastPlayerHandle, CastPlayerProps, cast_player};
#[cfg(feature = "diff")]
pub use changes::{Change, ChangeKind};
#[cfg(feature = "checkbox")]
pub use checkbox::{Checkbox, CheckboxProps, checkbox};
#[cfg(feature = "chip")]
pub use chip::{
    Chip, ChipFace, ChipList, ChipListProps, ChipProps, ChipToggle, ChipToggleProps, chip_count,
};
#[cfg(feature = "chip-select")]
pub use chip_select::{ChipSelect, ChipSelectProps, chip_select};
#[cfg(feature = "choice")]
pub use choice::{Choice, ChoiceBox, ChoiceFit, ChoiceOption, ChoiceProps, ChoiceStack};
#[cfg(feature = "shortcuts")]
pub use chord::{Chord, is_apple};
#[cfg(feature = "time")]
pub use clock::{TimeStyle, TimeText, now_seconds, time_next, time_text};
#[cfg(feature = "code-snippet")]
pub use code::{CodeSpan, CodeToken, Diagnostic, Severity, char_to_byte};
#[cfg(feature = "code-editor")]
pub use code_edit::{Completion, CompletionQuery, Completions};
#[cfg(feature = "code-editor")]
pub use code_editor::{
    CodeEditor, CodeEditorProps, code_editor, code_editor_compact, code_editor_insert,
};
#[cfg(feature = "code-snippet")]
pub use code_snippet::{CodeSnippet, CodeSnippetProps, code_snippet};
#[cfg(feature = "color-select")]
pub use color_select::{
    ColorOption, ColorSelect, ColorSelectField, ColorSelectProps, ColorSelectWidth, color_index,
    color_input_value, color_key, color_list, color_name, color_option, color_swatch,
};
#[cfg(feature = "composer")]
pub use compose::{ComposerMessage, composed, composer_draft, send_chord, set_composer_draft};
#[cfg(feature = "composer")]
pub use composer::{Composer, ComposerProps, composer};
#[cfg(feature = "confirm")]
pub use confirm::{
    Confirm, ConfirmButton, ConfirmButtonProps, ConfirmHost, ConfirmInline, ConfirmInlineProps,
    ConfirmPopover, ConfirmPopoverProps, ConfirmProps, ConfirmRequest, ask, confirm_inline,
    confirm_popover,
};
#[cfg(feature = "overlay")]
pub use dialog::{Dialog, DialogDismiss, DialogProps, DialogSize, dialog};
#[cfg(feature = "diff")]
pub use diff_view::{DiffView, DiffViewProps, diff_view};
#[cfg(feature = "disclosure")]
pub use disclosure::{Disclosure, DisclosureProps, disclosure, disclosure_summary};
#[cfg(feature = "seam")]
pub use divider::SeamAxis;
#[cfg(feature = "drop-zone")]
pub use drop_files::{DropState, Refusal, accepts, refusal};
#[cfg(feature = "drop-zone")]
pub use drop_zone::{DropZone, DropZoneProps, drop_zone};
#[cfg(feature = "property-list")]
pub use edit_keys::{EditKey, edit_key};
#[cfg(feature = "notice")]
pub use empty_state::{EmptyState, EmptyStateProps, empty_state};
#[cfg(feature = "notice")]
pub use error_box::{ErrorBox, ErrorBoxProps, error_box};
#[cfg(feature = "field")]
pub use field::{
    Field, FieldBox, FieldCheck, FieldCheckProps, FieldInputs, FieldProps, Fieldset, FieldsetProps,
    FormRow, FormRows, FormRowsProps, field_describedby, field_error, field_inputs, form_rows,
};
#[cfg(feature = "file-browser")]
pub use file_browser::{
    FileBrowser, FileBrowserProps, ListRequest, Place, file_browser_body, file_browser_note,
};
#[cfg(feature = "picker")]
pub use filter_picker::{
    FilterChoice, FilterPicker, FilterPickerProps, filter_picker, filter_summary, toggled,
};
#[cfg(feature = "head")]
pub use head::{Head, HeadLevel, HeadProps, PageHead, SectionHead};
#[cfg(feature = "button")]
pub use icon_button::{IconButton, IconButtonProps, icon_button};
#[cfg(feature = "icons")]
pub use icons::{Glyph, Icon, IconProps, IconSet, icon, use_icon, use_icon_named, use_icons};
#[cfg(feature = "media")]
pub use image::{
    Avatar, AvatarProps, AvatarSize, Image, ImageProps, Ratio, Status, avatar, image, initials,
};
#[cfg(feature = "input")]
pub use input::{
    InputBox, InputGroup, InputGroupProps, InputKind, InputSize, NativeSelect, SearchField,
    SearchFieldProps, TextInput, TextInputField, TextInputProps, Textarea, TextareaField,
    TextareaProps, group_classes,
};
#[cfg(feature = "lanes")]
pub use lanes::{
    GroupedLanes, GroupedLanesProps, Lane, LaneCell, LaneCellProps, LaneGroup, LaneGroupProps,
    LaneHead, LaneProps, Lanes, LanesProps, lanes,
};
#[cfg(feature = "layout")]
pub use layout::{
    Align, Card, CardBox, CardProps, Cluster, ClusterBox, ClusterProps, Gap, Inset, Justify, Stack,
    StackBox, StackProps, Toolbar, ToolbarBox, ToolbarPart, ToolbarPartBox, ToolbarPartProps,
    ToolbarProps, ToolbarSpacer, ToolbarSpacerProps, stack,
};
#[cfg(feature = "library-toolbar")]
pub use library_toolbar::{FilterField, FilterFieldProps, LibraryToolbar, LibraryToolbarProps};
#[cfg(feature = "lightbox")]
pub use lightbox::{Lightbox, LightboxItem, LightboxProps, lightbox};
#[cfg(feature = "select")]
pub use listbox::{ListKey, Listbox, listbox, listbox_option, option_id};
#[cfg(feature = "file-browser")]
pub use listing::{EntryKind, FileBrowserMode, Listing, ListingEntry, PlaceKind};
#[cfg(feature = "loadable")]
pub use loadable::{LoadState, Loadable, LoadableProps};
#[cfg(feature = "log-view")]
pub use log_scroll::LOG_ROW_KEY;
#[cfg(feature = "log-view")]
pub use log_view::{
    LogGroup, LogGroupProps, LogRow, LogRowProps, LogView, LogViewProps, log_group, log_view,
};
#[cfg(feature = "manual")]
pub use manual::{Manual, ManualProps, manual, manual_title};
#[cfg(feature = "mask-icon")]
pub use mask_icon::{MaskIcon, MaskIconProps, mask_icon_style};
#[cfg(feature = "menu")]
pub use menu::{
    ContextMenu, ContextMenuProps, Menu, MenuCheck, MenuCheckProps, MenuHeading, MenuItem,
    MenuItemProps, MenuNote, MenuPartProps, MenuPopup, MenuPopupProps, MenuProps, MenuRadio,
    MenuRadioProps, MenuSeparator, MenuSurface, MenuWidth, RowAction, RowActions, RowActionsProps,
    SplitButton, SplitButtonProps, menu_item,
};
#[cfg(feature = "tabs")]
pub use nav_list::{NavItem, NavList, NavListProps, nav_list};
#[cfg(feature = "notice")]
pub use notice::{Notice, NoticeProps, notice};
#[cfg(feature = "stepper")]
pub use numbers::{format_number, key_step, parse_decimal, parse_number, step_by, step_within};
#[cfg(feature = "checkbox")]
pub use option_card::{OptionCard, OptionCardBox, OptionCardKind, OptionCardProps};
#[cfg(feature = "overlay")]
pub use overlay::{
    OVERLAY_ID, OverlayHost, OverlayHostProps, Overlays, overlay, overlay_host, use_overlay,
    use_overlays,
};
#[cfg(feature = "pager")]
pub use pager::{Pager, PagerBox, PagerCounts, PagerProps, PagerSummary, page_count, pager_button};
#[cfg(feature = "panel")]
pub use panel::{Panel, PanelBox, PanelGround, PanelProps};
#[cfg(feature = "picker")]
pub use picker::{
    ChoiceList, ChoiceListProps, ChoicePopup, ChoicePopupProps, Picker, PickerDialog,
    PickerDialogProps, PickerField, PickerMenu, PickerMenuProps, PickerOption, PickerProps,
    PickerVariant, SEARCH_FROM, picker_matches,
};
#[cfg(feature = "overlay")]
pub use placement::{
    Dismiss, Fit, Placed, PopoverAlign, Rect, Side, place, place_fit, placement_bounds,
};
#[cfg(feature = "overlay")]
pub use popover::{Popover, PopoverProps, PopoverSurface, use_popover, use_popover_within};
#[cfg(feature = "property-list")]
pub use property_list::{
    InlineEdit, InlineEditField, InlineEditProps, PropertyList, PropertyListProps, PropertyRow,
    PropertyRowProps, property_list, property_row,
};
#[cfg(feature = "quantity")]
pub use quantity::{QuantityField, QuantityFieldProps, quantity};
#[cfg(feature = "reorder")]
pub use reorder::{
    DragHandle, DragHandleProps, Reorder, ReorderHandle, ReorderHandleProps, ReorderItem,
    ReorderItemProps, ReorderProps, ReorderRow, drag_handle, reorder_row, use_reorder_text,
};
#[cfg(feature = "reorder")]
pub use reorder_drag::{drag_target, move_item, move_items};
#[cfg(feature = "reorder")]
pub use reorder_text::{ReorderText, reorder_text};
#[cfg(feature = "reorder")]
pub use reorder_tree::{
    ReorderList, ReorderListProps, ReorderTree, ReorderTreeHandle, ReorderTreeHandleProps,
    ReorderTreeProps,
};
#[cfg(feature = "reorder")]
pub use tree_drag::{ReorderSpot, ReorderTreeMove};

pub use roving::{menu_step, printable, typeahead};
#[cfg(feature = "rows")]
pub use rows::{
    PickRow, PickRowProps, RowList, RowListBox, RowListItem, RowListItemProps, RowListProps,
    pick_row, row_list_item,
};
#[cfg(feature = "save-bar")]
pub use save_bar::{SaveBar, SaveBarBox, SaveBarProps, use_unload_guard};
#[cfg(feature = "seam")]
pub use seam::{Seam, SeamProps, seam};
#[cfg(feature = "search-select")]
pub use search_select::{
    Listed, SearchOption, SearchSelect, SearchSelectField, SearchSelectProps, SearchSelectRow,
    listed, offers_new, search_matches,
};
#[cfg(feature = "input")]
pub use secret_input::{Reveal, SecretInput, SecretInputProps};
#[cfg(feature = "select")]
pub use select::{
    Select, SelectFace, SelectOption, SelectProps, SelectWidth, chosen, filter_matches, picked,
};
#[cfg(feature = "rows")]
pub use selection::{
    ActionRow, ActionRowBox, ActionRowProps, SelectionBar, SelectionBarBox, SelectionBarProps,
};
#[cfg(feature = "shell")]
pub use shell::{
    AppShell, AppShellProps, BottomNav, BottomNavItem, BottomNavProps, app_shell, bottom_nav,
};
#[cfg(feature = "shortcuts")]
pub use shortcuts::{
    Kbd, KbdProps, ShortcutHelp, ShortcutHelpProps, kbd, use_shortcut, use_shortcut_layer,
    use_shortcut_list,
};
pub use size::use_width;
#[cfg(feature = "skeleton")]
pub use skeleton::{Skeleton, SkeletonProps, SkeletonShape, skeleton};
pub use sockel_core::{
    ManualGroup, ManualItem, ManualNavigation, ManualPage, ManualRef, ManualSource,
};
#[cfg(feature = "table")]
pub use sort_header::{
    SortDirection, SortHeader, SortHeaderProps, next_sort, sort_header, sort_mark,
};
#[cfg(feature = "skeleton")]
pub use spinner::{Spinner, SpinnerProps};
#[cfg(feature = "split-view")]
pub use split_view::{SplitView, SplitViewProps, split_view};
#[cfg(feature = "badge")]
pub use status::{StatusLabel, StatusLabelProps, status_label};
#[cfg(feature = "stepper")]
pub use stepper::{Stepper, StepperField, StepperProps};
#[cfg(feature = "switch")]
pub use switch::{Switch, SwitchFace, SwitchProps};
#[cfg(feature = "table")]
pub use table::{
    Col, Columns, Table, TableBox, TableCell, TableCellBox, TableCellProps, TableProps, TableRow,
    TableRowBox, TableRowProps, table, table_bulk, table_frame, table_wrap,
};
#[cfg(feature = "tabs")]
pub use tabs::{LinkTabs, LinkTabsProps, SubTabs, TabItem, Tabs, TabsProps, tabs};
#[cfg(feature = "terminal")]
pub use terminal::{Terminal, TerminalProps, terminal};
#[cfg(feature = "terminal")]
pub use terminal_handle::{PromptLine, TerminalHandle};
#[cfg(feature = "diff")]
pub use text_diff::{TextDiff, TextDiffProps, text_diff};
#[cfg(feature = "time")]
pub use time::{Time, TimeProps, time, use_wake_at};
#[cfg(feature = "tooltip")]
pub use tips::{HOVER_CARD_DELAY, reason_text};
#[cfg(feature = "toasts")]
pub use toast::{TOAST_MS, Toast, ToastHost, ToastHostProps, ToastProps, toast, toast_host};
#[cfg(feature = "tooltip")]
pub use tooltip::{
    DataTips, HoverCard, HoverCardProps, ReasonButton, ReasonButtonProps, Tooltip, TooltipProps,
    hover_card, tooltip,
};
#[cfg(feature = "quantity")]
pub use units::{Unit, byte_sizes, convert, durations, readable_unit, unit_bounds};
#[cfg(feature = "save-bar")]
pub use unsaved::{UnloadGuard, unsaved};
#[cfg(feature = "lightbox")]
pub use viewer::{LightboxKey, backdrop_close, lightbox_key};
/// The text in what the other frameworks' crates share.
#[cfg(any(
    feature = "code-snippet",
    feature = "composer",
    feature = "diff",
    feature = "file-browser",
    feature = "input",
    feature = "quantity",
    feature = "reorder",
    feature = "terminal"
))]
pub(crate) use yew::AttrValue as Str;

#[cfg(test)]
#[cfg(all(feature = "card-grid", feature = "media"))]
mod props_default {
    use super::*;
    use yew::prelude::*;

    #[test]
    fn default_matches_html_defaults() {
        assert!(yew::props!(CardGridProps {}) == CardGridProps::default());
        assert_eq!(CardGridProps::default().tag, "ul");
    }

    #[test]
    fn struct_update_fills_the_rest() {
        let built = AvatarProps {
            name: AttrValue::from("Ada"),
            ..Default::default()
        };
        assert!(built == yew::props!(AvatarProps { name: "Ada" }));
        assert!(built.lazy);

        let wide = CardGridProps {
            size: GridSize::Wide,
            ..Default::default()
        };
        assert!(
            wide == yew::props!(CardGridProps {
                size: GridSize::Wide
            })
        );
    }
}
