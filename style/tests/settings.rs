//! sockel's mixins and settings: what each emits, by default and configured.

mod support;

use support::{Sockel, cargo_features, declarations};

fn all() -> Sockel {
    Sockel::features(cargo_features().into_keys().collect())
}

/// An app's `@use "pkg:sockel-style" with (…)`, every feature on.
#[derive(Default)]
struct Config {
    with: Vec<(String, String)>,
    omit: Vec<String>,
}

struct Built {
    css: String,
}

fn sockel() -> Config {
    Config::default()
}

impl Config {
    fn with(mut self, name: &str, value: &str) -> Self {
        self.with.push((name.to_owned(), value.to_owned()));
        self
    }

    fn omit<'a>(mut self, parts: impl IntoIterator<Item = &'a str>) -> Self {
        self.omit
            .extend(parts.into_iter().map(|part| format!("\"{part}\"")));
        self
    }

    fn build(&self) -> Result<Built, sasso::Error> {
        let mut with: Vec<_> = self
            .with
            .iter()
            .map(|(name, value)| format!("${name}: {value}"))
            .collect();
        if !self.omit.is_empty() {
            with.push(format!("$omit: ({},)", self.omit.join(", ")));
        }
        let source = if with.is_empty() {
            "@use \"pkg:sockel-style\" as p;\n".to_owned()
        } else {
            format!(
                "@use \"pkg:sockel-style\" as p with ({});\n",
                with.join(", ")
            )
        };
        Ok(Built {
            css: all().compile(&source)?,
        })
    }
}

fn compile_probe(probe: &str) -> Result<String, sasso::Error> {
    all().compile(&format!("@use \"pkg:sockel-style\" as p;\n{probe}"))
}

#[test]
fn the_jitter_mixins_emit_their_rules() {
    let css = compile_probe(
        ".x-ring { @include p.focus-ring; }\n\
         .x-border { @include p.reserved-border; }\n\
         .x-numeric { @include p.numeric; }\n\
         .x-scroll { @include p.scroll-area; }\n\
         .x-truncate { @include p.truncate; }\n\
         .x-clamp { @include p.clamp(3); }\n\
         .x-hidden { @include p.visually-hidden; }\n\
         .x-phone { @include p.phone-only; }\n\
         .x-desktop { @include p.desktop-only; }\n\
         .x-bg { @include p.current; }\n\
         .x-color { @include p.current(color); }\n\
         .x-line { @include p.current(underline); }\n",
    )
    .unwrap();
    let probe = &css[css.find(".x-ring").unwrap()..];

    assert_eq!(
        declarations(probe, ".x-ring:focus-visible"),
        [
            "outline: var(--focus-ring-width) solid var(--focus-ring-color)",
            "outline-offset: var(--focus-ring-offset)"
        ]
    );
    assert_eq!(
        declarations(probe, ".x-border"),
        ["border: var(--space-px) solid transparent"]
    );
    assert_eq!(
        declarations(probe, ".x-numeric"),
        ["font-variant-numeric: tabular-nums"]
    );
    assert!(declarations(probe, ".x-scroll").contains(&"scrollbar-gutter: stable".to_owned()));
    assert!(declarations(probe, ".x-scroll").contains(&"overflow: auto".to_owned()));
    // Contained only through the scroll timelines, never on a box that fits.
    assert!(!probe.contains("overscroll-behavior: contain"));
    assert!(probe.contains("animation-timeline: scroll(self x), scroll(self y);"));
    // Never finishing at the scroll's end, which would hold it once it fits.
    assert!(probe.contains("animation-range-end: 101%;"));
    assert!(css.contains("@keyframes sockel-contain-x"));
    assert!(css.contains("@keyframes sockel-contain-y"));
    assert!(declarations(probe, ".x-truncate").contains(&"text-overflow: ellipsis".to_owned()));
    assert!(declarations(probe, ".x-clamp").contains(&"-webkit-line-clamp: 3".to_owned()));
    assert!(declarations(probe, ".x-hidden").contains(&"clip-path: inset(50%)".to_owned()));
    assert!(probe.contains("@media (width >= 40rem) {\n  .x-phone {\n    display: none;"));
    assert!(probe.contains("@media (width < 40rem) {\n  .x-desktop {\n    display: none;"));
    let current = "[aria-current]:not([aria-current=false]), ";
    let also = "[aria-checked=true], .x-bg[aria-pressed=true]";
    assert_eq!(
        declarations(
            probe,
            &format!(".x-bg{current}.x-bg[aria-selected=true], .x-bg{also}")
        ),
        ["background: var(--accent)", "color: var(--on-accent)"]
    );
    assert_eq!(
        declarations(
            probe,
            &format!(
                ".x-color{current}.x-color[aria-selected=true], .x-color[aria-checked=true], .x-color[aria-pressed=true]"
            )
        ),
        ["color: var(--accent)"]
    );
    assert!(
        !probe.contains("font-weight"),
        "a current item keeps its weight"
    );
    assert!(compile_probe(".x { @include p.current(bold); }").is_err());
}

#[test]
fn the_recipe_mixins_are_their_classes_rules() {
    let css = compile_probe(
        ".x-stack { @include p.stack; }\n\
         .x-cluster { @include p.cluster; }\n\
         .x-line { @include p.cluster($wrap: false); }\n\
         .x-card { @include p.card; }\n\
         .x-field { @include p.field; }\n\
         .x-label { @include p.field-label; }\n\
         .x-button { @include p.button; }\n\
         .x-input { @include p.input; }\n\
         .x-primary { @include p.button(primary); }\n",
    )
    .unwrap();
    let (sockel, probe) = css.split_at(css.find(".x-stack").unwrap());
    for (probe_rule, class) in [
        (".x-stack", ".sockel-stack"),
        (".x-cluster", ".sockel-cluster"),
        (".x-card", ".sockel-card"),
        (".x-field", ".sockel-field"),
        (".x-label", ".sockel-field-label"),
        (".x-button", ".sockel-button"),
        (".x-input", ".sockel-input"),
        (".x-button:hover", ".sockel-button:hover"),
        (
            ".x-button:disabled, .x-button[aria-disabled=true]",
            ".sockel-button:disabled, .sockel-button[aria-disabled=true]",
        ),
    ] {
        assert_eq!(
            declarations(probe, probe_rule),
            declarations(sockel, class),
            "{class}"
        );
    }
    assert!(declarations(probe, ".x-line").contains(&"flex-wrap: nowrap".to_owned()));
    let primary = declarations(probe, ".x-primary");
    assert!(primary.contains(&"--button-fill: var(--accent)".to_owned()));
    assert!(primary.contains(&"--button-height: var(--control-height)".to_owned()));
    assert!(primary.contains(&"height: var(--button-height)".to_owned()));
    assert!(compile_probe(".x { @include p.button(loud); }").is_err());
}

