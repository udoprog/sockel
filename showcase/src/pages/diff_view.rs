//! The DiffView page: a shell's staged changes, one of every kind, before
//! and after another command, or none, with a fixed height to choose.

use std::rc::Rc;

use yew::prelude::*;

use sockel_yew023::{Change, ChangeKind, DiffView, Gap, Stack, diff_view};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::{Demo, Select, Toggle, bind};

const MAIN_OLD: &str = "fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    println!(\"hello {name}\");
}
";

const MAIN_NEW: &str = "fn main() {
    let name = std::env::args().nth(1).unwrap_or_else(|| \"world\".into());
    println!(\"hello {name}\");
}
";

const GREETING_OLD: &str = "pub fn greet(name: &str) -> String {
    format!(\"hello {name}\")
}
";

const GREETING_NEW: &str = "/// Greets `name`, or the world.
pub fn greet(name: &str) -> String {
    if name.is_empty() {
        return \"hello world\".into();
    }

    format!(\"hello {name}\")
}
";

const README: &str = "# hello\n\nGreets whoever is named on its command line.\n";

const NOTES: &str = "todo:\n- greet in Swedish\n";

#[derive(Clone, Copy, PartialEq)]
enum Set {
    Every,
    Next,
    None,
}

const SETS: &[(&str, Set)] = &[
    ("every kind", Set::Every),
    ("after another command", Set::Next),
    ("none", Set::None),
];

fn changes(set: Set) -> Rc<[Change]> {
    let every = [
        Change::new("README.md", ChangeKind::Added).new_text(README),
        Change::new("src/main.rs", ChangeKind::Modified)
            .old_text(MAIN_OLD)
            .new_text(MAIN_NEW),
        Change::new("src/greeting.rs", ChangeKind::Renamed)
            .from("src/hello.rs")
            .old_text(GREETING_OLD)
            .new_text(GREETING_NEW),
        Change::new(
            "docs/getting-started/install-on-a-very-long-path/README.md",
            ChangeKind::Renamed,
        )
        .from("INSTALL.md"),
        Change::new("NOTES.txt", ChangeKind::Removed).old_text(NOTES),
        Change::new("current", ChangeKind::TypeChanged).detail("file", "symlink"),
        Change::new("scripts/run", ChangeKind::Metadata).detail("100644", "100755"),
    ];

    match set {
        Set::Every => Rc::from(every),
        Set::Next => {
            let mut next = vec![Change::new(".gitignore", ChangeKind::Added).new_text("/target\n")];
            next.extend(every);
            Rc::from(next)
        }
        Set::None => Rc::from([]),
    }
}

#[function_component]
pub fn DiffViewPage() -> Html {
    let set = use_state(|| Set::Every);
    let fixed = use_state(|| true);

    let controls = html! {
        <>
            <Select<Set> label="changes" options={SETS} value={*set} on_change={bind(&set)} />
            <Toggle label="fixed height" value={*fixed} on_change={bind(&fixed)} />
        </>
    };

    let el = El::new("DiffView").expr("changes", "changes");
    let lets = ["let changes = Rc::from([\n    \
         Change::new(\"src/main.rs\", ChangeKind::Modified).old_text(old).new_text(new),\n    \
         Change::new(\"src/greeting.rs\", ChangeKind::Renamed).from(\"src/hello.rs\"),\n    \
         Change::new(\"scripts/run\", ChangeKind::Metadata).detail(\"100644\", \"100755\"),\n\
         ]);"
    .to_owned()];
    let code = if *fixed {
        snippet(
            &lets,
            El::new("div")
                .text("style", "--diff-view-height: 24rem")
                .child(el),
        )
    } else {
        snippet(&lets, el)
    };

    let style = fixed.then_some("--diff-view-height: 24rem");

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `DiffView` to show a set of changed paths, like `git diff --staged`: \
                   one entry per path with a badge of how it changed (added, removed, modified, \
                   renamed, type changed or metadata only), the path it came from for a rename, \
                   what changed besides the text as `old → new`, and a `TextDiff` of its text \
                   where it has one. Build each `Change` with `Change::new` and its setters. \
                   Every entry is shown, none folded away; with none, it says \"No staged \
                   changes\" (`empty` overrides it). The box scrolls within its height, the \
                   diffs inside growing to their length; set `--diff-view-height` to keep one \
                   height as changes come and go, so nothing around it moves. Entries are keyed \
                   by path, so the one in view stays put when entries above it change. Available \
                   behind the opt-in `diff` Cargo feature.") }
            </p>
            <Demo {controls} {code}>
                <div {style}>
                    <DiffView changes={changes(*set)} testid="diff-view" />
                </div>
                <span class={class::CONTROL_LABEL}>
                    { format!("diff_view() → \"{}\"", diff_view().to_string()) }
                </span>
            </Demo>
        </Stack>
    }
}
