mod support;

use std::sync::LazyLock;

use support::{Sockel, declarations, rule};

/// sockel's stylesheet with the default features.
static STYLESHEET: LazyLock<String> = LazyLock::new(|| Sockel::new().css());

#[test]
fn embeds_the_rules() {
    assert!(STYLESHEET.contains(":root {"));
    assert!(STYLESHEET.contains("--text-md: 0.875rem;"));
    assert!(STYLESHEET.contains("--radius-lg: 16px;"));
    assert!(STYLESHEET.contains(".sockel-stack {"));
    assert!(STYLESHEET.contains(".sockel-card {"));
    assert!(STYLESHEET.contains("@media (width < 40rem)"));
}

#[test]
fn a_glyph_box_has_a_fixed_size() {
    let rule = STYLESHEET
        .split(".sockel-glyph {")
        .nth(1)
        .and_then(|r| r.split('}').next())
        .expect("a .sockel-glyph rule");
    assert!(rule.contains("width: var(--glyph-size);"), "{rule}");
    assert!(rule.contains("height: var(--glyph-size);"), "{rule}");
    assert!(rule.contains("overflow: hidden;"), "{rule}");
    assert!(STYLESHEET.contains("--glyph-size: 1em;"));
}

#[test]
fn a_stepper_keeps_its_width_in_a_stretching_parent() {
    let rule = STYLESHEET
        .split(".sockel-stepper {")
        .nth(1)
        .and_then(|r| r.split('}').next())
        .expect("a .sockel-stepper rule");
    assert!(rule.contains("width: fit-content;"), "{rule}");
    assert!(rule.contains("min-width: fit-content;"), "{rule}");
}

/// `ch` is the proportional `0`; a font's tabular digits can be wider.
#[test]
fn a_stepper_fits_tabular_digits_wider_than_ch() {
    let rule = STYLESHEET
        .split(".sockel-stepper-control {")
        .nth(1)
        .and_then(|r| r.split('}').next())
        .expect("a .sockel-stepper-control rule");
    assert!(
        rule.contains("width: calc(var(--stepper-chars, 1) * 1.1ch);"),
        "{rule}"
    );
    assert!(rule.contains("text-overflow: clip;"), "{rule}");
}

/// Every field follows `--field-width` and what is made of fields clears it.
#[test]
fn fields_follow_one_width() {
    for (class, own) in [
        ("input", "100%"),
        ("input-box", "100%"),
        ("native-select", "max-content"),
        ("select", "max-content"),
        ("search-select", "var(--menu-width-wide)"),
        ("picker", "var(--menu-width-wide)"),
        ("picker.sockel-small", "var(--menu-width)"),
    ] {
        let rule = declarations(&STYLESHEET, &format!(".sockel-{class}"));
        let width = format!("width: var(--field-width, {own})");
        assert!(rule.contains(&width), "{rule:?}");
    }
    for class in [
        "input-group",
        "quantity",
        "listbox",
        "picker-popup",
        "choice-list",
    ] {
        let rule = rule(&STYLESHEET, &format!("\n.sockel-{class}"));
        assert!(rule.contains("--field-width: initial;"), "{rule}");
    }
}

#[test]
fn a_small_fields_list_has_its_row_height_and_text() {
    for list in ["listbox", "picker-popup"] {
        let rule = rule(&STYLESHEET, &format!(".sockel-{list}:where(.sockel-small)"));
        assert!(
            rule.contains("--control-height: var(--control-height-small);"),
            "{rule}"
        );
        assert!(rule.contains("font-size: var(--text-sm);"), "{rule}");
    }
}

#[test]
fn a_mark_keeps_its_width_in_a_stretching_parent() {
    for selector in [
        ".sockel-pill {",
        ".sockel-badge {",
        ".sockel-count {",
        ".sockel-status-label {",
    ] {
        let rule = STYLESHEET
            .split(selector)
            .nth(1)
            .and_then(|r| r.split('}').next())
            .unwrap_or_else(|| panic!("a {selector} rule"));
        assert!(rule.contains("width: fit-content;"), "{selector} {rule}");
    }
}