#[test]
fn the_colour_contract_defaults_and_configures() {
    let plain = sockel().build().unwrap();
    let root = declarations(&plain.css, ":root");
    for token in [
        "--danger: color-mix(in srgb, #d92d20 70%, var(--text))",
        "--on-accent: var(--bg)",
        "--surface-raised: var(--surface)",
        "--field-border: var(--border)",
        "--field-bg: var(--surface)",
        "--card-border: var(--border)",
        "--card-border-width: var(--space-px)",
        "--band-chrome-ground: var(--surface)",
        "--band-search-text: var(--text-sm)",
        "--action-overlay-radius: var(--radius-sm)",
        "--action-overlay-padding: var(--space-3) var(--space-2)",
        "--panel-border: var(--border)",
        "--panel-tint-text: var(--text)",
        "--menu-item-icon-ink: currentColor",
        "--focus-ring-color: var(--accent)",
    ] {
        assert!(root.iter().any(|line| line == token), "{token} in {root:?}");
    }
    for token in [
        "--success",
        "--warning",
        "--scrim",
        "--layer-sticky",
        "--layer-overlay",
        "--layer-toast",
        "--layer-tooltip",
    ] {
        assert!(
            root.iter()
                .any(|line| line.starts_with(&format!("{token}: "))),
            "{token}"
        );
    }
    let tuned = sockel().with("danger", "#c00").build().unwrap();
    assert!(declarations(&tuned.css, ":root").contains(&"--danger: #c00".to_owned()));
}

#[test]
fn a_button_takes_its_padding_and_primary_weight_from_settings() {
    let plain = sockel().build().unwrap();
    assert!(
        declarations(&plain.css, ".sockel-button")
            .contains(&"padding-inline: var(--button-pad-x, var(--space-3))".to_owned())
    );
    assert!(
        !declarations(&plain.css, ".sockel-button.sockel-primary")
            .iter()
            .any(|line| line.starts_with("font-weight"))
    );
    let tuned = sockel()
        .with("button-padding", "var(--space-4)")
        .with("button-padding-small", "var(--space-3)")
        .with("button-primary-weight", "600")
        .build()
        .unwrap();
    assert!(
        declarations(&tuned.css, ".sockel-button")
            .contains(&"padding-inline: var(--button-pad-x, var(--space-4))".to_owned())
    );
    assert!(
        declarations(&tuned.css, ".sockel-button.sockel-small")
            .contains(&"padding-inline: var(--button-pad-x, var(--space-3))".to_owned())
    );
    assert!(
        declarations(&tuned.css, ".sockel-button.sockel-primary")
            .contains(&"font-weight: 600".to_owned())
    );
}

#[test]
fn a_dialog_takes_its_padding_body_gap_and_shadow_from_settings() {
    let plain = sockel().build().unwrap();
    assert!(
        declarations(&plain.css, ".sockel-dialog")
            .contains(&"--dialog-pad: var(--space-5)".to_owned())
    );
    assert!(
        declarations(&plain.css, ".sockel-dialog")
            .contains(&"box-shadow: var(--shadow-3, var(--shadow-2, var(--shadow-1)))".to_owned())
    );
    let body_gap = |css: &str| {
        css.match_indices(".sockel-dialog-body {")
            .flat_map(|(at, _)| declarations(&css[at..], ".sockel-dialog-body"))
            .find(|line| line.starts_with("gap"))
    };
    assert_eq!(body_gap(&plain.css), None);
    let tuned = sockel()
        .with("dialog-padding", "var(--space-6)")
        .with("dialog-padding-phone", "var(--space-4)")
        .with("dialog-body-gap", "var(--space-4)")
        .with("dialog-shadow", "var(--shadow-2)")
        .build()
        .unwrap();
    assert!(
        declarations(&tuned.css, ".sockel-dialog")
            .contains(&"--dialog-pad: var(--space-6)".to_owned())
    );
    assert!(
        declarations(&tuned.css, ".sockel-dialog.sockel-sheet")
            .contains(&"--dialog-pad: var(--space-4)".to_owned())
    );
    assert_eq!(body_gap(&tuned.css).as_deref(), Some("gap: var(--space-4)"));
    assert!(
        declarations(&tuned.css, ".sockel-dialog")
            .contains(&"box-shadow: var(--shadow-2)".to_owned())
    );
}

#[test]
fn a_dialog_head_and_body_take_their_padding_rule_and_title_from_settings() {
    let plain = sockel().build().unwrap();
    let head = declarations(&plain.css, ".sockel-dialog-head");
    assert!(
        head.contains(&"padding: var(--space-3) var(--space-3) 0 var(--dialog-pad)".to_owned())
    );
    assert!(head.contains(&"flex-wrap: nowrap".to_owned()));
    assert!(
        !head
            .iter()
            .any(|l| l.starts_with("border-bottom") || l.starts_with("--section-title-size"))
    );
    assert!(
        !plain
            .css
            .contains(".sockel-dialog-head > .sockel-head-heading > .sockel-section-head-title")
    );
    let tuned = sockel()
        .with("dialog-head-padding", "var(--space-3) var(--space-4)")
        .with("dialog-head-rule", "1px solid var(--border)")
        .with("dialog-body-padding", "0")
        .with("dialog-title-size", "var(--text-sm)")
        .with("dialog-title-weight", "500")
        .build()
        .unwrap();
    let head = declarations(&tuned.css, ".sockel-dialog-head");
    assert!(head.contains(&"padding: var(--space-3) var(--space-4)".to_owned()));
    assert!(head.contains(&"border-bottom: 1px solid var(--border)".to_owned()));
    assert!(head.contains(&"--section-title-size: var(--text-sm)".to_owned()));
    assert!(declarations(&tuned.css, ".sockel-dialog-body").contains(&"padding: 0".to_owned()));
    assert!(
        declarations(
            &tuned.css,
            ".sockel-dialog-head > .sockel-head-heading > .sockel-section-head-title"
        )
        .contains(&"font-weight: 500".to_owned())
    );
}

