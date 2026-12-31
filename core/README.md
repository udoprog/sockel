# sockel-core

[<img alt="github" src="https://img.shields.io/badge/github-udoprog/sockel-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/sockel)
[<img alt="crates.io" src="https://img.shields.io/crates/v/sockel-core.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/sockel-core)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-sockel--core-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/sockel-core)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/udoprog/sockel/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/udoprog/sockel/actions?query=branch%3Amain)

The integration points of [sockel], a component library for [Yew] and
[Leptos].

sockel depends on no translation engine and no documentation format.
Instead it defines what it needs from one, here, and the engine implements
that. This crate holds only those definitions and depends on nothing by
default, so an integration builds against it alone. It has a version of its
own, which changes only when these few types do, so the integration keeps
working across sockel's releases.

- **Translation.** [`l10n::Translate`] says sockel's messages by id. An app
  provides one as a [`l10n::Translator`] context; components without one
  speak sockel's own English.
- **Manuals.** [`ManualSource`] is a manual's pages and navigation, as
  sockel's `Manual` component reads them, and [`ManualRef`] the prop that
  holds one.

Both traits are `Send + Sync`: a server may render an app on any thread.

Apps don't need this crate: sockel re-exports all of it.

<br>

## Features

- `yew023`: the types as Yew 0.23's props and contexts, `ImplicitClone` and,
  for [`ManualRef`], `IntoPropValue`. `sockel-yew023` turns it on.

<br>

## Implementing an integration

A translation engine implements [`l10n::Translate`] for its handle, and an
app provides a [`l10n::Translator`] of it to sockel's components:

```rust
use sockel_core::l10n::{Message, Text, Translate, Translator};

#[derive(PartialEq)]
struct Shouting;

impl Translate for Shouting {
    fn translate(&self, message: &Message<'_>) -> Option<Text> {
        (message.id() == "sockel-save-bar-save").then(|| "SAVE".into())
    }
}

let translator = Translator::new(Shouting);
let save = translator.translate(&Message::new("sockel-save-bar-save"));
assert_eq!(save.as_deref(), Some("SAVE"));
```

A manual format implements [`ManualSource`] for its manual type. Then a
`&'static` manual, or an `Arc` of one, goes straight into a `Manual`'s
`manual` prop.

[`l10n::Translate`]: https://docs.rs/sockel-core/latest/sockel_core/l10n/trait.Translate.html
[`l10n::Translator`]: https://docs.rs/sockel-core/latest/sockel_core/l10n/struct.Translator.html
[`ManualRef`]: https://docs.rs/sockel-core/latest/sockel_core/struct.ManualRef.html
[`ManualSource`]: https://docs.rs/sockel-core/latest/sockel_core/trait.ManualSource.html
[sockel]: https://docs.rs/sockel
[Leptos]: https://leptos.dev
[Yew]: https://yew.rs
