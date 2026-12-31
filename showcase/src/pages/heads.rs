use yew::prelude::*;

use super::leptos::heads as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{Gap, Head, HeadLevel, HeadProps, PageHead, SectionHead, Stack};

use crate::code::{El, each_in, snippet_in, text_node};
use crate::controls::{COUNTS, Demo, Select, Text, Toggle, bind, button};
use crate::framework::{Framework, Island, use_framework};

const LEVELS: &[(&str, Option<HeadLevel>)] = &[
    ("Default", None),
    ("h1", Some(HeadLevel::H1)),
    ("h2", Some(HeadLevel::H2)),
    ("h3", Some(HeadLevel::H3)),
    ("h4", Some(HeadLevel::H4)),
];

const COUNTS_UP_TO_3: &[(&str, usize)] = &[("0", 0), ("1", 1), ("2", 2), ("3", 3)];

const TITLE_CLASSES: &[(&str, &str)] = &[("None", ""), ("muted", class::MUTED)];

#[derive(Properties, PartialEq)]
pub struct HeadPageProps {
    pub kind: Head,
}

/// What the controls of either page set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub page: bool,
    pub title: Text,
    pub title_span: bool,
    pub icon: bool,
    pub subtitle: bool,
    pub crumbs: usize,
    pub label: bool,
    pub list: bool,
    pub nested: bool,
    pub help: bool,
    pub back: bool,
    pub meta: bool,
    pub meta_below: bool,
    pub compact: bool,
    pub one_row: bool,
    pub actions: usize,
    pub labels: Text,
    pub level: Option<HeadLevel>,
    pub suffix: bool,
    pub title_class: &'static str,
    pub testids: bool,
}

