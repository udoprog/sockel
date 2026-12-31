use leptos::children::ToChildren;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use sockel_leptos08::{PageHead, PageHeadProps, SectionHead, SectionHeadProps, class as sockel};

use super::{Twin, joined};
use crate::class;
use crate::pages::heads::Shown;

fn link(name: &'static str) -> ViewFn {
    ViewFn::from(move || {
        view! { <a href="#" on:click=|e: MouseEvent| e.prevent_default()>{name}</a> }
    })
}

fn actions(labels: Vec<String>) -> AnyView {
    let last = labels.len();
    (1..=last)
        .zip(labels)
        .map(|(n, label)| {
            let primary = if n == last { class::PRIMARY } else { "" };
            view! {
                <button type="button" class=joined(&[class::BUTTON, primary])>
                    <span aria-hidden="true">"+"</span>
                    <span class=class::LABEL_TEXT>{label}</span>
                </button>
            }
        })
        .collect_view()
        .into_any()
}

/// Fills in the props a PageHead and a SectionHead share.
macro_rules! head {
    ($component:ident, $props:ident, $s:ident) => {{
        let s: Shown = $s;
        let title = s.title.of("The title");
        let span = s.title_span;
        let test = move |id: &'static str| s.testids.then(|| id.to_owned());
        let modifiers = joined(&[
            if s.compact { sockel::COMPACT } else { "" },
            if s.one_row { sockel::ONE_ROW } else { "" },
            if s.label { sockel::LABEL } else { "" },
            if s.list { sockel::LIST } else { "" },
            if s.nested { sockel::NESTED } else { "" },
        ]);
        let mut props = $props::builder()
            .title(move || {
                let title = title.clone();
                if span {
                    view! { {title}" "<span class=class::MUTED>"(span)"</span> }.into_any()
                } else {
                    title.into_any()
                }
            })
            .crumbs(
                ["Home", "Section", "Parent"]
                    .into_iter()
                    .take(s.crumbs)
                    .map(link)
                    .collect(),
            )
            .crumbs_label((s.crumbs > 0).then(|| "Trail".to_owned()))
            .help_testid(test("head-help"))
            .title_class(s.title_class.to_owned())
            .title_testid(test("head-title"))
            .head_testid(test("head"))
            .class(modifiers)
            .back_label(s.back.then(|| "Breadcrumb".to_owned()))
            .meta_below(s.meta_below)
            .build();
        props.icon = s.icon.then(|| ViewFn::from(|| "\u{2605}"));
        props.subtitle = s
            .subtitle
            .then(|| ViewFn::from(|| "A muted subtitle under the heading"));
        props.help = s.help.then(|| {
            ViewFn::from(|| {
                view! {
                    <button type="button" class=class::HELP_TIP aria-label="Help"
                        title="What this is">"?"</button>
                }
            })
        });
        props.level = s.level.map(Twin::twin);
        props.suffix = s
            .suffix
            .then(|| ViewFn::from(|| view! { <span class=class::CHIP>"12"</span> }));
        props.back = s.back.then(|| {
            ViewFn::from(|| {
                view! {
                    <a href="#" class=sockel::PAGE_HEAD_BACK
                        on:click=|e: MouseEvent| e.prevent_default()>
                        <span aria-hidden="true">"←"</span>
                        <span class=joined(&[class::LABEL_TEXT, sockel::PAGE_HEAD_BACK_LABEL])>
                            "Back"
                        </span>
                    </a>
                }
            })
        });
        props.meta = s.meta.then(|| {
            ViewFn::from(|| {
                view! {
                    <div class=sockel::PAGE_HEAD_META>
                        <span class=class::CHIP>"keyword"</span>
                        <span class=class::CHIP>"another"</span>
                    </div>
                }
            })
        });
        let labels: Vec<String> = (1..=s.actions)
            .map(|n| s.labels.of(&format!("Action {n}")))
            .collect();
        props.children =
            (!labels.is_empty()).then(|| ToChildren::to_children(move || actions(labels)));
        $component(props).into_any()
    }};
}

pub fn head(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    // Every slot of a head is what it is, so the head is built anew.
    (move || {
        let s = state.get();
        if s.page {
            head!(PageHead, PageHeadProps, s)
        } else {
            head!(SectionHead, SectionHeadProps, s)
        }
    })
    .into_any()
}
