use yew::prelude::*;

use sockel_yew023::{Button, ButtonSize, Disclosure, Gap, HeadLevel, Stack, disclosure};

use super::leptos::disclosures as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const BODIES: &[(&str, usize)] = &[("3 lines", 3), ("1 line", 1), ("12 lines", 12)];

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub title: Text,
    pub summary: Text,
    pub body: usize,
    pub open: bool,
    pub actions: bool,
    pub disabled: bool,
    pub heading: bool,
    pub wrap: bool,
    pub own: bool,
}

#[function_component]
pub fn DisclosurePage() -> Html {
    let framework = use_framework();
    let title = use_state(|| Text::Short);
    let summary = use_state(|| Text::Short);
    let body = use_state(|| 3usize);
    let open = use_state(|| false);
    let actions = use_state(|| true);
    let disabled = use_state(|| false);
    let heading = use_state(|| false);
    let wrap = use_state(|| false);
    let own = use_state(|| false);

    let controls = html! {
        <>
            <Select<Text> label="Title" options={Text::OPTIONS} value={*title} on_change={bind(&title)} />
            <Select<Text> label="Summary" options={Text::OPTIONS} value={*summary} on_change={bind(&summary)} />
            <Select<usize> label="Body" options={BODIES} value={*body} on_change={bind(&body)} />
            <Toggle label="open" value={*open} on_change={bind(&open)} />
            <Toggle label="actions" value={*actions} on_change={bind(&actions)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="heading" value={*heading} on_change={bind(&heading)} />
            <Toggle label="wrap" value={*wrap} on_change={bind(&wrap)} />
            <Toggle label="default_open" value={*own} on_change={bind(&own)} />
        </>
    };
    let title_text = title.of("Advanced");
    let summary_text = summary.of("3 rules, 1 off");
    // What each framework writes for a view, and for a prop given or not.
    let view = |markup: String| match framework {
        Framework::Yew023 => format!("html! {{ {markup} }}"),
        Framework::Leptos08 => format!("|| view! {{ {markup} }}"),
    };
    let given = |value: String| match framework {
        Framework::Yew023 => format!("Some({value})"),
        Framework::Leptos08 => value,
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("Disclosure")
            .expr("title", view(text_node(&title_text)))
            .expr_if(
                !summary_text.is_empty(),
                "summary",
                given(view(text_node(&summary_text))),
            )
            .expr_if(
                *actions,
                "actions",
                view(match framework {
                    Framework::Yew023 => "<Button>{ \"Edit\" }</Button>".to_owned(),
                    Framework::Leptos08 => "<Button>\"Edit\"</Button>".to_owned(),
                }),
            )
            .expr_if(!*own, "open", "open")
            .expr_if(!*own, "on_toggle", "on_toggle.clone()")
            .expr_if(
                *own,
                "default_open",
                match framework {
                    Framework::Yew023 => format!("Some({})", *open),
                    Framework::Leptos08 => open.to_string(),
                },
            )
            .flag("disabled", *disabled)
            .expr_if(*heading, "level", given("HeadLevel::H3".to_owned()))
            .expr_if(
                *wrap,
                "class",
                match framework {
                    Framework::Yew023 => "classes!(sockel_yew023::class::WRAP)",
                    Framework::Leptos08 => "sockel_leptos08::class::WRAP",
                },
            )
            .line("{ body }"),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Disclosure` when you want a collapsible detail section whose header \
                   keeps a steady height whether open or closed. Pass the header in `title`, \
                   control expansion with `open` and `on_toggle` (or let it hold its own state from \
                   `default_open`), and place the revealed content as \
                   children. You can add an optional one-line `summary` beside the title, trailing \
                   `actions` buttons that do not trigger the toggle, a heading `level` \
                   (`HeadLevel`) for document outlines, and an `id` to wire up `aria-controls`. \
                   Try toggling the options below and copy the generated Yew markup from the Code \
                   panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <Disclosure key={if *own { "own" } else { "held" }} title={html! { { title_text } }}
                            summary={(!summary_text.is_empty()).then(|| html! { { summary_text } })}
                            actions={if *actions {
                                html! { <Button size={ButtonSize::Small}>{ "Edit" }</Button> }
                            } else {
                                html! {}
                            }}
                            open={*open} default_open={own.then_some(*open)}
                            on_toggle={if *own { Callback::noop() } else { bind(&open) }}
                            id="disclosure-body" disabled={*disabled}
                            level={heading.then_some(HeadLevel::H3)}
                            class={classes!(wrap.then_some(sockel_yew023::class::WRAP))}>
                            { for (1..=*body).map(|n| html! { <p>{ format!("Line {n} of the section") }</p> }) }
                        </Disclosure>
                    },
                    Framework::Leptos08 => {
                        let state = Shown {
                            title: *title,
                            summary: *summary,
                            body: *body,
                            open: *open,
                            actions: *actions,
                            disabled: *disabled,
                            heading: *heading,
                            wrap: *wrap,
                            own: *own,
                        };
                        html! {
                            <Island<Shown, bool> {state} on_event={bind(&open)}
                                view={leptos::disclosure as fn(_, _) -> _} />
                        }
                    }
                } }
                { shown("disclosure(open)", &disclosure(*open)) }
            </Demo>
        </Stack>
    }
}
