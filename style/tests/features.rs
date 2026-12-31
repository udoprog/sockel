//! sockel's Cargo features against its partials: `[package.metadata.trug.gate]`
//! gates each partial a feature adds, and the stylesheet of a build follows
//! its features.

mod support;

use std::collections::BTreeSet;
use std::path::Path;

use support::{Sockel, cargo_features, class_names, closure, style, trug_gate};

/// Partials in every build, whatever the features.
const ALWAYS: &[&str] = &[
    "index",
    "parts",
    "root",
    "tokens",
    "hidden",
    "menu-surface",
    "utilities",
];

/// Partials gated on none of their own but loaded by each of these
/// features' partials, their rules only for the features built.
const SHARED: &[(&str, &[&str])] = &[("segmented", &["choice", "tabs"])];

/// Features `full` leaves out, because they add a dependency.
const OPT_IN: &[&str] = &[
    "cast-player",
    "diff",
    "manual",
    "manual-loading",
    "terminal",
];

/// Every feature but `default`, `full`.
fn features() -> BTreeSet<String> {
    cargo_features()
        .into_keys()
        .filter(|name| !["default", "full"].contains(&name.as_str()))
        .collect()
}

fn all() -> Sockel {
    Sockel::features(cargo_features().into_keys().collect())
}

fn source(partial: &str) -> String {
    std::fs::read_to_string(style().join(format!("_{partial}.scss"))).unwrap()
}

fn partial_classes(partial: &str) -> BTreeSet<String> {
    let css = all()
        .compile(&format!("@use \"pkg:sockel-style/{partial}\";\n"))
        .unwrap();
    class_names(&css)
}

/// A partial's classes less those of the partials it loads.
fn own_classes(partial: &str) -> BTreeSet<String> {
    let mut classes = partial_classes(partial);
    for line in source(partial).lines() {
        let used = line
            .strip_prefix("@use \"")
            .and_then(|rest| rest.split('"').next());
        let local = |used: &&str| !used.starts_with("sass:") && !used.contains(':');
        let shared = |used: &&str| SHARED.iter().any(|(name, _)| name == used);
        if let Some(used) = used.filter(|used| local(used) && !shared(used)) {
            for class in partial_classes(used) {
                classes.remove(&class);
            }
        }
    }
    classes
}

/// `$-feature-parts` in `_tokens.scss`: each part a feature owns, with its features.
fn feature_parts() -> Vec<(String, Vec<String>)> {
    let tokens = source("tokens");
    let start = tokens.find("$-feature-parts: (\n").unwrap();
    tokens[start..]
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with(')'))
        .map(|line| {
            let (part, features) = line.trim().split_once(": ").unwrap();
            let features = features.trim_end_matches(',').trim_matches(['(', ')']);
            let features = features
                .split(',')
                .map(|f| f.trim().trim_matches('"'))
                .filter(|f| !f.is_empty())
                .map(str::to_owned)
                .collect();
            (part.trim_matches('"').to_owned(), features)
        })
        .collect()
}

#[test]
fn full_has_every_feature_but_the_opt_in_ones() {
    let cargo = cargo_features();
    assert_eq!(cargo["default"], ["full"]);
    assert_eq!(
        cargo["full"].iter().cloned().collect::<BTreeSet<_>>(),
        features()
            .into_iter()
            .filter(|name| !OPT_IN.contains(&name.as_str()))
            .collect()
    );
}

/// Each feature of a framework's crate, and of the deprecated sockel, turns on
/// its namesake below it, with the same features beside it, so the CSS follows
/// the components.
#[test]
fn features_reach_the_styles() {
    let ours = cargo_features();
    for (package, below, manifest) in [
        (
            "leptos08",
            "sockel-style",
            include_str!("../../leptos08/Cargo.toml"),
        ),
        (
            "yew023",
            "sockel-style",
            include_str!("../../yew023/Cargo.toml"),
        ),
        (
            "sockel",
            "sockel-yew023",
            include_str!("../../sockel/Cargo.toml"),
        ),
    ] {
        let theirs = support::features_of(manifest);
        if package != "leptos08" {
            assert!(theirs.keys().eq(ours.keys()), "{package}");
        }
        for (name, deps) in theirs.iter().filter(|(name, _)| *name != "default") {
            // Not every component is there yet, so its `full` is a part.
            if package == "leptos08" && name == "full" {
                continue;
            }
            let mut expected = ours[name].clone();
            expected.push(format!("{below}/{name}"));
            let deps = deps.iter().filter(|dep| !dep.starts_with("dep:"));
            assert!(
                deps.clone().collect::<BTreeSet<_>>() == expected.iter().collect(),
                "{package} {name}: {expected:?}"
            );
        }
    }
}

