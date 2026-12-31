//! Each component renders the markup its Yew counterpart does, as both take
//! their styles from the same Sass.
#![cfg(feature = "full")]

use leptos::prelude::{AddAnyAttr, AnyView, ElementChild, IntoAny, Owner, RenderHtml, ViewFn, view};
use sockel_leptos08 as l;
use sockel_yew023 as y;
use yew::prelude::{Html, Properties, function_component, html};

#[derive(Properties, PartialEq)]
struct ShowProps {
    children: Html,
}

#[function_component]
fn Show(props: &ShowProps) -> Html {
    props.children.clone()
}

fn yew(children: Html) -> String {
    let html = futures::executor::block_on(
        yew::LocalServerRenderer::<Show>::with_props(ShowProps { children })
            .hydratable(false)
            .render(),
    );
    normal(&html)
}

fn leptos(view: impl FnOnce() -> AnyView) -> String {
    normal(&Owner::new().with(|| view().to_html()))
}

/// `html` with a tag or a text to a line: attributes sorted, comments and
/// self-closing slashes gone.
fn normal(html: &str) -> String {
    let mut out = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        if let Some(comment) = rest.strip_prefix("<!") {
            rest = comment.split_once('>').unwrap().1;
        } else if let Some(tag) = rest.strip_prefix('<') {
            let (tag, after) = split_tag(tag);
            rest = after;
            let closed = tag.strip_suffix('/');
            let (name, attributes) = attributes(closed.unwrap_or(tag));
            out.push(format!("<{name}{attributes}>"));
            if closed.is_some() && !matches!(name, "img" | "input") {
                out.push(format!("</{name}>"));
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            out.push(rest[..end].to_owned());
            rest = &rest[end..];
        }
    }
    out.join("\n")
}

fn split_tag(tag: &str) -> (&str, &str) {
    let mut quoted = false;
    let end = tag
        .find(|c| {
            quoted ^= c == '"';
            c == '>' && !quoted
        })
        .unwrap();
    (&tag[..end], &tag[end + 1..])
}

fn attributes(tag: &str) -> (&str, String) {
    let (name, mut rest) = tag.split_once(' ').unwrap_or((tag, ""));
    let mut all = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let end = rest.find(['=', ' ']).unwrap_or(rest.len());
        let key = &rest[..end];
        rest = &rest[end..];
        let mut value = "";
        if let Some(quoted) = rest.strip_prefix("=\"") {
            (value, rest) = quoted.split_once('"').unwrap();
        }
        // Yew spells a boolean attribute out, and Leptos ends a style.
        let value = if value == key { "" } else { value };
        all.push(format!(" {key}=\"{}\"", value.trim_end_matches(';')));
    }
    all.sort();
    (name, all.concat())
}

macro_rules! same {
    ($name:ident: $($yew:tt => $leptos:tt),+ $(,)?) => {
        #[test]
        fn $name() {
            $(assert_eq!(
                leptos(|| view! $leptos.into_any()),
                yew(html! $yew),
                "{}", stringify!($leptos)
            );)+
        }
    };
}

fn mark() -> ViewFn {
    ViewFn::from(|| view! { <i>"m"</i> })
}

same! { stacks:
    { <y::Stack /> } => { <l::Stack /> },
    { <y::Stack gap={y::Gap::Loose} flush=true tag="ul" class="mine" testid="t"><li>{ "a" }</li></y::Stack> }
        => { <l::Stack gap=l::Gap::Loose flush=true tag="ul" class="mine" testid="t"><li>"a"</li></l::Stack> },
}

same! { clusters:
    { <y::Cluster gap={y::Gap::Hair} justify={y::Justify::Between} align={y::Align::Baseline} nowrap=true inline=true lines=true flush=true>{ "a" }</y::Cluster> }
        => { <l::Cluster gap=l::Gap::Hair justify=l::Justify::Between align=l::Align::Baseline nowrap=true inline=true lines=true flush=true>"a"</l::Cluster> },
}

same! { toolbars:
    { <y::Toolbar label="Tools" boxed=true band=true chrome=true search=true gap={y::Gap::Snug} testid="t">
        <y::ToolbarPart ruled=true class="p">{ "a" }</y::ToolbarPart><y::ToolbarSpacer class="s" />
    </y::Toolbar> }
        => { <l::Toolbar label="Tools" boxed=true band=true chrome=true search=true gap=l::Gap::Snug testid="t">
            <l::ToolbarPart ruled=true class="p">"a"</l::ToolbarPart><l::ToolbarSpacer class="s" />
        </l::Toolbar> },
}

same! { cards:
    { <y::Card>{ "a" }</y::Card> } => { <l::Card>"a"</l::Card> },
    { <y::Card inset={y::Inset::Flush} link=true gap={y::Gap::Normal} tag="ol" class="mine" /> }
        => { <l::Card inset=l::Inset::Flush link=true gap=l::Gap::Normal tag="ol" class="mine" /> },
    { <y::CardGrid size={y::GridSize::Wide} testid="t"><li>{ "a" }</li></y::CardGrid> }
        => { <l::CardGrid size=l::GridSize::Wide testid="t"><li>"a"</li></l::CardGrid> },
}

same! { panels:
    { <y::Panel>{ "a" }</y::Panel> } => { <l::Panel>"a"</l::Panel> },
    { <y::Panel ground={y::PanelGround::Tint} line=true centered=true small=true label="Filters" class="mine" /> }
        => { <l::Panel ground=l::PanelGround::Tint line=true centered=true small=true label="Filters" class="mine" /> },
}

