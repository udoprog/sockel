mod support;

use support::{Sockel, cargo_features};

/// Every feature on, so every partial and part is in.
fn sockel() -> Sockel {
    Sockel::features(cargo_features().into_keys().collect())
}

fn compile(file: &str) -> String {
    sockel()
        .compile_file(file)
        .unwrap_or_else(|error| panic!("{file}: {error}"))
}

fn fails(file: &str) -> String {
    match sockel().compile_file(file) {
        Ok(_) => panic!("{file:?} compiled"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn defaults_compile() {
    let css = compile("scss/_index.scss");
    assert!(css.contains("--text-md: 0.875rem;"));
    assert!(css.contains("--radius-lg: 16px;"));
    assert!(css.contains("@media (width < 40rem)"));
}

#[test]
fn configured_through_index() {
    let css = compile("tests/fixtures/configured.scss");
    assert!(css.contains("--text-md: 1.0625rem;"));
    assert!(css.contains("--radius-lg: 12px;"));
    assert!(css.contains("padding: var(--space-4) var(--space-5);"));
    assert!(
        css.contains("@media (width < 42rem) {\n  .sockel-card {\n    padding: var(--space-3);")
    );
    assert!(css.contains("gap: var(--space-2);\n  min-width: 0;\n  overflow-x: auto;"));
    assert!(!css.contains("@media (width < 40rem)"));
}

#[test]
fn configured_through_tokens() {
    let css = compile("tests/fixtures/configured_tokens.scss");
    assert!(css.contains("--text-md: 1.0625rem;"));
    assert!(css.contains("--radius-lg: 12px;"));
}

#[test]
fn dialog_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains("--dialog-room: calc(100dvh - var(--dialog-top) - var(--space-4));"));
    let css = compile("tests/fixtures/dialog_centred.scss");
    assert!(css.contains(".sockel-dialog-layer {\n  align-items: center;"));
    assert!(css.contains("--dialog-room: min(85vh, 100dvh - 2 * var(--space-4));"));
    assert!(
        css.contains(
            "padding: 1rem var(--dialog-pad) var(--dialog-pad);\n  scrollbar-gutter: auto;"
        )
    );
    assert!(css.contains("--section-title-size: 1.125rem;"));
    assert!(
        css.contains("border-bottom-color: transparent;\n    border-width: var(--space-px) 0 0;")
    );
    assert!(!defaults.contains("border-width: var(--space-px) 0 0;"));
}

#[test]
fn popover_and_confirm_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(
        defaults.contains("border-radius: var(--radius-md);\n  background: var(--surface-raised);")
    );
    assert!(defaults.contains("flex-direction: column;\n  gap: var(--space-3);\n  min-width: 0;"));
    let css = compile("tests/fixtures/popover_settings.scss");
    assert!(css.contains("border-radius: 12px;\n  background: var(--surface-raised);"));
    assert!(css.contains("gap: 1rem;"));
    assert!(css.contains("scrollbar-gutter: stable;\n  scrollbar-gutter: auto;"));
    assert!(!defaults.contains("scrollbar-gutter: auto;\n  flex: 1 1 auto;"));
    // The popover keeps `stable`; only a confirm's body is given `auto`.
    assert!(defaults.contains("scrollbar-gutter: var(--popover-scroll-gutter, stable);"));
    assert!(defaults.contains("--popover-scroll-gutter: auto;"));
    assert!(css.contains("--popover-scroll-gutter: auto;"));
    let kept = compile("tests/fixtures/confirm_gutter_stable.scss");
    assert!(kept.contains("--popover-scroll-gutter: stable;"));
    assert!(
        css.contains("border-bottom-color: transparent;\n    border-width: var(--space-px) 0 0;")
    );
    assert!(css.contains(
        ".sockel-confirm-popover.sockel-compact {\n    --popover-max-width: 100vw;\n    width: max-content;"
    ));
}

