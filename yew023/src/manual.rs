//! Manual: a manual's navigation and pages (`style/_manual.scss`).

use crate::l10n::Say;
use crate::l10n::id;
use crate::l10n::use_translator;
use crate::l10n::{Args, Translator};
use yew::prelude::*;

use crate::{ManualItem, ManualRef, ManualSource};

use crate::l10n::label;
use crate::testid::with_testid;
use crate::{Gap, NavItem, NavList, PageHead, SectionHead, Stack, class};
#[cfg(feature = "manual-loading")]
use crate::{LoadState, Loadable};

#[derive(Properties, PartialEq)]
pub struct ManualProps {
    #[prop_or_default]
    pub class: Classes,
    /// The manual, once the app has it: any [`ManualSource`], `&'static`
    /// (such as what `trug_manual::include!()` returns), an `Arc` of one or an
    /// `Option` of either. Without one the navigation and page are empty, a
    /// skeleton with `manual-loading`.
    #[prop_or_default]
    pub manual: ManualRef,
    /// The current page's route, without the manual's prefix: `""` is the
    /// contents.
    pub route: AttrValue,
    #[cfg(feature = "manual-loading")]
    /// Overrides what `manual` implies: [`LoadState::Ready`] with one,
    /// else [`LoadState::Loading`].
    #[prop_or_default]
    pub state: Option<LoadState>,
    #[cfg(feature = "manual-loading")]
    /// Why the manual could not be loaded, under the error.
    #[prop_or_default]
    pub error_cause: Option<AttrValue>,
    #[cfg(feature = "manual-loading")]
    /// Shows the error's retry button.
    #[prop_or_default]
    pub on_retry: Option<Callback<MouseEvent>>,
    /// The navigation's accessible name, else the catalog's.
    #[prop_or_default]
    pub nav_label: Option<AttrValue>,
    /// The link to a page's source (its `blob`), else the catalog's.
    #[prop_or_default]
    pub source_label: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A manual's classes.
pub fn manual() -> Classes {
    classes!(class::MANUAL)
}

/// The window title of `route`: `<page> · <site> manual`, `Not found ·
/// <site> manual` for a route the manual lacks, and `<site> manual` while
/// there is no manual yet. In the `translator`'s language with `l10n`, else
/// English.
pub fn manual_title(
    translator: Option<&Translator>,
    manual: Option<&dyn ManualSource>,
    route: &str,
    site: &str,
) -> String {
    let phrases = translator.cloned();
    let mut args = Args::new();
    args.set("site", site);

    let Some(manual) = manual else {
        return phrases.say_with(id!("sockel-manual-title-loading"), &args);
    };

    match manual.page(route) {
        Some(page) => {
            args.set("page", page.title());
            phrases.say_with(id!("sockel-manual-title"), &args)
        }
        None => phrases.say_with(id!("sockel-manual-title-not-found"), &args),
    }
}

/// A manual, such as trug-manual's: its navigation (the contents, then a
/// group per heading of the contents page, the pages under a page indented
/// below it, the current page marked by `aria-current`) beside the current
/// page, with a link to its source, or a not-found page linking to the
/// contents. Without a manual the navigation is empty and so is the page,
/// which with the `manual-loading` feature shows a skeleton, or an error by
/// `state`. Routing and scrolling to a heading are the app's.
///
/// It renders an `<aside>` and an `<article>`, no landmark of its own: put it
/// in the site's `<main>`, such as an [`AppShell`](crate::AppShell)'s.
#[function_component]
pub fn Manual(props: &ManualProps) -> Html {
    let phrases = use_translator();
    let manual = props.manual.get();
    #[cfg(feature = "manual-loading")]
    let state = props.state.unwrap_or(match manual {
        Some(..) => LoadState::Ready,
        None => LoadState::Loading,
    });
    #[cfg(feature = "manual-loading")]
    let manual = manual.filter(|_| state == LoadState::Ready);
    let nav_label = label(&phrases, &props.nav_label, id!("sockel-manual-navigation"));

    let (nav, article) = match manual {
        Some(manual) => (
            navigation(manual, &props.route, &nav_label, &phrases),
            article(manual, &props.route, &props.source_label, &phrases),
        ),
        None => (Html::default(), Html::default()),
    };

    let page = html! { <Stack gap={Gap::Loose}>{ article }</Stack> };
    #[cfg(feature = "manual-loading")]
    let page = html! {
        <Loadable {state} rows={12} error_cause={props.error_cause.clone()}
            on_retry={props.on_retry.clone()}
            error={AttrValue::from(phrases.say(id!("sockel-manual-error")))}>
            { page }
        </Loadable>
    };

    with_testid(
        html! {
            <div class={classes!(self::manual(), props.class.clone())}>
                <div class={class::MANUAL_COLUMNS}>
                    <aside class={class::MANUAL_NAV}>{ nav }</aside>
                    <article class={class::MANUAL_PAGE}>{ page }</article>
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

fn article(
    manual: &dyn ManualSource,
    route: &str,
    source_label: &Option<AttrValue>,
    phrases: &Option<Translator>,
) -> Html {
    let Some(page) = manual.page(route) else {
        return html! {
            <>
                <PageHead title={html! { phrases.say(id!("sockel-manual-not-found")).to_string() }} />
                <p>
                    { phrases.say(id!("sockel-manual-not-found-before")).to_string() }
                    <a href={manual.href("")}>{ phrases.say(id!("sockel-manual-not-found-link")).to_string() }</a>
                    { phrases.say(id!("sockel-manual-not-found-after")).to_string() }
                </p>
            </>
        };
    };

    html! {
        <>
            if !page.has_heading() {
                <PageHead title={html! { page.title().to_owned() }} />
            }
            <div class={class::MARKDOWN}>
                { Html::from_html_unchecked(AttrValue::from(page.html().to_owned())) }
            </div>
            if let Some(blob) = page.blob() {
                <a href={blob.to_owned()} class={class::MANUAL_SOURCE}>
                    { label(phrases, source_label, id!("sockel-manual-source-link")) }
                </a>
            }
        </>
    }
}

fn navigation(
    manual: &dyn ManualSource,
    route: &AttrValue,
    label: &AttrValue,
    phrases: &Option<Translator>,
) -> Html {
    let contents = phrases.say(id!("sockel-manual-contents")).to_string();

    html! {
        <Stack gap={Gap::Loose}>
            <NavList label={label.clone()} value={route.clone()}
                items={vec![NavItem::new("", contents).href(manual.href(""))]} />
            { for manual.navigation().groups().iter().map(|group| html! {
                <Stack gap={Gap::Snug}>
                    <SectionHead title={html! { group.title().to_owned() }} class={class::LABEL} />
                    { nav_tree(manual, group.title(), group.items(), route) }
                </Stack>
            }) }
        </Stack>
    }
}

/// `items` as navigation lists, the pages under an item in an indented
/// branch after it.
fn nav_tree(
    manual: &dyn ManualSource,
    label: &str,
    items: &[ManualItem<'_>],
    current: &AttrValue,
) -> Html {
    let mut parts = Vec::new();
    let mut run = Vec::new();

    let list = |run: &mut Vec<NavItem>| {
        html! {
            <NavList label={label.to_owned()} value={current.clone()} items={std::mem::take(run)} />
        }
    };

    for item in items {
        run.push(
            NavItem::new(item.route().to_owned(), item.label().to_owned())
                .href(manual.href(item.route())),
        );

        if !item.children().is_empty() {
            parts.push(list(&mut run));
            parts.push(html! {
                <Stack gap={Gap::Snug} class={class::MANUAL_BRANCH}>
                    { nav_tree(manual, item.label(), item.children(), current) }
                </Stack>
            });
        }
    }

    if !run.is_empty() {
        parts.push(list(&mut run));
    }

    html! { <Stack gap={Gap::Snug}>{ for parts }</Stack> }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{ManualGroup, ManualNavigation, ManualPage};
    use yew::LocalServerRenderer;

    /// A manual of three pages, as trug-manual's would be.
    #[derive(PartialEq)]
    struct Sample;

    fn pages() -> [(&'static str, ManualPage<'static>); 3] {
        [
            (
                "",
                ManualPage::new("Contents", "<h1 id=\"contents\">Contents</h1>")
                    .with_heading(true)
                    .with_blob("https://example.com/blob/main/manual/README.md"),
            ),
            (
                "guide",
                ManualPage::new("Guide", "<p>Read <code>this</code>.</p>")
                    .with_heading(false)
                    .with_blob("https://example.com/blob/main/manual/guide.md"),
            ),
            (
                "guide/deep",
                ManualPage::new("Deep", "<h1 id=\"deep\">Deep</h1>").with_heading(true),
            ),
        ]
    }

    impl ManualSource for Sample {
        fn href(&self, route: &str) -> String {
            format!("#/manual/{route}")
        }

        fn page(&self, route: &str) -> Option<ManualPage<'_>> {
            pages()
                .into_iter()
                .find(|(r, _)| *r == route)
                .map(|(_, page)| page)
        }

        fn navigation(&self) -> ManualNavigation<'_> {
            let deep = ManualItem::new("guide/deep", "Deep");
            let guide = ManualItem::new("guide", "Guide").with_children([deep]);
            [ManualGroup::new("Learning").with_items([guide])]
                .into_iter()
                .collect()
        }
    }

    static SAMPLE: Sample = Sample;

    fn sample() -> Arc<Sample> {
        Arc::new(Sample)
    }

    fn render(props: ManualProps) -> String {
        futures::executor::block_on(
            LocalServerRenderer::<Manual>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn at(route: &'static str) -> String {
        render(yew::props!(ManualProps {
            manual: Some(sample()),
            route: route
        }))
    }

    #[test]
    fn a_static_manual_renders_as_a_shared_one_does() {
        let html = render(yew::props!(ManualProps {
            manual: Some(&SAMPLE),
            route: "guide"
        }));
        assert_eq!(html, at("guide"));
        assert!(!html.contains("<main"), "{html}");
        let html = render(yew::props!(ManualProps {
            manual: ManualRef::from(&SAMPLE),
            route: "guide"
        }));
        assert_eq!(html, at("guide"));
    }

    #[test]
    fn the_manual_is_its_class() {
        let names: Vec<String> = manual().into_iter().map(|c| c.to_string()).collect();
        assert_eq!(names, [class::MANUAL]);
    }

    #[test]
    fn a_page_without_its_own_heading_gets_a_page_head_and_its_source_link() {
        let html = at("guide");
        assert!(html.contains(class::PAGE_HEAD), "{html}");
        assert!(html.contains(">Guide</h1>"), "{html}");
        assert!(
            html.contains(&format!(
                "class=\"{}\"><p>Read <code>this</code>.</p>",
                class::MARKDOWN
            )),
            "{html}"
        );
        assert!(
            html.contains("href=\"https://example.com/blob/main/manual/guide.md\""),
            "{html}"
        );
        assert!(html.contains("View this page on GitHub"), "{html}");
    }

    #[test]
    fn a_page_with_its_own_heading_and_no_source_has_neither() {
        let html = at("guide/deep");
        assert!(!html.contains(class::PAGE_HEAD), "{html}");
        assert!(!html.contains("View this page"), "{html}");
    }

    #[test]
    fn the_current_page_alone_is_current_and_children_nest_in_a_branch() {
        let html = at("guide/deep");
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{html}");
        let current = html.find("aria-current").unwrap();
        let branch = html.find(class::MANUAL_BRANCH).unwrap();
        assert!(branch < current, "{html}");
        assert!(html.contains("href=\"#/manual/guide/deep\""), "{html}");
        assert!(html.contains(">Learning<"), "{html}");
        assert!(html.contains(">Contents<"), "{html}");
        assert!(html.contains("href=\"#/manual/\""), "{html}");
    }

    #[test]
    fn an_unknown_page_is_not_found_with_a_link_to_the_contents() {
        let html = at("nope");
        assert!(html.contains(">Page not found</h1>"), "{html}");
        assert!(
            html.contains("<a href=\"#/manual/\">its contents</a>"),
            "{html}"
        );
        assert_eq!(html.matches("aria-current").count(), 0, "{html}");
    }

    #[test]
    #[cfg(not(feature = "manual-loading"))]
    fn without_a_manual_the_page_and_navigation_are_empty() {
        let html = render(yew::props!(ManualProps { route: "guide" }));
        assert!(!html.contains("aria-busy"), "{html}");
        assert!(!html.contains(class::NAV_LIST), "{html}");
        assert!(!html.contains("Page not found"), "{html}");
        assert!(
            html.contains(&format!("<article class=\"{}\"><div", class::MANUAL_PAGE)),
            "{html}"
        );
    }

    #[test]
    #[cfg(feature = "manual-loading")]
    fn without_a_manual_it_loads_and_an_error_is_an_alert() {
        let html = render(yew::props!(ManualProps { route: "guide" }));
        assert!(html.contains("aria-busy=\"true\""), "{html}");
        assert!(!html.contains(class::NAV_LIST), "{html}");
        let html = render(yew::props!(ManualProps {
            route: "guide",
            state: Some(LoadState::Error),
            error_cause: Some(AttrValue::from("offline"))
        }));
        assert!(html.contains("role=\"alert\""), "{html}");
        assert!(html.contains("The manual could not be loaded."), "{html}");
        assert!(html.contains("offline"), "{html}");
    }

    #[test]
    fn the_title_names_the_page_the_site_and_a_missing_page() {
        let title = |route| manual_title(None, Some(&SAMPLE), route, "kick");
        assert_eq!(title("guide"), "Guide · kick manual");
        assert_eq!(title("nope"), "Not found · kick manual");
        assert_eq!(manual_title(None, None, "guide", "kick"), "kick manual");
    }

    #[cfg(feature = "l10n")]
    #[test]
    fn the_title_is_in_the_translator_s_language() {
        use crate::l10n::testing::{SV_SE, translator};

        let sv = translator(SV_SE);
        let title = manual_title(Some(&sv), Some(&SAMPLE), "guide", "kick");
        assert!(
            title.contains("Guide") && title.ends_with("s manual"),
            "{title}"
        );
    }
}
