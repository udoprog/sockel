# sockel-yew023

[<img alt="github" src="https://img.shields.io/badge/github-udoprog/sockel-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/sockel)
[<img alt="crates.io" src="https://img.shields.io/crates/v/sockel-yew023.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/sockel-yew023)
[<img alt="site" src="https://img.shields.io/badge/site-sockel--yew023-e78ac3?style=for-the-badge" height="20">](https://udoprog.github.io/sockel/)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-sockel--yew023-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/sockel-yew023)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/udoprog/sockel/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/udoprog/sockel/actions?query=branch%3Amain)

[Yew] components that hold still.

A button turning busy, a count gaining a digit, a field showing its error, a
menu opening: in most UIs each of these nudges the layout around it. With
sockel none of them does. Every component reserves the room its widest state
needs, and overlays float in a layer of their own, so an app's pages never
jitter.

**[See every component live on the documentation site](https://udoprog.github.io/sockel/)**:
each one has controls for its props, the code that renders it, and a probe
that checks nothing moves.

- **Styled out of the box.** Every component ships its Sass, and its variants
  are props, so markup and styles never drift apart.
- **Typed classes.** Your Sass and sockel's compile into one stylesheet, with a
  Rust constant per class: a misspelt class does not compile.
- **Pay for what you render.** Each component is a Cargo feature that gates
  its Rust and its CSS together.
- **Your colours.** sockel brings no palette. It reads seven colours from the
  app and derives the rest, in light or dark.
- **Translated.** No English in the code: every word comes from a catalog the
  app can extend.

<br>

## Getting started

sockel has a crate per framework, as each framework's macros name its own
crate: this is `sockel-yew023`, for Yew 0.23, and [`sockel-leptos08`] is an
experiment for Leptos 0.8 with its first component. The `sockel` crate is
deprecated: it re-exports `sockel-yew023`.

An app depends on `sockel-yew023`, and [trug] builds it: trug compiles the app's
Sass with sockel's into one stylesheet, links it in the page, and writes a
Rust constant per class of the app's own. The blocks below are the files of
a complete app. sockel builds on Rust 1.88 or later, and needs trug 0.4.0 or
later.

In `Cargo.toml`, pick the features the app renders (or leave out
`default-features` and `features` to get all of them):

<!-- check: Cargo.toml -->
```toml
[dependencies]
sockel-yew023 = { version = "0.26", default-features = false, features = ["button", "layout", "overlay"] }
yew = { version = "0.23", features = ["csr"] }
```

`index.html` names the crate and the stylesheet, which trug compiles before
cargo and links as a hashed asset:

<!-- check: index.html -->
```html
<!DOCTYPE html>
<html>
    <head>
        <link data-trug rel="rust" href="Cargo.toml" />
        <link data-trug rel="scss" href="style/_index.scss" />
    </head>
    <body></body>
</html>
```

`style/_sockel.scss` is sockel's configuration: it forwards `pkg:sockel-yew023`,
with any settings the app changes (see [Colours and
configuration](#colours-and-configuration)):

<!-- check: style/_sockel.scss -->
```scss
@forward "pkg:sockel-yew023" with ($radius-lg: 12px);
```

The app's `style/_index.scss` loads it first, so sockel's CSS comes before
the app's own, and its tokens and mixins are `p`. It also sets the colours
sockel reads:

<!-- check: style/_index.scss -->
```scss
@use "sockel" as p;

:root {
    --bg: #fafafa;
    --surface: #fff;
    --text: #1d1d1f;
    --muted: #6e6e73;
    --border: #d2d2d7;
    --accent: #0a66c2;
    --shadow-1: 0 1px 2px rgb(0 0 0 / 0.08);
}

.app-sidebar {
    padding: var(--space-4);

    @include p.below("phone") {
        padding: var(--space-2);
    }
}
```

`Trug.toml` names the file trug writes the app's class constants to, and the
prefix every class of the app's own starts with:

<!-- check: Trug.toml -->
```toml
[style]
classes = "src/style.rs"
prefix = "app-"
```

`trug build` writes `src/style.rs`, which is committed. The app uses it as its
`class` module, and wraps itself in an [`OverlayHost`] so menus and dialogs
have somewhere to float (an overlay of the app's own renders there with
[`use_overlays`]`().portal(..)`, and [`place`] or [`place_fit`] put it beside
its anchor):

<!-- check: src/main.rs -->
```rust
use yew::prelude::*;

#[path = "style.rs"]
mod class;

#[function_component]
fn App() -> Html {
    html! {
        <sockel_yew023::OverlayHost>
            <sockel_yew023::Stack class={classes!(sockel_yew023::class::CARD, class::SIDEBAR)}>
                <sockel_yew023::Button>{ "Save" }</sockel_yew023::Button>
            </sockel_yew023::Stack>
        </sockel_yew023::OverlayHost>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
```

Finally, `trug check`, run in CI, fails when the Sass defines a class no Rust
code writes, when the Rust writes a class the build leaves out, and when a
class of the app's own lacks its prefix.

An app on sockel 0.10 or earlier built its stylesheet with `sockel-build`;
the [migrating page](https://udoprog.github.io/sockel/#migrating/trug) says
what each of its settings becomes.

<br>

## Nothing moves

The idea sockel is built around is that a page holds still while its state
changes. A component never grows or shrinks because it turned busy, showed an
error or got a longer number: it reserves room for its widest state up front.
Borders are always there and only change colour, focus is an outline rather
than a border, numbers use figures of one width, and anything that floats
(menus, popovers, dialogs, toasts) sits in a layer above the page instead of
pushing it aside.

Every component's page on the [documentation
site](https://udoprog.github.io/sockel/) runs a probe that steps through its
states and reports anything that moved.

The same rules are available for the app's own markup as Sass mixins, and
most as utility classes: `numeric`, `reserve-ch`, `truncate`, `clamp`,
`scroll-area`, `focus-ring`, `visually-hidden` and more. There are also
mixins with the exact rules of sockel's components (`card`, `button`,
`input`, `stack`, ...), for markup sockel does not render, such as a
dependency's sign-in form (the [mixins
reference](https://udoprog.github.io/sockel/#mixins) lists every one, with
its arguments):

```scss
@use "sockel" as p;

.auth-card {
    @include p.card;
}
```

<br>

## Your classes, checked by the compiler

trug compiles sockel's CSS and the app's Sass into one stylesheet. For every
class the app defines it writes a constant, named without the prefix:
`.app-sidebar` becomes `class::SIDEBAR`. sockel's own classes are in
[`class`]. Since markup names classes through constants, a typo or a deleted
class is a compile error rather than an unstyled element.

Every class the app defines must start with its prefix (`app-`), so it never
collides with sockel's `sockel-` classes. sockel's classes are stable, so the
app may also refine them (`.sockel-card.app-sidebar`).

`trug check` covers the other direction: a class that is styled but never
written is dead weight, and the check fails on it. So does a sockel class
the app writes whose rules its features or `$omit` leave out.

<br>

## Pay for what you render

Every component, or family of components that only work together, is a Cargo
feature. `full`, the default, enables them all but `terminal` and
`cast-player`, which add a terminal emulator, `diff`, which adds a diff
algorithm, and `manual` and `manual-loading`, which add the manual's CSS. A
feature gates a component's Rust and its CSS together, so a component whose
feature is off does not compile, rather than rendering unstyled. Each feature brings in the features
it needs; the [features
reference](https://udoprog.github.io/sockel/#features) lists them all. `l10n`,
in `full`, reads the components' words from the app's translator (see
[Translations](#translations)); without it they are English, and their message
ids are left out. `manual` renders a manual the app already has, any
[`ManualSource`], such as one `trug_manual::include!()` gives with
trug-manual's sockel-core feature; `manual-loading` adds its loading, error and
retry views, for one fetched at run time.

The stylesheet follows the features: trug emits only the CSS of the features
Cargo enables for the app. So the way to leave out a component the app never
renders is to leave out its feature. Within the features that are on,
`$omit` leaves out whole parts the app never uses, such as a utility class or
a component it styles itself:

```scss
@forward "pkg:sockel-yew023" with ($omit: ("utilities.mono", "shell.bottom-nav"));
```

A style a component's prop turns on is not a part: it is always emitted, so a
prop never renders unstyled. A part the app reaches through a component
(`badges.pill` for a [`Pill`]) is not checked, so list only parts the app has
no use for. trug's `[style] prune` instead drops every rule the app's sources
never reach, with no list to keep. The parts `$omit` can name are listed on
the [configuration
reference](https://udoprog.github.io/sockel/#reference/parts-omit-can-name).

<br>

## Colours and configuration

sockel supplies no colours. The app sets seven custom properties, `--bg`,
`--surface`, `--text`, `--muted`, `--border`, `--accent` and `--shadow-1`, and
sockel derives the rest from them (danger, success, field borders, the dialog
scrim and so on). The status colours are mixed toward `--text`, so they keep
their contrast on light and dark backgrounds alike.

The one thing sockel itself picks by theme is which of a [`BrandLogo`]'s
files to show. It follows `prefers-color-scheme`, unless the app sets
`data-theme="light"` or `data-theme="dark"` on `:root`, as an app with a
theme toggle does.

sockel's scales (type sizes, spacing, radii, control heights) are custom
properties too, which the app can override in its own CSS, at the root or for
part of the page:

```css
.dense {
    --control-height: 2rem;
}
```

Every value is also a `!default` Sass variable, which the app's
`style/_sockel.scss` sets. This changes values, never class names, and a value
may name the app's own variables:

```scss
@use "vars" as v;

@forward "pkg:sockel-yew023" with (
    $text-md: v.$font-md,
    $radius-lg: 12px,
    $danger: false,
);
```

`false` leaves out a colour the app's theme defines itself. `$layer: sockel`
puts sockel's rules in a cascade layer, whose order the app names
(`@layer reset, sockel, app;`) in a file it loads before `_sockel.scss`.

Every variable, its default and what it sets is listed on the
[configuration reference](https://udoprog.github.io/sockel/#reference),
generated from sockel's Sass.

<br>

## Translations

Every word a component shows or announces is a message with an id, such as
`sockel-save-bar-save`, in sockel's catalogs: English and Swedish, in
Fluent, as [`l10n::SOURCES`]. Without anything else, components say the
English, compiled in.

With the `l10n` feature (in `full`), components first ask the
[`l10n::Translator`] the app provides with `ContextProvider<Translator>`.
A translator wraps any [`l10n::Translate`], so sockel works with any
translation engine: [phrasebook] implements it behind a feature, and loads
[`l10n::SOURCES`] into a catalog of its own. An engine of the app's own
takes a few lines:

```rust
use sockel_yew023::l10n::{Message, Text, Translate, Translator};
use yew::prelude::*;

#[derive(PartialEq)]
struct Swedish;

impl Translate for Swedish {
    fn translate(&self, message: &Message<'_>) -> Option<Text> {
        (message.id() == "sockel-save-bar-save").then(|| "Spara".into())
    }
}

let _ = html! {
    <ContextProvider<Translator> context={Translator::new(Swedish)}>
        { app }
    </ContextProvider<Translator>>
};
```

The app can reword any of sockel's messages by defining the same id in its
own catalog, and translate them into another language; [`l10n::ids`] lists
the ids its features say. Label props (`close_label` and the like)
override a single use. Without `l10n`, the message ids are left out of the
build and a provided translator changes nothing.

<br>

## Odds and ends

- **Upgrading.** What a breaking release changes, and what to write instead,
  is on the [migrating page](https://udoprog.github.io/sockel/#migrating).
- **Cursors.** A disabled control, or a busy one ignoring clicks, shows the
  plain arrow: its dimmed look or spinner is the signal. App markup gets the
  same from the `inert-cursor` mixin.
- **Test ids.** Every component takes a `testid` prop, written to
  `data-testid`. Set `SOCKEL_TEST_ID_ATTR` in the build environment to use
  another attribute name.
- **Props.** Props are built with `html!`, never as a struct literal, so a
  release can add a prop with a default without breaking anyone. Markup of
  one's own takes a component's classes from its class options, such as
  [`ButtonFace`]: `ButtonFace::default().variant(ButtonVariant::Primary).classes()`.
- **Data.** What an app hands a component, such as a [`PickerOption`] or a
  [`TabItem`], is built with `new` and the required fields, then a setter per
  optional one: `TabItem::new("inbox", "Inbox").icon(icon).disabled(true)`.
  None can be built as a struct literal, so a release can add a field without
  breaking anyone; the fields stay readable.
- **Icons.** sockel ships an icon set in `icons/` for [trug-icons] to bundle:
  the app lists the ones it wants under `sets = { sockel-style = ["x-mark"] }` and
  renders each with [`MaskIcon`], in the text's colour. Another brand's
  logo, which may not be recoloured, is a [`BrandLogo`] of its owner's files.
  sockel ships GitHub's as the named set `github`, kept apart in
  [`brands/`](https://github.com/udoprog/sockel/tree/main/brands) under
  GitHub's terms rather than sockel's license: grant
  `read = ["icons/*.svg", "pkg:sockel-style/brands/github/*.svg"]` (trug-icons
  lists the app's `icons` folder even when there is none), list the files
  under `sets = { "sockel-style:github" = ["github-invertocat-black",
  "github-invertocat-white"] }` and pass
  `style::Icon::GithubInvertocatBlack.url()` as the `src`, never to a
  `MaskIcon`. An `<img>` resolves that relative URL against the page, so
  the app's `index.html` needs `<base data-trug-public-url href="/">`.

<br>

## Stability

sockel follows semantic versioning, judged on what a component *means*,
never on how it looks. Until 1.0, a major release below is the next 0.x
and a minor one a patch.

- **Guaranteed:** what each component is and does. A `Dialog` is a modal
  dialog, a `Select` picks one option, and a component keeps its size as its
  content and state change. Sizes, colours, spacing, motion and defaults may
  change in any release, so an app may look different after an upgrade.
- **Props** are built with `html!` only, never as a struct literal. A new
  prop with a default is a minor release; removing, renaming or requiring a
  prop, or changing its type, is a major one.
- **Enums and data structs** are `#[non_exhaustive]`. Class options and data
  structs are built with `new()` or `default()` and setters. New variants,
  fields and setters arrive in minor releases.
- **CSS and Sass:** class names in [`class`], the app's colour properties,
  the documented custom properties, the `data-theme` attribute on `:root`,
  Sass variable names, `$omit` part names
  and the mixins and functions `pkg:sockel-yew023` forwards are stable. Their values
  are not, nor is the markup inside a component or which inner element
  carries a part's class. Other Sass paths, such as `pkg:sockel-style/tokens`, are
  not API.
- **Translations:** message ids (`sockel-*`) are stable; their wording is
  not.
- **Features** are never removed or renamed in a minor release, and `full`
  only grows.
- **Dependencies:** a new yew 0.x is a major release. Raising the minimum
  Rust or trug version is a minor one.
- **Integrations:** the types a translation engine or a manual format
  implements, such as [`l10n::Translate`] and [`ManualSource`], live in
  [sockel-core], which sockel re-exports and which has a version of its
  own. An integration depends on sockel-core alone. The `cast-player`, `diff`,
  `l10n`, `manual`, `manual-loading` and `terminal` features are covered
  like every other.

<br>

## Working on sockel

The documentation site is built from `showcase/` and served locally with
[trug]:

```sh
cd showcase
trug serve --port 8095
```

A new component lands with its page in `showcase/src/pages/mod.rs`, or
`cargo test --workspace` fails. Before sending a change, run:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
(cd style && trug check)
(cd showcase && trug check)
bash scripts/check-features.sh
bash scripts/check-packaged.sh
```

`trug check` in `style/` checks [`class`] against sockel's Sass,
both ways.

[`BrandLogo`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/struct.BrandLogo.html
[`ButtonFace`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/struct.ButtonFace.html
[`class`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/class/index.html
[`l10n::ids`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/l10n/fn.ids.html
[`l10n::SOURCES`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/l10n/constant.SOURCES.html
[`l10n::Translate`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/l10n/trait.Translate.html
[`l10n::Translator`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/l10n/struct.Translator.html
[`ManualSource`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/trait.ManualSource.html
[`MaskIcon`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/struct.MaskIcon.html
[`OverlayHost`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/struct.OverlayHost.html
[`PickerOption`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/struct.PickerOption.html
[`Pill`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/struct.Pill.html
[`place_fit`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/fn.place_fit.html
[`place`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/fn.place.html
[`TabItem`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/struct.TabItem.html
[`use_overlays`]: https://docs.rs/sockel-yew023/latest/sockel_yew023/fn.use_overlays.html
[Yew]: https://yew.rs
[phrasebook]: https://docs.rs/phrasebook
[sockel-core]: https://docs.rs/sockel-core
[trug]: https://crates.io/crates/trug
[trug-icons]: https://docs.rs/trug-icons
[`sockel-leptos08`]: https://docs.rs/sockel-leptos08
