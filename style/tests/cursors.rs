//! A control that will not act gives no cursor signal: it takes the plain
//! arrow of the `inert-cursor` mixin, never `not-allowed`, `progress` or
//! `wait`.

mod support;

use std::path::Path;

fn signals(line: &str) -> bool {
    line.contains("not-allowed")
        || (line.contains("cursor") && (line.contains("progress") || line.contains("wait")))
}

#[test]
fn no_stylesheet_signals_with_the_cursor() {
    let mut found = Vec::new();

    for dir in ["scss", "../showcase/style"] {
        for entry in std::fs::read_dir(Path::new(support::ROOT).join(dir)).unwrap() {
            let path = entry.unwrap().path();

            if path.extension().is_none_or(|e| e != "scss") {
                continue;
            }

            let source = std::fs::read_to_string(&path).unwrap();

            for (n, line) in source.lines().enumerate() {
                if signals(line) {
                    found.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                }
            }
        }
    }

    assert!(
        found.is_empty(),
        "use the `inert-cursor` mixin for what will not act:\n{}",
        found.join("\n")
    );
}
