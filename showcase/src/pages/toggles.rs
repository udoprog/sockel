use yew::prelude::*;

use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Avatar, Checkbox, Chip, ChipFace, ChipList, ChipToggle, Choice, ChoiceBox, ChoiceFit,
    ChoiceOption, Cluster, DataTips, Gap, Glyph, Icon, OptionCard, OptionCardBox, OptionCardKind,
    Stack, Switch, SwitchFace, Table, TableCell, TableRow, checkbox, chip_count,
};

use super::leptos::{switch as switch_leptos, toggles as leptos};
use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Off,
    On,
    Mixed,
}

const MARKS: &[(&str, Mark)] = &[
    ("Off", Mark::Off),
    ("On", Mark::On),
    ("Indeterminate", Mark::Mixed),
];

/// What the Checkbox page's controls set.
#[derive(Clone, PartialEq)]
pub struct CheckboxShown {
    pub mark: Mark,
    pub text: String,
    pub disabled: bool,
    pub invalid: bool,
    pub own: bool,
    pub tip: bool,
}

pub const CHECKBOX_TIP: &str = "One email a month";
const CHECKBOX_MARK: &str = r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="currentColor"><path d="M8 3l5 5-5 5-5-5z" /></svg>"#;
const SWITCH_TIP: &str = "Sound and a badge";

