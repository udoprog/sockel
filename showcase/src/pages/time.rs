use yew::prelude::*;

use sockel_yew023::{
    Gap, Stack, Time, TimeStyle, TimeText, now_seconds, time, time_next, time_text, use_wake_at,
};

use super::leptos::time as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const STYLES: &[(&str, TimeStyle)] = &[
    ("Ago", TimeStyle::Ago),
    ("Since", TimeStyle::Since),
    ("Until", TimeStyle::Until),
    ("Left", TimeStyle::Left),
    ("At", TimeStyle::At),
];

/// The moment, in seconds from when the page opened.
pub const MOMENTS: &[(&str, i64)] = &[
    ("3 s ago", -3),
    ("50 s ago", -50),
    ("3 min ago", -180),
    ("2 h ago", -7200),
    ("3 d ago", -3 * 86400),
    ("in 20 s", 20),
    ("in 43 min", 43 * 60),
    ("in 2 h", 7200),
];

#[derive(Clone, PartialEq)]
pub struct Shown {
    pub opened: i64,
    pub at: i64,
    pub style: TimeStyle,
    pub now: Option<i64>,
    pub end: bool,
    pub inline: bool,
}

/// A text of either crate, as the page tells it.
macro_rules! said {
    ($text:expr, $of:ident) => {
        match $text {
            Some($of::Said(n, id)) => format!("time_text: {id}, n = {n:?}"),
            Some($of::Within(n, id, outer)) => format!("time_text: {outer} of {id}, n = {n}"),
            Some(other) => format!("time_text: {other:?}"),
            None => "time_text: none (a date)".to_owned(),
        }
    };
}
pub(super) use said;

/// The page's own count of the clock's wakes, to show how rarely it ticks.
#[function_component]
fn Ticks(props: &TicksProps) -> Html {
    use_wake_at(time_next(props.style, props.at, now_seconds()));
    let said = said!(time_text(props.style, props.at, now_seconds()), TimeText);
    html! { <span class={class::CONTROL_LABEL}>{ said }</span> }
}

#[derive(Properties, PartialEq)]
struct TicksProps {
    style: TimeStyle,
    at: i64,
}

#[function_component]
pub fn TimePage() -> Html {
    let framework = use_framework();
    let opened = use_state(now_seconds);
    let style = use_state(TimeStyle::default);
    let moment = use_state(|| -50i64);
    let end = use_state(|| false);
    let inline = use_state(|| false);
    let frozen = use_state(|| false);

    let controls = html! {
        <>
            <Select<TimeStyle> label="style" options={STYLES} value={*style} on_change={bind(&style)} />
            <Select<i64> label="Moment" options={MOMENTS} value={*moment} on_change={bind(&moment)} />
            <Toggle label="end" value={*end} on_change={bind(&end)} />
            <Toggle label="inline (in running text)" value={*inline} on_change={bind(&inline)} />
            <Toggle label="Frozen now" value={*frozen} on_change={bind(&frozen)} />
        </>
    };

    let at = *opened + *moment;
    let now = frozen.then_some(*opened);
    let code = snippet_in(
        framework,
        &[],
        El::new("Time")
            .expr("at", "at")
            .variant("style", *style)
            .expr_if(*frozen, "now", "Some(now)")
            .flag("end", *end)
            .flag("inline", *inline),
    );

    let sample = match framework {
        Framework::Yew023 => html! {
            <>
                    <span class={class::CONTROL_LABEL}>
                        { "Updated " }
                        <Time {at} style={*style} {now} end={*end} inline={*inline} />
                        { " · the text after it stays in place as time ticks" }
                    </span>
                    <ul class={class::SAMPLE}>
                        { for MOMENTS.iter().map(|(name, offset)| html! {
                            <li>
                                <Time at={*opened + offset} style={*style} {now} end={*end} />
                                { format!(" {name}") }
                            </li>
                        }) }
                    </ul>
                    <Ticks style={*style} {at} />
            </>
        },
        Framework::Leptos08 => {
            let state = Shown {
                opened: *opened,
                at,
                now,
                style: *style,
                end: *end,
                inline: *inline,
            };
            html! {
                <Island<Shown, ()> {state} on_event={Callback::noop()} view={leptos::times as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Time` to render relative timestamps (such as \"3m ago\" or \
                   \"43m left\") or formatted local dates from a Unix timestamp in seconds. Pass \
                   `at` and choose a `style` (`TimeStyle::Ago`, `Since`, `Until`, `Left`, or \
                   `At`); every `Time` on the page shares a single timer that wakes only when a \
                   label's text actually changes. By default it uses tabular numerals in a fixed \
                   width so surrounding columns never shift as time ticks; set `end` to \
                   right-align within a column, `inline` to let it flow naturally in prose, or \
                   `now` to freeze it against a fixed reference time. Try the controls below and \
                   copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <Stack>
                { sample }
                    <code class={class::CLASS_CALL}>
                        { format!("time(style, end) → \"{}\" · reads \"just now\" below 5 s", time(*style, *end).to_string()) }
                    </code>
                </Stack>
            </Demo>
        </Stack>
    }
}
