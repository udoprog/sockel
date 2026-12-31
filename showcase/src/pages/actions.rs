use yew::prelude::*;

use super::leptos::actions as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{ActionGroup, ActionGroupBox, Cluster, Gap, IconButton, Stack, icon_button};

use crate::code::{El, each_in, snippet_in, text_node};
use crate::controls::{COUNTS, Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

/// A small icon, as an app would supply one.
fn icon() -> Html {
    html! {
        <svg class={class::SVG_ICON} viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"
            fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round">
            <path d="M8 3v10M3 8h10" />
        </svg>
    }
}

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

/// What the ActionGroup page's controls set.
#[derive(Clone, PartialEq)]
pub struct Group {
    pub end: bool,
    pub quiet: bool,
    pub nowrap: bool,
    pub in_row: bool,
    pub count: usize,
    pub text: Text,
}

#[function_component]
pub fn ActionGroupPage() -> Html {
    let framework = use_framework();
    let end = use_state(|| false);
    let quiet = use_state(|| false);
    let nowrap = use_state(|| false);
    let in_row = use_state(|| true);
    let count = use_state(|| 3);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Toggle label="end" value={*end} on_change={bind(&end)} />
            <Toggle label="quiet" value={*quiet} on_change={bind(&quiet)} />
            <Toggle label="nowrap" value={*nowrap} on_change={bind(&nowrap)} />
            <Toggle label="In a row after text" value={*in_row} on_change={bind(&in_row)} />
            <Select<usize> label="Buttons" options={COUNTS} value={*count} on_change={bind(&count)} />
            <Select<Text> label="Labels" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let buttons: Html = (1..=*count)
        .map(|n| {
            let class = if *quiet {
                classes!(class::BUTTON, class::GHOST, sockel_yew023::class::ICON)
            } else {
                classes!(class::BUTTON, (n == 1).then_some(class::PRIMARY))
            };

            html! {
                <IconButton {class} title={AttrValue::from(format!("Action {n}"))}>
                    { icon() }
                    if !*quiet { <span class={class::LABEL_TEXT}>{ text.of(&format!("Action {n}")) }</span> }
                </IconButton>
            }
        })
        .collect();

    let group = html! {
        <ActionGroup end={*end} quiet={*quiet} nowrap={*nowrap}>{ buttons }</ActionGroup>
    };

    let group_code = El::new("ActionGroup")
        .flag("end", *end)
        .flag("quiet", *quiet)
        .flag("nowrap", *nowrap)
        .line_if(
            *count > 0,
            each_in(framework, "actions", "action_button", *count, "button"),
        );
    let code = snippet_in(
        framework,
        &[],
        if *in_row {
            El::new("Cluster")
                .line(format!(
                    "<span>{}</span>",
                    text_node("Saved two minutes ago")
                ))
                .child(group_code)
        } else {
            group_code
        },
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Reach for `ActionGroup` when you need a consistent row of buttons at \
                   the end of a form, panel, or section. Set `end` to align the group to the \
                   trailing edge of its row, `quiet` to tighten spacing for low-emphasis icon \
                   buttons, or `nowrap` to keep buttons on a single line. If you want the same \
                   classes on your own container element, call \
                   `ActionGroupBox::default().end(end).quiet(quiet).nowrap(nowrap).classes()` directly. Use the controls below to preview each option and copy \
                   the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("ActionGroupBox::default().end(end).quiet(quiet).nowrap(nowrap).classes()", &ActionGroupBox::default().end(*end).quiet(*quiet).nowrap(*nowrap).classes()) }
                { match framework {
                    Framework::Yew023 => html! {
                        if *in_row {
                            <Cluster class={class::OUTLINED}>
                                <span>{ "Saved two minutes ago" }</span>
                                { group }
                            </Cluster>
                        } else {
                            <div class={class::OUTLINED}>{ group }</div>
                        }
                    },
                    Framework::Leptos08 => {
                        let state = Group {
                            end: *end,
                            quiet: *quiet,
                            nowrap: *nowrap,
                            in_row: *in_row,
                            count: *count,
                            text: *text,
                        };
                        html! {
                            <Island<Group, ()> {state} on_event={Callback::noop()}
                                view={leptos::action_group as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}

const VARIANTS: &[(&str, &str)] = &[
    ("Plain", ""),
    ("primary", class::PRIMARY),
    ("ghost", class::GHOST),
    ("danger", class::DANGER),
    ("icon (icon alone)", sockel_yew023::class::ICON),
];

const DIALOGS: &[(&str, bool)] = &[("No", false), ("Yes (click to open)", true)];

/// What the IconButton page's controls set, and what it has been told.
#[derive(Clone, PartialEq)]
pub struct IconShown {
    pub variant: &'static str,
    pub trailing: bool,
    pub disabled: bool,
    pub small: bool,
    pub named: bool,
    pub dialog: bool,
    pub open: bool,
    pub clicks: i32,
    pub text: Text,
}

impl IconShown {
    pub fn alone(&self) -> bool {
        self.variant == sockel_yew023::class::ICON
    }

    pub fn class(&self) -> String {
        let small = if self.small { class::SMALL } else { "" };
        super::leptos::joined(&[class::BUTTON, self.variant, small])
    }

    pub fn status(&self) -> String {
        let dialog = match (self.dialog, self.open) {
            (false, _) => "",
            (true, true) => ", dialog open",
            (true, false) => ", dialog closed",
        };
        format!("Clicked {} times{dialog}", self.clicks)
    }
}

#[function_component]
pub fn IconButtonPage() -> Html {
    let framework = use_framework();
    let variant = use_state(|| "");
    let trailing = use_state(|| false);
    let disabled = use_state(|| false);
    let small = use_state(|| false);
    let named = use_state(|| false);
    let dialog = use_state(|| false);
    let open = use_state(|| false);
    let clicks = use_state(|| 0);
    let text = use_state(|| Text::Short);

    let controls = html! {
        <>
            <Select<&'static str> label="class" options={VARIANTS} value={*variant} on_change={bind(&variant)} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Select<bool> label="dialog" options={DIALOGS} value={*dialog} on_change={bind(&dialog)} />
            <Toggle label="trailing" value={*trailing} on_change={bind(&trailing)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="Small" value={*small} on_change={bind(&small)} />
            <Toggle label="label (aria-label)" value={*named} on_change={bind(&named)} />
        </>
    };

    let onclick = {
        let open = open.clone();
        let clicks = clicks.clone();
        let dialog = *dialog;
        Callback::from(move |()| {
            clicks.set(*clicks + 1);
            if dialog {
                open.set(!*open);
            }
        })
    };

    let alone = *variant == sockel_yew023::class::ICON;
    let class = classes!(
        class::BUTTON,
        (!variant.is_empty()).then_some(*variant),
        small.then_some(class::SMALL)
    );
    let classes = icon_button(class.clone(), *trailing);
    let label = (!alone)
        .then(|| html! { <span class={class::LABEL_TEXT}>{ text.of("Add an item") }</span> });

    let name = VARIANTS
        .iter()
        .find(|(_, v)| v == &*variant)
        .map_or("", |(name, _)| *name);
    let button = El::new("IconButton");
    let button = if alone {
        let small = if *small { ", \"small\"" } else { "" };
        button.expr(
            "class",
            match framework {
                Framework::Yew023 => {
                    format!("classes!(\"button\", sockel_yew023::class::ICON{small})")
                }
                Framework::Leptos08 => {
                    format!("[\"button\", sockel_leptos08::class::ICON{small}].join(\" \")")
                }
            },
        )
    } else {
        let mut parts = vec!["button"];
        parts.extend((!variant.is_empty()).then_some(name));
        parts.extend(small.then_some("small"));
        button.text("class", &parts.join(" "))
    };
    let label_code =
        (!alone).then(|| format!("<span>{}</span>", text_node(&text.of("Add an item"))));
    let code = snippet_in(
        framework,
        &[],
        button
            .flag("trailing", *trailing)
            .flag("disabled", *disabled)
            .expr_if(
                *dialog,
                "dialog",
                match framework {
                    Framework::Yew023 => "Some(open)",
                    Framework::Leptos08 => "open",
                },
            )
            .text("title", "Add an item")
            .text_if(*named, "label", "Add an item to the list")
            .expr(
                match framework {
                    Framework::Yew023 => "onclick",
                    Framework::Leptos08 => "on_click",
                },
                "on_click",
            )
            .line_if(*trailing && !alone, label_code.clone().unwrap_or_default())
            .line("{ icon() }")
            .line_if(!*trailing && !alone, label_code.unwrap_or_default()),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `IconButton` when you want Sockel's icon-alignment styling and \
                   ARIA helpers on a button styled with your own CSS classes; if you want \
                   Sockel's built-in variants and busy spinner, reach for `Button` instead. \
                   Pass your icon and optional label as children, set `trailing` to place the \
                   icon after the label, and provide `label` (`aria-label`) whenever the \
                   button shows an icon without visible text. Use `dialog`, `pressed`, or \
                   `expanded` to keep ARIA state attributes in sync, or call `icon_button` to \
                   build the classes yourself. Try the controls below and copy the generated \
                   Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("icon_button(class, trailing)", &classes) }
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster>
                            <IconButton {class} trailing={*trailing} disabled={*disabled}
                                dialog={dialog.then_some(*open)} title="Add an item"
                                label={named.then(|| AttrValue::from("Add an item to the list"))}
                            onclick={onclick.reform(|_: MouseEvent| ())}>
                                if *trailing { { for label.clone() } { icon() } } else { { icon() } { for label } }
                            </IconButton>
                            <span class={class::CONTROL_LABEL}>
                                { format!("Clicked {} times{}", *clicks, if *dialog { format!(", dialog {}", if *open { "open" } else { "closed" }) } else { String::new() }) }
                            </span>
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = IconShown {
                            variant: *variant,
                            trailing: *trailing,
                            disabled: *disabled,
                            small: *small,
                            named: *named,
                            dialog: *dialog,
                            open: *open,
                            clicks: *clicks,
                            text: *text,
                        };
                        let on_event = onclick.clone();
                        html! {
                            <Island<IconShown, ()> {state} {on_event}
                                view={leptos::icon_button as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}
