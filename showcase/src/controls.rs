//! The controls a page sets its component's props with, and the frames it
//! shows the component in.

use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::class;
use crate::code::CodeCard;

use sockel_yew023::{Card, Cluster, Gap, SectionHead, Stack};

#[derive(Properties, PartialEq)]
pub struct SelectProps<T: PartialEq + 'static> {
    pub label: AttrValue,
    pub options: &'static [(&'static str, T)],
    pub value: T,
    pub on_change: Callback<T>,
}

/// One of a fixed set of values, by name: sockel's own Select.
#[function_component]
pub fn Select<T>(props: &SelectProps<T>) -> Html
where
    T: PartialEq + Copy + 'static,
{
    let options: Vec<_> = props
        .options
        .iter()
        .map(|(name, value)| sockel_yew023::SelectOption::new(*value, *name))
        .collect();

    html! {
        <Stack tag="label" gap={Gap::Snug}>
            <span class={class::CONTROL_LABEL}>{ props.label.clone() }</span>
            <sockel_yew023::Select<T> {options} value={Some(props.value)} on_change={props.on_change.clone()}
                label={props.label.clone()} size={sockel_yew023::InputSize::Small} />
        </Stack>
    }
}

#[derive(Properties, PartialEq)]
pub struct ToggleProps {
    pub label: AttrValue,
    pub value: bool,
    pub on_change: Callback<bool>,
}

#[function_component]
pub fn Toggle(props: &ToggleProps) -> Html {
    let onchange = props
        .on_change
        .reform(|e: Event| e.target_unchecked_into::<HtmlInputElement>().checked());

    html! {
        <Cluster tag="label" gap={Gap::Snug}>
            <input type="checkbox" checked={props.value} {onchange} />
            <span class={class::CONTROL_LABEL}>{ props.label.clone() }</span>
        </Cluster>
    }
}

/// A state hook and the callback that sets it, for a control.
pub fn bind<T: Clone + 'static>(state: &UseStateHandle<T>) -> Callback<T> {
    let state = state.clone();
    Callback::from(move |value| state.set(value))
}

/// The length of a text a page shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Text {
    Empty,
    Short,
    Medium,
    Long,
    Unbroken,
}

impl Text {
    pub const OPTIONS: &[(&str, Text)] = &[
        ("Short", Text::Short),
        ("Long", Text::Long),
        ("Long, unbroken", Text::Unbroken),
        ("Empty", Text::Empty),
    ];

    /// `short` itself, that text grown somewhat, or long enough to wrap.
    pub fn of(self, short: &str) -> String {
        match self {
            Text::Empty => String::new(),
            Text::Short => short.to_owned(),
            Text::Medium => format!("{short}: the longer name (1st edition)"),
            Text::Long => format!(
                "{short} with a much longer text that wraps onto further lines in a narrow container"
            ),
            Text::Unbroken => format!("{short}-{}", "without-a-single-space".repeat(3)),
        }
    }
}

/// How many items a page shows: none for the empty state.
pub const COUNTS: &[(&str, usize)] = &[("3", 3), ("0 (empty)", 0), ("1", 1), ("8", 8), ("20", 20)];

#[derive(Properties, PartialEq)]
pub struct DemoProps {
    /// The controls.
    pub controls: Html,
    /// The code that renders the component, as the controls set it.
    pub code: AttrValue,
    /// The component, as the controls set it.
    pub children: Html,
}

/// A page's controls over its component, shown twice: in a narrow frame
/// (which can be dragged wider) and in a wide one, side by side, then the
/// code that renders it: below the frames, so its length never moves them.
#[function_component]
pub fn Demo(props: &DemoProps) -> Html {
    html! {
        <Stack gap={Gap::Loose}>
            <Card inset={sockel_yew023::Inset::Compact}>
                <Cluster gap={Gap::Loose} align={sockel_yew023::Align::Bottom}>
                    { props.controls.clone() }
                </Cluster>
            </Card>
            <div class={class::FRAMES}>
                <section class={classes!(class::FRAME, class::NARROW)} aria-label="Narrow">
                    <span class={class::FRAME_LABEL}>{ "Narrow (drag the corner)" }</span>
                    { props.children.clone() }
                </section>
                <section class={classes!(class::FRAME, class::WIDE)} aria-label="Wide">
                    <span class={class::FRAME_LABEL}>{ "Wide" }</span>
                    { props.children.clone() }
                </section>
            </div>
            <CodeCard code={props.code.clone()} />
        </Stack>
    }
}

/// `count` placeholder items, every other one taller when `mixed`; as
/// paragraphs, they keep their default margins. In a list container (`ul` or
/// `ol`, named by `container`) they are `li`s.
pub fn samples(container: &str, count: usize, text: Text, mixed: bool, paragraphs: bool) -> Html {
    let tag = match container {
        "ul" | "ol" => "li",
        _ if paragraphs => "p",
        _ => "div",
    };

    (1..=count)
        .map(|n| {
            let tall = mixed && n % 2 == 0;
            html! {
                <@{tag} class={classes!(class::SAMPLE, tall.then_some(class::TALL))}>
                    { text.of(&format!("Item {n}")) }
                </@>
            }
        })
        .collect()
}

pub fn button(label: String, primary: bool, small: bool) -> Html {
    let class = classes!(
        class::BUTTON,
        primary.then_some(class::PRIMARY),
        small.then_some(class::SMALL)
    );

    html! {
        <button type="button" {class}>
            <span aria-hidden="true">{ "+" }</span>
            <span class={class::LABEL_TEXT}>{ label }</span>
        </button>
    }
}

/// A heading's text as a link to itself, its id the link's target, so a
/// heading can be linked to and its address copied.
pub fn heading_link(id: impl Into<AttrValue>, text: &'static str) -> Html {
    let id = id.into();
    html! {
        <a id={id.clone()} href={format!("#{id}")} class={class::HEADING_LINK}>{ text }</a>
    }
}

/// A section's head on a page, linkable as `#<page>/<section>`.
pub fn section_head(page: &str, title: &'static str) -> Html {
    html! { <SectionHead title={heading_link(crate::route::section(page, title), title)} /> }
}
