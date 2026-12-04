//! An icon from a URL (`style/_mask-icon.scss`).

use crate::class;
use crate::testid::with_testid;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MaskIconProps {
    /// The SVG's URL, such as an `Icon::url()` trug-icons generates.
    pub url: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    /// What the icon means ("Delete"): it is then an image for a screen
    /// reader, and decoration without it.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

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
#[function_component]
pub fn MaskIcon(props: &MaskIconProps) -> Html {
    let labelled = props.label.is_some();
    with_testid(
        html! {
            <span class={classes!(class::MASK_ICON, props.class.clone())}
                style={mask_icon_style(&props.url)}
                role={labelled.then_some("img")}
                aria-label={props.label.clone()}
                aria-hidden={(!labelled).then_some("true")}></span>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use yew::LocalServerRenderer;

    fn render(props: MaskIconProps) -> String {
        futures::executor::block_on(
            LocalServerRenderer::<MaskIcon>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn it_is_the_mask_icon_box_with_the_url_in_its_style() {
        let html = render(yew::props!(MaskIconProps {
            url: "icons/x-mark-91c0e2d4.svg",
        }));
        assert!(
            html.contains(&format!("class=\"{}\"", class::MASK_ICON)),
            "{html}"
        );
        assert!(
            html.contains("--icon: url(&quot;icons/x-mark-91c0e2d4.svg&quot;)"),
            "{html}"
        );
        assert!(html.contains("aria-hidden=\"true\""), "{html}");
        assert!(!html.contains("role="), "{html}");
    }

    #[test]
    fn a_label_makes_it_an_image() {
        let html = render(yew::props!(MaskIconProps {
            url: "icons/trash.svg",
            label: "Delete",
        }));
        assert!(html.contains("role=\"img\""), "{html}");
        assert!(html.contains("aria-label=\"Delete\""), "{html}");
        assert!(!html.contains("aria-hidden"), "{html}");
    }

    #[test]
    fn the_url_cannot_end_the_css_string() {
        assert_eq!(
            mask_icon_style("a\"b\\c\nd.svg"),
            "--icon: url(\"a\\\"b\\\\c\\a d.svg\")"
        );
    }
}