#[test]
fn a_menu_and_its_rows_take_their_look_from_settings() {
    let plain = sockel().build().unwrap();
    let menu = declarations(&plain.css, ".sockel-menu");
    assert!(menu.contains(&"background: var(--surface-raised)".to_owned()));
    assert!(!menu.iter().any(|l| l.starts_with("font-size")));
    let tuned = sockel()
        .with("menu-edge", "var(--edge)")
        .with("menu-ground", "var(--ground)")
        .with("menu-shadow", "var(--lift)")
        .with("menu-padding", "6px")
        .with("menu-text", "13px")
        .with("menu-item-height", "28px")
        .with("menu-item-padding", "0 8px")
        .with("menu-item-gap", "8px")
        .with("menu-item-radius", "4px")
        .with("menu-item-hover-fill", "var(--hover)")
        .build()
        .unwrap();
    let menu = declarations(&tuned.css, ".sockel-menu");
    for line in [
        "border-color: var(--edge)",
        "padding: 6px",
        "background: var(--ground)",
        "box-shadow: var(--lift)",
        "font-size: 13px",
    ] {
        assert!(menu.contains(&line.to_owned()), "{line} in {menu:?}");
    }
    let item = declarations(&tuned.css, ".sockel-menu-item");
    for line in [
        "gap: 8px",
        "min-height: 28px",
        "padding: 0 8px",
        "border-radius: 4px",
    ] {
        assert!(item.contains(&line.to_owned()), "{line} in {item:?}");
    }
    assert!(tuned.css.contains("background: var(--hover)"));
}

#[test]
fn a_menu_separator_heading_and_note_take_their_look_from_settings() {
    let plain = sockel().build().unwrap();
    let note = declarations(&plain.css, ".sockel-menu-note");
    assert_eq!(note.iter().filter(|l| l.starts_with("padding")).count(), 1);
    let tuned = sockel()
        .with("menu-separator-margin", "2px")
        .with("menu-separator-edge", "var(--rule)")
        .with("menu-heading-padding", "8px 12px 2px")
        .with("menu-heading-text", "11px")
        .with("menu-heading-ink", "var(--label)")
        .with("menu-heading-weight", "700")
        .with("menu-note-padding", "4px 12px")
        .with("menu-note-text", "12px")
        .with("menu-note-ink", "var(--hint)")
        .build()
        .unwrap();
    for (selector, lines) in [
        (
            ".sockel-menu-separator",
            &["margin-block: 2px", "border-top-color: var(--rule)"][..],
        ),
        (
            ".sockel-menu-heading",
            &[
                "padding: 8px 12px 2px",
                "font-size: 11px",
                "color: var(--label)",
                "font-weight: 700",
            ],
        ),
        (
            ".sockel-menu-note",
            &["padding: 4px 12px", "font-size: 12px", "color: var(--hint)"],
        ),
    ] {
        let found = declarations(&tuned.css, selector);
        for line in lines {
            assert!(found.contains(&line.to_string()), "{line} in {found:?}");
        }
    }
}

#[test]
fn a_pager_takes_its_look_from_settings() {
    let tuned = sockel()
        .with("pager-gap", "2px")
        .with("pager-button-radius", "999px")
        .with("pager-button-ink", "var(--muted)")
        .with("pager-button-text", "14px")
        .with("pager-button-hover-fill", "var(--hover)")
        .with("pager-button-hover-ink", "var(--text)")
        .with("pager-current-fill", "var(--chosen)")
        .with("pager-current-ink", "var(--on-chosen)")
        .with("pager-step-ink", "var(--text)")
        .with("pager-phone-height", "44px")
        .build()
        .unwrap();
    assert!(declarations(&tuned.css, ".sockel-pager").contains(&"gap: 2px".to_owned()));
    let button = declarations(&tuned.css, ".sockel-pager-button");
    for line in [
        "border-radius: 999px",
        "color: var(--muted)",
        "font-size: 14px",
    ] {
        assert!(button.contains(&line.to_owned()), "{line} in {button:?}");
    }
    let hover = declarations(
        &tuned.css,
        ".sockel-pager-button:hover:not(:disabled, [aria-disabled=true])",
    );
    assert!(
        hover.contains(&"color: var(--text)".to_owned()),
        "{hover:?}"
    );
    assert!(tuned.css.contains("background: var(--chosen)"));
    assert!(tuned.css.contains("--control-height: 44px"));
    let mark = declarations(&tuned.css, ".sockel-pager-mark");
    assert!(mark.contains(&"color: var(--text)".to_owned()), "{mark:?}");
}

#[test]
fn a_skeleton_takes_its_look_from_settings() {
    let plain = sockel().build().unwrap();
    assert!(
        !declarations(&plain.css, ".sockel-skeleton")
            .iter()
            .any(|l| l.starts_with("box-shadow"))
    );
    let tuned = sockel()
        .with("skeleton-fill", "var(--glass)")
        .with("skeleton-edge", "var(--soft)")
        .with("skeleton-radius", "0")
        .with("skeleton-line-height", "24px")
        .with("skeleton-line-inset", "0")
        .with("skeleton-phone-height", "44px")
        .build()
        .unwrap();
    let block = declarations(&tuned.css, ".sockel-skeleton");
    for line in [
        "border-radius: 0",
        "background-color: var(--glass)",
        "box-shadow: inset 0 0 0 1px var(--soft)",
    ] {
        assert!(block.contains(&line.to_owned()), "{line} in {block:?}");
    }
    let line = declarations(&tuned.css, ".sockel-skeleton.sockel-line");
    for decl in ["--skeleton-height: 24px", "--skeleton-inset: 0"] {
        assert!(line.contains(&decl.to_owned()), "{decl} in {line:?}");
    }
    assert!(tuned.css.contains("--skeleton-height: 44px"));
}

