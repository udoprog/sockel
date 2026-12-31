use yew::prelude::*;

use super::leptos::layout as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Align, Card, CardBox, Cluster, ClusterBox, Gap, Inset, Justify, Stack, StackBox, TextInput,
    Toolbar, ToolbarBox, ToolbarSpacer,
};

use crate::code::{El, each_in, snippet_in, text_node};
use crate::controls::{COUNTS, Demo, Select, Text, Toggle, bind, button, samples};
use crate::framework::{Framework, Island, use_framework};

const GAPS: &[(&str, Gap)] = &[
    ("Normal", Gap::Normal),
    ("None", Gap::None),
    ("Hair", Gap::Hair),
    ("Snug", Gap::Snug),
    ("Tight", Gap::Tight),
    ("Medium", Gap::Medium),
    ("Loose", Gap::Loose),
    ("Wide", Gap::Wide),
];

const JUSTIFIES: &[(&str, Justify)] = &[
    ("Start", Justify::Start),
    ("Center", Justify::Center),
    ("Between", Justify::Between),
    ("End", Justify::End),
];

const ALIGNS: &[(&str, Align)] = &[
    ("Center", Align::Center),
    ("Top", Align::Top),
    ("Baseline", Align::Baseline),
    ("Bottom", Align::Bottom),
    ("Stretch", Align::Stretch),
];

const INSETS: &[(&str, Inset)] = &[
    ("Normal", Inset::Normal),
    ("Compact", Inset::Compact),
    ("Flush", Inset::Flush),
];

const TAGS: &[(&str, &str)] = &[
    ("div", "div"),
    ("section", "section"),
    ("ul", "ul"),
    ("ol", "ol"),
];

/// What the Stack page's controls set.
#[derive(Clone, PartialEq)]
pub struct StackShown {
    pub gap: Gap,
    pub tag: &'static str,
    pub count: usize,
    pub text: Text,
    pub flush: bool,
    pub paragraphs: bool,
}