#[test]
fn error_box_settings() {
    let centred = "padding-block: calc((var(--control-height) - 1lh) / 2);";
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains(centred));
    let css = compile("tests/fixtures/error_box_settings.scss");
    assert!(css.contains("padding-block: calc((var(--control-height) - 1lh) / 2) 0;"));
    assert!(!css.contains(centred));
}

#[test]
fn empty_state_settings() {
    let defaults = compile("scss/_index.scss");
    let rule = |css: &str| {
        css.split(".sockel-empty-state {")
            .nth(1)
            .and_then(|rest| rest.split('}').next())
            .expect("an empty state rule")
            .to_string()
    };
    assert!(!rule(&defaults).contains("border:"));
    let css = compile("tests/fixtures/empty_state_settings.scss");
    assert!(rule(&css).contains("border: 1px dashed gray;"));
    assert!(rule(&css).contains("border-radius: 12px;"));
    assert!(css.contains("width: 3rem;"));
    assert!(css.contains("border-radius: 50%;"));
    assert!(css.contains("color: inherit;"));
    assert!(css.contains(".sockel-empty-state.sockel-compact .sockel-empty-state-title {"));
    assert!(css.contains("font-size: 13px;"));
    assert!(css.contains("max-width: 31rem;"));
    assert!(!defaults.contains(".sockel-empty-state.sockel-compact .sockel-empty-state-title {"));
    assert!(css.contains("font-size: var(--text-lg);"));
    assert!(defaults.contains("font-size: var(--text-md);"));
}

#[test]
fn a_ghost_danger_button_has_no_edge() {
    let css = compile("scss/_index.scss");
    let rule = css
        .split(".sockel-button.sockel-ghost.sockel-danger {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("a ghost danger rule");
    assert!(rule.contains("--button-edge: transparent;"));
    assert!(rule.contains("--button-ink: var(--danger);"));
}

#[test]
fn notice_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains("min-height: calc(var(--control-height-small) + 2 * var(--space-2)"));
    assert!(defaults.contains("line-height: 1.4;"));
    let css = compile("tests/fixtures/notice_settings.scss");
    assert!(!css.contains("min-height: calc(var(--control-height-small) + 2 * var(--space-2)"));
    assert!(!css.contains("line-height: 1.4;"));
    assert!(css.contains("min-height: 0;"));
}

#[test]
fn pager_settings() {
    let defaults = compile("scss/_index.scss");
    let box_end = "\n}\n\n.sockel-pager-button {\n  min-height: 0;\n  margin: 0;";
    assert!(defaults.contains(&format!("height: var(--control-height);{box_end}")));
    let css = compile("tests/fixtures/pager_settings.scss");
    assert!(css.contains(&format!("height: 32px;{box_end}")));
    assert!(css.contains("2 * 4px"));
    assert!(css.contains("max(\n      32px,\n"));
    assert!(css.contains("padding-top: 8px;"));
    assert!(css.contains("border-color: red;"));
    assert!(css.contains("font-size: 13px;"));
}

#[test]
fn button_part_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains("min-width: var(--button-min-width, auto);"));
    assert!(!defaults.contains("min-width: var(--button-min-width, 0)"));
    assert!(defaults.contains(
        ".sockel-input-clear:disabled,\n.sockel-input-action:disabled {\n  cursor: default;"
    ));
    let css = compile("tests/fixtures/button_parts.scss");
    assert!(css.contains("min-width: var(--button-min-width, 0);"));
    assert!(css.contains(".sockel-menu-item:where(button) {\n  justify-content: center;"));
    assert!(css.contains("justify-content: center;\n  min-width: 0;\n  border-radius: 8px;"));
    assert!(css.contains("min-height: 36px;"));
    assert!(css.contains(".sockel-input-clear:disabled,\n.sockel-input-action:disabled {\n  opacity: 0.5;\n  cursor: default;"));
}

