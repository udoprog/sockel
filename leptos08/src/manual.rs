//! Manual: a manual's navigation and pages (`style/_manual.scss`).

use leptos::attr::custom::custom_attribute;
#[cfg(feature = "manual-loading")]
use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::l10n::{Args, Phrases, Translator, id, translated, use_phrases};
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{
    Gap, ManualItem, ManualRef, ManualSource, NavItem, NavList, PageHead, SectionHead, Stack, class,
};
#[cfg(feature = "manual-loading")]
use crate::{LoadState, Loadable, LoadableProps};

/// A manual's classes.
pub fn manual() -> String {
    class::MANUAL.to_owned()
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
    let mut args = Args::new();
    args.set("site", site);

    let Some(manual) = manual else {
        return translated(translator, id!("sockel-manual-title-loading"), &args);
    };

    match manual.page(route) {
        Some(page) => {
            args.set("page", page.title());
            translated(translator, id!("sockel-manual-title"), &args)
        }
        None => translated(translator, id!("sockel-manual-title-not-found"), &args),
    }
}

/// What a [`Manual`] shows, and where.
#[derive(Clone, Copy)]
struct Shown {
    manual: Signal<ManualRef>,
    /// Whether the manual shows once it is there.
    ready: Memo<bool>,
    route: Memo<String>,
    source_label: Signal<String>,
    phrases: Phrases,
}

impl Shown {
    fn with(self, view: impl FnOnce(&dyn ManualSource) -> AnyView) -> Option<AnyView> {
        self.manual
            .try_with(|manual| {
                let ready = self.ready.try_get().unwrap_or_default();
                manual.get().filter(|_| ready).map(view)
            })
            .flatten()
    }

    fn article(self) -> Option<AnyView> {
        let route = self.route.try_get().unwrap_or_default();
        self.with(|manual| article(manual, &route, self.source_label, self.phrases))
    }
}

// `manual-loading` adds props, which a component's own cannot do by `cfg`.
macro_rules! manual_component {
    (($($props:tt)*) |$manual:ident, $phrases:ident, $page:ident| $state:expr, $body:expr) => {
        /// A manual, such as trug-manual's: its navigation (the contents, then a
        /// group per heading of the contents page, the pages under a page indented
        /// below it, the current page marked by `aria-current`) beside the current
        /// page, with a link to its source, or a not-found page linking to the
        /// contents. Without a manual the navigation is empty and so is the page,
        /// which with the `manual-loading` feature shows a skeleton, or an error by
        /// `state`. Routing and scrolling to a heading are the app's.
        ///
        /// It renders an `<aside>` and an `<article>`, no landmark of its own: put it
        /// in the site's `<main>`, such as an `AppShell`'s.
        #[component]
        pub fn Manual(
            #[prop(into, optional)] class: MaybeProp<String>,
            /// The manual, once the app has it: a [`ManualRef`] of any
            /// [`ManualSource`], `&'static` (such as what
            /// `trug_manual::include!()` returns) or an `Arc` of one, or a
            /// signal of one. Without one the navigation and page are empty, a
            /// skeleton with `manual-loading`.
            #[prop(into, optional)]
            manual: Signal<ManualRef>,
            /// The current page's route, without the manual's prefix: `""` is
            /// the contents.
            #[prop(into)]
            route: Signal<String>,
            $($props)*
            /// The navigation's accessible name, else the catalog's.
            #[prop(into, optional)]
            nav_label: MaybeProp<String>,
            /// The link to a page's source (its `blob`), else the catalog's.
            #[prop(into, optional)]
            source_label: MaybeProp<String>,
            #[prop(into, optional)] testid: MaybeProp<String>,
        ) -> impl IntoView {
            let $phrases = use_phrases();
            let $manual = manual;
            let ready = $state;
            let shown = Shown {
                manual,
                ready: Memo::new(move |_| ready()),
                route: Memo::new(move |_| get(route)),
                source_label: $phrases.label(source_label, id!("sockel-manual-source-link")),
                phrases: $phrases,
            };
            let nav_label = $phrases.label(nav_label, id!("sockel-manual-navigation"));
            let nav = move || shown.with(|manual| navigation(manual, shown, nav_label));
            let $page = move || {
                view! { <Stack gap=Gap::Loose>{move || shown.article()}</Stack> }.into_any()
            };
            let page = $body;
            view! {
                <div class=move || classes!(self::manual(), own(class))
                    {..custom_attribute(ATTR, text(testid))}>
                    <div class=class::MANUAL_COLUMNS>
                        <aside class=class::MANUAL_NAV>{nav}</aside>
                        <article class=class::MANUAL_PAGE>{page}</article>
                    </div>
                </div>
            }
        }
    };
}

#[cfg(not(feature = "manual-loading"))]
manual_component! { () |_manual, phrases, page| || true, page() }

#[cfg(feature = "manual-loading")]
manual_component! {
    (
        /// Overrides what `manual` implies: [`LoadState::Ready`] with one,
        /// else [`LoadState::Loading`].
        #[prop(into, optional)]
        state: MaybeProp<LoadState>,
        /// Why the manual could not be loaded, under the error.
        #[prop(into, optional)]
        error_cause: MaybeProp<String>,
        /// Shows the error's retry button.
        #[prop(into, optional)]
        on_retry: Option<Callback<MouseEvent>>,
    )
    |manual, phrases, page| move || load_state(manual, state) == LoadState::Ready, {
        let error = Signal::derive(move || phrases.say(id!("sockel-manual-error")));
        let mut loadable = LoadableProps::builder()
            .state(Signal::derive(move || load_state(manual, state)))
            .rows(12)
            .error(error)
            .error_cause(error_cause)
            .children(std::sync::Arc::new(page))
            .build();
        loadable.on_retry = on_retry;
        Loadable(loadable)
    }
}