same! { action_groups:
    { <y::ActionGroup end=true quiet=true nowrap=true class="mine" testid="t">{ "a" }</y::ActionGroup> }
        => { <l::ActionGroup end=true quiet=true nowrap=true class="mine" testid="t">"a"</l::ActionGroup> },
}

same! { brand_logos:
    { <y::BrandLogo src="a.svg" alt="" /> } => { <l::BrandLogo src="a.svg" alt="" /> },
    { <y::BrandLogo src="a.svg" dark="b.svg" alt="B" class="mine" /> }
        => { <l::BrandLogo src="a.svg" dark="b.svg" alt="B" class="mine" /> },
    { <y::BrandLogo src="a.svg" dark="b.svg" alt="B" theme={y::Theme::Dark} /> }
        => { <l::BrandLogo src="a.svg" dark="b.svg" alt="B" theme=l::Theme::Dark /> },
}

same! { mask_icons:
    { <y::MaskIcon url="a.svg" /> } => { <l::MaskIcon url="a.svg" /> },
    { <y::MaskIcon url="a.svg" label="Delete" class="mine" testid="t" /> }
        => { <l::MaskIcon url="a.svg" label="Delete" class="mine" testid="t" /> },
}

#[test]
fn glyphs() {
    assert_eq!(l::Glyph::ALL.len(), y::Glyph::ALL.len());
    for (ours, theirs) in l::Glyph::ALL.iter().zip(y::Glyph::ALL) {
        assert_eq!(
            leptos(|| view! { <l::Icon glyph=*ours class="mine" /> }.into_any()),
            yew(html! { <y::Icon glyph={*theirs} class="mine" /> }),
            "{ours:?}"
        );
    }
}

same! { spinners:
    { <y::Spinner /> } => { <l::Spinner /> },
    { <y::Spinner label="Saving" class="mine" testid="t" /> }
        => { <l::Spinner label="Saving" class="mine" testid="t" /> },
}

same! { pills:
    { <y::Pill>{ "a" }</y::Pill> } => { <l::Pill>"a"</l::Pill> },
    { <y::Pill tone={y::Tone::Danger} plain=true title="T" tip="P" testid="t">{ "a" }</y::Pill> }
        => { <l::Pill tone=l::Tone::Danger plain=true title="T" tip="P" testid="t">"a"</l::Pill> },
    { <y::Pill icon={html! { <i>{ "m" }</i> }} disabled=true onclick={|_| ()}>{ "a" }</y::Pill> }
        => { <l::Pill icon=mark() disabled=true on_click=|_| ()>"a"</l::Pill> },
}

same! { badges:
    { <y::Badge solid=true corner=true tone={y::Tone::Success} title="T">{ "3" }</y::Badge> }
        => { <l::Badge solid=true corner=true tone=l::Tone::Success title="T">"3"</l::Badge> },
    { <y::Dot /> } => { <l::Dot /> },
    { <y::Dot on=false tone={y::Tone::Busy} label="Working" /> }
        => { <l::Dot on=false tone=l::Tone::Busy label="Working" /> },
    { <y::Count value=0 hide_zero=true /> } => { <l::Count value=0 hide_zero=true /> },
    { <y::Count value=1000 max=999 inherit=true class="mine" /> }
        => { <l::Count value=1000 max=999 inherit=true class="mine" /> },
}

same! { status_labels:
    { <y::StatusLabel states={vec!["Saved".into(), "Saving".into()]} current=1 tone={y::Tone::Accent} spinner=true busy=true pill=true /> }
        => { <l::StatusLabel states=vec!["Saved".to_owned(), "Saving".to_owned()] current=1 tone=l::Tone::Accent spinner=true busy=true pill=true /> },
    { <y::StatusLabel states={vec!["Saved".into()]} /> }
        => { <l::StatusLabel states=vec!["Saved".to_owned()] /> },
}

same! { buttons:
    { <y::Button>{ "Save" }</y::Button> } => { <l::Button>"Save"</l::Button> },
    { <y::Button variant={y::ButtonVariant::Primary} size={y::ButtonSize::Small} submit=true busy=true disabled=true title="T" tip="P" testid="t" label_testid="l">{ "Save" }</y::Button> }
        => { <l::Button variant=l::ButtonVariant::Primary size=l::ButtonSize::Small submit=true busy=true disabled=true title="T" tip="P" testid="t" label_testid="l">"Save"</l::Button> },
    { <y::Button icon={html! { <i>{ "m" }</i> }} wide=true label="Close" pressed=false /> }
        => { <l::Button icon=mark() wide=true label="Close" pressed=false /> },
    { <y::Button icon={html! { <i>{ "m" }</i> }} trailing=true chevron=true fold=true fold_wide=true spread=true justify=true expanded=true after={html! { <b>{ "2" }</b> }}>{ "Save" }</y::Button> }
        => { <l::Button icon=mark() trailing=true chevron=true fold=true fold_wide=true spread=true justify=true expanded=true after=|| view! { <b>"2"</b> }>"Save"</l::Button> },
    { <y::Button href="/a" selected=true link=true unavailable=true busy_mark=true autofocus=true>{ "Go" }</y::Button> }
        => { <l::Button href="/a" selected=true link=true unavailable=true busy_mark=true autofocus=true>"Go"</l::Button> },
    { <y::Button href="/a" disabled=true controls="m" tabindex="-1">{ "Go" }</y::Button> }
        => { <l::Button href="/a" disabled=true attr:aria-controls="m" attr:tabindex="-1">"Go"</l::Button> },
}

same! { switches:
    { <y::Switch on=true busy=true invalid=true on_change={|_| ()}>{ "On" }</y::Switch> }
        => { <l::Switch on=true busy=true invalid=true on_change=|_| ()>"On"</l::Switch> },
}