#[test]
fn button_wide_and_spread() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains(".sockel-button.sockel-spread {\n  width: 100%;"));
    assert!(defaults.contains(".sockel-button[hidden] {\n  display: none;"));
    assert!(
        defaults
            .contains(".sockel-button.sockel-icon.sockel-wide {\n  width: var(--control-height);")
    );
}

#[test]
fn carried_rows_are_dimmed() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains(".sockel-reorder-row.sockel-carried {\n  opacity: 0.5;\n}"));
}

#[test]
fn drag_handle_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(
        defaults.contains(
            "width: var(--control-height-small);\n  height: var(--control-height-small);"
        )
    );
    assert!(defaults.contains("border-radius: var(--radius-xs);"));
    let css = compile("tests/fixtures/drag_handle_settings.scss");
    assert!(css.contains("width: 32px;\n  height: 32px;"));
    assert!(css.contains("border-radius: 6px;"));
    assert!(css.contains("background: rgba(1, 2, 3, 0.08);"));
    assert!(css.contains("width: 44px;\n    height: 44px;"));
    assert!(!css.contains("width: var(--control-height-small)"));
}

#[test]
fn a_dialogs_scrim_reaches_over_the_kept_gutter() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains(
        ".sockel-dialog-layer {\n  position: fixed;\n  inset: 0 calc(-1 * var(--scroll-gutter, 0px)) 0 0;"
    ));
}

#[test]
fn a_dialog_body_gap_spaces_its_paragraphs() {
    let defaults = compile("scss/_index.scss");
    assert!(!defaults.contains(".sockel-dialog-body > p"));
    let css = compile("tests/fixtures/dialog_body_gap.scss");
    assert!(css.contains("gap: 1rem;"));
    assert!(css.contains(".sockel-dialog-body > p {\n  margin: 0;\n}"));
}

#[test]
fn a_native_select_gives_way_in_a_row() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains(
        ".sockel-native-select {\n  width: var(--field-width, max-content);\n  max-width: 100%;\n  flex-shrink: 1;"
    ));
}

#[test]
fn a_picker_gives_way_in_a_row() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains(
        ".sockel-picker {\n  width: var(--field-width, var(--menu-width-wide));\n  max-width: 100%;\n  flex-shrink: 1;"
    ));
}

#[test]
fn input_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains("--input-edge: var(--accent);"));
    assert!(!defaults.contains("--input-height: 44px;"));
    assert!(
        defaults.contains(".sockel-native-select {\n  width: var(--field-width, max-content);")
    );
    let css = compile("tests/fixtures/input_settings.scss");
    assert!(css.contains("--input-edge: var(--border-strong);"));
    assert!(css.contains(":focus-within {\n  --input-edge: var(--accent);"));
    assert!(css.contains("--input-height: 44px;"));
    assert!(css.contains("padding-inline: 10px;"));
    assert!(css.contains("font-size: var(--text-sm);"));
    assert!(css.contains("outline-offset: -1px;"));
}

#[test]
fn omitted_parts_are_left_out() {
    let defaults = compile("scss/_index.scss");
    let css = compile("tests/fixtures/omit.scss");
    for part in [
        ".sockel-toolbar",
        "--band-chrome-ground",
        ".sockel-split-button",
        ".sockel-menu-heading",
        "--table-max-height",
        "--danger:",
        ".sockel-fieldset",
        ".sockel-textarea",
    ] {
        assert!(defaults.contains(part), "{part} in the defaults");
        assert!(!css.contains(part), "{part} left out");
    }
    // What a component's prop turns on is always emitted.
    for kept in [
        ".sockel-stack.sockel-loose,\n.sockel-cluster.sockel-loose {",
        ".sockel-cluster.sockel-wide",
        ".sockel-button.sockel-fold {",
        ".sockel-head-trail",
        ".sockel-input.sockel-small",
        ".sockel-input-box.sockel-invalid",
        ".sockel-menu-item[aria-disabled=true]",
        ".sockel-menu-item-mark",
        ".sockel-pager.sockel-ranged",
        ".sockel-pager-button[data-sort-page]",
        ".sockel-select-filter",
        ".sockel-select-sheet",
        ".sockel-disclosure-heading",
        ".sockel-disclosure-detail",
        ".sockel-button.sockel-fold-wide",
        ".sockel-head-subtitle {\n  flex: 0 0 100%;",
        ".sockel-menu-item {",
        "--success:",
        ".sockel-field-hint,\n.sockel-field-error {\n  margin: 0;",
        ".sockel-field-inputs {",
        ".sockel-input:disabled",
        ".sockel-input-box:focus-within",
        ".sockel-menu-item-icon {",
        ".sockel-pager-button {",
        ".sockel-pager-button,\n.sockel-pager-gap {",
        ".sockel-select-options {",
        ".sockel-select-popup {",
        ".sockel-disclosure-title {",
    ] {
        assert!(css.contains(kept), "{kept} kept");
    }
}