#[function_component]
pub fn StackPage() -> Html {
    let framework = use_framework();
    let gap = use_state(|| Gap::Normal);
    let tag = use_state(|| "div");
    let count = use_state(|| 3);
    let text = use_state(|| Text::Short);
    let flush = use_state(|| false);
    let paragraphs = use_state(|| false);

    let controls = html! {
        <>
            <Select<Gap> label="gap" options={GAPS} value={*gap} on_change={bind(&gap)} />
            <Select<&'static str> label="tag" options={TAGS} value={*tag} on_change={bind(&tag)} />
            <Select<usize> label="Items" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="flush" value={*flush} on_change={bind(&flush)} />
            <Toggle label="Items are paragraphs" value={*paragraphs} on_change={bind(&paragraphs)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("Stack")
            .variant("gap", *gap)
            .text_if(*tag != "div", "tag", *tag)
            .flag("flush", *flush)
            .line_if(*count > 0, items(framework, *tag, *count, *paragraphs)),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Stack` to arrange blocks vertically with a uniform `gap` \
                   (`Gap::Normal` defaults to `--space-3`; other steps run from `Gap::None` and \
                   `Gap::Hair` up to `Gap::Wide`). Set `tag` to render a semantic element such as \
                   `section`, `ul`, or `ol`—list tags automatically strip default browser bullets \
                   and padding. Pass `flush=true` to remove top and bottom margins on direct \
                   children such as paragraphs so the gap stays even. Adjust the controls below \
                   to preview spacing and elements, then copy the generated markup from the \
                   Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Stack gap={*gap} tag={*tag} flush={*flush} class={class::OUTLINED}>
                            { samples(*tag, *count, *text, false, *paragraphs) }
                        </Stack>
                    },
                    Framework::Leptos08 => {
                        let state = StackShown {
                            gap: *gap,
                            tag: *tag,
                            count: *count,
                            text: *text,
                            flush: *flush,
                            paragraphs: *paragraphs,
                        };
                        html! {
                            <Island<StackShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::stack as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

/// What the Cluster page's controls set.
#[derive(Clone, PartialEq)]
pub struct ClusterShown {
    pub gap: Gap,
    pub tag: &'static str,
    pub justify: Justify,
    pub align: Align,
    pub nowrap: bool,
    pub inline: bool,
    pub mixed: bool,
    pub lines: bool,
    pub flush: bool,
    pub paragraphs: bool,
    pub count: usize,
    pub text: Text,
}

#[function_component]
pub fn ClusterPage() -> Html {
    let framework = use_framework();
    let gap = use_state(|| Gap::Normal);
    let tag = use_state(|| "div");
    let justify = use_state(|| Justify::Start);
    let align = use_state(|| Align::Center);
    let nowrap = use_state(|| false);
    let inline = use_state(|| false);
    let mixed = use_state(|| true);
    let lines = use_state(|| false);
    let flush = use_state(|| false);
    let paragraphs = use_state(|| false);
    let count = use_state(|| 3);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<Gap> label="gap" options={GAPS} value={*gap} on_change={bind(&gap)} />
            <Select<&'static str> label="tag" options={TAGS} value={*tag} on_change={bind(&tag)} />
            <Select<Justify> label="justify" options={JUSTIFIES} value={*justify} on_change={bind(&justify)} />
            <Select<Align> label="align" options={ALIGNS} value={*align} on_change={bind(&align)} />
            <Select<usize> label="Items" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="nowrap" value={*nowrap} on_change={bind(&nowrap)} />
            <Toggle label="inline" value={*inline} on_change={bind(&inline)} />
            <Toggle label="lines" value={*lines} on_change={bind(&lines)} />
            <Toggle label="flush" value={*flush} on_change={bind(&flush)} />
            <Toggle label="Mixed heights" value={*mixed} on_change={bind(&mixed)} />
            <Toggle label="Items are paragraphs" value={*paragraphs} on_change={bind(&paragraphs)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("Cluster")
            .variant("gap", *gap)
            .text_if(*tag != "div", "tag", *tag)
            .variant("justify", *justify)
            .variant("align", *align)
            .flag("nowrap", *nowrap)
            .flag("inline", *inline)
            .flag("lines", *lines)
            .flag("flush", *flush)
            .line_if(*count > 0, items(framework, *tag, *count, *paragraphs)),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Cluster` to lay items out side by side with a shared `gap` \
                   (`Gap::Normal` defaults to `--space-2`). Control horizontal distribution with \
                   `justify` (`Justify::Start`, `Center`, `Between`, or `End`) and vertical \
                   alignment with `align` (`Align::Center`, `Top`, `Baseline`, `Bottom`, or \
                   `Stretch`). Pass `nowrap=true` to stay on one line, `inline=true` to sit \
                   inside surrounding text, `lines=true` to pull wrapped lines closer together \
                   (`--space-1`), `flush=true` to zero direct children's vertical margins, or \
                   `tag` for a semantic wrapper such as `ul`. Try the controls below and copy the \
                   generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster gap={*gap} justify={*justify} align={*align} nowrap={*nowrap} inline={*inline}
                            lines={*lines} flush={*flush} tag={*tag} class={class::OUTLINED}>
                            { samples(*tag, *count, *text, *mixed, *paragraphs) }
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = ClusterShown {
                            gap: *gap,
                            tag: *tag,
                            justify: *justify,
                            align: *align,
                            nowrap: *nowrap,
                            inline: *inline,
                            mixed: *mixed,
                            lines: *lines,
                            flush: *flush,
                            paragraphs: *paragraphs,
                            count: *count,
                            text: *text,
                        };
                        html! {
                            <Island<ClusterShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::cluster as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

/// What the Toolbar page's controls set.
#[derive(Clone, PartialEq)]
pub struct ToolbarShown {
    pub gap: Gap,
    pub boxed: bool,
    pub spacer: bool,
    pub small: bool,
    pub count: usize,
    pub text: Text,
}

#[function_component]
pub fn ToolbarPage() -> Html {
    let framework = use_framework();
    let gap = use_state(|| Gap::Normal);
    let boxed = use_state(|| true);
    let spacer = use_state(|| true);
    let small = use_state(|| false);
    let count = use_state(|| 3);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<Gap> label="gap" options={GAPS} value={*gap} on_change={bind(&gap)} />
            <Toggle label="boxed" value={*boxed} on_change={bind(&boxed)} />
            <Toggle label="ToolbarSpacer" value={*spacer} on_change={bind(&spacer)} />
            <Toggle label="Small buttons" value={*small} on_change={bind(&small)} />
            <Select<usize> label="Buttons" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Labels" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let half = count.div_ceil(2);
    let buttons = |range: std::ops::RangeInclusive<usize>| -> Html {
        range
            .map(|n| button(text.of(&format!("Action {n}")), false, *small))
            .collect()
    };

    let rest = *count - half;
    let code = snippet_in(
        framework,
        &[],
        El::new("Toolbar")
            .text("label", "Showcase toolbar")
            .flag("boxed", *boxed)
            .variant("gap", *gap)
            .line_if(
                half > 0,
                each_in(
                    framework,
                    if *spacer { "first" } else { "actions" },
                    "button",
                    if *spacer { half } else { *count },
                    "button",
                ),
            )
            .line_if(*spacer, "<ToolbarSpacer />")
            .line_if(
                *spacer && rest > 0,
                each_in(framework, "rest", "button", rest, "button"),
            ),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Toolbar` (`role=\"toolbar\"`) to group action buttons or controls \
                   on one line, and always pass a descriptive `label` for assistive technology. \
                   Set `boxed=true` to frame the bar on a bordered surface, pick a `gap` \
                   (`Gap::Normal` defaults to `--space-1`), and drop a `ToolbarSpacer` between \
                   children to push trailing controls to the far end. For toolbars whose groups \
                   should wrap cleanly onto multiple lines instead of scrolling, see `ToolBand`. \
                   Use the controls below to experiment with spacing and layout, then copy the \
                   generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Toolbar label="Showcase toolbar" boxed={*boxed} gap={*gap}>
                            { buttons(1..=half) }
                            if *spacer { <ToolbarSpacer /> }
                            { buttons(half + 1..=*count) }
                        </Toolbar>
                    },
                    Framework::Leptos08 => {
                        let state = ToolbarShown {
                            gap: *gap,
                            boxed: *boxed,
                            spacer: *spacer,
                            small: *small,
                            count: *count,
                            text: *text,
                        };
                        html! {
                            <Island<ToolbarShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::toolbar as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

/// What the Card page's controls set.
#[derive(Clone, PartialEq)]
pub struct CardShown {
    pub inset: Inset,
    pub tag: &'static str,
    pub text: Text,
    pub list: bool,
    pub stacked: bool,
}

#[function_component]
pub fn CardPage() -> Html {
    let framework = use_framework();
    let inset = use_state(|| Inset::Normal);
    let tag = use_state(|| "div");
    let text = use_state(|| Text::Short);
    let list = use_state(|| false);
    let stacked = use_state(|| false);

    let controls = html! {
        <>
            <Select<Inset> label="inset" options={INSETS} value={*inset} on_change={bind(&inset)} />
            <Toggle label="Stacked, with a row" value={*stacked} on_change={bind(&stacked)} />
            <Select<&'static str> label="tag" options={TAGS} value={*tag} on_change={bind(&tag)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="Holds a list" value={*list} on_change={bind(&list)} />
        </>
    };

    let content = if *list {
        html! { <Stack gap={Gap::Hair}>{ samples("div", 4, *text, false, false) }</Stack> }
    } else {
        html! { <p class={class::PROSE}>{ text.of("A card's content") }</p> }
    };

    let content = match *tag {
        "ul" | "ol" => html! { <li>{ content }</li> },
        _ => content,
    };
    let inner = if *list {
        El::new("Stack")
            .variant("gap", Gap::Hair)
            .line(each_in(framework, "items", "item", 4, "item"))
    } else {
        El::new("p").line(text_node(&text.of("A card's content")))
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("Card")
            .variant("inset", *inset)
            .text_if(*tag != "div", "tag", *tag)
            .child(match *tag {
                "ul" | "ol" => El::new("li").child(inner),
                _ => inner,
            }),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Card` to place content on an elevated surface with consistent \
                   padding. Choose an `inset` (`Inset::Normal`, `Compact` for dense layouts, or \
                   `Flush` when inner content such as a list or image should run edge to edge). \
                   Pass `gap` (such as `Some(Gap::Normal)`) to lay the card's children out \
                   vertically like a `Stack` without nesting an extra wrapper, and `tag` to pick \
                   the HTML element (`div`, `section`, `li`, and so on). For a card that acts as \
                   a link or button itself, apply `CardBox::default().link(true).classes()` \
                   directly to your element. Try the controls below and copy the generated markup from \
                   the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Card inset={*inset} tag={*tag} class={classes!(sockel_yew023::class::SHRINK)} gap={(*stacked).then_some(Gap::Normal)}>
                            { content }
                            if *stacked {
                                <Cluster>
                                    <TextInput value="" on_input={Callback::noop()} label="Name"
                                        class={classes!(sockel_yew023::class::IN_ROW, sockel_yew023::class::LEAST)} />
                                    { button("Save".to_owned(), false, false) }
                                </Cluster>
                            }
                        </Card>
                    },
                    Framework::Leptos08 => {
                        let state = CardShown {
                            inset: *inset,
                            tag: *tag,
                            text: *text,
                            list: *list,
                            stacked: *stacked,
                        };
                        html! {
                            <Island<CardShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::card as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn ClassesPage() -> Html {
    let gap = use_state(|| Gap::Normal);
    let justify = use_state(|| Justify::Start);
    let align = use_state(|| Align::Center);
    let wrap = use_state(|| true);
    let inline = use_state(|| false);
    let flush = use_state(|| false);
    let boxed = use_state(|| false);
    let inset = use_state(|| Inset::Normal);
    let link = use_state(|| true);

    let controls = html! {
        <>
            <Select<Gap> label="gap" options={GAPS} value={*gap} on_change={bind(&gap)} />
            <Select<Justify> label="justify" options={JUSTIFIES} value={*justify} on_change={bind(&justify)} />
            <Select<Align> label="align" options={ALIGNS} value={*align} on_change={bind(&align)} />
            <Toggle label="wrap" value={*wrap} on_change={bind(&wrap)} />
            <Toggle label="inline" value={*inline} on_change={bind(&inline)} />
            <Toggle label="flush" value={*flush} on_change={bind(&flush)} />
            <Toggle label="boxed" value={*boxed} on_change={bind(&boxed)} />
            <Select<Inset> label="inset" options={INSETS} value={*inset} on_change={bind(&inset)} />
            <Toggle label="link" value={*link} on_change={bind(&link)} />
        </>
    };

    let stack = StackBox::default().gap(*gap).flush(*flush).classes();
    let cluster = ClusterBox::default()
        .gap(*gap)
        .justify(*justify)
        .align(*align)
        .nowrap(!*wrap)
        .inline(*inline)
        .flush(*flush)
        .classes();
    let toolbar = ToolbarBox::default().boxed(*boxed).classes();
    let card = CardBox::default().inset(*inset).link(*link).classes();
    let stack_call = format!(
        "StackBox::default().gap(Gap::{:?}).flush({}).classes()",
        *gap, *flush
    );
    let cluster_call = format!(
        "ClusterBox::default().gap(Gap::{:?}).justify(Justify::{:?}).align(Align::{:?}).nowrap({}).inline({}).flush({}).classes()",
        *gap, *justify, *align, !*wrap, *inline, *flush
    );
    let shown = |call: &str, classes: &Classes| {
        html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
    };

    let code = snippet_in(
        Framework::Yew023,
        &[
            format!("let stack = {stack_call};"),
            format!("let cluster = {cluster_call};"),
            format!(
                "let toolbar = ToolbarBox::default().boxed({}).classes();",
                *boxed
            ),
            format!(
                "let card = CardBox::default().inset(Inset::{:?}).link({}).classes();",
                *inset, *link
            ),
        ],
        El::new("")
            .line("<ul class={stack}>{ for items.iter().map(item) }</ul>")
            .line("<ul class={cluster}>{ for items.iter().map(item) }</ul>")
            .line("<nav class={toolbar}>{ for actions.iter().map(button) }</nav>")
            .line(format!(
                "<a href=\"#classes\" class={{card}}>{}</a>",
                text_node(
                    "A card styled as a link. Hover or focus it to see the interactive state."
                )
            )),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Call `classes()` on `StackBox`, `ClusterBox`, `ToolbarBox`, or \
                   `CardBox` when you want Sockel's layout styling on an existing HTML \
                   element—such as a `<ul>`, `<nav>`, or `<a>`—without adding an extra wrapper \
                   node. Start from `default()` and set the options you need with their \
                   setters; `classes()` gives a `Classes` in Yew and a `String` in Leptos. Adjust the controls \
                   below to inspect the generated class lists and copy the markup from the \
                   Code panel.") }
            </p>
            <Demo {controls} {code}>
                <Stack gap={Gap::Loose}>
                    { shown("StackBox::default().gap(gap).flush(flush).classes()", &stack) }
                    <ul class={classes!(stack, sockel_yew023::class::PLAIN_LIST, class::OUTLINED)}>{ samples("ul", 3, Text::Short, false, false) }</ul>
                    { shown("ClusterBox::default().gap(gap).justify(justify).align(align).nowrap(nowrap).inline(inline).flush(flush).classes()", &cluster) }
                    <ul class={classes!(cluster, sockel_yew023::class::PLAIN_LIST, class::OUTLINED)}>{ samples("ul", 3, Text::Short, true, false) }</ul>
                    { shown("ToolbarBox::default().boxed(boxed).classes()", &toolbar) }
                    <nav class={toolbar} aria-label="Toolbar classes">
                        { button("One".into(), false, false) }
                        { button("Two".into(), false, false) }
                    </nav>
                    { shown("CardBox::default().inset(inset).link(link).classes()", &card) }
                    <a href="#classes" class={card} onclick={Callback::from(|e: MouseEvent| e.prevent_default())}>
                        { "A card styled as a link. Hover or focus it to see the interactive state." }
                    </a>
                </Stack>
            </Demo>
        </Stack>
    }
}

/// The children line for `count` sample items: paragraphs, or list items
/// in a list.
fn items(framework: Framework, tag: &str, count: usize, paragraphs: bool) -> String {
    let thing = match tag {
        "ul" | "ol" => "list item",
        _ if paragraphs => "paragraph",
        _ => "item",
    };
    each_in(framework, "items", "item", count, thing)
}
