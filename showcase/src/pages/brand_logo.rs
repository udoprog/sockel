use yew::prelude::*;

use super::leptos::brand_logo as leptos;
use super::mask_icon::data_url;
use super::reference::prose;
use crate::class;

use sockel_yew023::{BrandLogo, Button, Cluster, Gap, Stack, Theme};

use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

pub(super) const INVERTOCAT_BLACK: &str =
    include_str!("../../../style/brands/github/github-invertocat-black.svg");
pub(super) const INVERTOCAT_WHITE: &str =
    include_str!("../../../style/brands/github/github-invertocat-white.svg");
const LOCKUP_BLACK: &str = include_str!("../../../style/brands/github/github-lockup-black.svg");
const LOCKUP_WHITE: &str = include_str!("../../../style/brands/github/github-lockup-white.svg");

#[derive(Clone, Copy, PartialEq)]
enum Logo {
    Invertocat,
    Lockup,
}

impl Logo {
    fn files(self) -> (&'static str, &'static str) {
        match self {
            Logo::Invertocat => (INVERTOCAT_BLACK, INVERTOCAT_WHITE),
            Logo::Lockup => (LOCKUP_BLACK, LOCKUP_WHITE),
        }
    }

    /// The start of trug-icons' variant names for its two files.
    fn variant(self) -> &'static str {
        match self {
            Logo::Invertocat => "GithubInvertocat",
            Logo::Lockup => "GithubLockup",
        }
    }
}

const LOGOS: &[(&str, Logo)] = &[("Invertocat", Logo::Invertocat), ("Lockup", Logo::Lockup)];

const THEMES: &[(&str, Option<Theme>)] = &[
    ("The page's", None),
    ("Light", Some(Theme::Light)),
    ("Dark", Some(Theme::Dark)),
];

const SIZES: &[(&str, &str)] = &[
    ("1em (text size)", ""),
    ("2em", "font-size: 2em"),
    ("Small text", "font-size: 0.75rem"),
];

#[derive(Properties, PartialEq)]
struct LogosProps {
    logo: Logo,
    theme: Option<Theme>,
    size: &'static str,
    one_file: bool,
}

#[function_component]
fn Logos(props: &LogosProps) -> Html {
    let style = (!props.size.is_empty()).then_some(props.size);
    let (black, white) = props.logo.files();
    let src = AttrValue::from(data_url(black));
    let dark = (!props.one_file).then(|| AttrValue::from(data_url(white)));
    html! {
        <Stack>
            <div {style}><Cluster>
                <span class={class::OUTLINED}>
                    <BrandLogo src={src.clone()} dark={dark.clone()} alt="GitHub" theme={props.theme} />
                </span>
                <Button icon={html! {
                    <BrandLogo {src} {dark} alt="" theme={props.theme} />
                }}>{ "Source on GitHub" }</Button>
            </Cluster></div>
        </Stack>
    }
}

/// What the page's controls set, its files as data URLs.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub src: String,
    pub dark: Option<String>,
    pub theme: Option<Theme>,
    pub size: &'static str,
}

#[function_component]
pub fn BrandLogoPage() -> Html {
    let framework = use_framework();
    let logo = use_state(|| Logo::Invertocat);
    let theme = use_state(|| None);
    let size = use_state(|| "");
    let one_file = use_state(|| false);

    let controls = html! {
        <>
            <Select<Logo> label="logo" options={LOGOS} value={*logo} on_change={bind(&logo)} />
            <Select<Option<Theme>> label="theme" options={THEMES} value={*theme} on_change={bind(&theme)} />
            <Select<&'static str> label="Size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Toggle label="one file" value={*one_file} on_change={bind(&one_file)} />
        </>
    };

    let variant = logo.variant();
    let el = El::new("BrandLogo")
        .expr("src", format!("style::Icon::{variant}Black.url()"))
        .expr_if(
            !*one_file,
            "dark",
            format!("style::Icon::{variant}White.url()"),
        )
        .text("alt", "GitHub")
        .expr_if(
            theme.is_some(),
            "theme",
            match *theme {
                Some(Theme::Dark) => "Theme::Dark",
                _ => "Theme::Light",
            },
        );
    let code = snippet_in(
        framework,
        &[],
        if size.is_empty() {
            el
        } else {
            El::new("div").text("style", *size).child(el)
        },
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("`BrandLogo` shows another brand's logo, such as GitHub's on a link to a \
                   repository, as an `<img>` of its owner's file: brand guidelines forbid \
                   recolouring a logo, so it is never a `MaskIcon` in the text's colour. `src` is \
                   the owner's file for a light theme and `dark` the one for a dark theme (leave \
                   it out for a logo that suits both). Which shows follows \
                   `prefers-color-scheme`, unless the app sets `data-theme=\"light\"` or \
                   `data-theme=\"dark\"` on `:root`, as this page's theme switch does; `theme` \
                   picks one outright, for an app whose theme comes from elsewhere. It is \
                   `--glyph-size` tall (`1em`) and as wide as the file, so it sits in `Button`'s \
                   `icon` like an `Icon`.") }
            </p>
            <p class={class::PROSE}>
                { prose("`alt` says what the logo stands for, or is `\"\"` beside a label that \
                   already names it. sockel's repository keeps the logos it uses in `brands/`, \
                   each beside its owner's guidelines: what a logo may be used for, never \
                   recoloured or changed, and always less prominent than the app's own brand.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Logos logo={*logo} theme={*theme} size={*size} one_file={*one_file} />
                    },
                    Framework::Leptos08 => {
                        let (black, white) = logo.files();
                        let state = Shown {
                            src: data_url(black),
                            dark: (!*one_file).then(|| data_url(white)),
                            theme: *theme,
                            size: *size,
                        };
                        html! {
                            <Island<Shown, ()> {state} on_event={Callback::noop()}
                                view={leptos::brand_logo as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}