/// An app's own class folds a button at a breakpoint of its choosing.
#[test]
fn an_apps_class_folds_a_button() {
    let css = compile("tests/fixtures/button_folded.scss");
    for rule in [
        ".app-nav.sockel-button {\n    flex: none;",
        ".app-nav.sockel-button .sockel-button-label {\n    position: absolute;",
        ".app-nav.sockel-button .sockel-button-chevron {\n    display: none;",
        ".app-nav.sockel-button .sockel-button-icon:first-child:not(:last-child) {\n    margin-inline-start: 0;",
    ] {
        assert!(css.contains(rule), "{rule} in {css}");
    }
}

/// A part renamed or dropped never fails an app's build: naming it warns.
#[test]
fn an_unknown_part_warns_and_is_ignored() {
    let all = sockel();
    let (css, warnings) = all
        .compile_warned("@use \"pkg:sockel-style\" as p with ($omit: (\"layout.toolbars\",));\n")
        .unwrap();
    assert_eq!(css, all.css());
    assert!(
        matches!(&warnings[..], [w] if w.starts_with("$omit: no part layout.toolbars")),
        "{warnings:?}"
    );
}

#[test]
fn a_former_part_warns_and_is_ignored() {
    let all = sockel();
    let (css, warnings) = all
        .compile_warned("@use \"pkg:sockel-style\" as p with ($omit: (\"buttons.busy\",));\n")
        .unwrap();
    assert_eq!(css, all.css());
    assert!(
        matches!(&warnings[..], [w] if w.starts_with("$omit: buttons.busy is no longer a part")),
        "{warnings:?}"
    );
}

#[test]
fn badge_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains("height: var(--mark-height);"));
    assert!(!defaults.contains(":not(.sockel-solid)"));
    assert!(defaults.contains("transform: translate(50%, -50%);"));
    assert!(defaults.contains("inset-block-start: var(--corner-top, 0);"));
    let css = compile("tests/fixtures/badge_settings.scss");
    assert!(css.contains("height: 1.375rem;"));
    assert!(css.contains("--tone: var(--text);"));
    assert!(css.contains("transform: none;"));
    assert!(css.contains("background: color-mix(in srgb, var(--tone) 12%, transparent);"));
    assert!(css.contains("calc((var(--count-digits) + 1) * 1ch + 2 * 0.25rem)"));
}