#[test]
fn a_pick_row_takes_its_look_from_settings() {
    let tuned = sockel()
        .with("pick-row-height", "36px")
        .with("pick-row-padding", "0 6px")
        .with("pick-row-gap", "8px")
        .with("pick-row-radius", "8px")
        .with("pick-row-text", "13px")
        .with("pick-row-hover-fill", "var(--hover)")
        .with("pick-row-detail-ink", "var(--hint)")
        .with("pick-row-detail-text", "11px")
        .build()
        .unwrap();
    let row = declarations(&tuned.css, ".sockel-pick-row");
    for line in [
        "gap: 8px",
        "min-height: 36px",
        "padding: 0 6px",
        "border-radius: 8px",
        "font-size: 13px",
    ] {
        assert!(row.contains(&line.to_owned()), "{line} in {row:?}");
    }
    assert!(tuned.css.contains("--pick-fill: var(--hover)"));
    let detail = declarations(&tuned.css, ".sockel-pick-row-detail");
    for line in ["color: var(--hint)", "font-size: 11px"] {
        assert!(detail.contains(&line.to_owned()), "{line} in {detail:?}");
    }
}

#[test]
fn a_selection_bar_takes_its_look_from_settings() {
    let plain = sockel().build().unwrap();
    let bar = declarations(&plain.css, ".sockel-selection-bar");
    assert!(bar.contains(&"border-top: var(--space-px) solid var(--border)".to_owned()));
    assert!(!bar.iter().any(|l| l.starts_with("background")));
    let tuned = sockel()
        .with("selection-bar-ground", "var(--tint)")
        .with("selection-bar-rule", "none")
        .with("selection-bar-padding", "3px")
        .with("selection-bar-min-height", "0")
        .with("selection-bar-radius", "8px")
        .with("selection-bar-margin", "0 0 4px")
        .with("selection-bar-text", "13px")
        .with("selection-bar-inset-margin", "0 6px 6px")
        .with("selection-bar-count-ink", "var(--ink)")
        .with("selection-bar-count-weight", "500")
        .with("selection-bar-count-padding", "10px")
        .build()
        .unwrap();
    let bar = declarations(&tuned.css, ".sockel-selection-bar");
    for line in [
        "min-height: 0",
        "margin: 0 0 4px",
        "padding: 3px",
        "border-top: none",
        "border-radius: 8px",
        "background: var(--tint)",
        "font-size: 13px",
    ] {
        assert!(bar.contains(&line.to_owned()), "{line} in {bar:?}");
    }
    assert!(tuned.css.contains("margin: 0 6px 6px"));
    let count = declarations(&tuned.css, ".sockel-selection-bar-count");
    for line in [
        "padding-inline-start: 10px",
        "color: var(--ink)",
        "font-weight: 500",
    ] {
        assert!(count.contains(&line.to_owned()), "{line} in {count:?}");
    }
}

#[test]
fn a_menu_rows_edge_is_a_border_unless_set() {
    // The focus rule of its own, not the one it shares with hover.
    let focus_of = |css: &str| {
        let at = css.find("\n.sockel-menu-item:focus-visible {").unwrap();
        declarations(&css[at..], ".sockel-menu-item:focus-visible")
    };
    let plain = sockel().build().unwrap();
    let focus = focus_of(&plain.css);
    assert!(focus.contains(&"outline: none".to_owned()), "{focus:?}");
    let row = declarations(&plain.css, ".sockel-menu-item");
    assert!(!row.contains(&"border-width: 0".to_owned()));
    let tuned = sockel().with("menu-item-edge", "outline").build().unwrap();
    let row = declarations(&tuned.css, ".sockel-menu-item");
    assert!(row.contains(&"border-width: 0".to_owned()), "{row:?}");
    let focus = focus_of(&tuned.css);
    assert!(
        focus.contains(&"outline-offset: calc(-1 * var(--space-px))".to_owned()),
        "{focus:?}"
    );
}

#[test]
fn a_buttons_line_height_is_a_setting() {
    let plain = sockel().build().unwrap();
    let base = declarations(&plain.css, ".sockel-button");
    assert!(base.contains(&"line-height: 1".to_owned()));
    let tuned = sockel()
        .with("button-line-height", "inherit")
        .build()
        .unwrap();
    let base = declarations(&tuned.css, ".sockel-button");
    assert!(
        base.contains(&"line-height: inherit".to_owned()),
        "{base:?}"
    );
}

#[test]
fn a_switch_takes_its_fill_thumb_and_inset_from_settings() {
    let plain = sockel().build().unwrap();
    let switch = declarations(&plain.css, ".sockel-switch");
    assert!(switch.contains(&"--switch-fill: var(--surface)".to_owned()));
    let track = declarations(&plain.css, ".sockel-switch-track");
    assert!(track.contains(&"padding: var(--space-px)".to_owned()));
    let tuned = sockel()
        .with("switch-fill", "var(--sunken)")
        .with("switch-on-thumb", "#fff")
        .with("switch-thumb-inset", "3px")
        .build()
        .unwrap();
    let switch = declarations(&tuned.css, ".sockel-switch");
    assert!(
        switch.contains(&"--switch-fill: var(--sunken)".to_owned()),
        "{switch:?}"
    );
    assert!(tuned.css.contains("--switch-thumb: #fff"));
    let track = declarations(&tuned.css, ".sockel-switch-track");
    assert!(
        track.contains(&"padding: calc(3px - var(--space-px))".to_owned()),
        "{track:?}"
    );
    let thumb = declarations(&tuned.css, ".sockel-switch-thumb");
    assert!(
        thumb.contains(&"width: calc(var(--switch-height) - 2 * 3px)".to_owned()),
        "{thumb:?}"
    );
}

#[test]
fn a_selection_bar_count_wraps_only_when_set() {
    let plain = sockel().build().unwrap();
    let count = declarations(&plain.css, ".sockel-selection-bar-count");
    assert!(count.contains(&"white-space: nowrap".to_owned()));
    let tuned = sockel()
        .with("selection-bar-count-wrap", "true")
        .build()
        .unwrap();
    let count = declarations(&tuned.css, ".sockel-selection-bar-count");
    for line in ["flex: 1 1 0", "white-space: normal", "overflow: visible"] {
        assert!(count.contains(&line.to_owned()), "{line} in {count:?}");
    }
}