#[function_component]
pub fn CheckboxPage() -> Html {
    let framework = use_framework();
    let mark = use_state(|| Mark::Off);
    let text = use_state(|| Text::Short);
    let disabled = use_state(|| false);
    let invalid = use_state(|| false);
    let own = use_state(|| false);
    let tip = use_state(|| false);

    let controls = html! {
        <>
            <Select<Mark> label="State" options={MARKS} value={*mark} on_change={bind(&mark)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
            <Toggle label="mark" value={*own} on_change={bind(&own)} />
            <Toggle label="tip" value={*tip} on_change={bind(&tip)} />
        </>
    };
    let on_change = {
        let mark = mark.clone();
        Callback::from(move |on: bool| mark.set(if on { Mark::On } else { Mark::Off }))
    };

    let words = text.of("Subscribe to the newsletter");
    let code = snippet_in(
        framework,
        &[],
        El::new("Checkbox")
            .flag("checked", *mark == Mark::On)
            .expr_if(*mark != Mark::On, "checked", "false")
            .flag("indeterminate", *mark == Mark::Mixed)
            .flag("disabled", *disabled)
            .flag("invalid", *invalid)
            .expr_if(*own, "mark", framework.slot(CHECKBOX_MARK))
            .text_if(*tip, "tip", CHECKBOX_TIP)
            .expr("on_change", "on_change")
            .text_if(words.is_empty(), "label", "Subscribe")
            .line_if(!words.is_empty(), text_node(&words)),
    );

    let checkbox_node = match framework {
        Framework::Yew023 => {
            let own_mark = own.then(|| {
                html! {
                    <svg viewBox="0 0 16 16" width="16" height="16" fill="currentColor">
                        <path d="M8 3l5 5-5 5-5-5z" />
                    </svg>
                }
            });
            html! {
                <Checkbox checked={*mark == Mark::On} indeterminate={*mark == Mark::Mixed}
                    disabled={*disabled} invalid={*invalid} mark={own_mark} {on_change}
                    tip={tip.then_some(AttrValue::from(CHECKBOX_TIP))}
                    label={words.is_empty().then(|| AttrValue::from("Subscribe"))}>
                    { words }
                </Checkbox>
            }
        }
        Framework::Leptos08 => {
            let state = CheckboxShown {
                mark: *mark,
                text: words,
                disabled: *disabled,
                invalid: *invalid,
                own: *own,
                tip: *tip,
            };
            html! {
                <Island<CheckboxShown, bool> {state} on_event={on_change}
                    view={leptos::checkbox as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Checkbox` for boolean options or multi-selection lists that also \
                   need a mixed parent state. It wraps a native `<input type=\"checkbox\">` \
                   inside a fixed-size box so checking, unchecking, focusing, or setting \
                   `indeterminate` never shifts neighbouring elements. Pass `checked`, \
                   `on_change`, and visible text as children—or pass `label` for an accessible \
                   name when rendering a box with no visible label—plus optional `disabled`, \
                   `invalid`, `tip` (for `DataTips`), or `title`. A `mark` of your own takes the \
                   check's place on an outlined box, such as for an option held on by \
                   another. Try the controls below and \
                   copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("checkbox(disabled) → \"{}\"", checkbox(*disabled).to_string()) }
                </code>
                { checkbox_node }
                if *tip { <DataTips /> }
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn SwitchPage() -> Html {
    let framework = use_framework();
    let on = use_state(|| false);
    let text = use_state(|| Text::Short);
    let busy = use_state(|| false);
    let disabled = use_state(|| false);
    let invalid = use_state(|| false);
    let tip = use_state(|| false);

    let controls = html! {
        <>
            <Toggle label="on" value={*on} on_change={bind(&on)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
            <Toggle label="tip" value={*tip} on_change={bind(&tip)} />
        </>
    };

    let words = text.of("Notifications");
    let uses: &[String] = match framework {
        Framework::Yew023 => &[],
        Framework::Leptos08 => &["use sockel_leptos08::Switch;".to_owned()],
    };
    let code = snippet_in(
        framework,
        uses,
        El::new("Switch")
            .flag("on", *on)
            .expr_if(!*on, "on", "false")
            .flag("busy", *busy)
            .flag("disabled", *disabled)
            .flag("invalid", *invalid)
            .text_if(*tip, "tip", SWITCH_TIP)
            .expr("on_change", "on_change")
            .text_if(words.is_empty(), "label", "Notifications")
            .line_if(!words.is_empty(), text_node(&words)),
    );

    let switch = match framework {
        Framework::Yew023 => html! {
            <Switch on={*on} busy={*busy} disabled={*disabled} invalid={*invalid}
                on_change={bind(&on)} tip={tip.then_some(AttrValue::from(SWITCH_TIP))}
                label={text.of("").is_empty().then(|| AttrValue::from("Notifications"))}>
                { text.of("Notifications") }
            </Switch>
        },
        Framework::Leptos08 => {
            let state = switch_leptos::State {
                on: *on,
                busy: *busy,
                disabled: *disabled,
                invalid: *invalid,
                tip: tip.then_some(SWITCH_TIP),
                text: words,
            };
            html! {
                <Island<switch_leptos::State, bool> {state} on_event={bind(&on)}
                    view={switch_leptos::view as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Switch` for settings that take effect immediately when toggled, \
                   rather than waiting for a form submit button. It renders a `<button \
                   role=\"switch\">` whose track and thumb keep the same size across every state, \
                   including `busy` (which displays a spinner inside the thumb and ignores clicks \
                   while a save is in flight). Pass `on`, `on_change`, and label text as children \
                   (or `label` when unlabelled), along with optional `disabled`, `invalid`, `tip`, \
                   or `title`. Experiment with the controls below and copy the generated \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("SwitchFace::default().on(on).invalid(invalid).classes() → \"{}\"",
                        SwitchFace::default().on(*on).invalid(*invalid).classes().to_string()) }
                </code>
                { switch }
                if *tip { <DataTips /> }
            </Demo>
        </Stack>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Content {
    Text,
    Long,
    Icons,
    IconOnly,
    Disabled,
}

const CONTENTS: &[(&str, Content)] = &[
    ("Text", Content::Text),
    ("Long text", Content::Long),
    ("Icons and text", Content::Icons),
    ("Icons only", Content::IconOnly),
    ("A disabled option", Content::Disabled),
];

const FITS: &[(&str, ChoiceFit)] = &[
    ("Equal", ChoiceFit::Equal),
    ("Stretch", ChoiceFit::Stretch),
    ("Fixed", ChoiceFit::Fixed),
];

const SELECTED: &[(&str, usize)] = &[("1st", 0), ("2nd", 1), ("3rd", 2)];

/// What the Choice page's controls set.
#[derive(Clone, PartialEq)]
pub struct ChoiceShown {
    pub selected: usize,
    pub content: Content,
    pub fit: ChoiceFit,
    pub small: bool,
    pub invalid: bool,
    pub disabled: bool,
}

pub fn option_labels(content: Content) -> [&'static str; 3] {
    match content {
        Content::Long => [
            "Day",
            "A much longer week than the others",
            "Month-without-a-single-space-or-break",
        ],
        _ => ["Day", "Week", "Month"],
    }
}

fn options(content: Content) -> Vec<ChoiceOption> {
    let glyphs = [Glyph::Plus, Glyph::Search, Glyph::Close];
    let labels = option_labels(content);
    labels
        .iter()
        .zip(glyphs)
        .enumerate()
        .map(|(i, (label, glyph))| {
            let option = ChoiceOption::new(format!("option-{i}"), *label);
            let icon = html! { <Icon {glyph} /> };
            match content {
                Content::Icons => option.icon(icon),
                Content::IconOnly => option.icon_only(icon),
                Content::Disabled => option.disabled(i == 1),
                _ => option,
            }
        })
        .collect()
}

#[function_component]
pub fn ChoicePage() -> Html {
    let framework = use_framework();
    let selected = use_state(|| 0usize);
    let content = use_state(|| Content::Text);
    let fit = use_state(|| ChoiceFit::Equal);
    let small = use_state(|| false);
    let invalid = use_state(|| false);
    let disabled = use_state(|| false);

    let controls = html! {
        <>
            <Select<usize> label="Selected" options={SELECTED} value={*selected} on_change={bind(&selected)} />
            <Select<Content> label="Content" options={CONTENTS} value={*content} on_change={bind(&content)} />
            <Select<ChoiceFit> label="fit" options={FITS} value={*fit} on_change={bind(&fit)} />
            <Toggle label="small" value={*small} on_change={bind(&small)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };

    let options = options(*content);
    let on_change = {
        let selected = selected.clone();
        let options = options.clone();
        Callback::from(move |value: AttrValue| {
            if let Some(i) = options.iter().position(|o| o.value == value) {
                selected.set(i);
            }
        })
    };

    let mut lets = vec!["let options = vec![".to_owned()];
    lets.extend(
        options
            .iter()
            .zip(["Plus", "Search", "Close"])
            .enumerate()
            .map(|(i, (option, glyph))| {
                let icon = framework.slot(&format!("<Icon glyph={{Glyph::{glyph}}} />"));
                let then = match *content {
                    Content::Icons => format!(".icon({icon})"),
                    Content::IconOnly => format!(".icon_only({icon})"),
                    Content::Disabled if i == 1 => ".disabled(true)".to_owned(),
                    _ => String::new(),
                };
                format!(
                    "    ChoiceOption::new({:?}, {:?}){then},",
                    option.value.as_str(),
                    option.label.as_str()
                )
            }),
    );
    lets.push("];".to_owned());
    let code = snippet_in(
        framework,
        &lets,
        El::new("Choice")
            .expr(
                "value",
                match framework {
                    Framework::Yew023 => {
                        format!("Some({:?})", options[*selected].value.as_str())
                    }
                    Framework::Leptos08 => format!("{:?}", options[*selected].value.as_str()),
                },
            )
            .expr("options", "options")
            .text("label", "Range")
            .variant("fit", *fit)
            .flag("small", *small)
            .flag("invalid", *invalid)
            .flag("disabled", *disabled)
            .expr("on_change", "on_change"),
    );

    let choice = match framework {
        Framework::Yew023 => html! {
            <Choice value={options.get(*selected).map(|o| o.value.clone())} {options}
                label="Range" fit={*fit} small={*small} invalid={*invalid} disabled={*disabled}
                {on_change} />
        },
        Framework::Leptos08 => {
            let state = ChoiceShown {
                selected: *selected,
                content: *content,
                fit: *fit,
                small: *small,
                invalid: *invalid,
                disabled: *disabled,
            };
            html! {
                <Island<ChoiceShown, usize> {state} on_event={bind(&selected)}
                    view={leptos::choice as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Choice` for a segmented control with a small, mutually exclusive \
                   set of options—or set `multiple` with `values` when several options can be \
                   active at once. Build each entry with `ChoiceOption::new(value, label)` \
                   (optionally chaining `.icon(...)`, `.icon_only(...)`, `.disabled(true)`, or \
                   `.tip(...)`), pass `value`, `on_change`, and an accessible `label` (or \
                   `labelled_by`). Choose how options share width with `fit` (`ChoiceFit::Equal`, \
                   `Stretch`, or `Fixed`), stack them on narrow screens with `stack` \
                   (`ChoiceStack::Never`, `Narrow`, or `Always`), and use `small` for compact \
                   toolbars. In single-select mode, Tab enters the group and the arrow keys, \
                   Home, and End move between options without changing their width. Try the \
                   controls below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("ChoiceBox::default().fit(fit).small(small).invalid(invalid).disabled(disabled).classes() → \"{}\"",
                        ChoiceBox::default().fit(*fit).small(*small).invalid(*invalid).disabled(*disabled).classes().to_string()) }
                </code>
                { choice }
                <span class={class::CONTROL_LABEL}>{ "Tab to the group, then use the arrow keys, Home, and End to move between options." }</span>
            </Demo>
        </Stack>
    }
}

const COUNTS_OF_CHIPS: &[(&str, usize)] =
    &[("1", 1), ("0 (empty)", 0), ("2", 2), ("8", 8), ("20", 20)];

const CHIP_COUNTS: &[(&str, Option<u32>)] = &[
    ("7", Some(7)),
    ("0", Some(0)),
    ("42", Some(42)),
    ("None", None),
];

/// What the Chip page's controls set.
#[derive(Clone, PartialEq)]
pub struct ChipsShown {
    pub on: Vec<bool>,
    pub text: Text,
    pub count: Option<u32>,
    pub disabled: bool,
}

#[function_component]
pub fn ChipPage() -> Html {
    let framework = use_framework();
    let chips = use_state(|| 1);
    let text = use_state(|| Text::Short);
    let count = use_state(|| Some(7));
    let disabled = use_state(|| false);
    let on = use_state(|| vec![false; 20]);

    let controls = html! {
        <>
            <Select<usize> label="Chips" options={COUNTS_OF_CHIPS} value={*chips} on_change={bind(&chips)} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Select<Option<u32>> label="Count" options={CHIP_COUNTS} value={*count} on_change={bind(&count)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };

    let on_toggle = {
        let on = on.clone();
        Callback::from(move |(n, value): (usize, bool)| {
            let mut next = (*on).clone();
            next[n] = value;
            on.set(next);
        })
    };
    let chip = |n: usize| {
        let on_toggle = on_toggle.reform(move |value: bool| (n, value));
        html! {
            <ChipToggle on={on[n]} count={*count} disabled={*disabled} {on_toggle}>
                { text.of(&format!("Filter {}", n + 1)) }
            </ChipToggle>
        }
    };

    let chip_code = El::new("ChipToggle")
        .expr("on", "on")
        .expr_if(
            count.is_some(),
            "count",
            format!("Some({})", count.unwrap_or(0)),
        )
        .flag("disabled", *disabled)
        .expr("on_toggle", "on_toggle")
        .line(text_node(&text.of("Filter 1")));
    let list = El::new("ChipList").text("label", "Filters");
    let list = if *chips > 0 {
        list.child(chip_code).line_if(
            *chips > 1,
            format!("// and {} more ChipToggles", *chips - 1),
        )
    } else {
        list
    };
    let code = snippet_in(framework, &[], list);
    let chip_list = match framework {
        Framework::Yew023 => html! {
            <ChipList label="Filters">
                { for (0..*chips).map(chip) }
            </ChipList>
        },
        Framework::Leptos08 => {
            let state = ChipsShown {
                on: on.iter().take(*chips).copied().collect(),
                text: *text,
                count: *count,
                disabled: *disabled,
            };
            html! {
                <Island<ChipsShown, (usize, bool)> {state} on_event={on_toggle}
                    view={leptos::chips as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `ChipToggle` inside a `ChipList` for toggleable filter chips that \
                   optionally display a live item count. Pass `on`, `on_toggle`, and an optional \
                   `count`; toggling a chip updates `aria-pressed` and changes its fill without \
                   changing its width or height. Wrapping chips in `ChipList` (with an accessible \
                   `label`) reserves at least one row of height even when zero chips are rendered, \
                   so filters appearing or disappearing never shift the list below. Adjust the \
                   controls below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <Stack>
                    <code class={class::CLASS_CALL}>
                        { format!("chip_count(count) → \"{}\"", chip_count(count.unwrap_or(0)).to_string()) }
                    </code>
                    { chip_list }
                    <Cluster>
                        <span class={class::CONTROL_LABEL}>
                            { format!("{} active", on.iter().take(*chips).filter(|o| **o).count()) }
                        </span>
                    </Cluster>
                </Stack>
            </Demo>
        </Stack>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Item,
    Link,
    Button,
}

const FORMS: &[(&str, Form)] = &[
    ("Item", Form::Item),
    ("Link", Form::Link),
    ("Button", Form::Button),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lead {
    None,
    Media,
    Icon,
}

const LEADS: &[(&str, Lead)] = &[
    ("None", Lead::None),
    ("Avatar (media)", Lead::Media),
    ("Icon", Lead::Icon),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    List,
    Table,
}

const PLACES: &[(&str, Place)] = &[("Chip list", Place::List), ("Table (cards)", Place::Table)];

/// What the Chip item page's controls set.
#[derive(Clone, PartialEq)]
pub struct ChipShown {
    pub form: Form,
    pub lead: Lead,
    pub text: String,
    pub removable: bool,
    pub trim: bool,
    pub place: Place,
}

#[function_component]
pub fn ChipItemPage() -> Html {
    let framework = use_framework();
    let form = use_state(|| Form::Item);
    let lead = use_state(|| Lead::Media);
    let text = use_state(|| Text::Short);
    let removable = use_state(|| true);
    let trim = use_state(|| false);
    let place = use_state(|| Place::List);
    let removed = use_state(|| 0u32);

    let controls = html! {
        <>
            <Select<Form> label="Form" options={FORMS} value={*form} on_change={bind(&form)} />
            <Select<Lead> label="Lead" options={LEADS} value={*lead} on_change={bind(&lead)} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="removable" value={*removable} on_change={bind(&removable)} />
            <Toggle label="trim" value={*trim} on_change={bind(&trim)} />
            <Select<Place> label="In" options={PLACES} value={*place} on_change={bind(&place)} />
        </>
    };

    let label = text.of("Ada Lovelace");
    let media = (*lead == Lead::Media).then(|| html! { <Avatar name="Ada Lovelace" /> });
    let icon = (*lead == Lead::Icon).then(|| html! { <Icon glyph={Glyph::Search} /> });
    let href = (*form == Form::Link).then(|| AttrValue::from("#chip-item"));
    let onclick = (*form == Form::Button).then(|| Callback::from(|_: MouseEvent| ()));
    let on_remove = (*removable && *form == Form::Item).then(|| {
        let removed = removed.clone();
        Callback::from(move |_: MouseEvent| removed.set(*removed + 1))
    });

    let classes = ChipFace::default()
        .clickable(href.is_some() || onclick.is_some())
        .media(media.is_some())
        .icon(icon.is_some())
        .trim(*trim)
        .classes();
    let code = El::new("Chip")
        .text_if(*form == Form::Link, "href", "#chip-item")
        .expr_if(
            *form == Form::Button,
            match framework {
                Framework::Yew023 => "onclick",
                Framework::Leptos08 => "on_click",
            },
            "on_click",
        )
        .expr_if(
            *lead == Lead::Media,
            "media",
            framework.slot("<Avatar name=\"Ada Lovelace\" />"),
        )
        .expr_if(
            *lead == Lead::Icon,
            "icon",
            framework.slot("<Icon glyph={Glyph::Search} />"),
        )
        .expr_if(on_remove.is_some(), "on_remove", "on_remove")
        .expr_if(*trim, "trim", "true")
        .line(text_node(&label));
    let code = snippet_in(framework, &[], code);
    let chip_node = html! {
        <Chip {href} {onclick} {media} {icon} {on_remove} trim={*trim}>{ label.clone() }</Chip>
    };
    let placed = match (framework, *place) {
        (Framework::Yew023, Place::List) => html! {
            <ChipList label="People">{ chip_node }</ChipList>
        },
        (Framework::Yew023, Place::Table) => html! {
            <Table columns=3 cards=true head={html! {
                <>
                    <TableCell head=true>{ "Name" }</TableCell>
                    <TableCell head=true>{ "Author" }</TableCell>
                    <TableCell head=true>{ "Status" }</TableCell>
                </>
            }}>
                <TableRow>
                    <TableCell title=true>{ "Notes on the engine" }</TableCell>
                    <TableCell>{ chip_node }</TableCell>
                    <TableCell>{ "Draft" }</TableCell>
                </TableRow>
            </Table>
        },
        (Framework::Leptos08, _) => {
            let state = ChipShown {
                form: *form,
                lead: *lead,
                text: label,
                removable: *removable,
                trim: *trim,
                place: *place,
            };
            let on_event = {
                let removed = removed.clone();
                Callback::from(move |()| removed.set(*removed + 1))
            };
            html! {
                <Island<ChipShown, ()> {state} {on_event}
                    view={leptos::chip as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Chip` for a non-toggle tag, person pill, or removable item—either \
                   static, a clickable button (`onclick`), or a link (`href`). Pass `media` for a \
                   leading `Avatar` or `icon` for a leading glyph, `after` for a trailing badge \
                   that stays visible when the label truncates, and `on_remove` (on static items) \
                   to add a remove button with an optional `remove_label`. Set `trim` when placing \
                   a chip inside a table cell or narrow card so long labels truncate cleanly \
                   instead of stretching the column. Try the controls below and copy the generated \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <Stack>
                    <code class={class::CLASS_CALL}>
                        { format!(
                            "ChipFace::default().clickable(clickable).media(media).icon(icon).trim(trim).classes() → \"{}\"",
                            classes.to_string()
                        ) }
                    </code>
                    { placed }
                    <span class={class::CONTROL_LABEL}>{ format!("Removed {} times", *removed) }</span>
                </Stack>
            </Demo>
        </Stack>
    }
}

const KINDS: &[(&str, OptionCardKind)] = &[
    ("Radio", OptionCardKind::Radio),
    ("Checkbox", OptionCardKind::Checkbox),
];

pub const CARDS: &[(&str, &str)] = &[
    ("Keep", "Leave the card where it is"),
    ("Move", "Send it to another list"),
    ("Close", "Mark it invalid"),
];

/// What the OptionCard page's controls set.
#[derive(Clone, PartialEq)]
pub struct CardsShown {
    pub kind: OptionCardKind,
    pub checked: Vec<bool>,
    pub text: Text,
    pub disabled: bool,
    pub invalid: bool,
}

#[function_component]
pub fn OptionCardPage() -> Html {
    let framework = use_framework();
    let kind = use_state(|| OptionCardKind::Radio);
    let selected = use_state(|| 0usize);
    let text = use_state(|| Text::Short);
    let disabled = use_state(|| false);
    let invalid = use_state(|| false);
    let picked = use_state(|| vec![true, false, false]);

    let controls = html! {
        <>
            <Select<OptionCardKind> label="Kind" options={KINDS} value={*kind} on_change={bind(&kind)} />
            <Select<usize> label="Selected" options={SELECTED} value={*selected} on_change={bind(&selected)} />
            <Select<Text> label="Description" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="invalid" value={*invalid} on_change={bind(&invalid)} />
        </>
    };
    let radio = *kind == OptionCardKind::Radio;
    let checked = |i: usize| if radio { *selected == i } else { picked[i] };

    let (label, description) = CARDS[0];
    let description = text.of(description);
    let code = snippet_in(
        framework,
        &[],
        El::new("OptionCard")
            .variant("kind", *kind)
            .flag("checked", checked(0))
            .expr_if(!checked(0), "checked", "false")
            .text("label", label)
            .text_if(!description.is_empty(), "description", &description)
            .flag("disabled", *disabled)
            .flag("invalid", *invalid)
            .expr("on_change", "on_change"),
    );

    let on_change = {
        let (selected, picked) = (selected.clone(), picked.clone());
        Callback::from(move |(i, on): (usize, bool)| {
            if radio {
                selected.set(i);
            } else {
                let mut next = (*picked).clone();
                next[i] = on;
                picked.set(next);
            }
        })
    };
    let cards = match framework {
        Framework::Yew023 => html! {
            <Stack>
                { for CARDS.iter().enumerate().map(|(i, (label, description))| {
                    let on_change = on_change.reform(move |on: bool| (i, on));
                    let description = text.of(description);
                    html! {
                        <OptionCard kind={*kind}
                            value={*label} checked={checked(i)} label={*label}
                            description={(!description.is_empty()).then(|| AttrValue::from(description))}
                            disabled={*disabled} invalid={*invalid} {on_change} />
                    }
                }) }
            </Stack>
        },
        Framework::Leptos08 => {
            let state = CardsShown {
                kind: *kind,
                checked: (0..CARDS.len()).map(checked).collect(),
                text: *text,
                disabled: *disabled,
                invalid: *invalid,
            };
            html! {
                <Island<CardsShown, (usize, bool)> {state} on_event={on_change}
                    view={leptos::option_cards as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `OptionCard` when each choice in a radio or checkbox set needs a \
                   clear label and a short explanatory description. Set `kind` to \
                   `OptionCardKind::Radio` (the default; pass a shared `name` across cards in the \
                   same radio group) or `OptionCardKind::Checkbox`, and pass `checked`, `label`, \
                   optional `description`, `on_change`, `disabled`, and `invalid`. Selecting, \
                   hovering, or focusing a card updates only its border and fill colours so the \
                   stack of cards never shifts. Note that this showcase omits `name` because it \
                   renders two preview frames side by side. Try the controls below and copy the \
                   generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("OptionCardBox::default().checked(checked).disabled(disabled).invalid(invalid).classes() → \"{}\"",
                        OptionCardBox::default().checked(checked(0)).disabled(*disabled).invalid(*invalid).classes().to_string()) }
                </code>
                { cards }
            </Demo>
        </Stack>
    }
}
