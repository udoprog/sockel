//! Another brand's logo, as its owner supplied it (`style/_brand-logo.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, own, text};
use crate::testid::ATTR;

/// The theme a [`BrandLogo`] is shown on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Theme {
    /// A light background: the logo's `src` file.
    Light,
    /// A dark background: the logo's `dark` file.
    Dark,
}

/// Another company's or product's logo, such as GitHub's on a link to a
/// repository: an `<img>` of the owner's own file, `--glyph-size` tall (`1em`)
/// and as wide as the file's proportions make it, so it sits where an `Icon`
/// does.
///
/// Brand guidelines forbid recolouring a logo, so it is never drawn in the
/// text's colour as [`MaskIcon`](crate::MaskIcon) draws an icon. The owner
/// supplies a file for each theme instead: `src` is shown on a light theme and
/// `dark` on a dark one. Which is the system's (`prefers-color-scheme`), unless
/// the app sets `data-theme="light"` or `data-theme="dark"` on `:root`, or
/// passes `theme`.
#[component]
pub fn BrandLogo(
    /// The URL of the owner's file for a light theme, or for both when `dark`
    /// is unset.
    #[prop(into)]
    src: Signal<String>,
    /// The URL of the owner's file for a dark theme.
    #[prop(into, optional)]
    dark: MaybeProp<String>,
    /// What the logo stands for ("GitHub"), or `""` when a label beside it
    /// already names it: it is then decoration.
    #[prop(into)]
    alt: Signal<String>,
    /// Which file to show, for an app whose theme is neither the system's
    /// nor set by `data-theme` on `:root`.
    #[prop(into, optional)]
    theme: MaybeProp<Theme>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let img = move |src: String, theme: Option<&'static str>| {
        view! { <img class=classes!(class::BRAND_LOGO_IMG, theme) src=src alt=move || get(alt) /> }
    };
    let files = move || {
        let src = get(src);
        match (own(dark), own(theme)) {
            (Some(dark), Some(Theme::Dark)) => (img(dark, None), None),
            (Some(dark), None) => (
                img(src, Some(class::BRAND_LOGO_LIGHT)),
                Some(img(dark, Some(class::BRAND_LOGO_DARK))),
            ),
            _ => (img(src, None), None),
        }
    };
    view! {
        <span class=move || classes!(class::BRAND_LOGO, own(class))
            aria-hidden=move || get(alt).is_empty().then_some("true")
            {..custom_attribute(ATTR, text(testid))}>
            {files}
        </span>
    }
}
