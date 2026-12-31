use leptos::html::custom;
use leptos::prelude::*;
use sockel_leptos08::{Card, Cluster, Gap, Stack, TextInput, Toolbar, ToolbarSpacer};

use super::{Fields, joined};
use crate::class;
use crate::controls::Text;
use crate::pages::layout::{CardShown, ClusterShown, StackShown, ToolbarShown};

/// The sample items of [`crate::controls::samples`].
fn samples(container: &str, count: usize, text: Text, mixed: bool, paragraphs: bool) -> AnyView {
    let tag = match container {
        "ul" | "ol" => "li",
        _ if paragraphs => "p",
        _ => "div",
    };
    (1..=count)
        .map(|n| {
            let tall = if mixed && n % 2 == 0 { class::TALL } else { "" };
            custom(tag)
                .class(joined(&[class::SAMPLE, tall]))
                .child(text.of(&format!("Item {n}")))
        })
        .collect_view()
        .into_any()
}

/// The button of [`crate::controls::button`].
fn button(label: String, small: bool) -> impl IntoView {
    let small = if small { class::SMALL } else { "" };
    view! {
        <button type="button" class=joined(&[class::BUTTON, small])>
            <span aria-hidden="true">"+"</span>
            <span class=class::LABEL_TEXT>{label}</span>
        </button>
    }
}

pub fn stack(state: ArcRwSignal<StackShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let tag = set.get(|s| s.tag);
    let items = set.get(|s| (s.tag, s.count, s.text, s.paragraphs));
    // The element is what the stack is built as.
    (move || {
        view! {
            <Stack gap=set.twin(|s| s.gap) tag=tag.get() flush=set.get(|s| s.flush)
                class=class::OUTLINED>
                {move || {
                    let (tag, count, text, paragraphs) = items.get();
                    samples(tag, count, text, false, paragraphs)
                }}
            </Stack>
        }
    })
    .into_any()
}

pub fn cluster(state: ArcRwSignal<ClusterShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let tag = set.get(|s| s.tag);
    let items = set.get(|s| (s.tag, s.count, s.text, s.mixed, s.paragraphs));
    (move || {
        view! {
            <Cluster gap=set.twin(|s| s.gap) justify=set.twin(|s| s.justify)
                align=set.twin(|s| s.align) nowrap=set.get(|s| s.nowrap)
                inline=set.get(|s| s.inline) lines=set.get(|s| s.lines)
                flush=set.get(|s| s.flush) tag=tag.get() class=class::OUTLINED>
                {move || {
                    let (tag, count, text, mixed, paragraphs) = items.get();
                    samples(tag, count, text, mixed, paragraphs)
                }}
            </Cluster>
        }
    })
    .into_any()
}

pub fn toolbar(state: ArcRwSignal<ToolbarShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let buttons = set.get(|s| (s.spacer, s.small, s.count, s.text));
    view! {
        <Toolbar label="Showcase toolbar" boxed=set.get(|s| s.boxed) gap=set.twin(|s| s.gap)>
            {move || {
                let (spacer, small, count, text) = buttons.get();
                let half = count.div_ceil(2);
                let part = |range: std::ops::RangeInclusive<usize>| {
                    range
                        .map(|n| button(text.of(&format!("Action {n}")), small))
                        .collect_view()
                };
                view! {
                    {part(1..=half)}
                    {spacer.then(|| view! { <ToolbarSpacer /> })}
                    {part(half + 1..=count)}
                }
            }}
        </Toolbar>
    }
    .into_any()
}

pub fn card(state: ArcRwSignal<CardShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let tag = set.get(|s| s.tag);
    let content = set.get(|s| (s.tag, s.list, s.text));
    let stacked = set.get(|s| s.stacked);
    let content = move || {
        let (tag, list, text) = content.get();
        let content = if list {
            view! { <Stack gap=Gap::Hair>{samples("div", 4, text, false, false)}</Stack> }
                .into_any()
        } else {
            view! { <p class=class::PROSE>{text.of("A card's content")}</p> }.into_any()
        };
        match tag {
            "ul" | "ol" => view! { <li>{content}</li> }.into_any(),
            _ => content,
        }
    };
    let row = move || {
        stacked.get().then(|| {
            view! {
                <Cluster>
                    <TextInput value="" on_input=|_| () label="Name"
                        class=joined(&[sockel_leptos08::class::IN_ROW, sockel_leptos08::class::LEAST]) />
                    {button("Save".to_owned(), false)}
                </Cluster>
            }
        })
    };
    (move || {
        view! {
            <Card inset=set.twin(|s| s.inset) tag=tag.get()
                class=sockel_leptos08::class::SHRINK
                gap=Signal::derive(move || stacked.get().then_some(Gap::Normal))>
                {content}
                {row}
            </Card>
        }
    })
    .into_any()
}
