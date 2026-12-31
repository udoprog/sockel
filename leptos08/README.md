# sockel-leptos08

[<img alt="github" src="https://img.shields.io/badge/github-udoprog/sockel-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/sockel)
[<img alt="crates.io" src="https://img.shields.io/crates/v/sockel-leptos08.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/sockel-leptos08)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-sockel--leptos08-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/sockel-leptos08)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/udoprog/sockel/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/udoprog/sockel/actions?query=branch%3Amain)

sockel's components for [Leptos] 0.8: components that hold still, each
shipped with its Sass. They are those of [sockel-yew023], with the same
names, features and markup.

**[See every component live on the documentation site](https://udoprog.github.io/sockel/)**:
its Framework control shows each one, and the code that renders it, in
Leptos.

<br>

## Getting started

An app is set up as the docs of [sockel-yew023] say for that crate, and loads
the styles with `@forward "pkg:sockel-leptos08";`. Two of its files differ.
In `Cargo.toml`, the app picks how Leptos renders with its own `leptos`
dependency's `csr`, `hydrate` or `ssr` feature:

<!-- check: Cargo.toml -->
```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
sockel-leptos08 = { version = "0.27", default-features = false, features = ["button", "layout", "overlay"] }
```

And `src/main.rs` renders with Leptos:

<!-- check: src/main.rs -->
```rust
use leptos::prelude::*;
use sockel_leptos08::{Button, OverlayHost, Stack};

#[path = "style.rs"]
mod class;

#[component]
fn App() -> impl IntoView {
    view! {
        <OverlayHost>
            <Stack class=format!("{} {}", sockel_leptos08::class::CARD, class::SIDEBAR)>
                <Button>"Save"</Button>
            </Stack>
        </OverlayHost>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
```

Each framework has a crate of its own because `view!` names leptos as
`::leptos`, so a crate can only render with one version of it.

[sockel-yew023]: https://docs.rs/sockel-yew023
[Leptos]: https://leptos.dev
