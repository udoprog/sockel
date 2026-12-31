//! Another brand's logo, as its owner supplied it (`style/_brand-logo.scss`).

use crate::class;
use crate::testid::with_testid;
use yew::prelude::*;

/// The theme a [`BrandLogo`] is shown on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Theme {
    /// A light background: the logo's `src` file.
    Light,
    /// A dark background: the logo's `dark` file.
    Dark,
}

#[derive(Properties, PartialEq)]
pub struct BrandLogoProps {
    /// The URL of the owner's file for a light theme (usually its black
    /// logo), or for both when `dark` is unset, such as
    /// `style::Icon::GithubInvertocatBlack.url()`.
    pub src: AttrValue,
    /// The URL of the owner's file for a dark theme (usually its white
    /// logo), such as `style::Icon::GithubInvertocatWhite.url()`.
    #[prop_or_default]
    pub dark: Option<AttrValue>,
    /// What the logo stands for ("GitHub"), or `""` when a label beside it
    /// already names it, as in a "Source on GitHub" button: it is then
    /// decoration.
    pub alt: AttrValue,
    /// Which file to show, for an app whose theme is neither the system's
    /// nor set by `data-theme` on `:root`.
    #[prop_or_default]
    pub theme: Option<Theme>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// Another company's or product's logo, such as GitHub's on a link to a
/// repository: an `<img>` of the owner's own file, `--glyph-size` tall (`1em`)
/// and as wide as the file's proportions make it, so it sits where an `Icon`
/// does, in `Button`'s `icon` among others.
///
/// Brand guidelines forbid recolouring a logo, so it is never drawn in the
/// text's colour as [`MaskIcon`](crate::MaskIcon) draws an icon. The owner
/// supplies a file for each theme instead: `src` is shown on a light theme and
/// `dark` on a dark one. Which is the system's (`prefers-color-scheme`), unless
/// the app sets `data-theme="light"` or `data-theme="dark"` on `:root`, or
/// passes `theme`.
///
/// The logos sockel's repository carries are in its `brands/` directory, each
/// beside its owner's guidelines: read them before using one. A brand's logo
/// stands for that brand alone and is shown less prominently than the app's
/// own.
#[function_component]
pub fn BrandLogo(props: &BrandLogoProps) -> Html {
    let decorative = props.alt.is_empty();
    let img = |src: &AttrValue, theme: Option<&'static str>| {
        html! {
            <img class={classes!(class::BRAND_LOGO_IMG, theme)}
                src={src.clone()}
                alt={props.alt.clone()} />
        }
    };
    let files = match (&props.dark, props.theme) {
        (Some(dark), Some(Theme::Dark)) => img(dark, None),
        (Some(dark), None) => html! {
            <>
                { img(&props.src, Some(class::BRAND_LOGO_LIGHT)) }
                { img(dark, Some(class::BRAND_LOGO_DARK)) }
            </>
        },
        _ => img(&props.src, None),
    };
    with_testid(
        html! {
            <span class={classes!(class::BRAND_LOGO, props.class.clone())}
                aria-hidden={decorative.then_some("true")}>
                { files }
            </span>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use yew::LocalServerRenderer;

    fn render(props: BrandLogoProps) -> String {
        futures::executor::block_on(
            LocalServerRenderer::<BrandLogo>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn count(html: &str, needle: &str) -> usize {
        html.matches(needle).count()
    }

    #[test]
    fn both_files_are_rendered_for_the_stylesheet_to_pick() {
        let html = render(yew::props!(BrandLogoProps {
            src: "black.svg",
            dark: "white.svg",
            alt: "GitHub",
        }));
        assert!(
            html.contains(&format!("class=\"{}\"", class::BRAND_LOGO)),
            "{html}"
        );
        assert!(
            html.contains(&format!(
                "src=\"black.svg\" alt=\"GitHub\" class=\"{} {}\"",
                class::BRAND_LOGO_IMG,
                class::BRAND_LOGO_LIGHT
            )),
            "{html}"
        );
        assert!(
            html.contains(&format!(
                "src=\"white.svg\" alt=\"GitHub\" class=\"{} {}\"",
                class::BRAND_LOGO_IMG,
                class::BRAND_LOGO_DARK
            )),
            "{html}"
        );
        assert_eq!(count(&html, "alt=\"GitHub\""), 2, "{html}");
        assert!(!html.contains("aria-hidden"), "{html}");
    }

    #[test]
    fn a_theme_renders_its_file_alone() {
        let html = render(yew::props!(BrandLogoProps {
            src: "black.svg",
            dark: "white.svg",
            alt: "GitHub",
            theme: Theme::Dark,
        }));
        assert_eq!(count(&html, "<img"), 1, "{html}");
        assert!(
            html.contains(&format!(
                "src=\"white.svg\" alt=\"GitHub\" class=\"{}\"",
                class::BRAND_LOGO_IMG
            )),
            "{html}"
        );

        let html = render(yew::props!(BrandLogoProps {
            src: "black.svg",
            dark: "white.svg",
            alt: "GitHub",
            theme: Theme::Light,
        }));
        assert_eq!(count(&html, "<img"), 1, "{html}");
        assert!(html.contains("src=\"black.svg\""), "{html}");
    }

    #[test]
    fn one_file_serves_both_themes() {
        let html = render(yew::props!(BrandLogoProps {
            src: "logo.svg",
            alt: "Acme",
            theme: Theme::Dark,
        }));
        assert_eq!(count(&html, "<img"), 1, "{html}");
        assert!(
            html.contains(&format!(
                "src=\"logo.svg\" alt=\"Acme\" class=\"{}\"",
                class::BRAND_LOGO_IMG
            )),
            "{html}"
        );
    }

    #[test]
    fn an_empty_alt_makes_it_decoration() {
        let html = render(yew::props!(BrandLogoProps {
            src: "logo.svg",
            alt: "",
        }));
        assert!(html.contains("aria-hidden=\"true\""), "{html}");
        assert!(html.contains("alt=\"\""), "{html}");
    }
}