#[test]
fn only_a_sticky_table_keeps_its_scrollbar_room_and_paints_its_head() {
    let css = sockel().build().unwrap().css;
    let wrap = declarations(&css, ".sockel-table-wrap");
    assert!(wrap.contains(&"overflow: auto".to_owned()), "{wrap:?}");
    assert!(
        !wrap.iter().any(|d| d.starts_with("scrollbar-gutter")),
        "{wrap:?}"
    );
    let sticky = declarations(&css, ".sockel-table-wrap.sockel-sticky");
    assert!(
        sticky.contains(&"scrollbar-gutter: stable".to_owned()),
        "{sticky:?}"
    );

    // The last background of a rule is the one that holds.
    let background = |selector: &str| {
        declarations(&css, selector)
            .into_iter()
            .rfind(|d| d.starts_with("background:"))
    };
    let transparent = Some("background: transparent".to_owned());
    assert_eq!(background(".sockel-table-head-cell"), transparent);
    assert_eq!(background(".sockel-sort-header"), transparent);
    assert_eq!(
        background(".sockel-table-wrap.sockel-sticky .sockel-sort-header"),
        Some("background: var(--surface)".to_owned())
    );
    // Framed outranks sticky (one more class), so its band holds on both.
    assert_eq!(
        background(".sockel-table-frame.sockel-framed .sockel-table-wrap .sockel-sort-header"),
        Some(
            "background: linear-gradient(color-mix(in srgb, var(--text) 3%, transparent) 0 0), var(--surface)"
                .to_owned()
        )
    );
    for head in [".sockel-table-head-cell", ".sockel-sort-header"] {
        assert!(css.contains(&format!(".sockel-table-wrap.sockel-sticky {head}")));
        assert!(css.contains(&format!(
            ".sockel-table-frame.sockel-framed .sockel-table-wrap {head}"
        )));
    }
}

#[test]
fn a_table_takes_its_head_and_rows_from_settings() {
    let tuned = sockel()
        .with("table-head-fill", "transparent")
        .with("table-head-text", "12px")
        .with("table-head-weight", "500")
        .with("table-head-ink", "var(--text)")
        .with("table-head-transform", "uppercase")
        .with("table-head-height", "40px")
        .with("table-row-height", "48px")
        .with("table-row-hover-fill", "var(--hover)")
        .build()
        .unwrap();
    let head = declarations(&tuned.css, ".sockel-table-head-cell");
    for line in [
        "height: 40px",
        "color: var(--text)",
        "font-size: 12px",
        "font-weight: 500",
        "text-transform: uppercase",
    ] {
        assert!(head.contains(&line.to_owned()), "{line} in {head:?}");
    }
    let cell = declarations(&tuned.css, ".sockel-table-cell");
    assert!(cell.contains(&"height: 48px".to_owned()), "{cell:?}");
    assert!(
        tuned
            .css
            .contains("linear-gradient(transparent 0 0), var(--surface)")
    );
    let hover = declarations(
        &tuned.css,
        ".sockel-table-row:hover, .sockel-table-row:focus-within",
    );
    assert!(
        hover.contains(&"background: var(--hover)".to_owned()),
        "{hover:?}"
    );

    // A row list takes a table row's height and hover unless set.
    let item = declarations(&tuned.css, ".sockel-row-list-item");
    assert!(item.contains(&"min-height: 48px".to_owned()), "{item:?}");
    assert!(tuned.css.contains("--overlay-tint: var(--hover)"));

    let plain = sockel().build().unwrap().css;
    let head = declarations(&plain, ".sockel-table-head-cell");
    assert!(
        !head.iter().any(|d| d.starts_with("text-transform")),
        "{head:?}"
    );
}

/// Asserts that `modifier`'s rule for a card's cell holds over the stacked
/// cells' rule: as specific (four classes, `:where` adding none) and later.
fn outranks_stacked(css: &str, modifier: &str, declaration: &str) {
    let stacked = ".sockel-table.sockel-cards.sockel-stacked \
        .sockel-table-cell:where(:not(:first-child, .sockel-actions)) {";
    let cell = format!(".sockel-table.sockel-cards .sockel-table-cell{modifier}");
    assert_eq!(css.matches(".sockel-cards.sockel-stacked").count(), 1);
    assert_eq!(declarations(css, &cell), [declaration]);
    assert!(css.find(stacked).unwrap() < css.find(&format!("{cell} {{")).unwrap());
}

#[test]
fn a_stacked_card_leaves_its_empty_cells_out() {
    let css = sockel().build().unwrap().css;
    outranks_stacked(&css, ":empty", "display: none");
}

#[test]
fn a_stacked_card_gives_a_full_cell_its_whole_line() {
    let css = sockel().build().unwrap().css;
    outranks_stacked(&css, ".sockel-full", "flex-basis: 100%");
}

#[test]
fn a_count_takes_its_ink_and_fills_from_settings() {
    let plain = sockel().build().unwrap().css;
    let count = declarations(&plain, ".sockel-count");
    for line in [
        "background: color-mix(in srgb, var(--text) 9%, transparent)",
        "color: color-mix(in srgb, var(--muted) 70%, var(--text))",
    ] {
        assert!(count.contains(&line.to_owned()), "{line} in {count:?}");
    }
    // A zero count dims its fill, not its text.
    let zero = declarations(&plain, ".sockel-count.sockel-zero");
    assert!(!zero.iter().any(|d| d.starts_with("opacity")), "{zero:?}");
    let tuned = sockel()
        .with("count-ink", "var(--ink)")
        .with("count-fill", "var(--tint)")
        .with("count-zero-fill", "transparent")
        .build()
        .unwrap()
        .css;
    let count = declarations(&tuned, ".sockel-count");
    for line in ["background: var(--tint)", "color: var(--ink)"] {
        assert!(count.contains(&line.to_owned()), "{line} in {count:?}");
    }
    let zero = declarations(&tuned, ".sockel-count.sockel-zero");
    assert!(
        zero.contains(&"background: transparent".to_owned()),
        "{zero:?}"
    );
}