#[test]
fn choice_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(!defaults.contains("--segmented-fill:"));
    assert!(!defaults.contains("--segmented-track:"));
    assert!(!defaults.contains("border-inline-start-color: var(--border);"));
    let css = compile("tests/fixtures/choice_settings.scss");
    assert!(css.contains("border-inline-start-color: var(--border);"));
    assert!(css.contains("color: var(--muted);"));
    assert!(css.contains("--segmented-track: var(--bg);"));
    assert!(css.contains("--segmented-fill: color-mix(in srgb, var(--accent) 22%, transparent);\n  --segmented-shadow: none;"));
    assert!(css.contains("--segmented-ink: var(--accent);"));
    assert!(
        css.contains("--segmented-hover-fill: color-mix(in srgb, var(--text) 7%, transparent);")
    );
    assert!(!css.contains("--segmented-hover-ink:"));
    assert!(css.contains("padding: 0;"));
    assert!(defaults.contains("--choice-height: var(--control-height);\n  display: inline-grid;"));
    assert!(!defaults.contains("border-block-start-color: var(--border);"));
    assert!(css.contains("--choice-height: var(--control-height-small);\n  display: inline-grid;"));
    assert!(css.contains("border-block-start-color: var(--border);"));
    assert!(css.contains("@media (width < 48rem) {\n  .sockel-choice.sockel-stack-narrow {"));
    assert!(!defaults.contains(":where(.sockel-choice)"));
    assert!(css.contains(":where(.sockel-choice) {\n  align-self: center;"));
    assert!(css.contains("grid-auto-columns: auto;"));
    assert!(css.contains(".sockel-choice-option.sockel-icon {\n  min-width: var(--control-height-small);\n  padding-inline: 0;"));
    assert!(css.contains(".sockel-choice:focus-within {\n  border-color: var(--accent);"));
}

#[test]
fn segmented_settings() {
    let defaults = compile("scss/_index.scss");
    let track = ":is(.sockel-tabs.sockel-segmented, .sockel-choice)";
    assert!(defaults.contains(&format!(
        "{track} {{\n  background: var(--segmented-track, var(--surface-2, color-mix(in srgb, var(--text) 6%, var(--surface))));"
    )));
    assert!(defaults.contains(
        "background: var(--segmented-fill, var(--surface));\n  box-shadow: var(--segmented-shadow, var(--shadow-2, var(--shadow-1)));\n  color: var(--segmented-ink, var(--text));\n}"
    ));
    assert!(defaults.contains("@supports (anchor-scope: all)"));
    assert!(defaults.contains("transition: inset var(--motion) var(--ease-in-out);"));
    assert!(defaults.contains(".sockel-choice[role=radiogroup])::before"));
    let css = compile("tests/fixtures/segmented_settings.scss");
    assert!(css.contains(&format!(
        "{track} {{\n  background: var(--segmented-track, var(--bg));"
    )));
    assert!(css.contains(
        "background: var(--segmented-fill, var(--accent));\n  box-shadow: var(--segmented-shadow, none);\n  color: var(--segmented-ink, var(--on-accent));\n  font-weight: 600;"
    ));
    assert!(!css.contains("anchor-scope"));
    assert!(
        fails("tests/fixtures/segmented_thumb_unknown.scss")
            .contains("$segmented-thumb: surface or accent, not raised")
    );
}

#[test]
fn stepper_settings() {
    let defaults = compile("scss/_index.scss");
    assert!(!defaults.contains("@media (pointer: coarse)"));
    assert!(!defaults.contains(".sockel-stepper:focus-within"));
    assert!(defaults.contains(".sockel-stepper.sockel-fill"));
    let css = compile("tests/fixtures/stepper_settings.scss");
    assert!(css.contains("width: 1.75rem;"));
    assert!(css.contains("background: color-mix(in srgb, var(--text) 7%, transparent);"));
    assert!(css.contains("border-inline: var(--space-px) solid var(--border);"));
    assert!(css.contains(
        "border-start-start-radius: calc(var(--radius-inner, var(--radius-sm)) - var(--space-px));"
    ));
    assert!(css.contains(".sockel-stepper:focus-within {\n  outline: none;"));
    assert!(css.contains(".sockel-stepper:not(.sockel-quiet) {\n    --input-height: 2.75rem;"));
    assert!(css.contains("::placeholder {\n  font-style: italic;"));
    assert!(css.contains(".sockel-stepper:not(.sockel-quiet) {\n  font-size: inherit;"));
    assert!(css.contains("--stepper-step: max(24px, 1.75rem);"));
    assert!(css.contains("--stepper-step: max(24px, 2.75rem);"));
}

