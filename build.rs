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
    // `links` names the breaking version, so two of them can be in one
    // build graph: a library on sockel need not move with its users.
    let links = std::env::var("CARGO_MANIFEST_LINKS").unwrap_or_default();
    assert_eq!(
        links,
        sockel_build::LINKS,
        "Cargo.toml's `links` must follow sockel's version"
    );
    // A dependent's build.rs sees these as sockel-build's FEATURES_VAR and
    // STYLE_VAR, so its stylesheet has the same subset from the same sources.
    println!("cargo::metadata=features={}", enabled.join(","));
    println!("cargo::metadata=style={}", style.display());
    english(Path::new(&manifest).join("locales/en-US.ftl"));
    ids(Path::new(&manifest).join("src"), &enabled);
    breakpoints(style.join("_tokens.scss"));
    sockel_build::Config::new()
        .style(style)
        .features(enabled)
        .compile();
}

/// The English catalog as code, for the components' words without the
/// `l10n` feature (see src/l10n.rs):
///
/// - `$OUT_DIR/english.rs`, a match from any id to its message, for
///   `Phrases::text`;
/// - `$OUT_DIR/id.rs`, the `id!` macro, one arm per id: with `l10n` the id
///   itself, else its message, so a build keeps only the messages it names.
///
/// A message is text, `{ $variable }` and `{"literal"}` placeables, which is
/// all the catalog uses; anything else fails the build.
fn english(ftl: std::path::PathBuf) {
    println!("cargo::rerun-if-changed={}", ftl.display());
    let source = std::fs::read_to_string(&ftl).expect("locales/en-US.ftl");
    let mut out = String::from("match id {\n");
    let mut ids = String::new();
    let mut messages = String::new();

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
                    parts.push(format!("Text({:?})", std::mem::take(&mut text)));
                }
                parts.push(format!("Var({name:?})"));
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
            parts.push(format!("Text({text:?})"));
        }
        let parts = parts
            .iter()
            .map(|part| format!("$crate::l10n::Part::{part}"))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!("    {id:?} => Some(&[{parts}]),\n"));
        ids.push_str(&format!("    ({id:?}) => {{ {id:?} }};\n"));
        messages.push_str(&format!(
            "    ({id:?}) => {{ $crate::l10n::Msg(&[{parts}]) }};\n"
        ));
    }

    out.push_str("    _ => None,\n}\n");
    let dir = std::env::var_os("OUT_DIR").expect("OUT_DIR");
    // `$crate` only means something inside a macro.
    let out = out.replace("$crate::l10n::", "");
    std::fs::write(Path::new(&dir).join("english.rs"), out).expect("english.rs");
    let id = format!(
        "#[cfg(feature = \"l10n\")]\nmacro_rules! id {{\n{ids}}}\n\n\
         #[cfg(not(feature = \"l10n\"))]\nmacro_rules! id {{\n{messages}}}\n"
    );
    std::fs::write(Path::new(&dir).join("id.rs"), id).expect("id.rs");
}

/// `$OUT_DIR/feature_ids.rs`: the catalog ids each feature's components name with
/// `id!`, from the modules `src/lib.rs` gates on that feature, as `IDS`;
/// and `BUILT`, those of the features enabled in this build.
fn ids(src: std::path::PathBuf, enabled: &[&str]) {
    println!("cargo::rerun-if-changed={}", src.display());
    let lib = std::fs::read_to_string(src.join("lib.rs")).expect("src/lib.rs");
    let mut gates = std::collections::HashMap::new();
    let mut feature = None;

    for line in lib.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("#[cfg(feature = \"") {
            feature = rest.strip_suffix("\")]");
            continue;
        }
        let module = line.strip_prefix("pub ").unwrap_or(line);
        if let (Some(f), Some(module)) = (feature, module.strip_prefix("mod "))
            && let Some(module) = module.strip_suffix(';')
        {
            gates.insert(module.to_owned(), f);
        }
        feature = None;
    }

    let mut by_feature =
        std::collections::BTreeMap::<&str, std::collections::BTreeSet<String>>::new();
    let mut files = std::fs::read_dir(&src)
        .expect("src")
        .map(|entry| entry.expect("src entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .collect::<Vec<_>>();
    files.sort();

    for path in files {
        let source = std::fs::read_to_string(&path).expect("source");
        // Tests ask for ids that are not there on purpose.
        let source = source.split("#[cfg(test)]").next().unwrap_or_default();
        let module = path.file_stem().expect("stem").to_string_lossy();

        for (start, _) in source.match_indices("id!(\"") {
            let line = source[..start].rsplit('\n').next().unwrap_or_default();
            if line.trim_start().starts_with("//") {
                continue;
            }
            let rest = &source[start + "id!(\"".len()..];
            let id = &rest[..rest.find('"').expect("closing quote")];
            let feature = gates.get(&*module).unwrap_or_else(|| {
                panic!("src/{module}.rs names `{id}` but lib.rs gates it on no feature")
            });
            by_feature.entry(feature).or_default().insert(id.to_owned());
        }
    }

    let mut out = String::from(
        "/// Every catalog id by the feature whose components say it, for an app\n\
         /// picking what to translate. A feature also says the ids of the\n\
         /// features it turns on.\n\
         pub const IDS: &[(&str, &[&str])] = &[\n",
    );
    let mut built = std::collections::BTreeSet::new();
    for (feature, ids) in &by_feature {
        out.push_str(&format!(
            "    ({feature:?}, &{:?}),\n",
            ids.iter().collect::<Vec<_>>()
        ));
        if enabled.contains(feature) {
            built.extend(ids);
        }
    }
    out.push_str("];\n\n");
    out.push_str(&format!(
        "const BUILT: &[&str] = &{:?};\n",
        built.into_iter().collect::<Vec<_>>()
    ));
    let dir = std::env::var_os("OUT_DIR").expect("OUT_DIR");
    std::fs::write(Path::new(&dir).join("feature_ids.rs"), out).expect("feature_ids.rs");
}

/// `$OUT_DIR/breakpoints.rs`: `BREAKPOINTS`, sockel's default breakpoints
/// from `$-default-breakpoints` in `style/_tokens.scss`, by name and width.
fn breakpoints(tokens: std::path::PathBuf) {
    println!("cargo::rerun-if-changed={}", tokens.display());
    let source = std::fs::read_to_string(&tokens).expect("style/_tokens.scss");
    let start = source
        .find("$-default-breakpoints: (")
        .expect("$-default-breakpoints in _tokens.scss");
    let mut out = String::from(
        "/// sockel's breakpoints by name and width, as `style/_tokens.scss`\n\
         /// sets them. An app's `$breakpoints` may move or add some: read the\n\
         /// one in force with [`breakpoint`].\n\
         pub const BREAKPOINTS: &[(&str, &str)] = &[\n",
    );
    for line in source[start..].lines().skip(1) {
        let line = line.trim();
        if line.starts_with(')') {
            break;
        }
        let (name, width) = line
            .trim_end_matches(',')
            .split_once(": ")
            .unwrap_or_else(|| panic!("_tokens.scss: not a breakpoint: {line}"));
        out.push_str(&format!("    ({:?}, {width:?}),\n", name.trim_matches('"')));
    }
    out.push_str("];\n");
    let dir = std::env::var_os("OUT_DIR").expect("OUT_DIR");
    std::fs::write(Path::new(&dir).join("breakpoints.rs"), out).expect("breakpoints.rs");
}
