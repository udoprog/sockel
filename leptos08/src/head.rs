//! PageHead and SectionHead (`style/_heads.scss`).

use crate::class;
use crate::props::{own, text};
use crate::testid::ATTR;
use leptos::attr::custom::custom_attribute;
use leptos::html::custom;
use leptos::prelude::*;

/// A title's heading level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HeadLevel {
    H1,
    H2,
    H3,
    H4,
}

impl HeadLevel {
    pub(crate) fn tag(self) -> &'static str {
        match self {
            HeadLevel::H1 => "h1",
            HeadLevel::H2 => "h2",
            HeadLevel::H3 => "h3",
            HeadLevel::H4 => "h4",
        }
    }
}

/// Which head it is: its classes and its title's element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Head {
    Page,
    Section,
}

impl Head {
    /// The head's classes, its title's and its actions'.
    pub fn classes(self) -> [&'static str; 3] {
        match self {
            Head::Page => [
                class::PAGE_HEAD,
                class::PAGE_HEAD_TITLE,
                class::PAGE_HEAD_ACTIONS,
            ],
            Head::Section => [
                class::SECTION_HEAD,
                class::SECTION_HEAD_TITLE,
                class::SECTION_HEAD_ACTIONS,
            ],
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Head::Page => "h1",
            Head::Section => "h2",
        }
    }
}

/// A head's own classes: `crumb` when it leads back.
fn head_classes(head: &'static str, crumb: bool) -> String {
    classes!(head, crumb.then_some(class::CRUMB))
}

macro_rules! heads {
    ($($(#[$meta:meta])* $name:ident => $kind:expr;)*) => {$(
        $(#[$meta])*
        #[component]
        pub fn $name(
            /// The title's content: text, or formatted names and spans.
            #[prop(into)]
            title: ViewFn,
            /// An icon before the title's text, inside the heading, in the
            /// accent.
            #[prop(into, optional)]
            icon: Option<ViewFn>,
            /// One muted line under the head's row.
            #[prop(into, optional)]
            subtitle: Option<ViewFn>,
            /// The pages above this one, outermost first: each a link, in a
            /// list above the title's row with a chevron after it.
            #[prop(optional)]
            crumbs: Vec<ViewFn>,
            /// The crumbs' accessible name.
            #[prop(into, optional)]
            crumbs_label: MaybeProp<String>,
            /// What explains the page or section (a help tip), after the
            /// heading as its sibling, so the heading's text excludes it.
            #[prop(into, optional)]
            help: Option<ViewFn>,
            /// The title's heading level, instead of the head's own (`h1`
            /// for a page, `h2` for a section).
            #[prop(into, optional)]
            level: Option<HeadLevel>,
            /// What follows the title (a count, a badge), after its help.
            #[prop(into, optional)]
            suffix: Option<ViewFn>,
            /// The title's own classes.
            #[prop(into, optional)]
            title_class: MaybeProp<String>,
            /// The title's test id.
            #[prop(into, optional)]
            testid: MaybeProp<String>,
            /// The head's test id.
            #[prop(into, optional)]
            head_testid: MaybeProp<String>,
            #[prop(into, optional)] class: MaybeProp<String>,
            /// A back link that turns the head into a crumb: the link, a
            /// `/`, then the title.
            #[prop(into, optional)]
            back: Option<ViewFn>,
            /// The crumb's accessible name.
            #[prop(into, optional)]
            back_label: MaybeProp<String>,
            /// What stands between the title and the actions, such as
            /// keywords.
            #[prop(into, optional)]
            meta: Option<ViewFn>,
            /// The meta on a line of its own under the title, the actions
            /// level with the title.
            #[prop(into, optional)]
            meta_below: bool,
            /// The actions, at the end: full-size buttons, the primary last.
            #[prop(optional)]
            children: Option<Children>,
        ) -> impl IntoView {
            let [head, title_own, actions] = $kind.classes();
            let title = custom(level.map_or($kind.tag(), HeadLevel::tag))
                .class(move || classes!(title_own, own(title_class)))
                .add_any_attr(custom_attribute(ATTR, text(testid)))
                .child((
                    icon.map(|icon| view! { <span class=class::HEAD_ICON>{icon.run()}</span> }),
                    title.run(),
                ));
            let trail = (!crumbs.is_empty()).then(|| {
                let crumbs = crumbs.iter().map(|crumb| {
                    view! { <li class=class::HEAD_TRAIL_ITEM>{crumb.run()}</li> }
                });
                view! {
                    <nav class=class::HEAD_TRAIL aria-label=text(crumbs_label)>
                        <ol class=class::HEAD_TRAIL_LIST>{crumbs.collect_view()}</ol>
                    </nav>
                }
            });
            let crumb = back.is_some();
            let (help, suffix) = (help.map(|help| help.run()), suffix.map(|suffix| suffix.run()));
            let heading = match back {
                Some(back) => view! {
                    <nav class=class::PAGE_HEAD_CRUMBS aria-label=text(back_label)>
                        {back.run()}
                        <span class=class::PAGE_HEAD_SEP aria-hidden="true">"/"</span>
                        {title}{help}{suffix}
                    </nav>
                }
                .into_any(),
                None => view! { <div class=class::HEAD_HEADING>{title}{help}{suffix}</div> }
                    .into_any(),
            };
            let meta = meta.map(|meta| meta.run());
            let (heading, meta) = if meta_below {
                let lead = view! { <div class=class::HEAD_LEAD>{heading}{meta}</div> };
                (lead.into_any(), None)
            } else {
                (heading, meta)
            };
            let classes = move || {
                classes!(
                    head_classes(head, crumb),
                    meta_below.then_some(class::META_BELOW),
                    own(class)
                )
            };
            view! {
                <header class={classes} {..custom_attribute(ATTR, text(head_testid))}>
                    {trail}
                    {heading}
                    {meta}
                    {children.map(|children| view! { <div class=actions>{children()}</div> })}
                    {subtitle.map(|subtitle| {
                        view! { <p class=class::HEAD_SUBTITLE>{subtitle.run()}</p> }
                    })}
                </header>
            }
        }
    )*};
}

heads! {
    /// A page's head: its title (`h1`) with its help, and its actions.
    PageHead => Head::Page;
    /// A section's head: its title (`h2`) with its help, and its actions.
    SectionHead => Head::Section;
}
