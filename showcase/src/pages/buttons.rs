use yew::prelude::*;

use super::leptos::buttons as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Badge, Button, ButtonFace, ButtonSize, ButtonVariant, Cluster, Gap, Glyph, Icon, Stack,
};

use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const VARIANTS: &[(&str, ButtonVariant)] = &[
    ("Secondary", ButtonVariant::Secondary),
    ("Primary", ButtonVariant::Primary),
    ("Ghost", ButtonVariant::Ghost),
    ("Quiet", ButtonVariant::Quiet),
    ("Danger", ButtonVariant::Danger),
    ("Success", ButtonVariant::Success),
];

const SIZES: &[(&str, ButtonSize)] = &[
    ("Regular", ButtonSize::Regular),
    ("Small", ButtonSize::Small),
    ("Touch", ButtonSize::Touch),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    None,
    Leading,
    Trailing,
}

const ICONS: &[(&str, Placement)] = &[
    ("Leading", Placement::Leading),
    ("Trailing", Placement::Trailing),
    ("None", Placement::None),
];

const PRESSED: &[(&str, Option<bool>)] = &[
    ("Not a toggle", None),
    ("Off (click to toggle)", Some(false)),
    ("On (click to toggle)", Some(true)),
];

/// What the page's controls set, and how often the button was clicked.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub text: Text,
    pub placement: Placement,
    pub fold: bool,
    pub fold_wide: bool,
    pub pressed: Option<bool>,
    pub busy: bool,
    pub badge: bool,
    pub justify: bool,
    pub labelled: bool,
    pub disabled: bool,
    pub link: bool,
    pub selected: bool,
    pub link_look: bool,
    pub clicks: i32,
}