#[test]
fn a_tinted_badge_takes_its_edge_and_ink_from_settings() {
    let selector = ".sockel-badge.sockel-accent:not(.sockel-solid), .sockel-badge.sockel-success:not(.sockel-solid), .sockel-badge.sockel-warning:not(.sockel-solid), .sockel-badge.sockel-danger:not(.sockel-solid)";
    let tinted = sockel().with("badge-tint", "12%").build().unwrap().css;
    let badge = declarations(&tinted, selector);
    for line in [
        "border-color: color-mix(in srgb, var(--tone) 45%, transparent)",
        "color: color-mix(in srgb, var(--tone) 70%, var(--text))",
    ] {
        assert!(badge.contains(&line.to_owned()), "{line} in {badge:?}");
    }
    let accent = declarations(&tinted, ".sockel-badge.sockel-accent:not(.sockel-solid)");
    assert!(
        accent.contains(&"color: var(--accent-ink, var(--accent))".to_owned()),
        "{accent:?}"
    );

    let edgeless = sockel()
        .with("badge-tint", "12%")
        .with("badge-edge", "none")
        .build()
        .unwrap()
        .css;
    let badge = declarations(&edgeless, selector);
    assert!(
        badge.contains(&"border-color: transparent".to_owned()),
        "{badge:?}"
    );
}

#[test]
fn a_neutral_badge_is_tinted_by_its_own_setting() {
    let fill = "background: color-mix(in srgb, var(--tone) 10%, transparent)".to_owned();
    let soft = sockel()
        .with("badge-tint", "12%")
        .with("badge-neutral-tint", "10%")
        .with("badge-edge", "none")
        .build()
        .unwrap()
        .css;
    let badge = declarations(&soft, ".sockel-badge");
    for line in [
        fill.as_str(),
        "border-color: transparent",
        "color: color-mix(in srgb, var(--tone) 70%, var(--text))",
    ] {
        assert!(badge.contains(&line.to_owned()), "{line} in {badge:?}");
    }
    let unset = declarations(&soft, ".sockel-badge.sockel-unset:not(.sockel-solid)");
    for line in ["border-color: var(--border)", "background: transparent"] {
        assert!(unset.contains(&line.to_owned()), "{line} in {unset:?}");
    }

    // Without `$badge-neutral-tint` a neutral badge keeps its outline.
    let toned = sockel().with("badge-tint", "12%").build().unwrap().css;
    let badge = declarations(&toned, ".sockel-badge");
    assert!(
        !badge.iter().any(|d| d.starts_with("background")),
        "{badge:?}"
    );
}

#[test]
fn a_head_title_takes_its_weight_and_tracking_from_settings() {
    let tuned = sockel()
        .with("page-title-weight", "650")
        .with("page-title-tracking", "-0.022em")
        .with("section-title-weight", "600")
        .with("section-title-tracking", "-0.01em")
        .build()
        .unwrap();
    let page = declarations(&tuned.css, ".sockel-page-head-title");
    for line in ["font-weight: 650", "letter-spacing: -0.022em"] {
        assert!(page.contains(&line.to_owned()), "{line} in {page:?}");
    }
    let section = declarations(&tuned.css, ".sockel-section-head-title");
    for line in ["font-weight: 600", "letter-spacing: -0.01em"] {
        assert!(section.contains(&line.to_owned()), "{line} in {section:?}");
    }
    // A label head keeps its own spacing.
    let label = declarations(
        &tuned.css,
        ".sockel-section-head.sockel-label > .sockel-head-heading > .sockel-section-head-title",
    );
    assert!(
        label.contains(&"letter-spacing: inherit".to_owned()),
        "{label:?}"
    );

    let plain = sockel().build().unwrap().css;
    let page = declarations(&plain, ".sockel-page-head-title");
    assert!(
        !page.iter().any(|d| d.starts_with("letter-spacing")),
        "{page:?}"
    );
}

#[test]
fn a_menu_keeps_its_scrollbar_room_unless_set() {
    let plain = sockel().build().unwrap();
    let menu = declarations(&plain.css, ".sockel-menu");
    assert!(menu.contains(&"scrollbar-gutter: stable".to_owned()));
    assert!(!menu.contains(&"scrollbar-gutter: auto".to_owned()));
    let tuned = sockel().with("menu-scroll-gutter", "auto").build().unwrap();
    let menu = declarations(&tuned.css, ".sockel-menu");
    assert!(
        menu.contains(&"scrollbar-gutter: auto".to_owned()),
        "{menu:?}"
    );
}

#[test]
fn a_button_takes_its_look_and_colours_per_variant_from_settings() {
    let plain = sockel().build().unwrap();
    let base = declarations(&plain.css, ".sockel-button");
    assert!(base.contains(&"border-radius: var(--radius-inner, var(--radius-sm))".to_owned()));
    assert!(!base.iter().any(|line| line.starts_with("gap")));
    assert!(base.contains(&"transition: var(--motion-hover)".to_owned()));
    assert!(!plain.css.contains(":where(:active"));
    assert!(
        !declarations(&plain.css, ".sockel-button.sockel-danger")
            .iter()
            .any(|line| line.starts_with("--button-fill"))
    );

    let tuned = sockel()
        .with("button-radius", "3px")
        .with("button-gap", "4px")
        .with("button-transition", "background-color 80ms ease")
        .with("button-press-shade", "rgba(0, 0, 0, 0.2)")
        .with(
            "button-colours",
            "(secondary: (fill: var(--raised), hover-fill: var(--raised-high), hover-ink: var(--text-high)), danger: (edge: var(--border)))",
        )
        .build()
        .unwrap();
    let base = declarations(&tuned.css, ".sockel-button");
    for line in [
        "border-radius: 3px",
        "gap: 4px",
        "transition: background-color 80ms ease",
        "--button-fill: var(--raised)",
        "--button-hover-fill: var(--raised-high)",
        "--button-hover-ink: var(--text-high)",
    ] {
        assert!(base.contains(&line.to_owned()), "{line} in {base:?}");
    }
    assert!(
        declarations(&tuned.css, ".sockel-button.sockel-danger")
            .contains(&"--button-edge: var(--border)".to_owned())
    );
    assert!(
        tuned
            .css
            .contains("background-image: linear-gradient(rgba(0, 0, 0, 0.2), rgba(0, 0, 0, 0.2))")
    );

    assert!(
        sockel()
            .with("button-colours", "(secondary: (glow: red))")
            .build()
            .is_err()
    );
}

