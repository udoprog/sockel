use yew::prelude::*;

use super::leptos::media as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{Avatar, AvatarSize, Cluster, Gap, Image, Ratio, Stack};

use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

/// Loads, in a different shape than every box it is shown in.
const PICTURE: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 300 200'%3E%3Crect width='300' height='200' fill='%236d3fc0'/%3E%3Ccircle cx='150' cy='100' r='60' fill='%23ece6f7'/%3E%3C/svg%3E";
/// Fails to decode, without the network.
const BROKEN: &str = "data:image/png;base64,AAAA";
/// Never answers: an address nothing is at.
const SLOW: &str = "http://192.0.2.1/never.png";

const SOURCES: &[(&str, Option<&str>)] = &[
    ("Picture (loads)", Some(PICTURE)),
    ("Broken (error)", Some(BROKEN)),
    ("Never answers (loading)", Some(SLOW)),
    ("None (empty)", None),
];

/// What a page names a source in its code.
fn source_name(source: Option<&str>) -> &'static str {
    match source {
        Some(PICTURE) => "picture_url",
        Some(BROKEN) => "broken_url",
        Some(_) => "slow_url",
        None => "",
    }
}

const RATIOS: &[(&str, Ratio)] = &[
    ("Poster", Ratio::Poster),
    ("Screenshot", Ratio::Screenshot),
    ("Banner", Ratio::Banner),
    ("Square", Ratio::Square),
    ("Explicit 4/3", Ratio::Explicit(4, 3)),
];

const WIDTHS: &[(&str, &str)] = &[
    ("Container", ""),
    ("6rem", class::WIDTH_SMALL),
    ("12rem", class::WIDTH_MEDIUM),
];

/// What the Image page's controls set.
#[derive(Clone, PartialEq)]
pub struct ImageShown {
    pub src: Option<&'static str>,
    pub ratio: Ratio,
    pub width: &'static str,
    pub alt: Text,
    pub lazy: bool,
}

#[function_component]
pub fn ImagePage() -> Html {
    let framework = use_framework();
    let source = use_state(|| SOURCES[0].1);
    let ratio = use_state(|| Ratio::Poster);
    let width = use_state(|| class::WIDTH_MEDIUM);
    let alt = use_state(|| Text::Short);
    let lazy = use_state(|| true);

    let controls = html! {
        <>
            <Select<Option<&'static str>> label="Source" options={SOURCES} value={*source} on_change={bind(&source)} />
            <Select<Ratio> label="Ratio" options={RATIOS} value={*ratio} on_change={bind(&ratio)} />
            <Select<&'static str> label="Width" options={WIDTHS} value={*width} on_change={bind(&width)} />
            <Select<Text> label="alt" options={Text::OPTIONS} value={*alt} on_change={bind(&alt)} />
            <Toggle label="lazy" value={*lazy} on_change={bind(&lazy)} />
        </>
    };

    let width_name = WIDTHS
        .iter()
        .find(|(_, w)| w == &*width)
        .map_or("", |(name, _)| *name);
    let code = snippet_in(
        framework,
        &[],
        El::new("Image")
            .expr("ratio", format!("Ratio::{:?}", *ratio))
            .expr_if(source.is_some(), "src", source_name(*source))
            .text_if(!alt.of("A picture").is_empty(), "alt", &alt.of("A picture"))
            .expr_if(!*lazy, "lazy", "false")
            .text_if(!width.is_empty(), "class", &format!("width-{width_name}")),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Image` whenever you display user-supplied or remote pictures and \
                   want to prevent layout shift as they load. Always pass a `ratio` \
                   (`Ratio::Poster`, `Screenshot`, `Banner`, `Square`, or `Ratio::Explicit(w, h)`\
                   —there is no default so an image can never collapse to zero height). Pass \
                   `src` (`Option<AttrValue>`), descriptive `alt` text, `lazy` (enabled by \
                   default for `loading=\"lazy\"`), and optional `onload` or `onerror` callbacks; \
                   while loading, broken, or `None`, Sockel displays a status placeholder inside \
                   the same box. Switch the source and ratio below, then copy the generated Yew \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Image
                            ratio={*ratio}
                            src={source.map(AttrValue::from)}
                            alt={alt.of("A picture")}
                            lazy={*lazy}
                            class={classes!((!width.is_empty()).then_some(*width))}
                        />
                    },
                    Framework::Leptos08 => {
                        let state = ImageShown {
                            src: *source,
                            ratio: *ratio,
                            width: *width,
                            alt: *alt,
                            lazy: *lazy,
                        };
                        html! {
                            <Island<ImageShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::image as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

const NAMES: &[(&str, &str)] = &[
    ("Short", "Ada Lovelace"),
    ("One word", "Ada"),
    ("Long", "Augusta Ada King Countess of Lovelace"),
    ("Empty", ""),
];

const SIZES: &[(&str, AvatarSize)] = &[
    ("Medium", AvatarSize::Medium),
    ("Small", AvatarSize::Small),
    ("Large", AvatarSize::Large),
    ("Huge", AvatarSize::Huge),
];

/// What the Avatar page's controls set.
#[derive(Clone, PartialEq)]
pub struct AvatarShown {
    pub src: Option<&'static str>,
    pub name: &'static str,
    pub size: AvatarSize,
}

#[function_component]
pub fn AvatarPage() -> Html {
    let framework = use_framework();
    let source = use_state(|| SOURCES[0].1);
    let name = use_state(|| NAMES[0].1);
    let size = use_state(|| AvatarSize::Medium);

    let controls = html! {
        <>
            <Select<Option<&'static str>> label="Source" options={SOURCES} value={*source} on_change={bind(&source)} />
            <Select<&'static str> label="Name" options={NAMES} value={*name} on_change={bind(&name)} />
            <Select<AvatarSize> label="Size" options={SIZES} value={*size} on_change={bind(&size)} />
        </>
    };

    let avatar = El::new("Avatar")
        .text("name", *name)
        .expr_if(source.is_some(), "src", source_name(*source))
        .variant("size", *size);
    let code = snippet_in(framework, &[], avatar);

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Avatar` to display a user or entity portrait alongside names, \
                   comments, or list rows. Pass `name` (used both as the `aria-label` and to \
                   compute up to two fallback letters via `initials(name)`), an optional image \
                   URL in `src`, `size` (`AvatarSize::Small`, `Medium` by default, `Large`, or \
                   `Huge`, driven by `--avatar-*` tokens), and `lazy` (enabled by default). The \
                   initials sit behind the image so loading, missing, or failed URLs never change \
                   the avatar's box. Try changing the source, name, and size below, then copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster>
                            <Avatar name={*name} src={source.map(AttrValue::from)} size={*size} />
                            <Avatar name={*name} src={source.map(AttrValue::from)} size={*size} />
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = AvatarShown {
                            src: *source,
                            name: *name,
                            size: *size,
                        };
                        html! {
                            <Island<AvatarShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::avatar as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}