#[function_component]
pub fn ButtonPage() -> Html {
    let framework = use_framework();
    let variant = use_state(ButtonVariant::default);
    let size = use_state(ButtonSize::default);
    let text = use_state(|| Text::Short);
    let placement = use_state(|| Placement::Leading);
    let fold = use_state(|| false);
    let fold_wide = use_state(|| false);
    let pressed = use_state(|| None);
    let busy = use_state(|| false);
    let badge = use_state(|| false);
    let justify = use_state(|| false);
    let labelled = use_state(|| false);
    let disabled = use_state(|| false);
    let link = use_state(|| false);
    let selected = use_state(|| false);
    let link_look = use_state(|| false);
    let clicks = use_state(|| 0);

    let controls = html! {
        <>
            <Select<ButtonVariant> label="variant" options={VARIANTS} value={*variant} on_change={bind(&variant)} />
            <Select<ButtonSize> label="size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Select<Placement> label="icon" options={ICONS} value={*placement} on_change={bind(&placement)} />
            <Select<Option<bool>> label="pressed" options={PRESSED} value={*pressed} on_change={bind(&pressed)} />
            <Toggle label="fold (icon-only on phones)" value={*fold} on_change={bind(&fold)} />
            <Toggle label="fold_wide (icon-only on desktop)" value={*fold_wide} on_change={bind(&fold_wide)} />
            <Toggle label="justify (space icon and label apart)" value={*justify} on_change={bind(&justify)} />
            <Toggle label="labelled (keep label slot when empty)" value={*labelled} on_change={bind(&labelled)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="after (trailing badge)" value={*badge} on_change={bind(&badge)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="selected" value={*selected} on_change={bind(&selected)} />
            <Toggle label="link (style as text link)" value={*link_look} on_change={bind(&link_look)} />
            <Toggle label="href (a link)" value={*link} on_change={bind(&link)} />
        </>
    };

    let clicked = {
        let clicks = clicks.clone();
        let pressed = pressed.clone();
        Callback::from(move |()| {
            clicks.set(*clicks + 1);
            if let Some(on) = *pressed {
                pressed.set(Some(!on));
            }
        })
    };

    let label = text.of("Save the draft");
    let classes = ButtonFace::default()
        .variant(*variant)
        .size(*size)
        .icon(*placement != Placement::None)
        .fold(*fold)
        .fold_wide(*fold_wide)
        .justify(*justify)
        .label(true)
        .selected(*selected)
        .link(*link_look)
        .after(*badge)
        .classes();

    let code = snippet_in(
        framework,
        &[],
        El::new("Button")
            .variant("variant", *variant)
            .variant("size", *size)
            .expr_if(
                *placement != Placement::None,
                "icon",
                match framework {
                    Framework::Yew023 => "html! { <Icon glyph={Glyph::Check} /> }",
                    Framework::Leptos08 => "|| view! { <Icon glyph=Glyph::Check /> }",
                },
            )
            .flag("trailing", *placement == Placement::Trailing)
            .flag("fold", *fold)
            .flag("fold_wide", *fold_wide)
            .flag("justify", *justify)
            .flag("labelled", *labelled)
            .expr_if(
                pressed.is_some(),
                "pressed",
                format!("Some({})", pressed.unwrap_or_default()),
            )
            .flag("selected", *selected)
            .flag("link", *link_look)
            .flag("busy", *busy)
            .expr_if(
                *badge,
                "after",
                match framework {
                    Framework::Yew023 => "Some(html! { <Badge>{ \"3\" }</Badge> })",
                    Framework::Leptos08 => "|| view! { <Badge>\"3\"</Badge> }",
                },
            )
            .flag("disabled", *disabled)
            .text_if(*link, "href", "#button")
            .text("title", "Save the draft")
            .text_if(label.is_empty(), "label", "Save the draft")
            .expr(
                match framework {
                    Framework::Yew023 => "onclick",
                    Framework::Leptos08 => "on_click",
                },
                "on_click",
            )
            .line_if(!label.is_empty(), text_node(&label)),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Button` for most clickable actions across your app. Choose a \
                   `variant` (`ButtonVariant::Primary`, `Secondary`, `Ghost`, `Quiet`, `Danger`, \
                   `Success`, or `Bare`) and a `size` (`Regular`, `Small`, or `Touch`) to match \
                   the action's emphasis. Pass `icon` for a leading or `trailing` icon, `busy` \
                   to show a spinner without changing the button's size, `pressed` for a toggle \
                   button, `disabled` or `unavailable` when it cannot act, or `href` to render \
                   an anchor link. Use the controls below to combine these props and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <code class={class::CLASS_CALL}>
                    { format!("ButtonFace::default().variant(variant).size(size).icon(icon).fold(fold).classes() → \"{}\"", classes.to_string()) }
                </code>
                { match framework {
                    Framework::Yew023 => html! {
                        <Cluster>
                            <Button variant={*variant} size={*size}
                                icon={(*placement != Placement::None).then(|| html! { <Icon glyph={Glyph::Check} /> })}
                                trailing={*placement == Placement::Trailing}
                                fold={*fold} fold_wide={*fold_wide} justify={*justify} labelled={*labelled} pressed={*pressed} selected={*selected} link={*link_look} busy={*busy} disabled={*disabled}
                                after={(*badge).then(|| html! { <Badge>{ "3" }</Badge> })}
                                href={link.then(|| AttrValue::from("#button"))}
                                title="Save the draft" label={label.is_empty().then(|| AttrValue::from("Save the draft"))}
                                onclick={clicked.reform(|e: MouseEvent| e.prevent_default())}>
                                { label }
                            </Button>
                            <span class={class::CONTROL_LABEL}>{ format!("Clicked {} times", *clicks) }</span>
                        </Cluster>
                    },
                    Framework::Leptos08 => {
                        let state = Shown {
                            variant: *variant,
                            size: *size,
                            text: *text,
                            placement: *placement,
                            fold: *fold,
                            fold_wide: *fold_wide,
                            pressed: *pressed,
                            busy: *busy,
                            badge: *badge,
                            justify: *justify,
                            labelled: *labelled,
                            disabled: *disabled,
                            link: *link,
                            selected: *selected,
                            link_look: *link_look,
                            clicks: *clicks,
                        };
                        html! {
                            <Island<Shown, ()> {state} on_event={clicked.clone()}
                                view={leptos::button as fn(_, _) -> _} />
                        }
                    }
                } }
            </Demo>
        </Stack>
    }
}