#[test]
fn every_partial_is_gated_or_always_in() {
    let gate = trug_gate();
    let features = features();
    for (partial, feature) in &gate {
        assert!(features.contains(feature), "{partial}: {feature}");
        assert!(!ALWAYS.contains(&partial.as_str()), "{partial}");
    }
    let mut partials = BTreeSet::new();
    for entry in std::fs::read_dir(style()).unwrap() {
        let file = entry.unwrap().file_name().into_string().unwrap();
        let partial = file
            .strip_prefix('_')
            .and_then(|file| file.strip_suffix(".scss"))
            .unwrap_or_else(|| panic!("{file}: not a partial"))
            .to_owned();
        let shared = SHARED.iter().any(|(name, _)| *name == partial);
        assert!(
            gate.contains_key(&partial) || ALWAYS.contains(&partial.as_str()) || shared,
            "scss/{file} is neither gated on a feature nor always in"
        );
        partials.insert(partial);
    }
    for partial in gate.keys() {
        assert!(
            partials.contains(partial),
            "the gate names no _{partial}.scss"
        );
    }
}

#[test]
fn every_partial_is_loaded_by_the_index() {
    let parts = source("parts");
    // `toast` and `toggles` load other partials together, for an app's own `@use`.
    let aggregates = ["toast", "toggles"];
    for partial in trug_gate()
        .keys()
        .filter(|p| !aggregates.contains(&p.as_str()))
    {
        let used = parts.contains(&format!("@use \"{partial}\";"))
            || trug_gate().keys().any(|other| {
                other != partial && source(other).contains(&format!("@use \"{partial}\""))
            });
        assert!(used, "{partial}");
    }
}

#[test]
fn each_feature_s_css_is_its_own() {
    let gate = trug_gate();
    let always: BTreeSet<_> = ALWAYS
        .iter()
        .filter(|partial| !["index", "parts"].contains(*partial))
        .flat_map(|partial| partial_classes(partial))
        .collect();
    let none = class_names(&Sockel::features(BTreeSet::new()).css());
    for feature in features() {
        let enabled = closure(&feature);
        let mut allowed = always.clone();
        allowed.extend(none.iter().cloned());
        for (partial, _) in gate.iter().filter(|(_, f)| enabled.contains(*f)) {
            allowed.extend(own_classes(partial));
        }
        let css = Sockel::features(enabled).css();
        let foreign: Vec<_> = class_names(&css)
            .into_iter()
            .filter(|class| !allowed.contains(class))
            .collect();
        assert!(foreign.is_empty(), "{feature}: {foreign:?}");
    }
}

/// The custom properties `css` defines (`--x: ...`) and reads (`var(--x`).
fn custom_properties(css: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut defined, mut read) = (BTreeSet::new(), BTreeSet::new());
    for (at, _) in css.match_indices("--") {
        let rest = &css[at + 2..];
        let len = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(rest.len());
        let name = rest[..len].to_owned();
        if rest[len..].starts_with(':') {
            defined.insert(name);
        } else if css[..at].ends_with("var(") {
            read.insert(name);
        }
    }
    (defined, read)
}

#[test]
fn feature_parts_name_features() {
    let features = features();
    let parts = feature_parts();
    assert!(!parts.is_empty());
    for (part, owners) in parts {
        assert!(!owners.is_empty(), "{part}");
        for feature in owners {
            assert!(features.contains(&feature), "{part}: {feature}");
        }
    }
}

