use yew::prelude::*;

use super::leptos::mask_icon as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{Cluster, Gap, IconButton, MaskIcon, Stack, mask_icon_style};

use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

/// sockel's `icons/` set, by stem. An app gets each from trug-icons as a file
/// in its `dist`; the showcase inlines them as data URLs instead.
pub(super) const SET: &[(&str, &str)] = &[
    (
        "arrow-left",
        include_str!("../../../style/icons/arrow-left.svg"),
    ),
    (
        "arrow-right",
        include_str!("../../../style/icons/arrow-right.svg"),
    ),
    ("bars-3", include_str!("../../../style/icons/bars-3.svg")),
    ("check", include_str!("../../../style/icons/check.svg")),
    (
        "chevron-down",
        include_str!("../../../style/icons/chevron-down.svg"),
    ),
    (
        "chevron-left",
        include_str!("../../../style/icons/chevron-left.svg"),
    ),
    (
        "chevron-right",
        include_str!("../../../style/icons/chevron-right.svg"),
    ),
    (
        "chevron-up",
        include_str!("../../../style/icons/chevron-up.svg"),
    ),
    (
        "cog-6-tooth",
        include_str!("../../../style/icons/cog-6-tooth.svg"),
    ),
    (
        "ellipsis-horizontal",
        include_str!("../../../style/icons/ellipsis-horizontal.svg"),
    ),
    (
        "exclamation-triangle",
        include_str!("../../../style/icons/exclamation-triangle.svg"),
    ),
    (
        "information-circle",
        include_str!("../../../style/icons/information-circle.svg"),
    ),
    (
        "magnifying-glass",
        include_str!("../../../style/icons/magnifying-glass.svg"),
    ),
    ("minus", include_str!("../../../style/icons/minus.svg")),
    (
        "pencil-square",
        include_str!("../../../style/icons/pencil-square.svg"),
    ),
    ("plus", include_str!("../../../style/icons/plus.svg")),
    ("trash", include_str!("../../../style/icons/trash.svg")),
    ("x-mark", include_str!("../../../style/icons/x-mark.svg")),
];

const PICKS: &[(&str, &str)] = &[
    ("x-mark", "x-mark"),
    ("check", "check"),
    ("chevron-down", "chevron-down"),
    ("magnifying-glass", "magnifying-glass"),
    ("trash", "trash"),
    ("cog-6-tooth", "cog-6-tooth"),
];

const SIZES: &[(&str, &str)] = &[
    ("1em (text size)", ""),
    ("2em box", "font-size: 2em"),
    ("Small text", "font-size: 0.75rem"),
];

pub(super) fn data_url(svg: &str) -> String {
    let mut url = String::from("data:image/svg+xml,");
    for b in svg.trim().bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~/:=;,()!*'".contains(&b) {
            url.push(char::from(b));
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

pub(super) fn url_of(stem: &str) -> String {
    SET.iter()
        .find(|(s, _)| *s == stem)
        .map(|(_, svg)| data_url(svg))
        .unwrap_or_default()
}

/// `x-mark` as trug-icons names its variant: `XMark`.
fn variant(stem: &str) -> String {
    stem.split(['-', '_'])
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|c| c.to_ascii_uppercase().to_string() + chars.as_str())
                .unwrap_or_default()
        })
        .collect()
}

#[derive(Properties, PartialEq)]
struct IconsProps {
    pick: &'static str,
    size: &'static str,
    labelled: bool,
}

#[function_component]
fn Icons(props: &IconsProps) -> Html {
    let style = (!props.size.is_empty()).then_some(props.size);
    let label = props.labelled.then(|| AttrValue::from(props.pick));
    let url = url_of(props.pick);
    html! {
        <Stack>
            <code class={class::CLASS_CALL}>
                { format!("mask_icon_style(\"icons/{}.svg\") → \"{}\"", props.pick, mask_icon_style(&format!("icons/{}.svg", props.pick))) }
            </code>
            <Cluster>
                { for SET.iter().map(|(stem, svg)| html! {
                    <span class={class::OUTLINED} {style} title={*stem}><MaskIcon url={data_url(svg)} /></span>
                }) }
            </Cluster>
            <div {style}><Cluster>
                <span><MaskIcon url={url.clone()} label={label.clone()} /></span>
                <IconButton class={classes!(class::BUTTON, class::PRIMARY)}>
                    <MaskIcon url={url.clone()} />
                    <span class={class::LABEL_TEXT}>{ props.pick }</span>
                </IconButton>
                <IconButton class={classes!(class::BUTTON, class::GHOST, sockel_yew023::class::ICON)} title={props.pick}>
                    <MaskIcon {url} {label} />
                </IconButton>
            </Cluster></div>
        </Stack>
    }
}

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub pick: &'static str,
    pub size: &'static str,
    pub labelled: bool,
}

#[function_component]
pub fn MaskIconPage() -> Html {
    let framework = use_framework();
    let pick = use_state(|| "x-mark");
    let size = use_state(|| "");
    let labelled = use_state(|| false);

    let controls = html! {
        <>
            <Select<&'static str> label="icon" options={PICKS} value={*pick} on_change={bind(&pick)} />
            <Select<&'static str> label="Size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Toggle label="label" value={*labelled} on_change={bind(&labelled)} />
        </>
    };

    let icon = El::new("MaskIcon")
        .expr("url", format!("style::Icon::{}.url()", variant(&pick)))
        .text_if(*labelled, "label", &pick);
    let code = snippet_in(
        framework,
        &[],
        if size.is_empty() {
            icon
        } else {
            El::new("div").text("style", *size).child(icon)
        },
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("`MaskIcon` draws an SVG from a URL in the text's colour, in the same \
                   `--glyph-size` box (`1em` by default) as `Icon`: the SVG is a mask, so only its \
                   shape counts. sockel ships an icon set in `icons/` (Heroicons' outline set, \
                   MIT) for trug-icons to bundle: grant `read = [\"pkg:sockel-style/icons/*.svg\"]` and \
                   list the icons the app wants under `sets = { sockel-style = [\"x-mark\", \
                   \"chevron-*\"] }`, and only those are copied into `dist` and become \
                   `style::Icon` variants. Pass `Icon::url()` as `url`; `label` makes it an image \
                   for a screen reader, and decoration without it. `mask_icon_style(url)` is the \
                   inline style that sets `--icon`, for other markup.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Icons pick={*pick} size={*size} labelled={*labelled} />
                    },
                    Framework::Leptos08 => {
                        let state = Shown {
                            pick: *pick,
                            size: *size,
                            labelled: *labelled,
                        };
                        html! {
                            <Island<Shown, ()> {state} on_event={Callback::noop()}
                                view={leptos::mask_icons as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_shows_every_icon_in_the_set() {
        let mut files: Vec<String> =
            std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../style/icons"))
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .filter_map(|n| n.strip_suffix(".svg").map(str::to_owned))
                .collect();
        files.sort();
        let shown: Vec<&str> = SET.iter().map(|(stem, _)| *stem).collect();
        assert_eq!(shown, files);
    }

    #[test]
    fn every_icon_draws_in_current_color() {
        for (stem, svg) in SET {
            assert!(svg.contains("currentColor"), "{stem}");
        }
    }

    #[test]
    fn variants_are_named_as_trug_icons_names_them() {
        assert_eq!(variant("x-mark"), "XMark");
        assert_eq!(variant("cog-6-tooth"), "Cog6Tooth");
    }
}