/// A lead avatar has an even ring of `$chip-media-inset`, border included,
/// so it shares the round start's centre.
#[test]
fn a_chip_rings_its_avatar_evenly() {
    let ring = "max(0px, var(--space-1) - var(--space-px))";
    let defaults = compile("scss/_index.scss");
    assert!(defaults.contains(&format!(
        ".sockel-chip.sockel-lead-media {{\n  padding-inline-start: {ring};\n}}"
    )));
    assert!(defaults.contains(
        "--media-size: calc(var(--control-height-small) - 2 * var(--space-1));\n  \
         width: var(--media-size);\n  height: var(--media-size);"
    ));
    assert!(defaults.contains(".sockel-chip-media > * {\n  max-width: 100%;\n  max-height: 100%;"));
    assert!(defaults.contains("--size: var(--media-size, var(--avatar-md));"));
    let css = compile("tests/fixtures/chip_auto_height.scss");
    assert!(css.contains(&format!(
        ".sockel-chip.sockel-lead-media {{\n  padding-inline-start: {ring};\n  padding-block: {ring};\n}}"
    )));
    assert!(!css.contains("--media-size: calc("));
}

/// The mixins and functions `_index.scss` hides: sockel's own, out of an
/// app's reach through `pkg:sockel-style`.
fn hidden() -> Vec<String> {
    let index = std::fs::read_to_string(support::style().join("_index.scss")).unwrap();
    let (_, rest) = index.split_once("@forward \"tokens\" hide").unwrap();
    let (list, _) = rest.split_once(';').unwrap();
    list.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .flat_map(|l| l.split(','))
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

#[test]
fn an_app_reaches_only_the_public_mixins_and_functions() {
    let tokens = std::fs::read_to_string(support::style().join("_tokens.scss")).unwrap();
    let all = sockel();
    let hidden = hidden();
    assert!(!hidden.is_empty());

    for name in &hidden {
        let source = if tokens.contains(&format!("@function {name}(")) {
            format!("@use \"pkg:sockel-style\" as p;\n.x {{ width: p.{name}(1); }}\n")
        } else {
            assert!(
                tokens.contains(&format!("@mixin {name} {{"))
                    || tokens.contains(&format!("@mixin {name}(")),
                "_index.scss hides {name}, which _tokens.scss does not define"
            );
            format!("@use \"pkg:sockel-style\" as p;\n.x {{ @include p.{name}; }}\n")
        };
        let error = all.compile(&source).unwrap_err().to_string();
        assert!(error.contains("Undefined"), "{name}: {error}");
    }

    let css = all
        .compile("@use \"pkg:sockel-style\" as p;\n.x { @include p.truncate; width: p.breakpoint(\"phone\"); }\n")
        .unwrap();
    assert!(css.contains("text-overflow: ellipsis;"), "{css}");
}

#[test]
fn a_narrow_lanes_empty_group_shows_while_a_row_is_lifted() {
    let css = compile("scss/_index.scss");
    assert!(css.contains(
        ".sockel-lanes-band,\n  .sockel-lanes-track:not(.sockel-lifting) .sockel-lane-group.sockel-empty {\n    display: none;"
    ));
}

#[test]
fn a_lanes_group_has_a_ground_only_below_the_breakpoint() {
    let css = compile("scss/_index.scss");
    let rule = ".sockel-lane-group,\n  .sockel-lane-group-top {\n    background: inherit;\n  }";
    let at = css.find(rule).expect("the narrow layout's ground");
    let query = css[..at].rfind("@container").expect("a container query");
    assert!(css[query..].starts_with("@container sockel-lanes (width < "));
    // A group covers its band while it slides, so none from the breakpoint up.
    assert_eq!(css.matches(".sockel-lane-group,").count(), 1);
}