#[test]
fn a_panel_reads_its_ring_type_and_tint_from_tokens() {
    let css = STYLESHEET.as_str();
    let box_ = rule(css, ".sockel-panel-box");
    assert!(box_.contains("border: var(--space-px) solid var(--panel-border)"));
    assert!(box_.contains("font-size: var(--panel-text)"));
    assert!(box_.contains("margin-block-end: var(--panel-space-after)"));
    let tint = rule(css, ".sockel-panel-box.sockel-tint");
    assert!(tint.contains("border-radius: var(--panel-tint-radius)"));
    assert!(tint.contains("color: var(--panel-tint-text)"));
    assert!(tint.contains("margin-block-end: var(--panel-tint-space-after)"));
    assert!(css.contains(".sockel-panel-box.sockel-small {"));
}

#[test]
fn an_overlay_is_inert_until_its_row_is_hovered_or_focused() {
    let css = STYLESHEET.as_str();
    let overlay = rule(css, ".sockel-action-row.sockel-overlay");
    assert!(overlay.contains("opacity: var(--overlay-opacity, 0)"));
    assert!(overlay.contains("pointer-events: var(--overlay-events, none)"));
    assert!(overlay.contains("position: absolute"));

    // Focus reaches its controls (they stay in the tab order) and shows it.
    let focused = rule(css, ".sockel-action-row.sockel-overlay:focus-within");
    assert!(focused.contains("opacity: 1"));
    assert!(focused.contains("pointer-events: auto"));

    let row = rule(
        css,
        ".sockel-row-list-item:hover, .sockel-row-list-item:focus-within",
    );
    assert!(row.contains("--overlay-opacity: 1"));
    assert!(row.contains("--overlay-events: auto"));
}

#[test]
fn the_stylesheet_holds_the_utilities_and_reserves_borders() {
    let compact: String = STYLESHEET.split_whitespace().collect();
    for rule in [
        ".sockel-focus-ring:focus-visible{outline:var(--focus-ring-width)solidvar(--focus-ring-color);",
        ".sockel-numeric{font-variant-numeric:tabular-nums;}",
        ".sockel-reserve-ch{min-width:calc(var(--reserve-ch,0)*1ch);}",
        ".sockel-mono{font-family:var(--code-font);}",
        "scrollbar-gutter:stable;}",
        ".sockel-truncate{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;}",
        ".sockel-clamp-2{",
        ".sockel-clamp-4{",
        ".sockel-visually-hidden{position:absolute;",
        "@media(width>=40rem){.sockel-phone-only.sockel-phone-only{display:none;}}",
        "@media(width<40rem){.sockel-desktop-only.sockel-desktop-only{display:none;}}",
        ".sockel-card.sockel-link:focus-visible{outline:",
    ] {
        assert!(compact.contains(rule), "{rule}");
    }
    assert!(compact.contains(
        ".sockel-card{padding:var(--space-4);border:var(--card-border-width)solidvar(--card-border);"
    ));
    assert!(!STYLESHEET.contains("!important"));
}

#[test]
fn the_tokens_module_emits_no_css() {
    let css = Sockel::new()
        .compile("@use \"pkg:sockel-style/tokens\";\n")
        .unwrap();
    assert_eq!(css, "");
}

#[test]
fn a_layer_holds_every_rule_once() {
    let css = Sockel::new()
        .compile("@use \"pkg:sockel-style\" as p with ($layer: sockel);\n.app-x { color: red; }\n")
        .unwrap();
    let css = css.trim_start_matches("@charset \"UTF-8\";\n");
    assert!(
        css.starts_with("@layer sockel {\n  :root {"),
        "{}",
        &css[..80]
    );
    assert_eq!(
        css.matches(":root {").count(),
        STYLESHEET.matches(":root {").count()
    );
    assert!(css.ends_with("}\n.app-x {\n  color: red;\n}"), "{css}");
}
