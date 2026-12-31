use yew::prelude::*;

use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Button, ButtonFace, ButtonSize, ButtonVariant, Cluster, Dismiss, Fit, Gap, Popover,
    PopoverAlign, Side, Stack,
};

use super::leptos::overlays as leptos;
use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const SIDES: &[(&str, Side)] = &[
    ("Below", Side::Below),
    ("Above", Side::Above),
    ("Start", Side::Start),
    ("End", Side::End),
];

const ALIGNS: &[(&str, PopoverAlign)] = &[
    ("Start", PopoverAlign::Start),
    ("Center", PopoverAlign::Center),
    ("End", PopoverAlign::End),
];

const FITS: &[(&str, Fit)] = &[("Scroll", Fit::Scroll), ("Slide", Fit::Slide)];

/// Rows enough to be taller than the room on either side of the anchor.
pub const TALL: usize = 40;

#[derive(Clone, Properties, PartialEq)]
pub struct PopoverDemoProps {
    pub side: Side,
    pub align: PopoverAlign,
    pub fit: Fit,
    pub tall: bool,
    pub text: Text,
    pub sheet: bool,
    pub titled: bool,
    pub within: bool,
    pub flush: bool,
    pub focus_first: bool,
    pub match_anchor: bool,
    pub keep_focus: bool,
}

/// One anchor and its popover, with its own open state, so each frame has
/// its own.
#[function_component]
fn PopoverDemo(props: &PopoverDemoProps) -> Html {
    let anchor = use_node_ref();
    let open = use_state(|| false);
    let closed = use_state(|| None::<Dismiss>);

    let toggle = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    let on_dismiss = {
        let (open, closed) = (open.clone(), closed.clone());
        Callback::from(move |why| {
            open.set(false);
            closed.set(Some(why));
        })
    };
    let done = {
        let (open, closed) = (open.clone(), closed.clone());
        Callback::from(move |_: MouseEvent| {
            open.set(false);
            closed.set(None);
        })
    };
    let text = props.text.of("Filters for the list");
    let classes = ButtonFace::default().classes();

    html! {
        <Stack>
            <Cluster>
                // Wide, when the popover matches it, to show it doing so.
                <button type="button" ref={anchor.clone()} class={classes}
                    style={props.match_anchor.then_some("min-width: 20rem")}
                    aria-expanded={open.to_string()} onclick={toggle}>
                    <span class={sockel_yew023::class::BUTTON_LABEL}>{ "Open the popover" }</span>
                </button>
            </Cluster>
            <p class={class::SAMPLE}>{ "Content beneath the popover stays in place as it opens, flips, or closes." }</p>
            <span class={class::CONTROL_LABEL}>
                { match *closed {
                    Some(why) => format!("Dismissed: {why:?}"),
                    None => "Dismissed: -".to_owned(),
                } }
            </span>
            <Popover anchor={anchor} open={*open} {on_dismiss}
                side={props.side} align={props.align} fit={props.fit} sheet={props.sheet}
                within={props.within.then(|| AttrValue::from(format!(".{}", class::FRAME)))}
                flush={props.flush} focus_first={props.focus_first}
                match_anchor={props.match_anchor} keep_focus={props.keep_focus}
                title={props.titled.then_some(AttrValue::Static("Filters"))}>
                <Stack>
                    if !text.is_empty() {
                        <p class={class::PROSE}>{ text }</p>
                    }
                    if props.tall {
                        { for (1..=TALL).map(|n| html! { <p class={class::PROSE}>{ format!("Row {n}") }</p> }) }
                    }
                    <Cluster>
                        <Button variant={ButtonVariant::Primary} size={ButtonSize::Small} onclick={done}>
                            { "Done" }
                        </Button>
                    </Cluster>
                </Stack>
            </Popover>
        </Stack>
    }
}

