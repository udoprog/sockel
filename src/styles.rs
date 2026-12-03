use yew::prelude::*;

/// Sockel's compiled stylesheet: `style/` built with its defaults, for an
/// app with no Sass of its own (`<Styles css={sockel::STYLESHEET} />`).
pub const STYLESHEET: &str = include_str!(concat!(env!("OUT_DIR"), "/style.css"));

/// The id of the one `<style>` element [`Styles`] fills. A
/// `<link rel="stylesheet">` with this id in the page stands in for it.
pub const STYLE_ID: &str = "sockel-styles";

trait StyleHost {
    /// Whether the element with `id` is a `<link>`.
    fn is_link(&self, id: &str) -> bool;
    /// Adds the style element, or replaces its text.
    fn set_style(&self, id: &str, css: &str);
}

impl StyleHost for web_sys::Document {
    fn is_link(&self, id: &str) -> bool {
        self.get_element_by_id(id)
            .is_some_and(|element| element.tag_name().eq_ignore_ascii_case("link"))
    }

    fn set_style(&self, id: &str, css: &str) {
        if let Some(style) = self.get_element_by_id(id) {
            style.set_text_content(Some(css));
            return;
        }
        let Some(head) = self.head() else { return };
        let Ok(style) = self.create_element("style") else {
            return;
        };
        style.set_id(id);
        style.set_text_content(Some(css));
        let _ = head.append_child(&style);
    }
}

fn ensure_styles(host: &impl StyleHost, css: &str) {
    if !host.is_link(STYLE_ID) {
        host.set_style(STYLE_ID, css);
    }
}

#[derive(Properties, PartialEq)]
pub struct StylesProps {
    /// The page's stylesheet: the app's from sockel-build, which holds
    /// sockel's CSS, or [`STYLESHEET`].
    pub css: &'static str,
}

/// Puts the page's one stylesheet in `<head>` (`<style id="sockel-styles">`),
/// however many times it is mounted. Does nothing when the page links it
/// instead (`<link rel="stylesheet" id="sockel-styles">`).
#[function_component]
pub fn Styles(props: &StylesProps) -> Html {
    use_effect_with(props.css, |css| {
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            ensure_styles(&document, css);
        }
    });
    Html::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Head {
        link: bool,
        styles: RefCell<Vec<(String, String)>>,
    }

    impl StyleHost for Head {
        fn is_link(&self, id: &str) -> bool {
            self.link && id == STYLE_ID
        }

        fn set_style(&self, id: &str, css: &str) {
            let mut styles = self.styles.borrow_mut();
            match styles.iter_mut().find(|(existing, _)| existing == id) {
                Some(style) => style.1 = css.to_owned(),
                None => styles.push((id.to_owned(), css.to_owned())),
            }
        }
    }

    fn only(head: &Head) -> (String, String) {
        let styles = head.styles.borrow();
        assert_eq!(styles.len(), 1);
        styles[0].clone()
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
    fn injects_once() {
        let head = Head::default();
        ensure_styles(&head, STYLESHEET);
        ensure_styles(&head, STYLESHEET);
        assert_eq!(only(&head), (STYLE_ID.to_owned(), STYLESHEET.to_owned()));
    }

    #[test]
    fn the_last_stylesheet_given_is_the_only_one() {
        let app = format!("{STYLESHEET}.app-sidebar {{}}");
        let head = Head::default();
        ensure_styles(&head, STYLESHEET);
        ensure_styles(&head, &app);
        assert_eq!(only(&head), (STYLE_ID.to_owned(), app));
    }

    #[test]
    fn a_linked_stylesheet_is_left_alone() {
        let head = Head {
            link: true,
            ..Head::default()
        };
        ensure_styles(&head, STYLESHEET);
        assert!(head.styles.borrow().is_empty());
    }
}
