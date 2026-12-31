use yew::prelude::*;

use super::leptos::loading as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Button, Gap, LoadState, Loadable, Ratio, RowList, RowListItem, Skeleton, SkeletonShape,
    Spinner, Stack, skeleton,
};

use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

/// What the Spinner page's controls set.
#[derive(Clone, PartialEq)]
pub struct SpinnerShown {
    pub label: bool,
    pub text: Text,
}

#[function_component]
pub fn SpinnerPage() -> Html {
    let framework = use_framework();
    let label = use_state(|| true);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Toggle label="label" value={*label} on_change={bind(&label)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let words = text.of("Saving your changes");
    let code = snippet_in(
        framework,
        &[],
        El::new("Spinner").text_if(*label, "label", "Saving"),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Spinner` to show an inline loading indicator inside text, panels, or \
                   custom controls. It inherits the surrounding text colour and keeps a fixed icon \
                   box size regardless of your icon set. Pass `label` (such as `\"Saving\"`) when \
                   the spinner stands on its own so screen readers announce it with \
                   `role=\"status\"`; omit `label` when adjacent text already describes the \
                   activity so it stays hidden as decoration. Try the controls below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <>
                            <p>
                                <Spinner label={label.then_some(AttrValue::Static("Saving"))} />
                                { format!(" {words}") }
                            </p>
                            <Button busy=true>{ "Save" }</Button>
                        </>
                    },
                    Framework::Leptos08 => {
                        let state = SpinnerShown {
                            label: *label,
                            text: *text,
                        };
                        html! {
                            <Island<SpinnerShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::spinner as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

const SHAPES: &[(&str, SkeletonShape)] = &[
    ("Row", SkeletonShape::Row),
    ("Line", SkeletonShape::Line),
    ("Block", SkeletonShape::Block),
    ("Poster", SkeletonShape::Image(Ratio::Poster)),
    ("Screenshot", SkeletonShape::Image(Ratio::Screenshot)),
    ("Banner", SkeletonShape::Image(Ratio::Banner)),
    ("Square", SkeletonShape::Image(Ratio::Square)),
    (
        "Explicit 4 / 3",
        SkeletonShape::Image(Ratio::Explicit(4, 3)),
    ),
];

const COUNT: &[(&str, usize)] = &[("3", 3), ("1", 1), ("5", 5), ("8", 8)];

const WIDTHS: &[(&str, &str)] = &[("none", ""), ("14rem", "14rem"), ("50%", "50%")];

/// What the Skeleton page's controls set.
#[derive(Clone, PartialEq)]
pub struct SkeletonShown {
    pub shape: SkeletonShape,
    pub count: usize,
    pub width: &'static str,
    pub compare: bool,
}

#[function_component]
pub fn SkeletonPage() -> Html {
    let framework = use_framework();
    let shape = use_state(|| SkeletonShape::Row);
    let count = use_state(|| 3);
    let width = use_state(|| "");
    let compare = use_state(|| true);

    let controls = html! {
        <>
            <Select<SkeletonShape> label="shape" options={SHAPES} value={*shape} on_change={bind(&shape)} />
            <Select<usize> label="count" options={COUNT} value={*count} on_change={bind(&count)} />
            <Select<&'static str> label="width" options={WIDTHS} value={*width} on_change={bind(&width)} />
            <Toggle label="RowList beside" value={*compare} on_change={bind(&compare)} />
        </>
    };

    let name = SHAPES
        .iter()
        .find(|(_, s)| s == &*shape)
        .map_or("Block", |(name, _)| *name);
    let code = snippet_in(
        framework,
        &[],
        El::new("Skeleton")
            .expr_if(
                *shape != SkeletonShape::Block,
                "shape",
                match *shape {
                    SkeletonShape::Image(ratio) => {
                        format!("SkeletonShape::Image(Ratio::{ratio:?})")
                    }
                    other => format!("SkeletonShape::{other:?}"),
                },
            )
            .expr_if(*count != 1, "count", count.to_string())
            .text_if(!width.is_empty(), "width", &width),
    );
    let width: &'static str = *width;
    let shown_width = (!width.is_empty()).then(|| AttrValue::from(width));

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Skeleton` to reserve space for content that is still loading so the \
                   page does not jump when data arrives. Choose a `shape` (`SkeletonShape::Block`, \
                   `Line`, `Row`, or `Image(Ratio)`) that matches the real component, set `count` \
                   to stack several placeholders (with the last line shortened automatically), and \
                   pass `width` for a custom CSS length. Skeletons are hidden from screen readers, \
                   so pair them with a status message or wrap them in `Loadable`. Use the controls \
                   below to compare shapes and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown(&format!("skeleton({name}, short)"), &skeleton(*shape, false)) }
                { match framework {
                    Framework::Yew023 => html! {
                        <>
                            <Skeleton shape={*shape} count={*count} width={shown_width} />
                            if *compare {
                                <RowList divided=true>
                                    { for (1..=*count).map(|n| html! {
                                        <RowListItem name={html! { { format!("Row {n}") } }} />
                                    }) }
                                </RowList>
                            }
                        </>
                    },
                    Framework::Leptos08 => {
                        let state = SkeletonShown {
                            shape: *shape,
                            count: *count,
                            width,
                            compare: *compare,
                        };
                        html! {
                            <Island<SkeletonShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::skeleton as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

const STATES: &[(&str, LoadState)] = &[
    ("Ready", LoadState::Ready),
    ("Loading", LoadState::Loading),
    ("Empty", LoadState::Empty),
    ("Error", LoadState::Error),
];

const DELAYS: &[(&str, u32)] = &[("250 ms", 250), ("0 (at once)", 0), ("1000 ms", 1000)];

/// What the Loadable page's controls set.
#[derive(Clone, PartialEq)]
pub struct LoadableShown {
    pub state: LoadState,
    pub rows: usize,
    pub delay: u32,
    pub custom: bool,
    pub message: Text,
    pub retry: bool,
    pub retrying: bool,
}

#[function_component]
pub fn LoadablePage() -> Html {
    let framework = use_framework();
    let state = use_state(|| LoadState::Ready);
    let rows = use_state(|| 3);
    let delay = use_state(|| 250);
    let custom = use_state(|| false);
    let message = use_state(|| Text::Short);
    let retry = use_state(|| true);
    let retrying = use_state(|| false);
    let retries = use_state(|| 0);

    let controls = html! {
        <>
            <Select<LoadState> label="state" options={STATES} value={*state} on_change={bind(&state)} />
            <Select<usize> label="rows" options={COUNT} value={*rows} on_change={bind(&rows)} />
            <Select<u32> label="empty_delay" options={DELAYS} value={*delay} on_change={bind(&delay)} />
            <Toggle label="placeholder" value={*custom} on_change={bind(&custom)} />
            <Select<Text> label="error" options={Text::OPTIONS} value={*message} on_change={bind(&message)} />
            <Toggle label="on_retry" value={*retry} on_change={bind(&retry)} />
            <Toggle label="retrying" value={*retrying} on_change={bind(&retrying)} />
        </>
    };

    let retried = {
        let retries = retries.clone();
        Callback::from(move |()| retries.set(*retries + 1))
    };
    let on_retry = retried.reform(|_: MouseEvent| ());
    let error = message.of("Could not load the items");

    let state_name = STATES
        .iter()
        .find(|(_, s)| s == &*state)
        .map_or("Ready", |(name, _)| *name);
    let code = snippet_in(
        framework,
        &[],
        El::new("Loadable")
            .expr("state", format!("LoadState::{state_name}"))
            .expr_if(*rows != 3, "rows", rows.to_string())
            .expr_if(*delay != 250, "empty_delay", delay.to_string())
            .expr_if(
                *custom,
                "placeholder",
                match framework {
                    Framework::Yew023 => {
                        "html! { <Skeleton shape={SkeletonShape::Line} count=4 /> }"
                    }
                    Framework::Leptos08 => {
                        "|| view! { <Skeleton shape=SkeletonShape::Line count=4 /> }"
                    }
                },
            )
            .text_if(
                !error.is_empty() && *message != Text::Short,
                "error",
                &error,
            )
            .expr_if(*retry, "on_retry", "on_retry")
            .flag("retrying", *retrying)
            .line(match framework {
                Framework::Yew023 => "<RowList divided=true>{ for items }</RowList>",
                Framework::Leptos08 => "<RowList divided=true>{items}</RowList>",
            }),
    );

    let placeholder = (*custom).then(|| html! { <Skeleton shape={SkeletonShape::Line} count=4 /> });

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Loadable` to wrap asynchronous content that transitions between \
                   `LoadState::Loading`, `Ready`, `Empty`, and `Error`. While reloading, it holds \
                   the last settled height so content further down the page does not jump, and \
                   `empty_delay` (default `250` ms) keeps the empty state from flashing briefly \
                   before data arrives. Set `rows` or pass a custom `placeholder` for the loading \
                   view, customise the empty view with `empty` or `empty_title`, and wire up \
                   `error`, `error_cause`, `on_retry`, and `retrying` for error recovery. Switch \
                   states with the controls below and copy the generated Yew markup from the Code \
                   panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Loadable state={*state} rows={*rows} empty_delay={*delay} {placeholder}
                            error={error.clone()} on_retry={retry.then_some(on_retry)} retrying={*retrying}>
                            <RowList divided=true>
                                { for (1..=*rows).map(|n| html! {
                                    <RowListItem name={html! { { format!("Row {n}") } }} />
                                }) }
                            </RowList>
                        </Loadable>
                    },
                    Framework::Leptos08 => {
                        let state = LoadableShown {
                            state: *state,
                            rows: *rows,
                            delay: *delay,
                            custom: *custom,
                            message: *message,
                            retry: *retry,
                            retrying: *retrying,
                        };
                        html! {
                            <Island<LoadableShown, ()> {state} on_event={retried}
                                view={leptos::loadable as fn(_, _) -> _} />
                        }
                    }
                } }
                <span class={class::CONTROL_LABEL}>{ format!("Retried {} times", *retries) }</span>
            </Demo>
        </Stack>
    }
}