#[test]
fn each_feature_defines_the_tokens_it_reads() {
    let root = all().compile("@use \"pkg:sockel-style/root\";\n").unwrap();
    let (full, _) = custom_properties(&root);
    for feature in features() {
        let css = Sockel::features(closure(&feature)).css();
        let (defined, read) = custom_properties(&css);
        let missing: Vec<_> = read
            .iter()
            .filter(|name| full.contains(*name) && !defined.contains(*name))
            .collect();
        assert!(missing.is_empty(), "{feature}: {missing:?}");
    }
}

#[test]
fn a_subset_leaves_out_its_parts_and_an_apps() {
    let layout = Sockel::features(closure("layout"));
    let css = layout.css();
    assert!(!css.contains("--table-max-height:"));
    assert!(Sockel::new().css().contains("--table-max-height:"));
    assert!(css.contains("--band-chrome-gap:"));
    let omitted = layout
        .compile("@use \"pkg:sockel-style\" as p with ($omit: (\"layout.toolbar\",));\n")
        .unwrap();
    assert!(!omitted.contains("--table-max-height:"));
    assert!(!omitted.contains("--band-chrome-gap:"));
}

/// Moving a part between features never fails an app's build: naming one
/// its feature already leaves out warns.
#[test]
fn an_omit_of_a_part_its_feature_left_out_warns() {
    let layout = Sockel::features(closure("layout"));
    let (css, warnings) = layout
        .compile_warned("@use \"pkg:sockel-style\" as p with ($omit: (\"tokens.table\",));\n")
        .unwrap();
    assert_eq!(css, layout.css());
    assert!(
        matches!(&warnings[..], [w] if w.contains("its feature is off")),
        "{warnings:?}"
    );
}

#[test]
fn features_leave_out_the_feature_parts_as_omit_does() {
    let parts = feature_parts();
    let all = all();
    let compile = |with: String| {
        let sass = format!(
            "@use \"pkg:sockel-style/tokens\" with ({with});\n@use \"pkg:sockel-style/root\";\n@use \"pkg:sockel-style/skeleton\";\n"
        );
        all.compile(&sass).unwrap()
    };
    for feature in features() {
        let on = closure(&feature);
        let map: Vec<_> = on.iter().map(|name| format!("\"{name}\": true")).collect();
        let omit: Vec<_> = parts
            .iter()
            .filter(|(_, features)| !features.iter().any(|name| on.contains(name)))
            .map(|(part, _)| format!("\"{part}\""))
            .collect();
        let every: Vec<_> = features()
            .iter()
            .map(|name| format!("\"{name}\": true"))
            .collect();
        assert_eq!(
            compile(format!("$features: ({})", map.join(", "))),
            compile(format!(
                "$features: ({}), $omit: ({},)",
                every.join(", "),
                omit.join(", ")
            )),
            "{feature}"
        );
    }
}

#[test]
fn a_component_s_feature_leaves_out_its_siblings() {
    let css = |feature: &str| Sockel::features(closure(feature)).css();
    let switch = css("switch");
    assert!(switch.contains(".sockel-switch"));
    for sibling in [".sockel-checkbox", ".sockel-choice", ".sockel-chip"] {
        assert!(!switch.contains(sibling), "{sibling}");
    }
    let toasts = css("toasts");
    assert!(toasts.contains(".sockel-toast-host"));
    assert!(!toasts.contains(".sockel-save-bar"));
    let save_bar = css("save-bar");
    assert!(save_bar.contains(".sockel-save-bar"));
    assert!(!save_bar.contains(".sockel-toast"));
    for (whole, parts) in [
        (
            "toggles",
            [".sockel-checkbox", ".sockel-switch", ".sockel-choice"],
        ),
        (
            "toast",
            [".sockel-toast-host", ".sockel-save-bar", ".sockel-toast "],
        ),
    ] {
        let whole = css(whole);
        for part in parts {
            assert!(whole.contains(part), "{part}");
        }
    }
}