#[test]
fn a_button_takes_a_shadow_only_when_a_variant_has_one() {
    let plain = sockel().build().unwrap();
    assert!(!plain.css.contains("--button-shadow"));

    let tuned = sockel()
        .with(
            "button-colours",
            "(secondary: (shadow: var(--shadow-1), hover-shadow: var(--shadow-2)), primary: (shadow: none))",
        )
        .build()
        .unwrap();
    let base = declarations(&tuned.css, ".sockel-button");
    for line in [
        "--button-shadow: var(--shadow-1)",
        "--button-hover-shadow: var(--shadow-2)",
        "box-shadow: var(--button-shadow, none)",
    ] {
        assert!(base.contains(&line.to_owned()), "{line} in {base:?}");
    }
    assert!(
        tuned
            .css
            .contains("box-shadow: var(--button-hover-shadow, var(--button-shadow, none))")
    );
    assert!(
        declarations(&tuned.css, ".sockel-button.sockel-primary")
            .contains(&"--button-shadow: none".to_owned())
    );
}

#[test]
fn a_scrim_blurs_what_lies_behind_it_when_set() {
    let plain = sockel().build().unwrap();
    assert!(!plain.css.contains("backdrop-filter"));

    let tuned = sockel().with("scrim-blur", "2px").build().unwrap();
    assert!(
        declarations(&tuned.css, ".sockel-dialog-layer")
            .contains(&"backdrop-filter: blur(2px)".to_owned())
    );
    assert!(tuned.css.matches("backdrop-filter: blur(2px)").count() > 1);
}

#[test]
fn a_button_colour_setting_replaces_sockel_s_in_place() {
    let tuned = sockel()
        .with(
            "button-colours",
            "(danger: (fill: var(--danger-bg), edge: transparent))",
        )
        .build()
        .unwrap();
    let danger = declarations(&tuned.css, ".sockel-button.sockel-danger");
    assert_eq!(
        danger,
        [
            "--button-ink: var(--danger)",
            "--button-edge: transparent",
            "--button-hover-edge: var(--text)",
            "--button-fill: var(--danger-bg)",
        ]
    );
}

#[test]
fn omitted_parts_are_left_out() {
    let plain = sockel().build().unwrap();
    let lean = sockel()
        .omit(["layout.toolbar", "menu.context", "tokens.seam"])
        .build()
        .unwrap();
    for part in [".sockel-toolbar", ".sockel-context-target", "--seam-grip:"] {
        assert!(plain.css.contains(part), "{part}");
        assert!(!lean.css.contains(part), "{part}");
    }
    assert!(lean.css.len() < plain.css.len());
    // A name that is no part (unquoted, or not one) warns and leaves out nothing.
    assert_eq!(sockel().omit(["seam"]).build().unwrap().css, plain.css);
    assert_eq!(sockel().omit(["\"seam\""]).build().unwrap().css, plain.css);
}

#[test]
fn a_popover_takes_its_padding_and_shadow_from_settings() {
    let plain = sockel().build().unwrap();
    assert!(
        declarations(&plain.css, ".sockel-popover-body")
            .contains(&"padding: var(--space-3)".to_owned())
    );
    assert!(
        declarations(&plain.css, ".sockel-popover")
            .contains(&"box-shadow: var(--shadow-2, var(--shadow-1))".to_owned())
    );
    let tuned = sockel()
        .with("popover-padding", "var(--space-3) var(--space-4)")
        .with("popover-shadow", "var(--shadow-2)")
        .build()
        .unwrap();
    assert!(
        declarations(&tuned.css, ".sockel-popover-body")
            .contains(&"padding: var(--space-3) var(--space-4)".to_owned())
    );
    assert!(
        declarations(&tuned.css, ".sockel-popover")
            .contains(&"box-shadow: var(--shadow-2)".to_owned())
    );
}

#[test]
fn a_dialog_shares_the_overlay_level_and_its_old_variable_still_compiles() {
    let plain = sockel().build().unwrap();
    assert!(
        declarations(&plain.css, ".sockel-dialog-layer")
            .contains(&"z-index: var(--layer-overlay)".to_owned())
    );
    assert!(!plain.css.contains("--layer-dialog"));
    assert!(sockel().with("layer-dialog", "250").build().is_ok());
}

/// At a line height of 1 a label's box is shorter than its descenders.
#[test]
fn a_tight_label_is_cut_along_its_line_only() {
    let css = sockel().build().unwrap().css;
    for selector in [
        ".sockel-pill-label",
        ".sockel-button-label",
        ".sockel-chip-label",
        ".sockel-chip-text",
        ".sockel-choice-label",
        ".sockel-tab-label.sockel-stacked",
        ".sockel-nav-label",
        ".sockel-filter-picker-text",
    ] {
        let label = declarations(&css, selector);
        for line in ["overflow: clip visible", "text-overflow: ellipsis"] {
            assert!(label.contains(&line.to_owned()), "{selector}: {label:?}");
        }
    }
}

#[test]
fn a_dialog_foot_takes_its_fill_from_settings() {
    let sheet = ".sockel-dialog.sockel-sheet > .sockel-dialog-foot";
    let plain = sockel().build().unwrap().css;
    assert!(
        !declarations(&plain, ".sockel-dialog-foot")
            .iter()
            .any(|d| d.starts_with("background") || d.starts_with("border-radius"))
    );
    assert!(!plain.contains(sheet));

    // Over the sheet's bottom border too, where it has one.
    for (edge, margin) in [
        (
            "all",
            "margin-bottom: calc(-1 * (env(safe-area-inset-bottom) + var(--space-px)))",
        ),
        (
            "top",
            "margin-bottom: calc(-1 * env(safe-area-inset-bottom))",
        ),
    ] {
        let filled = sockel()
            .with("dialog-foot-fill", "var(--surface-2)")
            .with("dialog-sheet-edge", edge)
            .build()
            .unwrap()
            .css;
        assert!(
            declarations(&filled, ".sockel-dialog-foot")
                .contains(&"background: var(--surface-2)".to_owned())
        );
        assert_eq!(
            declarations(&filled, sheet),
            [
                margin,
                "border-radius: 0",
                "padding-bottom: calc(var(--space-3) + env(safe-area-inset-bottom))",
            ]
        );
    }
}