#[cfg(feature = "manual-loading")]
fn load_state(manual: Signal<ManualRef>, state: MaybeProp<LoadState>) -> LoadState {
    let there = manual.try_with(|manual| manual.get().is_some());
    own(state).unwrap_or(match there {
        Some(true) => LoadState::Ready,
        _ => LoadState::Loading,
    })
}

fn article(
    manual: &dyn ManualSource,
    route: &str,
    source_label: Signal<String>,
    phrases: Phrases,
) -> AnyView {
    let Some(page) = manual.page(route) else {
        return view! {
            <PageHead title=move || phrases.say(id!("sockel-manual-not-found")) />
            <p>
                {move || phrases.say(id!("sockel-manual-not-found-before"))}
                <a href=manual.href("")>
                    {move || phrases.say(id!("sockel-manual-not-found-link"))}
                </a>
                {move || phrases.say(id!("sockel-manual-not-found-after"))}
            </p>
        }
        .into_any();
    };

    let head = (!page.has_heading()).then(|| {
        let title = page.title().to_owned();
        view! { <PageHead title=move || title.clone() /> }
    });
    let source = page.blob().map(|blob| {
        view! {
            <a href=blob.to_owned() class=class::MANUAL_SOURCE>{move || get(source_label)}</a>
        }
    });
    view! {
        {head}
        <div class=class::MARKDOWN inner_html=page.html().to_owned()></div>
        {source}
    }
    .into_any()
}

fn navigation(manual: &dyn ManualSource, shown: Shown, label: Signal<String>) -> AnyView {
    let home = manual.href("");
    let contents = Signal::derive(move || {
        let contents = shown.phrases.say(id!("sockel-manual-contents"));
        vec![NavItem::new("", contents).href(home.clone())]
    });
    let navigation = manual.navigation();
    let groups = navigation.groups().iter().map(|group| {
        let title = group.title().to_owned();
        let pages = nav_tree(manual, group.title(), group.items(), shown.route);
        view! {
            <Stack gap=Gap::Snug>
                <SectionHead title=move || title.clone() class=class::LABEL />
                {pages}
            </Stack>
        }
    });
    let groups = groups.collect_view();
    view! {
        <Stack gap=Gap::Loose>
            <NavList label value=shown.route items=contents />
            {groups}
        </Stack>
    }
    .into_any()
}

/// `items` as navigation lists, the pages under an item in an indented
/// branch after it.
fn nav_tree(
    manual: &dyn ManualSource,
    label: &str,
    items: &[ManualItem<'_>],
    current: Memo<String>,
) -> AnyView {
    let mut parts = Vec::new();
    let mut run = Vec::new();

    let list = |run: &mut Vec<NavItem>| {
        let items = std::mem::take(run);
        view! { <NavList label=label.to_owned() value=current items /> }.into_any()
    };

    for item in items {
        run.push(NavItem::new(item.route(), item.label()).href(manual.href(item.route())));

        if !item.children().is_empty() {
            parts.push(list(&mut run));
            let branch = nav_tree(manual, item.label(), item.children(), current);
            parts.push(
                view! { <Stack gap=Gap::Snug class=class::MANUAL_BRANCH>{branch}</Stack> }
                    .into_any(),
            );
        }
    }

    if !run.is_empty() {
        parts.push(list(&mut run));
    }

    view! { <Stack gap=Gap::Snug>{parts}</Stack> }.into_any()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::thread;

    use super::*;
    use crate::l10n::{Message, Text, Translate, provide_translator};
    use crate::{ManualGroup, ManualNavigation, ManualPage};

    struct Sample {
        title: String,
    }

    impl ManualSource for Sample {
        fn href(&self, route: &str) -> String {
            format!("#/{route}")
        }

        fn page(&self, route: &str) -> Option<ManualPage<'_>> {
            (route == "guide").then(|| ManualPage::new(&self.title, "<p>Hi</p>"))
        }

        fn navigation(&self) -> ManualNavigation<'_> {
            let guide = ManualItem::new("guide", &self.title);
            [ManualGroup::new("Learning").with_items([guide])]
                .into_iter()
                .collect()
        }
    }

    #[derive(PartialEq)]
    struct Swedish;

    impl Translate for Swedish {
        fn translate(&self, message: &Message<'_>) -> Option<Text> {
            (message.id() == "sockel-manual-contents").then(|| Arc::<str>::from("Innehåll").into())
        }
    }

    /// As on a server, which may render an app on another thread than the one
    /// that set it up.
    #[test]
    fn a_translator_and_a_manual_render_on_another_thread() {
        crate::idle::init();
        let owner = Owner::new();
        let translator = Translator::new(Swedish);
        let shared = ManualRef::from(Arc::new(Sample {
            title: "Guide".to_owned(),
        }));
        let derived = owner.with(|| {
            provide_translator(move || translator.clone());
            let shared = shared.clone();
            Signal::derive(move || shared.clone())
        });

        let rendered = thread::spawn(move || {
            owner.with(|| {
                let plain = view! { <Manual manual=shared route="guide" /> }.to_html();
                let followed = view! { <Manual manual=derived route="guide" /> }.to_html();
                [plain, followed]
            })
        });

        let contents = if cfg!(feature = "l10n") {
            "Innehåll"
        } else {
            "Contents"
        };
        for html in rendered.join().unwrap() {
            assert!(html.contains("<p>Hi</p>"), "{html}");
            assert!(html.contains("Learning"), "{html}");
            assert!(html.contains(contents), "{html}");
        }
    }
}
