# sockel's icon set

Icons an app takes with trug-icons' `sets`, drawn in `currentColor` and shown
with `MaskIcon`:

```toml
[[module]]
package = "trug-icons"
version = "0.2"
read = ["pkg:sockel-style/icons/*.svg"]
config = { sets = { sockel-style = ["x-mark", "chevron-*"] } }
```

The SVGs are the 24px outline icons of
[Heroicons](https://github.com/tailwindlabs/heroicons) 2.2.0 (commit
616b7a4d), by Tailwind Labs, unchanged, under the MIT license in
[`LICENSE`](LICENSE). sockel's own chrome glyphs (`Glyph`, `IconSet`) are a
separate set.
