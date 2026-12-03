# sockel-build

[<img alt="github" src="https://img.shields.io/badge/github-udoprog/sockel-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/sockel)
[<img alt="crates.io" src="https://img.shields.io/crates/v/sockel-build.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/sockel-build)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-sockel--build-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/sockel-build)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/udoprog/sockel/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/udoprog/sockel/actions?query=branch%3Amain)

The build half of [sockel](https://docs.rs/sockel): compiles sockel's CSS and
an app's own Sass into one stylesheet, with a Rust constant for every class.

Because markup names classes through constants, a misspelt or deleted class
is a compile error, and a test finds classes that are styled but never
written. See sockel's components on the
[documentation site](https://udoprog.github.io/sockel/).

<br>

## Building the stylesheet

Add sockel-build as a build dependency, and in `build.rs`:

```rust
sockel_build::Config::new()
    .local("style/")
    .prefix("app-")
    .compile();
```

The app's Sass lives in `style/`, with an `_index.scss` that loads sockel's
tokens and mixins as `"sockel"`:

```scss
@use "sockel" as p;

.app-sidebar {
    padding: var(--space-4);

    @include p.below("phone") {
        padding: var(--space-2);
    }
}
```

The build writes `style.css` (sockel's CSS, then the app's) and `classes.rs`
to `OUT_DIR`, and reruns when the Sass changes. Every class the app defines
must start with the prefix, so it never collides with sockel's.

`classes.rs` holds a constant per class, named without the prefix:

```rust
pub const SIDEBAR: &str = "app-sidebar";
```

The app includes both and passes the constants to sockel's `class` props:

```rust
mod class {
    include!(concat!(env!("OUT_DIR"), "/classes.rs"));
}

const STYLESHEET: &str = include_str!(concat!(env!("OUT_DIR"), "/style.css"));
```

and mounts it with `<sockel::Styles css={STYLESHEET} />`. `style.css` is a
plain stylesheet, so a bundler can link it as an asset instead (see
[sockel's getting started](https://docs.rs/sockel/latest/sockel/#getting-started)).

<br>

## Finding dead classes

A class the Sass defines and no Rust writes is dead weight.
[`assert_clean!`] finds them in a test, checking the stylesheet `build.rs`
compiled (with its features, settings and [`Config::prune`]) against the
Rust in `src/`:

```rust
#[test]
fn every_styled_class_is_written() {
    sockel_build::assert_clean!();
}
```

[`Usage`]'s settings follow, for classes built at run time or sources
beside `src/`: `assert_clean!(.dynamic(["app-tone-*"]).source("manual.rs"))`.

A class counts as written when the sources name its constant, or the class in
a string literal. The test also catches a class written without its prefix,
and a sockel class the build leaves out but the sources still use.

<br>

## Keeping the stylesheet small

The stylesheet only holds the CSS of the sockel features the app enables. On
top of that:

- [`Config::prune`]
  drops sockel's rules for components the app's sources never reach.
- [`Config::css_budget`]
  fails the build when the stylesheet grows past a size.

<br>

## How it finds sockel

sockel's own build script tells every package that depends on it directly
which features it was built with and where its Sass is (Cargo's `links`
metadata). That is how the stylesheet always matches the sockel the app links.
A package that only reaches sockel through another crate finds it with
`cargo metadata` instead, or names it itself with [`Config::features`] and
[`Config::style`].

The `links` key changes with each version that may break ([`LINKS`]), so
an app can move to a new sockel while a library it uses is still on the
old one: each package's stylesheet is built from the sockel it depends
on. sockel-build must be the same version as that sockel.

<br>

## Libraries built on sockel

A library that renders sockel's components needs nothing of its own. The
app names it with [`Usage::dependency`] in its [`Config::prune`], so its
components' rules are kept:

```rust
sockel_build::Config::new()
    .local("style/")
    .prefix("app-")
    .prune(
        sockel_build::Usage::new()
            .source("src/")
            .dependency("evalite-sockel"),
    )
    .compile();
```

Its sources are read like the app's, so no hand-kept list of the classes
it writes is needed. Its own build script and tests find sockel through
`cargo metadata` when it does not depend on it directly.

<br>

## Configuring sockel

sockel's tokens are `!default` Sass variables. An app sets them in a Sass file
of its own, which [`Config::tokens`] reads, so the values are Sass with the
app's variables in scope:

```scss
// style/_sockel.scss
@use "vars" as v;

$radius-lg: 12px;
$text-sm: v.$font-sm;
```

```rust
sockel_build::Config::new()
    .local("style/")
    .prefix("app-")
    .tokens("style/_sockel.scss")
    .omit(["tabs.nav", "badges.status"])
    .app_defines(["danger", "success"])
    .compile();
```

[`Config::with`] sets one variable from Rust, over the file's
(`.with("radius-lg", "12px")`). [`Config::omit`] leaves out whole parts
the app never uses (a component, a utility class), and
[`Config::app_defines`] the custom properties ([`APP_TOKENS`]) the app's
theme defines itself. Every variable, its default
and what it sets is on the
[configuration reference](https://udoprog.github.io/sockel/#reference).

[`assert_clean!`]: https://docs.rs/sockel-build/latest/sockel_build/macro.assert_clean.html
[`Config::prune`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.prune
[`Usage`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Usage.html
[`Config::css_budget`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.css_budget
[`Config::features`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.features
[`Config::style`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.style
[`LINKS`]: https://docs.rs/sockel-build/latest/sockel_build/constant.LINKS.html
[`Usage::dependency`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Usage.html#method.dependency
[`Config::tokens`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.tokens
[`Config::with`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.with
[`Config::omit`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.omit
[`Config::app_defines`]: https://docs.rs/sockel-build/latest/sockel_build/struct.Config.html#method.app_defines
[`APP_TOKENS`]: https://docs.rs/sockel-build/latest/sockel_build/constant.APP_TOKENS.html
