use yew::prelude::*;

use sockel_yew023::{
    Gap, Pager, PagerBox, PagerCounts, PagerSummary, Stack, page_count, pager_button,
};

use super::leptos::pagers as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const PAGES: &[(&str, usize)] = &[
    ("20", 20),
    ("1", 1),
    ("5", 5),
    ("8", 8),
    ("9", 9),
    ("1000", 1000),
];
const SLOTS: &[(&str, usize)] = &[("7", 7), ("5", 5), ("9", 9)];

#[derive(Clone, Copy, PartialEq)]
pub struct Shown {
    pub page: usize,
    pub pages: usize,
    pub slots: usize,
    pub edges: bool,
    pub phone_steps: bool,
    pub titles: bool,
    pub summary: bool,
    pub counts: bool,
    pub disabled: bool,
    pub busy: bool,
}

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

#[function_component]
pub fn PagerPage() -> Html {
    let framework = use_framework();
    let pages = use_state(|| 20usize);
    let slots = use_state(|| 7usize);
    let edges = use_state(|| true);
    let phone_steps = use_state(|| true);
    let titles = use_state(|| false);
    let summary = use_state(|| false);
    let counted = use_state(|| false);
    let disabled = use_state(|| false);
    let busy = use_state(|| false);
    let page = use_state(|| 0usize);

    let controls = html! {
        <>
            <Select<usize> label="Pages" options={PAGES} value={*pages} on_change={bind(&pages)} />
            <Select<usize> label="Slots" options={SLOTS} value={*slots} on_change={bind(&slots)} />
            <Toggle label="edges" value={*edges} on_change={bind(&edges)} />
            <Toggle label="phone_steps" value={*phone_steps} on_change={bind(&phone_steps)} />
            <Toggle label="titles" value={*titles} on_change={bind(&titles)} />
            <Toggle label="summary" value={*summary} on_change={bind(&summary)} />
            <Toggle label="counts" value={*counted} on_change={bind(&counted)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
        </>
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("Pager")
            .expr("page", "page")
            .expr("pages", pages.to_string())
            .expr("on_page", "on_page.clone()")
            .expr_if(*slots != 7, "slots", slots.to_string())
            .expr_if(!*edges, "edges", "false")
            .expr_if(!*phone_steps, "phone_steps", "false")
            .flag("titles", *titles)
            .expr_if(
                *summary,
                "summary",
                "Some(PagerSummary::new(shown, position))",
            )
            .expr_if(
                *counted,
                "counts",
                format!("Some(PagerCounts::new({}, 50))", 50 * *pages),
            )
            .flag("disabled", *disabled)
            .flag("busy", *busy),
    );
    let current = (*page).min(*pages - 1);
    let counts = summary.then(|| {
        PagerSummary::new(
            format!(
                "{}–{} of {}",
                current * 50 + 1,
                current * 50 + 50,
                50 * *pages
            ),
            format!("Page {} of {}", current + 1, *pages),
        )
    });
    let tally = counted.then(|| PagerCounts::new(50 * *pages, 50));

    let pager = match framework {
        Framework::Yew023 => html! {
                <Pager page={current} pages={*pages} slots={*slots} edges={*edges} phone_steps={*phone_steps} titles={*titles}
                    disabled={*disabled} busy={*busy} summary={counts} counts={tally} on_page={bind(&page)} />
        },
        Framework::Leptos08 => {
            let state = Shown {
                page: current,
                pages: *pages,
                slots: *slots,
                edges: *edges,
                phone_steps: *phone_steps,
                titles: *titles,
                summary: *summary,
                counts: *counted,
                disabled: *disabled,
                busy: *busy,
            };
            html! {
                <Island<Shown, usize> {state} on_event={bind(&page)}
                    view={leptos::pager as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Pager` to navigate multi-page lists or tables without the button bar \
                   shifting width as the current page changes. Pass the zero-based `page`, the \
                   total number of `pages` (which you can compute with `page_count`), and an \
                   `on_page` callback. Tune the number of visible page `slots` (default `7`, \
                   minimum `5`), toggle `edges` for First/Last buttons or `phone_steps` on \
                   narrow screens, and pass `summary` (`PagerSummary`) or `counts` (`PagerCounts`) \
                   for an item-range readout. Set `busy` or `disabled` while fetching the next \
                   page. Experiment with the controls below and copy the generated Yew markup from \
                   the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { pager }
                <span class={class::CONTROL_LABEL}>{ format!("Page {} of {}", current + 1, *pages) }</span>
                <span class={class::CONTROL_LABEL}>{ format!("Showing items 1–50 of {} ({} pages total)", 50 * *pages, page_count(50 * *pages, 50)) }</span>
                { shown("PagerBox::default().disabled(disabled).busy(busy).classes()", &PagerBox::default().disabled(*disabled).busy(*busy).classes()) }
                { shown("pager_button(edge)", &pager_button(true)) }
            </Demo>
        </Stack>
    }
}
