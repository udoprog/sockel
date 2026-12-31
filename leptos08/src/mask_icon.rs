//! An icon from a URL (`style/_mask-icon.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, own, text};
use crate::testid::ATTR;

/// The inline style giving [`MaskIcon`] its `url`: `--icon: url("<url>")`.
pub fn mask_icon_style(url: &str) -> String {
    let mut style = String::from("--icon: url(\"");
    for c in url.chars() {
        match c {
            '"' | '\\' => {
                style.push('\\');
                style.push(c);
            }
            '\n' | '\r' | '\x0c' => style.push_str(&format!("\\{:x} ", u32::from(c))),
            c => style.push(c),
        }
    }
    style.push_str("\")");
    style
}

/// An SVG drawn in the text's colour in the `--glyph-size` box `Icon` uses:
/// only its shape counts, cut as a mask. Made for the icons trug-icons bundles,
/// sockel's own `icons/` set among them.
#[component]
pub fn MaskIcon(
    /// The SVG's URL, such as an `Icon::url()` trug-icons generates.
    #[prop(into)]
    url: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What the icon means ("Delete"): it is then an image for a screen
    /// reader, and decoration without it.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span class=move || classes!(class::MASK_ICON, own(class))
            style=move || mask_icon_style(&get(url))
            role=move || own(label).map(|_| "img")
            aria-label=text(label)
            aria-hidden=move || own(label).is_none().then_some("true")
            {..custom_attribute(ATTR, text(testid))}></span>
    }
}
