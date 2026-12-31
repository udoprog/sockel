# Brand logos

Logos of other companies and products, such as a "Sign in with GitHub" button
or a link to a project's repository.

These files are **not** part of sockel and are **not** covered by its
`MIT OR Apache-2.0` license. Each logo belongs to its owner, is usually a
registered trademark, and may only be used as its owner's brand guidelines
allow. sockel's own icons are in [`icons/`](../icons) and are under a
different license.

Each brand has its own directory. That directory's README names the owner and
links to their guidelines. Read it before you use a logo, and add one for any
new brand.

| Brand              | Owner        | Guidelines                                       |
| ------------------ | ------------ | ------------------------------------------------ |
| [GitHub](github/)  | GitHub, Inc. | <https://brand.github.com/foundations/logo>      |

## Using a logo in an app

Each brand's directory is a named [trug-icons] set the sockel crate ships,
keyed `"sockel:<brand>"`. Grant the module read access to the directory and
list the files you want. Grant your app's `icons` folder too: trug-icons lists
it even when you don't have one.

```toml
[[module]]
package = "trug-icons"
version = "0.2"
read = ["icons/*.svg", "pkg:sockel-style/brands/github/*.svg"]
config = { sets = { "sockel-style:github" = ["github-invertocat-black", "github-invertocat-white"] } }
```

Each file becomes a variant of the app's `style::Icon`, named after its file:
`github-invertocat-black.svg` is `Icon::GithubInvertocatBlack`. Render it as
an `<img>`, for instance with sockel's `BrandLogo`, passing the black file as
`src` and the white one as `dark`:

```rust
html! {
    <BrandLogo src={Icon::GithubInvertocatBlack.url()}
        dark={Icon::GithubInvertocatWhite.url()}
        alt="GitHub" />
}
```

Never render one with `MaskIcon`: a mask redraws the logo in the text's
colour. The URLs are relative, and an `<img>` resolves them against the page,
so the app's `index.html` needs `<base data-trug-public-url href="/">` for
them to load on a nested route.

[trug-icons]: https://docs.rs/trug-icons

## Rules

General rules for every logo here:

- Keep the files exactly as the owner supplied them. Don't change colours or
  proportions, don't trace or simplify them, and don't combine them with other
  artwork. A file that `MaskIcon` recolours with `currentColor` counts as a
  changed logo. Use a variant the owner supplied instead.
- Use a logo only for what it stands for, such as a link to the service or a
  sign that something integrates with it. Never use one in a way that suggests
  the owner endorses this project or an app built with it.