#[function_component]
pub fn PopoverPage() -> Html {
    let framework = use_framework();
    let side = use_state(Side::default);
    let align = use_state(PopoverAlign::default);
    let fit = use_state(Fit::default);
    let tall = use_state(|| false);
    let text = use_state(|| Text::Short);
    let sheet = use_state(|| true);
    let titled = use_state(|| true);
    let within = use_state(|| false);
    let flush = use_state(|| false);
    let focus_first = use_state(|| false);
    let match_anchor = use_state(|| false);
    let keep_focus = use_state(|| false);

    let controls = html! {
        <>
            <Select<Side> label="side" options={SIDES} value={*side} on_change={bind(&side)} />
            <Select<PopoverAlign> label="align" options={ALIGNS} value={*align} on_change={bind(&align)} />
            <Select<Fit> label="fit" options={FITS} value={*fit} on_change={bind(&fit)} />
            <Toggle label="tall (taller than either side)" value={*tall} on_change={bind(&tall)} />
            <Select<Text> label="Content" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="sheet (on a phone)" value={*sheet} on_change={bind(&sheet)} />
            <Toggle label="title" value={*titled} on_change={bind(&titled)} />
            <Toggle label="within its frame" value={*within} on_change={bind(&within)} />
            <Toggle label="flush" value={*flush} on_change={bind(&flush)} />
            <Toggle label="focus_first" value={*focus_first} on_change={bind(&focus_first)} />
            <Toggle label="match_anchor" value={*match_anchor} on_change={bind(&match_anchor)} />
            <Toggle label="keep_focus" value={*keep_focus} on_change={bind(&keep_focus)} />
        </>
    };

    let words = text.of("Filters for the list");
    let code = snippet_in(
        framework,
        &[],
        El::new("Popover")
            .expr("anchor", "anchor.clone()")
            .expr("open", "*open")
            .expr("on_dismiss", "on_dismiss")
            .variant("side", *side)
            .variant("align", *align)
            .variant("fit", *fit)
            .expr_if(!*sheet, "sheet", "false")
            .text_if(*titled, "title", "Filters")
            .text_if(*within, "within", &format!(".{}", class::FRAME))
            .expr_if(*flush, "flush", "true")
            .expr_if(*focus_first, "focus_first", "true")
            .expr_if(*match_anchor, "match_anchor", "true")
            .expr_if(*keep_focus, "keep_focus", "true")
            .child(
                El::new("Stack")
                    .line_if(!words.is_empty(), format!("<p>{}</p>", text_node(&words)))
                    .line_if(*tall, "{ for rows }")
                    .line(
                        "<Button variant={ButtonVariant::Primary} size={ButtonSize::Small} onclick={done}>{ \"Done\" }</Button>",
                    ),
            ),
    );

    let setup = PopoverDemoProps {
        side: *side,
        align: *align,
        fit: *fit,
        tall: *tall,
        text: *text,
        sheet: *sheet,
        titled: *titled,
        within: *within,
        flush: *flush,
        focus_first: *focus_first,
        match_anchor: *match_anchor,
        keep_focus: *keep_focus,
    };
    let demo = match framework {
        Framework::Yew023 => html! { <PopoverDemo ..setup /> },
        Framework::Leptos08 => html! {
            <Island<PopoverDemoProps, ()> state={setup} on_event={Callback::noop()}
                        view={leptos::popover as fn(_, _) -> _} />
        },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Popover` to display a floating panel beside an anchor element, such \
                   as a filter form or detail card, without disturbing surrounding layout. Pass \
                   `anchor` (a `NodeRef` on the trigger), `open`, and `on_dismiss` (which reports \
                   a `Dismiss` reason when the user clicks outside or presses Escape, then returns \
                   focus to the anchor). Configure placement with `side`, `align`, and `fit` \
                   (`Fit::Scroll` or `Fit::Slide`), constrain bounds with `within`, match the \
                   trigger's width with `match_anchor`, or disable the mobile bottom sheet with \
                   `sheet=false`. Use `focus_first`, `focus`, or `keep_focus` to control focus on \
                   open, and `flush` to remove default padding. Try the controls below and copy \
                   the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { demo }
            </Demo>
        </Stack>
    }
}
