use std::path::Path;

fn main() {
    let enabled: Vec<_> = sockel_build::FEATURES
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| {
            let var = format!("CARGO_FEATURE_{}", name.to_uppercase().replace('-', "_"));
            std::env::var_os(var).is_some()
        })
        .collect();
    // The test-id attribute is read with `option_env!` (see src/testid.rs).
    println!("cargo::rerun-if-env-changed=SOCKEL_TEST_ID_ATTR");
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let style = Path::new(&manifest).join("style");
    // A dependent's build.rs sees these as DEP_SOCKEL_FEATURES and
    // DEP_SOCKEL_STYLE, which sockel-build reads, so its stylesheet has the
    // same subset from the same sources.
    println!("cargo::metadata=features={}", enabled.join(","));
    println!("cargo::metadata=style={}", style.display());
    english(Path::new(&manifest).join("locales/en-US.ftl"));
    sockel_build::Config::new()
        .style(style)
        .features(enabled)
        .compile();
}

/// `$OUT_DIR/english.rs`: the English catalog as code, for the components'
/// words without the `l10n` feature (see src/l10n.rs). A message is text,
/// `{ $variable }` and `{"literal"}` placeables, which is all the catalog
/// uses; anything else fails the build.
fn english(ftl: std::path::PathBuf) {
    println!("cargo::rerun-if-changed={}", ftl.display());
    let source = std::fs::read_to_string(&ftl).expect("locales/en-US.ftl");
    let mut out = String::from("match id {\n");

    for (n, line) in source.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (id, pattern) = line
            .split_once(" = ")
            .unwrap_or_else(|| panic!("en-US.ftl:{}: not `id = message`", n + 1));
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut rest = pattern;
        while let Some(start) = rest.find('{') {
            text.push_str(&rest[..start]);
            let end = rest[start..]
                .find('}')
                .unwrap_or_else(|| panic!("en-US.ftl:{}: unclosed placeable", n + 1))
                + start;
            let inner = rest[start + 1..end].trim();
            if let Some(name) = inner.strip_prefix('$') {
                if !text.is_empty() {
                    parts.push(format!("Part::Text({:?})", std::mem::take(&mut text)));
                }
                parts.push(format!("Part::Var({name:?})"));
            } else if let Some(literal) = inner.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
            {
                text.push_str(literal);
            } else {
                panic!("en-US.ftl:{}: unsupported placeable {{{inner}}}", n + 1);
            }
            rest = &rest[end + 1..];
        }
        text.push_str(rest);
        if !text.is_empty() {
            parts.push(format!("Part::Text({text:?})"));
        }
        out.push_str(&format!("    {id:?} => Some(&[{}]),\n", parts.join(", ")));
    }

    out.push_str("    _ => None,\n}\n");
    let dir = std::env::var_os("OUT_DIR").expect("OUT_DIR");
    std::fs::write(Path::new(&dir).join("english.rs"), out).expect("english.rs");
}