/// Prints each feature's stylesheet size, the build with only it and what it
/// brings in, as `<feature> <bytes>` lines, `(none)` and `full` too. Run by
/// `scripts/feature-sizes.sh`, which prints them in kilobytes.
#[test]
#[ignore = "prints the sizes for scripts/feature-sizes.sh"]
fn feature_sizes() {
    let size = |features: BTreeSet<String>| Sockel::features(features).css().len();
    println!("(none) {}", size(BTreeSet::new()));
    for feature in features() {
        println!("{feature} {}", size(closure(&feature)));
    }
    println!("full {}", Sockel::new().css().len());
}

/// The most bytes the full stylesheet may compress to: 115,773 when the
/// budget was set, and about 5% over; raised since by CodeEditor, CodeSnippet,
/// Manual, MaskIcon and smaller rules (see git history), which builds without
/// their features leave out, by `contain-overscroll` on every scroll area (and
/// its range past the scroll's end), by the table's grid of sized columns, and
/// by the focus ring's halo and the shadow scale's sheet shadows, and by the
/// motion tokens' entrances, exits and hovers (about 1.9 kB; `$omit:
/// ("tokens.motion",)` leaves them out), and by the segmented look Tabs and
/// Choice share, its sliding thumb part of `tokens.motion`, and by
/// `--button-icon-size` and the stepper number's slack (each under 100 bytes),
/// and by a flagged row's tones and the room around tall table cells, and by
/// the lists' sizes, `--field-width` and the SearchSelect's sizer (1.5 kB),
/// and by the LibraryToolbar's filter columns and the SearchSelect's two-line
/// rows (each under 400 bytes), and by the quiet fields and the growing
/// Textarea (about 3 kB), and by the quiet Stepper (about 1.3 kB), and by the
/// heads' `meta_below` (under 500 bytes), and by the CastPlayer and a
/// terminal's colours (about 2.5 kB), and by its seek bar, whose track and
/// thumb are written once per browser engine (about 1.5 kB), and by the
/// GroupedLanes' bands and headings (about 1.9 kB), and by BottomNav's
/// sections out of the top bar (under 100 bytes), and by the Terminal's input
/// for a prompt (under 400 bytes), and by TextDiff (about 2 kB) and DiffView
/// (about 900 bytes), both left out of builds without `diff`, and by BrandLogo
/// and its file for each theme (under 600 bytes before compression), and by
/// what forced colours would hide (about 1.3 kB).
const BUDGET: usize = 158_600;

/// The stylesheet with every feature, compressed, with `$omit` set.
fn compressed(omit: &[&str]) -> usize {
    let omit = omit
        .iter()
        .map(|part| format!("\"{part}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let omit = if omit.is_empty() { omit } else { omit + "," };
    let source = format!("@use \"pkg:sockel-style\" as p with ($omit: ({omit}));\n");
    let all = all();
    let path = Path::new(support::ROOT).join("tests/probe.scss");
    let url = path.to_string_lossy();
    let options = sasso::Options::new()
        .with_importer(&all)
        .with_url(&url)
        .with_style(sasso::OutputStyle::Compressed);
    sasso::compile(&source, &options).unwrap().len()
}

/// The full stylesheet, every part emitted, stays within [`BUDGET`]. A part
/// that grows it past the limit is made omittable (`$omit`), or the limit is
/// raised on purpose, here.
#[test]
fn the_full_stylesheet_is_within_its_budget() {
    let size = compressed(&[]);
    assert!(
        size <= BUDGET,
        "the full stylesheet is {size} bytes compressed, over the budget of {BUDGET}; \
         make what grew omittable (`$omit`), or raise BUDGET in tests/features.rs on purpose"
    );
}

/// Prints the stylesheet's size with every part and with a typical app's
/// `$omit`.
#[test]
#[ignore = "prints sizes"]
fn omit_sizes() {
    let omit = [
        "badges.count",
        "badges.dot",
        "badges.pill",
        "badges.status",
        "tabs.nav",
        "table.sort-header",
        "shell.bottom-nav",
        "rows.action-row",
        "rows.pick-row",
        "rows.selection-bar",
    ];
    println!("full {}", compressed(&[]));
    println!("omitting {}", compressed(&omit));
    for part in omit {
        println!("{part} {}", compressed(&[part]));
    }
}
