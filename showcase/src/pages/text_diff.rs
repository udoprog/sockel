//! The TextDiff page: a few files' changes, each kind of diff and message
//! TextDiff shows, with the context and a fixed height to choose.

use yew::prelude::*;

use sockel_yew023::{Gap, Stack, TextDiff, text_diff};

use super::leptos::diffs as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const OLD: &str = "use std::fs;
use std::io;

/// Reads the config, falling back on the defaults.
fn load(path: &str) -> io::Result<Config> {
    let text = fs::read_to_string(path)?;
    let mut config = Config::default();

    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        match key.trim() {
            \"name\" => config.name = value.trim().to_owned(),
            \"port\" => config.port = value.trim().parse().unwrap_or(8080),
            _ => {}
        }
    }

    Ok(config)
}

fn main() {
    let config = load(\"app.conf\").unwrap();
    println!(\"{} on {}\", config.name, config.port);
}
";

const NEW: &str = "use std::fs;
use std::io;

/// Reads the config, falling back on the defaults.
fn load(path: &str) -> io::Result<Config> {
    let text = fs::read_to_string(path)?;
    let mut config = Config::default();

    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        match key.trim() {
            \"name\" => config.name = value.trim().to_owned(),
            \"port\" => config.port = value.trim().parse().unwrap_or(8080),
            _ => {}
        }
    }

    Ok(config)
}

fn main() -> io::Result<()> {
    let config = load(\"app.conf\")?;
    println!(\"{} on {} with a line far longer than the box is wide, so that it scrolls sideways within it rather than widening the page\", config.name, config.port);
    Ok(())
}";

const README: &str = "# app\n\nServes the config's name on its port.\n";

#[derive(Clone, Copy, PartialEq)]
pub enum Sample {
    Modified,
    Added,
    Removed,
    Same,
    Binary,
    TooLarge,
}

const SAMPLES: &[(&str, Sample)] = &[
    ("modified", Sample::Modified),
    ("added", Sample::Added),
    ("removed", Sample::Removed),
    ("no changes", Sample::Same),
    ("binary", Sample::Binary),
    ("too large", Sample::TooLarge),
];

const CONTEXTS: &[(&str, usize)] = &[("3", 3), ("0", 0), ("1", 1), ("10", 10)];

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub sample: Sample,
    pub context: usize,
}

/// A sample's texts and how it is diffed.
pub struct File {
    pub old: Option<&'static str>,
    pub new: Option<&'static str>,
    pub max_lines: usize,
    pub label: &'static str,
}

pub fn sample(sample: Sample) -> File {
    let file = |old, new, label| File {
        old,
        new,
        max_lines: 10_000,
        label,
    };
    match sample {
        Sample::Modified => file(Some(OLD), Some(NEW), "src/main.rs"),
        Sample::Added => file(None, Some(README), "README.md"),
        Sample::Removed => file(Some(README), None, "README.md"),
        Sample::Same => file(Some(OLD), Some(OLD), "src/main.rs"),
        Sample::Binary => file(Some("\u{89}PNG\r\n\u{1a}\n\0\0\0\rIHDR"), None, "logo.png"),
        Sample::TooLarge => File {
            max_lines: 20,
            ..file(Some(OLD), Some(NEW), "src/main.rs")
        },
    }
}

#[function_component]
pub fn TextDiffPage() -> Html {
    let framework = use_framework();
    let sample = use_state(|| Sample::Modified);
    let context = use_state(|| 3usize);
    let fixed = use_state(|| true);

    let controls = html! {
        <>
            <Select<Sample> label="sample" options={SAMPLES} value={*sample} on_change={bind(&sample)} />
            <Select<usize> label="context" options={CONTEXTS} value={*context} on_change={bind(&context)} />
            <Toggle label="fixed height" value={*fixed} on_change={bind(&fixed)} />
        </>
    };

    let File {
        old,
        new,
        max_lines,
        label,
    } = self::sample(*sample);

    let el = El::new("TextDiff")
        .expr("old", "old")
        .expr("new", "new")
        .text("label", label)
        .expr_if(*context != 3, "context", context.to_string())
        .expr_if(max_lines != 10_000, "max_lines", max_lines.to_string());
    let code = if *fixed {
        snippet_in(
            framework,
            &[],
            El::new("div")
                .text("style", "--text-diff-height: 16rem")
                .child(el),
        )
    } else {
        snippet_in(framework, &[], el)
    };

    let shown = match framework {
        Framework::Yew023 => html! {
            <TextDiff old={old.map(AttrValue::from)} new={new.map(AttrValue::from)}
                context={*context} {max_lines} label={label} testid="text-diff" />
        },
        Framework::Leptos08 => {
            let state = Shown {
                sample: *sample,
                context: *context,
            };
            html! {
                <Island<Shown, ()> {state} on_event={Callback::noop()}
                    view={leptos::text_diff as fn(_, _) -> _} />
            }
        }
    };
    let style = fixed.then_some("--text-diff-height: 16rem");

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `TextDiff` to show one file's changes as a unified diff, like \
                   `git diff`: give it the file's `old` and `new` text, `None` for a file that \
                   did not exist or is gone, and it computes the hunks itself, with line numbers \
                   on both sides, `+` and `-` marks that read without colour, and the unchanged \
                   lines between hunks counted rather than shown. `context` sets how many \
                   unchanged lines surround a change. Binary text, or text over `max_bytes` or \
                   `max_lines`, says so in one line instead. The box scrolls within its height, \
                   long lines sideways; set `--text-diff-height` to keep one height as the diff \
                   changes, so nothing around it moves. Available behind the opt-in `diff` Cargo \
                   feature.") }
            </p>
            <Demo {controls} {code}>
                <div {style}>{ shown }</div>
                <span class={class::CONTROL_LABEL}>
                    { format!("text_diff() → \"{}\"", text_diff().to_string()) }
                </span>
            </Demo>
        </Stack>
    }
}