#[test]
fn a_dialog_sheet_shows_a_handle_when_asked() {
    let handle = ".sockel-dialog.sockel-sheet::before";
    let plain = sockel().build().unwrap().css;
    assert!(!plain.contains(handle));

    let css = sockel()
        .with("dialog-sheet-handle", "true")
        .build()
        .unwrap()
        .css;
    // Only below the sheet breakpoint.
    assert!(!css.contains(&format!("\n{handle}")));
    let bar = declarations(&css, handle);
    for line in ["align-self: center", "background: var(--border)"] {
        assert!(bar.contains(&line.to_owned()), "{bar:?}");
    }
}

#[test]
fn a_segmented_thumb_takes_its_fill_from_settings() {
    for thumb in ["surface", "accent"] {
        let css = sockel()
            .with("segmented-thumb", thumb)
            .with("segmented-thumb-fill", "var(--thumb)")
            .build()
            .unwrap()
            .css;
        assert!(css.contains("background: var(--segmented-fill, var(--thumb))"));
    }
}

#[test]
fn the_halo_focus_style_draws_a_soft_band_at_the_edge() {
    let plain = sockel().build().unwrap();
    let ring = [
        "outline: var(--focus-ring-width) solid var(--focus-ring-color)",
        "outline-offset: var(--focus-ring-offset)",
    ];
    assert_eq!(declarations(&plain.css, ".sockel-chip:focus-visible"), ring);
    assert!(!plain.css.contains("Highlight;\n    outline-offset"));
    let input = declarations(&plain.css, ".sockel-input:focus-visible");
    assert_eq!(input, ring);

    let halo = sockel().with("focus-ring-style", "halo").build().unwrap();
    let band = [
        "outline: 3px solid color-mix(in srgb, var(--focus-ring-color) 75%, transparent)",
        "outline-offset: 0",
    ];
    // Every control through the one mixin: buttons, chips, tabs.
    for selector in [
        ".sockel-chip:focus-visible",
        ".sockel-checkbox-input:focus-visible",
    ] {
        assert_eq!(declarations(&halo.css, selector), band, "{selector}");
    }
    assert!(halo.css.contains(
        "@media (forced-colors: active) {\n  .sockel-chip:focus-visible {\n    outline: var(--focus-ring-width) solid Highlight;\n    outline-offset: var(--focus-ring-offset);"
    ));
    // A text field's edge turns the ring's colour while focused, so its
    // halo is softer, as is the one of the box around an input.
    let soft = [
        "outline: 3px solid color-mix(in srgb, var(--focus-ring-color) var(--input-halo, 30%), transparent)",
        "outline-offset: 0",
    ];
    for selector in [
        ".sockel-input:focus-visible",
        ".sockel-textarea:focus-visible",
    ] {
        assert_eq!(declarations(&halo.css, selector), soft, "{selector}");
    }
    let mut boxed = vec!["--input-edge: var(--focus-ring-color)"];
    boxed.extend(soft);
    for selector in [
        ".sockel-input-box:focus-within",
        ".sockel-code-editor:focus-within",
    ] {
        assert_eq!(declarations(&halo.css, selector), boxed, "{selector}");
    }
    // An invalid one keeps its edge, so its halo is the full one.
    assert!(halo.css.contains(".sockel-invalid {\n  --input-halo: 75%;"));
    assert!(!plain.css.contains("--input-halo"));
    // A tab keeps its halo inside, where a scrolling strip does not clip it.
    assert!(halo.css.contains("outline-offset: calc(-1 * 3px);"));

    let tuned = sockel()
        .with("focus-ring-style", "halo")
        .with("focus-halo-width", "4px")
        .with("focus-halo-strength", "40%")
        .with("input-halo-strength", "20%")
        .with("input-focus-edge", "var(--border-strong)")
        .build()
        .unwrap();
    assert!(tuned.css.contains(
        "outline: 4px solid color-mix(in srgb, var(--focus-ring-color) 40%, transparent)"
    ));
    assert!(tuned.css.contains("var(--input-halo, 20%)"));
    assert!(
        tuned
            .css
            .contains(":focus-within {\n  --input-edge: var(--border-strong);")
    );

    assert!(sockel().with("focus-ring-style", "glow").build().is_err());
}

#[test]
fn overlays_enter_and_leave_on_the_motion_tokens_unless_left_out() {
    let plain = sockel().build().unwrap();
    for token in [
        "--motion-fast: 120ms",
        "--motion: 160ms",
        "--motion-slow: 220ms",
        "--ease-out: cubic-bezier(0.2, 0, 0, 1)",
    ] {
        assert!(plain.css.contains(token), "{token}");
    }
    // Reduced motion stops every motion the tokens time.
    assert!(plain.css.contains(
        "@media (prefers-reduced-motion: reduce) {\n  :root {\n    --motion-fast: 0s;\n    --motion: 0s;\n    --motion-slow: 0s;"
    ));
    let pop = "animation: var(--pop, sockel-pop) var(--leave-time, var(--motion)) var(--ease-out) var(--leave-way, )";
    for surface in [
        ".sockel-popover.sockel-placed",
        ".sockel-menu.sockel-placed",
    ] {
        assert!(
            declarations(&plain.css, surface).contains(&pop.to_owned()),
            "{surface}"
        );
    }
    assert!(
        declarations(&plain.css, ".sockel-leaving")
            .contains(&"--leave-way: reverse forwards".to_owned())
    );
    assert!(declarations(&plain.css, ".sockel-dialog").contains(
        &"animation: var(--pop, sockel-rise) var(--leave-time, var(--motion-slow)) var(--ease-out) var(--leave-way, )".to_owned()
    ));

    let tuned = sockel().with("motion", "200ms").build().unwrap();
    assert!(tuned.css.contains("--motion: 200ms"));

    let still = sockel().omit(["tokens.motion"]).build().unwrap();
    for gone in [
        "--motion",
        "@keyframes sockel-pop",
        "sockel-leaving",
        "animation: var(--pop",
    ] {
        assert!(!still.css.contains(gone), "{gone}");
    }
}