/// PageHead's or SectionHead's page: both take [`HeadProps`].
#[function_component]
pub fn HeadPage(props: &HeadPageProps) -> Html {
    let framework = use_framework();
    let title = use_state(|| Text::Short);
    let title_span = use_state(|| false);
    let icon = use_state(|| false);
    let subtitle = use_state(|| false);
    let crumbs = use_state(|| 0);
    let label = use_state(|| false);
    let list = use_state(|| false);
    let nested = use_state(|| false);
    let help = use_state(|| true);
    let back = use_state(|| false);
    let meta = use_state(|| false);
    let meta_below = use_state(|| false);
    let compact = use_state(|| false);
    let one_row = use_state(|| false);
    let actions = use_state(|| 1);
    let labels = use_state(|| Text::Short);
    let level = use_state(|| None);
    let suffix = use_state(|| false);
    let title_class = use_state(|| "");
    let testids = use_state(|| false);

    let controls = html! {
        <>
            <Select<Text> label="title" options={Text::OPTIONS} value={*title} on_change={bind(&title)} />
            <Select<usize> label="Actions" options={COUNTS} value={*actions} on_change={bind(&actions)} />
            <Select<Text> label="Action labels" options={Text::OPTIONS} value={*labels} on_change={bind(&labels)} />
            <Select<Option<HeadLevel>> label="level" options={LEVELS} value={*level} on_change={bind(&level)} />
            <Select<&'static str> label="title_class" options={TITLE_CLASSES} value={*title_class} on_change={bind(&title_class)} />
            <Toggle label="title with a span" value={*title_span} on_change={bind(&title_span)} />
            <Toggle label="icon" value={*icon} on_change={bind(&icon)} />
            <Toggle label="subtitle" value={*subtitle} on_change={bind(&subtitle)} />
            <Select<usize> label="crumbs" options={COUNTS_UP_TO_3} value={*crumbs} on_change={bind(&crumbs)} />
            if props.kind == Head::Section {
                <Toggle label="class label" value={*label} on_change={bind(&label)} />
                <Toggle label="class list" value={*list} on_change={bind(&list)} />
                <Toggle label="class nested" value={*nested} on_change={bind(&nested)} />
            }
            <Toggle label="help" value={*help} on_change={bind(&help)} />
            <Toggle label="suffix" value={*suffix} on_change={bind(&suffix)} />
            <Toggle label="Test ids" value={*testids} on_change={bind(&testids)} />
            <Toggle label="back" value={*back} on_change={bind(&back)} />
            <Toggle label="meta" value={*meta} on_change={bind(&meta)} />
            <Toggle label="meta_below" value={*meta_below} on_change={bind(&meta_below)} />
            <Toggle label="class compact" value={*compact} on_change={bind(&compact)} />
            <Toggle label="class one_row" value={*one_row} on_change={bind(&one_row)} />
        </>
    };

    let children: Html = (1..=*actions)
        .map(|n| button(labels.of(&format!("Action {n}")), n == *actions, false))
        .collect();

    let chosen_title_class: &'static str = *title_class;
    let head = HeadProps {
        title: {
            let text = title.of("The title");
            if *title_span {
                html! { <>{ text }{ " " }<span class={class::MUTED}>{ "(span)" }</span></> }
            } else {
                html! { { text } }
            }
        },
        icon: icon.then(|| html! { { "\u{2605}" } }),
        subtitle: subtitle.then(|| html! { { "A muted subtitle under the heading" } }),
        crumbs: ["Home", "Section", "Parent"]
            .into_iter()
            .take(*crumbs)
            .map(|name| html! { <a href="#" onclick={Callback::from(|e: MouseEvent| e.prevent_default())}>{ name }</a> })
            .collect(),
        crumbs_label: (*crumbs > 0).then(|| AttrValue::from("Trail")),
        help: help.then(|| {
            html! {
                <button type="button" class={class::HELP_TIP} aria-label="Help" title="What this is">{ "?" }</button>
            }
        }),
        level: *level,
        suffix: suffix.then(|| html! { <span class={class::CHIP}>{ "12" }</span> }),
        help_testid: testids.then(|| AttrValue::from("head-help")),
        title_class: classes!((!title_class.is_empty()).then_some(*title_class)),
        title_testid: testids.then(|| AttrValue::from("head-title")),
        head_testid: testids.then(|| AttrValue::from("head")),
        testid: None,
        class: classes!(
            compact.then_some(sockel_yew023::class::COMPACT),
            one_row.then_some(sockel_yew023::class::ONE_ROW),
            label.then_some(sockel_yew023::class::LABEL),
            list.then_some(sockel_yew023::class::LIST),
            nested.then_some(sockel_yew023::class::NESTED),
        ),
        back: back.then(|| {
            html! {
                <a href="#" class={sockel_yew023::class::PAGE_HEAD_BACK}
                    onclick={Callback::from(|e: MouseEvent| e.prevent_default())}>
                    <span aria-hidden="true">{ "←" }</span>
                    <span class={classes!(class::LABEL_TEXT, sockel_yew023::class::PAGE_HEAD_BACK_LABEL)}>{ "Back" }</span>
                </a>
            }
        }),
        back_label: back.then(|| AttrValue::from("Breadcrumb")),
        meta: meta.then(|| {
            html! {
                <div class={sockel_yew023::class::PAGE_HEAD_META}>
                    <span class={class::CHIP}>{ "keyword" }</span>
                    <span class={class::CHIP}>{ "another" }</span>
                </div>
            }
        }),
        meta_below: *meta_below,
        children,
    };

    let yew = framework == Framework::Yew023;
    // A view as each framework writes it.
    let view = |markup: &str| match framework {
        Framework::Yew023 => format!("html! {{ {markup} }}"),
        Framework::Leptos08 => format!("|| view! {{ {markup} }}"),
    };
    let title_code = {
        let words = text_node(&title.of("The title"));
        if *title_span {
            view(&format!(
                "<>{words}{{ \" \" }}<span>{{ \"(span)\" }}</span></>"
            ))
        } else if yew {
            format!("html! {{ {:?} }}", title.of("The title"))
        } else {
            format!("|| {:?}", title.of("The title"))
        }
    };
    let modifiers: Vec<String> = [
        (*compact, "COMPACT"),
        (*one_row, "ONE_ROW"),
        (*label, "LABEL"),
        (*list, "LIST"),
        (*nested, "NESTED"),
    ]
    .into_iter()
    .filter_map(|(on, name)| {
        let krate = if yew {
            "sockel_yew023"
        } else {
            "sockel_leptos08"
        };
        on.then(|| format!("{krate}::class::{name}"))
    })
    .collect();
    let crumb_names = ["home", "section", "parent"];
    let code = snippet_in(
        framework,
        &[],
        El::new(match props.kind {
            Head::Page => "PageHead",
            _ => "SectionHead",
        })
        .expr("title", title_code)
        .expr_if(
            *icon,
            "icon",
            if yew {
                "html! { \"\u{2605}\" }"
            } else {
                "|| \"\u{2605}\""
            },
        )
        .expr_if(
            *subtitle,
            "subtitle",
            if yew {
                "html! { \"A muted subtitle under the heading\" }"
            } else {
                "|| \"A muted subtitle under the heading\""
            },
        )
        .expr_if(
            *crumbs > 0,
            "crumbs",
            format!(
                "vec![{}]",
                crumb_names[..*crumbs]
                    .iter()
                    .map(|c| if yew {
                        (*c).to_owned()
                    } else {
                        format!("{c}.into()")
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )
        .text_if(*crumbs > 0, "crumbs_label", "Trail")
        .expr_if(*help, "help", view("<HelpTip />"))
        .expr_if(
            level.is_some(),
            "level",
            format!("HeadLevel::{:?}", level.unwrap_or(HeadLevel::H1)),
        )
        .expr_if(
            *suffix,
            "suffix",
            view("<span class=\"chip\">{ \"12\" }</span>"),
        )
        .text_if(*testids, "help_testid", "head-help")
        .text_if(!title_class.is_empty(), "title_class", "muted")
        .text_if(*testids, "title_testid", "head-title")
        .text_if(*testids, "head_testid", "head")
        .expr_if(
            !modifiers.is_empty(),
            "class",
            if yew {
                format!("classes!({})", modifiers.join(", "))
            } else {
                format!("[{}].join(\" \")", modifiers.join(", "))
            },
        )
        .expr_if(*back, "back", view("<BackLink />"))
        .text_if(*back, "back_label", "Breadcrumb")
        .expr_if(
            *meta,
            "meta",
            view(if yew {
                "<div class={sockel_yew023::class::PAGE_HEAD_META}>{ keywords }</div>"
            } else {
                "<div class=sockel_leptos08::class::PAGE_HEAD_META>{keywords}</div>"
            }),
        )
        .flag("meta_below", *meta_below)
        .line_if(
            *actions > 0,
            each_in(framework, "actions", "action_button", *actions, "button"),
        ),
    );

    let shown = match (framework, props.kind) {
        (Framework::Yew023, Head::Page) => html! { <PageHead ..head /> },
        (Framework::Yew023, _) => html! { <SectionHead ..head /> },
        (Framework::Leptos08, kind) => {
            let state = Shown {
                page: kind == Head::Page,
                title: *title,
                title_span: *title_span,
                icon: *icon,
                subtitle: *subtitle,
                crumbs: *crumbs,
                label: *label,
                list: *list,
                nested: *nested,
                help: *help,
                back: *back,
                meta: *meta,
                meta_below: *meta_below,
                compact: *compact,
                one_row: *one_row,
                actions: *actions,
                labels: *labels,
                level: *level,
                suffix: *suffix,
                title_class: chosen_title_class,
                testids: *testids,
            };
            html! {
                <Island<Shown, ()> {state} on_event={Callback::noop()}
                    view={leptos::head as fn(_, _) -> _} />
            }
        }
    };

    let intro = match props.kind {
        Head::Page => prose(
            "Use `PageHead` at the top of a view to present its primary heading (`h1` by \
             default, or override with `level`) alongside navigation and actions. Pass `title` \
             as `Html`, optional `icon`, `subtitle`, `help` (rendered as a sibling so it stays \
             out of the heading's accessible text), `suffix`, `meta` (under the title with \
             `meta_below`), and either a `crumbs` trail or a `back` link. Place action buttons \
             as children to align them at the end, and apply modifier classes such as \
             `sockel_yew023::class::COMPACT` or `sockel_yew023::class::ONE_ROW` via `class`. Toggle the \
             controls below to combine slots and copy the generated Yew markup from the Code panel.",
        ),
        _ => prose(
            "Use `SectionHead` to introduce a subsection inside a page or card; it accepts the \
             same `HeadProps` as `PageHead` and renders an `h2` by default (override with \
             `level`). Pass `title`, optional `icon`, `subtitle`, `help`, `suffix`, `crumbs`, \
             `back`, or `meta`, and place section actions as children. You can also pass section \
             modifier classes such as `sockel_yew023::class::LABEL`, `sockel_yew023::class::LIST`, \
             `sockel_yew023::class::NESTED`, `COMPACT`, or `ONE_ROW` via `class`. Toggle the controls \
             below and copy the generated Yew markup from the Code panel.",
        ),
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>{ intro }</p>
            <Demo {controls} {code}>{ shown }</Demo>
        </Stack>
    }
}
