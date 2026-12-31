//! Each component renders the markup its Yew counterpart does, as both take
//! their styles from the same Sass.

use std::pin::Pin;

use any_spawner::{CustomExecutor, Executor};
use leptos::prelude::{
    AddAnyAttr, AnyView, ElementChild, IntoAny, Owner, RenderHtml, ViewFn, provide_context, view,
};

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

/// Runs no effects, as on a server: built with an app for the browser, Leptos
/// spawns them.
struct Idle;

impl CustomExecutor for Idle {
    fn spawn(&self, _: Pin<Box<dyn Future<Output = ()> + Send>>) {}
    fn spawn_local(&self, _: Pin<Box<dyn Future<Output = ()>>>) {}
    fn poll_local(&self) {}
}

fn leptos(view: impl FnOnce() -> AnyView) -> String {
    // Fails when an earlier test has set it.
    let _ = Executor::init_custom_executor(Idle);
    let html = Owner::new().with(|| {
        // Where they stand, as Yew's are on a server.
        provide_context(l::Overlays::in_place());
        view().to_html()
    });
    normal(&html)
}

/// `html` with a tag or a text to a line: attributes sorted, comments and
/// self-closing slashes gone, and the ids sockel gave numbered from the first.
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
    renumbered(&out.join("\n"))
}

/// `html` with the number of each id a crate gave (`sockel-menu-12`) replaced
/// by how many ids came before it.
fn renumbered(html: &str) -> String {
    let mut seen = Vec::new();
    let words = html.split_inclusive(|c: char| !c.is_ascii_alphanumeric() && c != '-');
    let word = |word: &str| {
        let mut numbered = !word.starts_with("sockel-");
        let part = |part: &str| {
            let digits = part.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
            if numbered || digits.parse::<usize>().is_err() {
                return part.to_owned();
            }
            numbered = true;
            let at = seen.iter().position(|id| id == digits).unwrap_or_else(|| {
                seen.push(digits.to_owned());
                seen.len() - 1
            });
            part.replacen(digits, &format!("#{at}"), 1)
        };
        word.split('-').map(part).collect::<Vec<_>>().join("-")
    };
    words.map(word).collect()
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
        // Leptos writes a class list of none.
        if key == "class" && value.is_empty() {
            continue;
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

fn slot() -> leptos::prelude::MaybeProp<ViewFn> {
    Some(mark()).into()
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
    { <y::Button icon={html! { <i>{ "m" }</i> }} labelled=true justify=true label="Close" /> }
        => { <l::Button icon=mark() labelled=true justify=true label="Close" /> },
    { <y::Button href="/a" selected=true link=true unavailable=true busy_mark=true autofocus=true>{ "Go" }</y::Button> }
        => { <l::Button href="/a" selected=true link=true unavailable=true busy_mark=true autofocus=true>"Go"</l::Button> },
    { <y::Button href="/a" disabled=true controls="m" tabindex="-1">{ "Go" }</y::Button> }
        => { <l::Button href="/a" disabled=true attr:aria-controls="m" attr:tabindex="-1">"Go"</l::Button> },
}

same! { switches:
    { <y::Switch on=true busy=true invalid=true on_change={|_| ()}>{ "On" }</y::Switch> }
        => { <l::Switch on=true busy=true invalid=true on_change=|_| ()>"On"</l::Switch> },
}

fn icon() -> Html {
    html! { <i>{ "m" }</i> }
}

same! { icon_buttons:
    { <y::IconButton trailing=true dialog=false label="More" class="mine">{ "a" }</y::IconButton> }
        => { <l::IconButton trailing=true dialog=false label="More" class="mine">"a"</l::IconButton> },
    { <y::IconButton submit=true disabled=true pressed=true expanded=true title="T" testid="t" /> }
        => { <l::IconButton submit=true disabled=true pressed=true expanded=true title="T" testid="t" /> },
}

same! { images:
    { <y::Image ratio={y::Ratio::Poster} /> } => { <l::Image ratio=l::Ratio::Poster /> },
    { <y::Image ratio={y::Ratio::Explicit(4, 3)} src="a.png" alt="A" class="mine" testid="t" /> }
        => { <l::Image ratio=l::Ratio::Explicit(4, 3) src="a.png" alt="A" class="mine" testid="t" /> },
    { <y::Avatar name="Ada King Lovelace" size={y::AvatarSize::Large} src="a.png" lazy=false /> }
        => { <l::Avatar name="Ada King Lovelace" size=l::AvatarSize::Large src="a.png" lazy=false /> },
}

same! { skeletons:
    { <y::Skeleton /> } => { <l::Skeleton /> },
    { <y::Skeleton shape={y::SkeletonShape::Line} count=3 width="10ch" class="mine" testid="t" /> }
        => { <l::Skeleton shape=l::SkeletonShape::Line count=3 width="10ch" class="mine" testid="t" /> },
    { <y::Skeleton shape={y::SkeletonShape::Image(y::Ratio::Explicit(4, 3))} width="1rem" /> }
        => { <l::Skeleton shape=l::SkeletonShape::Image(l::Ratio::Explicit(4, 3)) width="1rem" /> },
}

same! { checkboxes:
    { <y::Checkbox checked=false on_change={|_| ()} label="A" /> }
        => { <l::Checkbox checked=false on_change=|_| () label="A" /> },
    { <y::Checkbox checked=true invalid=true disabled=true tip="P" title="T" testid="t" on_change={|_| ()}>{ "a" }</y::Checkbox> }
        => { <l::Checkbox checked=true invalid=true disabled=true tip="P" title="T" testid="t" on_change=|_| ()>"a"</l::Checkbox> },
    { <y::Checkbox checked=true mark={icon()} on_change={|_| ()} /> }
        => { <l::Checkbox checked=true mark=mark() on_change=|_| () /> },
    { <y::Checkbox checked=true indeterminate=true mark={icon()} on_change={|_| ()} /> }
        => { <l::Checkbox checked=true indeterminate=true mark=mark() on_change=|_| () /> },
}

same! { option_cards:
    { <y::OptionCard checked=true label="A" name="n" value="v" on_change={|_| ()} /> }
        => { <l::OptionCard checked=true label="A" name="n" value="v" on_change=|_| () /> },
    { <y::OptionCard kind={y::OptionCardKind::Checkbox} checked=true disabled=true invalid=true label="A" description="D" testid="t" on_change={|_| ()} /> }
        => { <l::OptionCard kind=l::OptionCardKind::Checkbox checked=true disabled=true invalid=true label="A" description="D" testid="t" on_change=|_| () /> },
}

same! { chips:
    { <y::Chip on_remove={|_| ()} remove_testid="r">{ "a" }</y::Chip> }
        => { <l::Chip on_remove=|_| () remove_testid="r">"a"</l::Chip> },
    { <y::Chip href="/a" media={icon()} icon={icon()} after={icon()} trim=true tip="P">{ "a" }</y::Chip> }
        => { <l::Chip href="/a" media=mark() icon=mark() after=mark() trim=true tip="P">"a"</l::Chip> },
    { <y::Chip onclick={|_| ()} disabled=true testid="t" on_remove={|_| ()}>{ "a" }</y::Chip> }
        => { <l::Chip on_click=|_| () disabled=true testid="t" on_remove=|_| ()>"a"</l::Chip> },
    { <y::ChipList label="Filters"><y::ChipToggle on=true count=0 on_toggle={|_| ()}>{ "a" }</y::ChipToggle></y::ChipList> }
        => { <l::ChipList label="Filters"><l::ChipToggle on=true count=0 on_toggle=|_| ()>"a"</l::ChipToggle></l::ChipList> },
}

fn yew_options() -> Vec<y::ChoiceOption> {
    vec![
        y::ChoiceOption::new("a", "A").icon(icon()).testid("t"),
        y::ChoiceOption::new("b", "B")
            .disabled(true)
            .tip("P")
            .data("data-kind", "k"),
        y::ChoiceOption::new("c", "C")
            .icon_only(icon())
            .class("mine"),
    ]
}

fn leptos_options() -> Vec<l::ChoiceOption> {
    vec![
        l::ChoiceOption::new("a", "A").icon(mark()).testid("t"),
        l::ChoiceOption::new("b", "B")
            .disabled(true)
            .tip("P")
            .data("data-kind", "k"),
        l::ChoiceOption::new("c", "C")
            .icon_only(mark())
            .class("mine"),
    ]
}

same! { choices:
    { <y::Choice options={yew_options()} value="c" label="L" on_change={|_| ()} /> }
        => { <l::Choice options=leptos_options() value="c" label="L" on_change=|_| () /> },
    { <y::Choice options={yew_options()} label="L" labelled_by="x" invalid=true disabled=true small=true fit={y::ChoiceFit::Fixed} stack={y::ChoiceStack::Narrow} on_change={|_| ()} /> }
        => { <l::Choice options=leptos_options() label="L" labelled_by="x" invalid=true disabled=true small=true fit=l::ChoiceFit::Fixed stack=l::ChoiceStack::Narrow on_change=|_| () /> },
    { <y::Choice options={yew_options()} multiple=true values={vec!["a".into(), "c".into()]} label="L" on_change={|_| ()} /> }
        => { <l::Choice options=leptos_options() multiple=true values=vec!["a".to_owned(), "c".to_owned()] label="L" on_change=|_| () /> },
}

same! { heads:
    { <y::PageHead title="A" /> } => { <l::PageHead title=|| "A" /> },
    { <y::PageHead title="A" icon={icon()} subtitle={icon()} crumbs={vec![icon(), icon()]} crumbs_label="C" help={icon()} suffix={icon()} meta={icon()} meta_below=true testid="t" head_testid="h" title_class="big">{ "x" }</y::PageHead> }
        => { <l::PageHead title=|| "A" icon=mark() subtitle=mark() crumbs=vec![mark(), mark()] crumbs_label="C" help=mark() suffix=mark() meta=mark() meta_below=true testid="t" head_testid="h" title_class="big">"x"</l::PageHead> },
    { <y::PageHead title="A" help={icon()} help_testid="help" title_testid="title" testid="t" /> }
        => { <l::PageHead title=|| "A" help=mark() help_testid="help" title_testid="title" testid="t" /> },
    { <y::SectionHead title="A" level={y::HeadLevel::H3} back={icon()} back_label="B" meta={icon()} class="mine" /> }
        => { <l::SectionHead title=|| "A" level=l::HeadLevel::H3 back=mark() back_label="B" meta=mark() class="mine" /> },
}

same! { notices:
    { <y::Notice>{ "a" }</y::Notice> } => { <l::Notice>"a"</l::Notice> },
    { <y::Notice tone={y::Tone::Danger} icon={icon()} action={icon()} on_dismiss={|_| ()} id="i" testid="t">{ "a" }</y::Notice> }
        => { <l::Notice tone=l::Tone::Danger icon=mark() action=mark() on_dismiss=|_| () id="i" testid="t">"a"</l::Notice> },
    { <y::Notice tone={y::Tone::Danger} status=true /> } => { <l::Notice tone=l::Tone::Danger status=true /> },
    { <y::Notice alert=true on_dismiss={|_| ()} close_label="Hide" /> }
        => { <l::Notice alert=true on_dismiss=|_| () close_label="Hide" /> },
}

same! { empty_states:
    { <y::EmptyState title="None" /> } => { <l::EmptyState title="None" /> },
    { <y::EmptyState title="" icon={icon()} bare_icon=true hint={icon()} compact=true testid="t">{ "a" }</y::EmptyState> }
        => { <l::EmptyState title="" icon=mark() bare_icon=true hint=mark() compact=true testid="t">"a"</l::EmptyState> },
}

same! { error_boxes:
    { <y::ErrorBox>{ "a" }</y::ErrorBox> } => { <l::ErrorBox>"a"</l::ErrorBox> },
    { <y::ErrorBox title="T" cause="C" causes={vec!["1".into(), "2".into()]} on_retry={|_| ()} retrying=true icon={icon()} on_dismiss={|_| ()} id="i" testid="t">{ "a" }</y::ErrorBox> }
        => { <l::ErrorBox title="T" cause="C" causes=vec!["1".to_owned(), "2".to_owned()] on_retry=Some(leptos::prelude::Callback::new(|_| ())) retrying=true icon=mark() on_dismiss=|_| () id="i" testid="t">"a"</l::ErrorBox> },
}

same! { disclosures:
    { <y::Disclosure title="A" summary={icon()} id="i">{ "a" }</y::Disclosure> }
        => { <l::Disclosure title=|| "A" summary=mark() id="i">"a"</l::Disclosure> },
    { <y::Disclosure title="A" summary={icon()} open=true id="i" actions={icon()} level={y::HeadLevel::H3} disabled=true testid="t">{ "a" }</y::Disclosure> }
        => { <l::Disclosure title=|| "A" summary=mark() open=true id="i" actions=mark() level=l::HeadLevel::H3 disabled=true testid="t">"a"</l::Disclosure> },
    { <y::Disclosure title="A" default_open=true>{ "a" }</y::Disclosure> }
        => { <l::Disclosure title=|| "A" default_open=true>"a"</l::Disclosure> },
}

same! { loadables:
    { <y::Loadable>{ "a" }</y::Loadable> } => { <l::Loadable>"a"</l::Loadable> },
    { <y::Loadable state={y::LoadState::Ready} class="mine" testid="t">{ "a" }</y::Loadable> }
        => { <l::Loadable state=l::LoadState::Ready class="mine" testid="t">"a"</l::Loadable> },
    { <y::Loadable state={y::LoadState::Error} error_cause="C" on_retry={|_| ()} /> }
        => { <l::Loadable state=l::LoadState::Error error_cause="C" on_retry=|_| () /> },
    { <y::Loadable state={y::LoadState::Empty} empty_delay=0 /> }
        => { <l::Loadable state=l::LoadState::Empty empty_delay=0 /> },
}

same! { text_inputs:
    { <y::TextInput value="a" on_input={|_| ()} /> } => { <l::TextInput value="a" on_input=|_| () /> },
    { <y::TextInput value="" on_input={|_| ()} id="i" name="n" maxlength=9 list="d" inputmode="decimal" enterkeyhint="go" autocomplete="off" spellcheck=false kind={y::InputKind::Email} size={y::InputSize::Small} placeholder="P" label="L" describedby="x" unit={icon()} invalid=true disabled=true readonly=true required=true busy=true autofocus=true class="mine" testid="t" /> }
        => { <l::TextInput value="" on_input=|_| () id="i" name="n" maxlength=9u32 list="d" inputmode="decimal" enterkeyhint="go" autocomplete="off" spellcheck=false kind=l::InputKind::Email size=l::InputSize::Small placeholder="P" label="L" describedby="x" unit=mark() invalid=true disabled=true readonly=true required=true busy=true autofocus=true class="mine" testid="t" /> },
    { <y::TextInput value="" quiet=true on_input={|_| ()} /> } => { <l::TextInput value="" quiet=true on_input=|_| () /> },
    { <y::InputGroup class="mine">{ "a" }</y::InputGroup> } => { <l::InputGroup class="mine">"a"</l::InputGroup> },
}

same! { textareas:
    { <y::Textarea value="a" on_input={|_| ()} /> } => { <l::Textarea value="a" on_input=|_| () /> },
    { <y::Textarea value="" on_input={|_| ()} grow=true enter_commits=true rows=1 placeholder="P" maxlength=9 invalid=true busy=true class="mine" testid="t" /> }
        => { <l::Textarea value="" on_input=|_| () grow=true enter_commits=true rows=1 placeholder="P" maxlength=9u32 invalid=true busy=true class="mine" testid="t" /> },
}

same! { search_fields:
    { <y::SearchField value="" label="Find" on_input={|_| ()} /> } => { <l::SearchField value="" label="Find" on_input=|_| () /> },
    { <y::SearchField value="a" label="Find" busy=true controls="c" activedescendant="o" expanded=false placeholder="P" title="T" keyshortcuts="/" autofocus=true testid="t" on_input={|_| ()} /> }
        => { <l::SearchField value="a" label="Find" busy=true controls="c" activedescendant="o" expanded=false placeholder="P" title="T" keyshortcuts="/" autofocus=true testid="t" on_input=|_| () /> },
}

same! { secret_inputs:
    { <y::SecretInput value="" label="Key" on_input={|_| ()} /> } => { <l::SecretInput value="" label="Key" on_input=|_| () /> },
    { <y::SecretInput value="a" label="Key" titles=true commit=true invalid=true testid="t" on_input={|_| ()} /> }
        => { <l::SecretInput value="a" label="Key" titles=true commit=true invalid=true testid="t" on_input=|_| () /> },
}

same! { fields:
    { <y::Field id="f" label="L"><y::TextInput value="a" on_input={|_| ()} /></y::Field> }
        => { <l::Field id="f" label=|| "L"><l::TextInput value="a" on_input=|_| () /></l::Field> },
    { <y::Field id="f" label="L" required=true help={icon()} hint={icon()} error="E" disabled=true busy=true inputs={y::FieldInputs::Stack} class="mine" testid="t"><y::TextInput value="a" on_input={|_| ()} /></y::Field> }
        => { <l::Field id="f" label=|| "L" required=true help=mark() hint=mark() error="E" disabled=true busy=true inputs=l::FieldInputs::Stack class="mine" testid="t"><l::TextInput value="a" on_input=|_| () /></l::Field> },
    { <y::FormRows wide_labels=true><y::FormRow id="f" label="L" group=true reserve_error=true inputs={y::FieldInputs::Row}><y::SearchField value="" label="Find" on_input={|_| ()} /></y::FormRow></y::FormRows> }
        => { <l::FormRows wide_labels=true><l::FormRow id="f" label=|| "L" group=true reserve_error=true inputs=l::FieldInputs::Row><l::SearchField value="" label="Find" on_input=|_| () /></l::FormRow></l::FormRows> },
    { <y::Fieldset legend="G" hint={icon()} testid="t"><y::FieldCheck label="C" disabled=true>{ "a" }</y::FieldCheck></y::Fieldset> }
        => { <l::Fieldset legend=|| "G" hint=mark() testid="t"><l::FieldCheck label=|| "C" disabled=true>"a"</l::FieldCheck></l::Fieldset> },
}

#[test]
fn a_field_reaches_only_the_control_inside_it() {
    let html = leptos(|| {
        view! {
            <l::Field id="f" label=|| "L" error="E"><i></i></l::Field>
            <l::TextInput value="" on_input=|_| () />
        }
        .into_any()
    });
    assert!(!html.contains("aria-invalid"), "{html}");
}

same! { popovers:
    { <y::Popover open=false on_dismiss={|_| ()} /> } => { <l::Popover open=false on_dismiss=|_| () /> },
    { <y::Popover open=true title="T" on_dismiss={|_| ()} class="mine" testid="t">{ "a" }</y::Popover> }
        => { <l::Popover open=true title="T" on_dismiss=|_| () class="mine" testid="t">"a"</l::Popover> },
    { <y::Popover open=true title="T" sheet=false flush=true focus_first=true match_anchor=true role="tooltip" on_dismiss={|_| ()} /> }
        => { <l::Popover open=true title="T" sheet=false flush=true focus_first=true match_anchor=true role="tooltip" on_dismiss=|_| () /> },
}

same! { dialogs:
    { <y::Dialog open=false title="T" on_dismiss={|_| ()} /> } => { <l::Dialog open=false title="T" on_dismiss=|_| () /> },
    { <y::Dialog open=true title="T" on_dismiss={|_| ()} class="mine" testid="t">{ "a" }</y::Dialog> }
        => { <l::Dialog open=true title="T" on_dismiss=|_| () class="mine" testid="t">"a"</l::Dialog> },
    { <y::Dialog open=true title="T" icon={icon()} size={y::DialogSize::WideTall} dismiss={y::DialogDismiss::Actions} sheet=false flush=true head_actions={icon()} actions={icon()} actions_start={icon()} on_dismiss={|_| ()} /> }
        => { <l::Dialog open=true title="T" icon=mark() size=l::DialogSize::WideTall dismiss=l::DialogDismiss::Actions sheet=false flush=true head_actions=mark() actions=mark() actions_start=mark() on_dismiss=|_| () /> },
}

#[test]
fn tooltips() {
    let yew = yew(
        yew::html! { <y::Tooltip anchor={yew::NodeRef::default()} text="T" id="i" class="mine" testid="t" /> },
    );
    let leptos = leptos(|| {
        view! {
            <l::Tooltip anchor=l::ElementRef::new() text="T" id="i" class="mine" testid="t" />
        }
        .into_any()
    });
    assert_eq!(yew, leptos);
}

same! { confirms:
    { <y::Confirm open=true title="Delete?" explanation="Gone." accept="Delete" on_accept={|_| ()} on_cancel={|_| ()} testid="t" /> }
        => { <l::Confirm open=true title="Delete?" explanation="Gone." accept="Delete" on_accept=|_| () on_cancel=|_| () testid="t" /> },
    { <y::Confirm open=true title="Send?" explanation="To all." details={html! { <i>{ "m" }</i> }} accept="Send" cancel_label="No"
        icon={html! { <i>{ "m" }</i> }} danger=false busy=true accept_disabled=true error="It failed." on_accept={|_| ()} on_cancel={|_| ()} class="mine" /> }
        => { <l::Confirm open=true title="Send?" explanation="To all." details=mark() accept="Send" cancel_label="No"
            icon=mark() danger=false busy=true accept_disabled=true error="It failed." on_accept=|_| () on_cancel=|_| () class="mine" /> },
    { <y::Confirm open=false title="Delete?" explanation="Gone." accept="Delete" on_accept={|_| ()} on_cancel={|_| ()} /> }
        => { <l::Confirm open=false title="Delete?" explanation="Gone." accept="Delete" on_accept=|_| () on_cancel=|_| () /> },
}

same! { confirm_popovers:
    { <y::ConfirmPopover open=true title="Delete?" explanation="Gone." accept="Delete" on_accept={|_| ()} on_cancel={|_| ()} testid="t" /> }
        => { <l::ConfirmPopover open=true title="Delete?" explanation="Gone." accept="Delete" on_accept=|_| () on_cancel=|_| () testid="t" /> },
    { <y::ConfirmPopover open=true compact=true title="Delete?" explanation="Gone." explanation_icon={html! { <i>{ "m" }</i> }}
        details={html! { <i>{ "m" }</i> }} accept="Delete" danger=false error="It failed." on_accept={|_| ()} on_cancel={|_| ()} class="mine" /> }
        => { <l::ConfirmPopover open=true compact=true title="Delete?" explanation="Gone." explanation_icon=mark()
            details=mark() accept="Delete" danger=false error="It failed." on_accept=|_| () on_cancel=|_| () class="mine" /> },
}

same! { confirm_buttons:
    { <y::ConfirmButton variant={y::ButtonVariant::Danger} size={y::ButtonSize::Small} icon={html! { <i>{ "m" }</i> }} title="Delete?" explanation="Gone." accept="Delete"
        on_accept={|_| ()} class="mine" testid="t">{ "Delete" }</y::ConfirmButton> }
        => { <l::ConfirmButton variant=l::ButtonVariant::Danger size=l::ButtonSize::Small icon=mark() title="Delete?" explanation="Gone." accept="Delete"
            on_accept=|_| () class="mine" testid="t">"Delete"</l::ConfirmButton> },
    { <y::ConfirmInline on_accept={|_| ()} testid="t">{ "Delete" }</y::ConfirmInline> }
        => { <l::ConfirmInline on_accept=|_| () testid="t">"Delete"</l::ConfirmInline> },
    { <y::ConfirmInline asking={true} busy=true danger=false question="Sure?" no_label="N" yes_label="Y" size={y::ButtonSize::Small} on_accept={|_| ()} class="mine">{ "Delete" }</y::ConfirmInline> }
        => { <l::ConfirmInline asking=true busy=true danger=false question="Sure?" no_label="N" yes_label="Y" size=l::ButtonSize::Small on_accept=|_| () class="mine">"Delete"</l::ConfirmInline> },
}

same! { keycaps:
    { <y::Kbd keys="Mod+Shift+k" /> } => { <l::Kbd keys="Mod+Shift+k" /> },
    { <y::Kbd keys="ArrowDown" decorative=true class="mine" testid="t" /> }
        => { <l::Kbd keys="ArrowDown" decorative=true class="mine" testid="t" /> },
}

same! { shortcut_helps:
    { <y::ShortcutHelp open=true on_dismiss={|_| ()} class="mine" testid="t" /> }
        => { <l::ShortcutHelp open=true on_dismiss=|_| () class="mine" testid="t" /> },
    { <y::ShortcutHelp open=true on_dismiss={|_| ()} title="Keys" empty_label="None" /> }
        => { <l::ShortcutHelp open=true on_dismiss=|_| () title="Keys" empty_label="None" /> },
}

fn yew_images() -> Vec<y::LightboxItem> {
    vec![
        y::LightboxItem::new("a.png", "A")
            .caption("First")
            .href("/a"),
        y::LightboxItem::new("b.png", "B"),
    ]
}

fn leptos_images() -> Vec<l::LightboxItem> {
    vec![
        l::LightboxItem::new("a.png", "A")
            .caption("First")
            .href("/a"),
        l::LightboxItem::new("b.png", "B"),
    ]
}

same! { lightboxes:
    { <y::Lightbox items={yew_images()} index={Some(0)} on_index={|_| ()} on_dismiss={|_| ()} testid="t" /> }
        => { <l::Lightbox items=leptos_images() index=Some(0) on_index=|_| () on_dismiss=|_| () testid="t" /> },
    { <y::Lightbox items={yew_images()} index={Some(1)} on_index={|_| ()} on_dismiss={|_| ()} label="Photos" class="mine" /> }
        => { <l::Lightbox items=leptos_images() index=Some(1) on_index=|_| () on_dismiss=|_| () label="Photos" class="mine" /> },
    { <y::Lightbox items={yew_images()} index={Some(2)} on_index={|_| ()} on_dismiss={|_| ()} /> }
        => { <l::Lightbox items=leptos_images() index=Some(2) on_index=|_| () on_dismiss=|_| () /> },
}

same! { menus:
    { <y::Menu /> } => { <l::Menu /> },
    { <y::Menu text={html! { "Sort" }} label="Sort by" testid="t" tip="tip" title="title" opener_class="mine" /> }
        => { <l::Menu text=|| "Sort" label="Sort by" testid="t" tip="tip" title="title" opener_class="mine" /> },
    { <y::Menu text={html! { "Add" }} icon={icon()} chevron=true fold=true fold_wide=true variant={y::ButtonVariant::Primary} size={y::ButtonSize::Small} disabled=true opener_testid="o" testid="t" /> }
        => { <l::Menu text=|| "Add" icon=mark() chevron=true fold=true fold_wide=true variant=l::ButtonVariant::Primary size=l::ButtonSize::Small disabled=true opener_testid="o" testid="t" /> },
    { <y::Menu icon={icon()} label="Pen" pressed={Some(true)} /> }
        => { <l::Menu icon=mark() label="Pen" pressed=true /> },
    { <y::Menu icon={icon()} label="Pen" onclick={yew::Callback::noop()} /> }
        => { <l::Menu icon=mark() label="Pen" on_click=|_| {} /> },
}

same! { open_menus:
    { <y::Menu open={Some(true)} label="More" width={y::MenuWidth::Wide} tight=true sheet=true class="mine" testid="t"><y::MenuItem>{ "a" }</y::MenuItem></y::Menu> }
        => { <l::Menu open=true label="More" width=l::MenuWidth::Wide tight=true sheet=true class="mine" testid="t"><l::MenuItem>"a"</l::MenuItem></l::Menu> },
    { <y::Menu open={Some(false)} label="More" sheet=true keep_mounted=true width={y::MenuWidth::Wider}><y::MenuItem>{ "a" }</y::MenuItem></y::Menu> }
        => { <l::Menu open=false label="More" sheet=true keep_mounted=true width=l::MenuWidth::Wider><l::MenuItem>"a"</l::MenuItem></l::Menu> },
}

same! { menu_items:
    { <y::MenuItem>{ "a" }</y::MenuItem> } => { <l::MenuItem>"a"</l::MenuItem> },
    { <y::MenuItem /> } => { <l::MenuItem /> },
    { <y::MenuItem icon={icon()} aria_label="Find" title="Find it" /> }
        => { <l::MenuItem icon=mark() label="Find" title="Find it" /> },
    { <y::MenuItem icon={icon()} keys="Mod+k" /> } => { <l::MenuItem icon=mark() keys="Mod+k" /> },
    { <y::MenuItem icon={icon()} hint="h" /> } => { <l::MenuItem icon=mark() hint="h" /> },
    { <y::MenuItem icon={icon()} detail="d" /> } => { <l::MenuItem icon=mark() detail="d" /> },
    { <y::MenuItem detail_html={html! { <b>{ "d" }</b> }} /> }
        => { <l::MenuItem detail_html=|| view! { <b>"d"</b> } /> },
    { <y::MenuItem icon={icon()} lead={icon()} detail="d" detail_html={html! { <b>{ "e" }</b> }} hint="h" keys="e" end={icon()} class="mine" testid="t" tip="tip">{ "a" }</y::MenuItem> }
        => { <l::MenuItem icon=mark() lead=mark() detail="d" detail_html=|| view! { <b>"e"</b> } hint="h" keys="e" end=mark() class="mine" testid="t" tip="tip">"a"</l::MenuItem> },
    { <y::MenuItem danger=true disabled=true stay=true busy=true current=true pressed={Some(false)} dialog={Some(true)}>{ "a" }</y::MenuItem> }
        => { <l::MenuItem danger=true disabled=true stay=true busy=true current=true pressed=false dialog=true>"a"</l::MenuItem> },
    { <y::MenuItem haspopup="menu" dialog={Some(false)}>{ "a" }</y::MenuItem> }
        => { <l::MenuItem haspopup="menu" dialog=false>"a"</l::MenuItem> },
}

same! { menu_links:
    { <y::MenuItem href="/a" current=true>{ "a" }</y::MenuItem> }
        => { <l::MenuItem href="/a" current=true>"a"</l::MenuItem> },
    { <y::MenuItem href="/a" disabled=true haspopup="menu" testid="t">{ "a" }</y::MenuItem> }
        => { <l::MenuItem href="/a" disabled=true haspopup="menu" testid="t">"a"</l::MenuItem> },
    { <y::MenuItem href="/a" new_tab=true download=true title="t">{ "a" }</y::MenuItem> }
        => { <l::MenuItem href="/a" new_tab=true download=true title="t">"a"</l::MenuItem> },
}

same! { menu_choices:
    { <y::MenuCheck checked=true on_change={yew::Callback::noop()}>{ "a" }</y::MenuCheck> }
        => { <l::MenuCheck checked=true on_change=|_| {}>"a"</l::MenuCheck> },
    { <y::MenuCheck checked=false on_change={yew::Callback::noop()} icon={icon()} detail="d" hint="h" disabled=true class="mine" testid="t">{ "a" }</y::MenuCheck> }
        => { <l::MenuCheck checked=false on_change=|_| {} icon=mark() detail="d" hint="h" disabled=true class="mine" testid="t">"a"</l::MenuCheck> },
    { <y::MenuRadio checked=true on_pick={yew::Callback::noop()} stay=true>{ "a" }</y::MenuRadio> }
        => { <l::MenuRadio checked=true on_pick=|()| {} stay=true>"a"</l::MenuRadio> },
    { <y::MenuRadio checked=false on_pick={yew::Callback::noop()} icon={icon()} detail="d" hint="h" disabled=true class="mine" testid="t">{ "a" }</y::MenuRadio> }
        => { <l::MenuRadio checked=false on_pick=|()| {} icon=mark() detail="d" hint="h" disabled=true class="mine" testid="t">"a"</l::MenuRadio> },
}

same! { menu_parts:
    { <y::MenuSeparator class="mine" testid="t" /> } => { <l::MenuSeparator class="mine" testid="t" /> },
    { <y::MenuHeading class="mine" testid="t">{ "a" }</y::MenuHeading> }
        => { <l::MenuHeading class="mine" testid="t">"a"</l::MenuHeading> },
    { <y::MenuNote class="mine" testid="t">{ "a" }</y::MenuNote> }
        => { <l::MenuNote class="mine" testid="t">"a"</l::MenuNote> },
}

#[test]
fn row_actions() {
    for (on, open) in [(false, false), (true, false), (true, true)] {
        let none = yew::Callback::noop;
        let actions = vec![
            y::RowAction::new(icon(), "Delete", none()).danger(true),
            y::RowAction::new(icon(), "Forget", none()).danger(true),
            y::RowAction::new(icon(), "Show", none())
                .pressed(on)
                .testid("show"),
            y::RowAction::new(icon(), "Add", none()).disabled(true),
        ];
        let expected = yew(html! {
            <y::RowActions {actions} tips={on} spread={on} disabled={on} more_disabled={!on}
                more={html! { <y::MenuItem>{ "Rename" }</y::MenuItem> }} more_testid="more"
                open={Some(open)} class="mine" testid="t">{ "between" }</y::RowActions>
        });
        let actual = leptos(move || {
            let actions = vec![
                l::RowAction::new(mark(), "Delete", |_| {}).danger(true),
                l::RowAction::new(mark(), "Forget", |_| {}).danger(true),
                l::RowAction::new(mark(), "Show", |_| {})
                    .pressed(on)
                    .testid("show"),
                l::RowAction::new(mark(), "Add", |_| {}).disabled(true),
            ];
            view! {
                <l::RowActions actions tips=on spread=on disabled=on more_disabled=!on
                    more=|| view! { <l::MenuItem>"Rename"</l::MenuItem> } more_testid="more"
                    open=open class="mine" testid="t">"between"</l::RowActions>
            }
            .into_any()
        });
        assert_eq!(actual, expected, "{on} {open}");
    }
}

same! { split_buttons:
    { <y::SplitButton text={html! { "Save" }} onclick={yew::Callback::noop()} /> }
        => { <l::SplitButton text=|| "Save" on_click=|_| {} /> },
    { <y::SplitButton text={html! { "Save" }} onclick={yew::Callback::noop()} variant={y::ButtonVariant::Secondary} size={y::ButtonSize::Small} icon={icon()} menu_label="Ways" busy=true class="mine" testid="t" /> }
        => { <l::SplitButton text=|| "Save" on_click=|_| {} variant=l::ButtonVariant::Secondary size=l::ButtonSize::Small icon=mark() menu_label="Ways" busy=true class="mine" testid="t" /> },
}

same! { menu_popups:
    { <y::ContextMenu items={html! { "a" }}>{ "row" }</y::ContextMenu> }
        => { <l::ContextMenu items=|| "a">"row"</l::ContextMenu> },
    { <y::MenuPopup open=false on_dismiss={yew::Callback::noop()}>{ "a" }</y::MenuPopup> }
        => { <l::MenuPopup open=false on_dismiss=|_| {}>"a"</l::MenuPopup> },
    { <y::MenuPopup open=true at={Some((3, 4))} on_dismiss={yew::Callback::noop()} label="Cell" width={y::MenuWidth::Panel} testid="t">{ "a" }</y::MenuPopup> }
        => { <l::MenuPopup open=true at=(3, 4) on_dismiss=|_| {} label="Cell" width=l::MenuWidth::Panel testid="t">"a"</l::MenuPopup> },
}

fn yew_sizes() -> Vec<y::SelectOption<u8>> {
    vec![
        y::SelectOption::new(0, "Small").group("Everyday"),
        y::SelectOption::new(1, "Medium")
            .icon(icon())
            .disabled(true),
        y::SelectOption::new(2, "Large")
            .description(html! { "d" })
            .testid("large"),
    ]
}

fn leptos_sizes() -> Vec<l::SelectOption<u8>> {
    vec![
        l::SelectOption::new(0, "Small").group("Everyday"),
        l::SelectOption::new(1, "Medium")
            .icon(mark())
            .disabled(true),
        l::SelectOption::new(2, "Large")
            .description(|| "d")
            .testid("large"),
    ]
}

same! { selects:
    { <y::Select<u8> options={yew_sizes()} /> } => { <l::Select options=leptos_sizes() /> },
    { <y::Select<u8> options={yew_sizes()} value={Some(2)} label="Size" placeholder="Pick" width={y::SelectWidth::Fill} size={y::InputSize::Small} invalid=true disabled=true busy=true class="mine" testid="t" id="i" describedby="d" /> }
        => { <l::Select options=leptos_sizes() value=2 label="Size" placeholder="Pick" width=l::SelectWidth::Fill size=l::InputSize::Small invalid=true disabled=true busy=true class="mine" testid="t" id="i" describedby="d" /> },
    { <y::Select<u8> options={yew_sizes()} placeholder="Pick" value={Some(9)} label="Size" /> }
        => { <l::Select options=leptos_sizes() placeholder="Pick" value=9 label="Size" /> },
    { <y::Select<u8> options={yew_sizes()} multiple=true values={vec![0, 2]} label="Size" /> }
        => { <l::Select options=leptos_sizes() multiple=true values=vec![0, 2] label="Size" /> },
    { <y::Select<u8> options={yew_sizes()} multiple=true values={vec![0, 2]} summary="two" /> }
        => { <l::Select options=leptos_sizes() multiple=true values=vec![0, 2] summary="two" /> },
}

fn yew_fruit() -> Vec<y::SearchOption<u8>> {
    vec![
        y::SearchOption::new(0, "Apple").group("Pome"),
        y::SearchOption::new(1, "Pear")
            .detail("Conference")
            .icon(icon()),
        y::SearchOption::new(2, "Plum").disabled(true),
    ]
}

fn leptos_fruit() -> Vec<l::SearchOption<u8>> {
    vec![
        l::SearchOption::new(0, "Apple").group("Pome"),
        l::SearchOption::new(1, "Pear")
            .detail("Conference")
            .icon(mark()),
        l::SearchOption::new(2, "Plum").disabled(true),
    ]
}

same! { search_selects:
    { <y::SearchSelect<u8> options={yew_fruit()} label="Fruit" /> }
        => { <l::SearchSelect options=leptos_fruit() label="Fruit" /> },
    { <y::SearchSelect<u8> options={yew_fruit()} label="Fruit" value={Some(1)} placeholder="Find" size={y::InputSize::Small} fill=true invalid=true disabled=true busy=true autofocus=true maxlength={Some(4)} class="mine" testid="t" id="i" describedby="d" /> }
        => { <l::SearchSelect options=leptos_fruit() label="Fruit" value=1 placeholder="Find" size=l::InputSize::Small fill=true invalid=true disabled=true busy=true autofocus=true maxlength=4 class="mine" testid="t" id="i" describedby="d" /> },
    { <y::SearchSelect<u8> options={yew_fruit()} label="Fruit" chevron=true text="typed" /> }
        => { <l::SearchSelect options=leptos_fruit() label="Fruit" chevron=true text="typed" /> },
    { <y::SearchSelect<u8> options={yew_fruit()} label="Fruit" placeholder="" quiet=true /> }
        => { <l::SearchSelect options=leptos_fruit() label="Fruit" placeholder="" quiet=true /> },
}

same! { chip_selects:
    { <y::ChipSelect<u8> options={yew_fruit()} value={vec![1, 0]} on_change={yew::Callback::noop()} label="Fruit" /> }
        => { <l::ChipSelect options=leptos_fruit() value=vec![1, 0] on_change=|_| {} label="Fruit" /> },
    { <y::ChipSelect<u8> options={yew_fruit()} value={vec![1, 0]} on_change={yew::Callback::noop()} label="Fruit" ordered=true min=2 id="i" size={y::InputSize::Small} invalid=true testid="t" /> }
        => { <l::ChipSelect options=leptos_fruit() value=vec![1, 0] on_change=|_| {} label="Fruit" ordered=true min=2 id="i" size=l::InputSize::Small invalid=true testid="t" /> },
}

same! { pagers:
    { <y::Pager page=0 pages=20 on_page={yew::Callback::noop()} /> }
        => { <l::Pager page=0 pages=20 on_page=|_| {} /> },
    { <y::Pager page=9 pages=1000 slots=5 edges=false phone_steps=false titles=true on_page={yew::Callback::noop()} disabled=true busy=true label="Albums" page_label="Sheet" range="1–25 of 80" class="mine" testid="t" /> }
        => { <l::Pager page=9 pages=1000 slots=5 edges=false phone_steps=false titles=true on_page=|_| {} disabled=true busy=true label="Albums" page_label="Sheet" range="1–25 of 80" class="mine" testid="t" /> },
    { <y::Pager page=1 pages=35 compact="Page 2 of 35" on_page={yew::Callback::noop()} /> }
        => { <l::Pager page=1 pages=35 compact="Page 2 of 35" on_page=|_| {} /> },
    { <y::Pager page=0 pages=3 drop_page={yew::Callback::from(|n: usize| yew::AttrValue::from(n.to_string()))} on_page={yew::Callback::noop()} /> }
        => { <l::Pager page=0 pages=3 drop_page=leptos::prelude::Callback::new(|n: usize| n.to_string()) on_page=|_| {} /> },
    { <y::Pager page=9 pages=7 counts={y::PagerCounts::new(312, 50)} on_page={yew::Callback::noop()} /> }
        => { <l::Pager page=9 pages=7 counts=l::PagerCounts::new(312, 50) on_page=|_| {} /> },
    { <y::Pager page=0 pages=1 counts={y::PagerCounts::new(0, 50)} on_page={yew::Callback::noop()} /> }
        => { <l::Pager page=0 pages=1 counts=l::PagerCounts::new(0, 50) on_page=|_| {} /> },
    { <y::Pager page=1 pages=7 summary={y::PagerSummary::new("Some", "Here")} range="unused" on_page={yew::Callback::noop()} /> }
        => { <l::Pager page=1 pages=7 summary=l::PagerSummary::new("Some", "Here") range="unused" on_page=|_| {} /> },
}

fn yew_colours() -> Vec<y::ColorOption> {
    vec![
        y::ColorOption::new("", "None"),
        y::ColorOption::new("#d92d20", "Red"),
    ]
}

fn leptos_colours() -> Vec<l::ColorOption> {
    vec![
        l::ColorOption::new("", "None"),
        l::ColorOption::new("#d92d20", "Red"),
    ]
}

same! { color_selects:
    { <y::ColorSelect options={yew_colours()} /> }
        => { <l::ColorSelect options=leptos_colours() /> },
    { <y::ColorSelect options={yew_colours()} placeholder="Pick" label="Colour" id="i" describedby="d" /> }
        => { <l::ColorSelect options=leptos_colours() placeholder="Pick" label="Colour" id="i" describedby="d" /> },
    { <y::ColorSelect options={yew_colours()} value="#d92d20" label="Colour" size={y::InputSize::Small} width={y::ColorSelectWidth::Fill} invalid=true disabled=true busy=true class="mine" testid="t" /> }
        => { <l::ColorSelect options=leptos_colours() value="#d92d20" label="Colour" size=l::InputSize::Small width=l::ColorSelectWidth::Fill invalid=true disabled=true busy=true class="mine" testid="t" /> },
    { <y::ColorSelect options={yew_colours()} value="#8e44ad" width={y::ColorSelectWidth::Swatch} /> }
        => { <l::ColorSelect options=leptos_colours() value="#8e44ad" width=l::ColorSelectWidth::Swatch /> },
    { <y::ColorSelect options={yew_colours()} value="" placeholder="Pick" /> }
        => { <l::ColorSelect options=leptos_colours() value="" placeholder="Pick" /> },
}

fn yew_languages() -> Vec<y::PickerOption<u8>> {
    vec![
        y::PickerOption::new(0, "Swedish")
            .detail("sv")
            .icon(icon())
            .badge(html! { "New" }),
        y::PickerOption::new(1, "Finnish")
            .group("Other")
            .trailing(html! { "Nordic" })
            .badge(html! { "Old" })
            .marked(true),
        y::PickerOption::new(2, "Danish")
            .group("Other")
            .disabled(true)
            .data_value("da"),
    ]
}

fn leptos_languages() -> Vec<l::PickerOption<u8>> {
    vec![
        l::PickerOption::new(0, "Swedish")
            .detail("sv")
            .icon(mark())
            .badge(|| "New"),
        l::PickerOption::new(1, "Finnish")
            .group("Other")
            .trailing(|| "Nordic")
            .badge(|| "Old")
            .marked(true),
        l::PickerOption::new(2, "Danish")
            .group("Other")
            .disabled(true)
            .data_value("da"),
    ]
}

same! { choice_lists:
    { <y::ChoiceList<u8> options={yew_languages()} label="Language" /> }
        => { <l::ChoiceList options=leptos_languages() label="Language" /> },
    { <y::ChoiceList<u8> options={yew_languages()} label="Language" value={Some(0)} always_search=true search_label="Find" busy=true filter={html! { "Kinds" }} detail_below=true autofocus=true rows={Some(5)} class="mine" testid="t" /> }
        => { <l::ChoiceList options=leptos_languages() label="Language" value=0 always_search=true search_label="Find" busy=true filter=|| "Kinds" detail_below=true autofocus=true rows=5 class="mine" testid="t" /> },
    { <y::ChoiceList<u8> options={yew_languages()} label="Language" multi=true chosen={vec![0]} page_size={Some(1)} tab_cycles=true always_search=true testid="t" /> }
        => { <l::ChoiceList options=leptos_languages() label="Language" multi=true chosen=vec![0] page_size=1 tab_cycles=true always_search=true testid="t" /> },
    { <y::ChoiceList<u8> options={Vec::new()} label="Language" empty_label="Nothing" autofocus=true /> }
        => { <l::ChoiceList<u8> options=Vec::new() label="Language" empty_label="Nothing" autofocus=true /> },
    { <y::ChoiceList<u8> options={Vec::new()} label="Language" busy=true /> }
        => { <l::ChoiceList<u8> options=Vec::new() label="Language" busy=true /> },
}

same! { pickers:
    { <y::Picker<u8> options={yew_languages()} label="Language" placeholder="Choose" /> }
        => { <l::Picker options=leptos_languages() label="Language" placeholder="Choose" /> },
    { <y::Picker<u8> options={yew_languages()} label="Language" value={Some(0)} variant={y::PickerVariant::Small} fill=true invalid=true disabled=true fold=true title="Tip" id="i" describedby="d" class="mine" testid="t" /> }
        => { <l::Picker options=leptos_languages() label="Language" value=0 variant=l::PickerVariant::Small fill=true invalid=true disabled=true fold=true title="Tip" id="i" describedby="d" class="mine" testid="t" /> },
    { <y::PickerMenu<u8> options={yew_languages()} label="Add" text={html! { "Add one" }} tip="Tip" testid="t" /> }
        => { <l::PickerMenu options=leptos_languages() label="Add" text=|| "Add one" tip="Tip" testid="t" /> },
    { <y::PickerMenu<u8> options={yew_languages()} label="Add" icon={icon()} variant={y::ButtonVariant::Primary} size={y::ButtonSize::Small} fold=true disabled=true class="mine" /> }
        => { <l::PickerMenu options=leptos_languages() label="Add" icon=mark() variant=l::ButtonVariant::Primary size=l::ButtonSize::Small fold=true disabled=true class="mine" /> },
    { <y::PickerMenu<u8> options={yew_languages()} label="Add" text={html! { "Add one" }} icon={icon()} chevron=true /> }
        => { <l::PickerMenu options=leptos_languages() label="Add" text=|| "Add one" icon=mark() chevron=true /> },
    { <y::PickerMenu<u8> options={yew_languages()} label="Add" text={html! { "Add one" }} icon={icon()} field=true fill=true tip="Tip" class="mine" testid="t" /> }
        => { <l::PickerMenu options=leptos_languages() label="Add" text=|| "Add one" icon=mark() field=true fill=true tip="Tip" class="mine" testid="t" /> },
}

same! { file_browsers:
    { <y::FileBrowser open=false title="T" list={yew::Callback::noop()} on_choose={yew::Callback::noop()} on_dismiss={yew::Callback::noop()} /> }
        => { <l::FileBrowser open=false title="T" list=|_| () on_choose=|_| () on_dismiss=|()| () /> },
    { <y::FileBrowser open=true title="T" list={yew::Callback::noop()} on_choose={yew::Callback::noop()} on_dismiss={yew::Callback::noop()} /> }
        => { <l::FileBrowser open=true title="T" list=|_| () on_choose=|_| () on_dismiss=|()| () /> },
    { <y::FileBrowser open=true mode={y::FileBrowserMode::Save} title="T" path="/a" extensions={vec![".gz".into()]} list={yew::Callback::noop()} on_choose={yew::Callback::noop()} on_dismiss={yew::Callback::noop()} folder_icon={icon()} file_icon={icon()} testid="t" /> }
        => { <l::FileBrowser open=true mode=l::FileBrowserMode::Save title="T" path="/a" extensions=vec![".gz".to_owned()] list=|_| () on_choose=|_| () on_dismiss=|()| () folder_icon=mark() file_icon=mark() testid="t" /> },
    { <y::FileBrowser open=true mode={y::FileBrowserMode::Folder} title="T" list={yew::Callback::noop()} on_choose={yew::Callback::noop()} on_dismiss={yew::Callback::noop()} testid="t" /> }
        => { <l::FileBrowser open=true mode=l::FileBrowserMode::Folder title="T" list=|_| () on_choose=|_| () on_dismiss=|()| () testid="t" /> },
}

same! { filter_pickers:
    { <y::FilterPicker<u8> choices={vec![y::FilterChoice::new(1, "Rock"), y::FilterChoice::new(2, "Jazz")]} label="Genre" /> }
        => { <l::FilterPicker choices=vec![l::FilterChoice::new(1, "Rock"), l::FilterChoice::new(2, "Jazz")] label="Genre" /> },
    { <y::FilterPicker<u8> choices={vec![y::FilterChoice::new(1, "Rock"), y::FilterChoice::new(2, "Jazz")]} chosen={vec![2, 1]} label="Genre" all="Any" disabled=true class="mine" testid="t" /> }
        => { <l::FilterPicker choices=vec![l::FilterChoice::new(1, "Rock"), l::FilterChoice::new(2, "Jazz")] chosen=vec![2, 1] label="Genre" all="Any" disabled=true class="mine" testid="t" /> },
}

same! { library_toolbars:
    { <y::LibraryToolbar value="so" label="Search" testid="t" on_input={yew::Callback::noop()} class="mine" /> }
        => { <l::LibraryToolbar value="so" label="Search" testid="t" on_input=|_| {} class="mine" /> },
    { <y::LibraryToolbar value="" label="Search" testid="t" on_input={yew::Callback::noop()} active=12 autofocus=true filters_icon={icon()}><y::FilterField label="Kind" class="mine">{ "All" }</y::FilterField></y::LibraryToolbar> }
        => { <l::LibraryToolbar value="" label="Search" testid="t" on_input=|_| {} active=12 autofocus=true filters_icon=mark()><l::FilterField label="Kind" class="mine">"All"</l::FilterField></l::LibraryToolbar> },
    { <y::LibraryToolbar value="" label="Search" testid="t" on_input={yew::Callback::noop()} active=1 open={Some(false)} filters_label="Narrow">{ "All" }</y::LibraryToolbar> }
        => { <l::LibraryToolbar value="" label="Search" testid="t" on_input=|_| {} active=1 open=false filters_label="Narrow">"All"</l::LibraryToolbar> },
}

fn yew_tabs() -> Vec<y::TabItem> {
    vec![
        y::TabItem::new("a", "A")
            .testid("tab-a")
            .tip("Tip A")
            .class("mine")
            .href("/a"),
        y::TabItem::new("b", "B")
            .icon(html! { <i /> })
            .content(html! { <b>{ "Rich" }</b> })
            .after(html! { <u /> })
            .href("/b"),
        y::TabItem::new("c", "C").disabled(true).href("/c"),
        y::TabItem::new("d", "D")
            .invalid(true)
            .after(html! { <u /> })
            .after_selected_only(true),
    ]
}

fn yew_entries() -> Vec<y::NavItem> {
    vec![
        y::NavItem::new("a", "Profile")
            .href("#a")
            .testid("go-a")
            .icon(html! { <i /> }),
        y::NavItem::new("b", "Account").testid("go-b"),
        y::NavItem::new("c", "Billing").href("#c").disabled(true),
    ]
}

fn yew_sections(pinned: &[&str]) -> Vec<y::BottomNavItem> {
    let item = |value: &'static str| {
        y::BottomNavItem::new(value, value.to_uppercase()).pinned(pinned.contains(&value))
    };
    vec![
        item("a").href("/a").icon(html! { <i /> }),
        item("b").count(3),
        item("c").count(0),
        item("d").count(120).href("/d"),
    ]
}

fn leptos_tabs() -> Vec<l::TabItem> {
    vec![
        l::TabItem::new("a", "A")
            .testid("tab-a")
            .tip("Tip A")
            .class("mine")
            .href("/a"),
        l::TabItem::new("b", "B")
            .icon(|| leptos::prelude::view! { <i /> })
            .content(|| leptos::prelude::view! { <b>"Rich"</b> })
            .after(|| leptos::prelude::view! { <u /> })
            .href("/b"),
        l::TabItem::new("c", "C").disabled(true).href("/c"),
        l::TabItem::new("d", "D")
            .invalid(true)
            .after(|| leptos::prelude::view! { <u /> })
            .after_selected_only(true),
    ]
}

fn leptos_entries() -> Vec<l::NavItem> {
    vec![
        l::NavItem::new("a", "Profile")
            .href("#a")
            .testid("go-a")
            .icon(|| leptos::prelude::view! { <i /> }),
        l::NavItem::new("b", "Account").testid("go-b"),
        l::NavItem::new("c", "Billing").href("#c").disabled(true),
    ]
}

fn leptos_sections(pinned: &[&str]) -> Vec<l::BottomNavItem> {
    let item = |value: &'static str| {
        l::BottomNavItem::new(value, value.to_uppercase()).pinned(pinned.contains(&value))
    };
    vec![
        item("a")
            .href("/a")
            .icon(|| leptos::prelude::view! { <i /> }),
        item("b").count(3),
        item("c").count(0),
        item("d").count(120).href("/d"),
    ]
}

same! { tab_lists:
    { <y::Tabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()}  /> }
        => { <l::Tabs tabs=leptos_tabs() label="Sections" on_change=|_| {}  /> },
    { <y::Tabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="b" testid="t" class="mine" /> }
        => { <l::Tabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="b" testid="t" class="mine" /> },
    { <y::Tabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="d" segmented=true fill=true /> }
        => { <l::Tabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="d" segmented=true fill=true /> },
    { <y::Tabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="a" stacked=true /> }
        => { <l::Tabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="a" stacked=true /> },
    { <y::Tabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="b" overflow=true testid="t" /> }
        => { <l::Tabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="b" overflow=true testid="t" /> },
    { <y::Tabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="b" overflow=true fill=true /> }
        => { <l::Tabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="b" overflow=true fill=true /> },
    { <y::Tabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="none" /> }
        => { <l::Tabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="none" /> },
    { <y::SubTabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()}  /> }
        => { <l::SubTabs tabs=leptos_tabs() label="Sections" on_change=|_| {}  /> },
    { <y::SubTabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="b" testid="t" class="mine" /> }
        => { <l::SubTabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="b" testid="t" class="mine" /> },
    { <y::SubTabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="d" segmented=true fill=true /> }
        => { <l::SubTabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="d" segmented=true fill=true /> },
    { <y::SubTabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="a" stacked=true /> }
        => { <l::SubTabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="a" stacked=true /> },
    { <y::SubTabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="b" overflow=true testid="t" /> }
        => { <l::SubTabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="b" overflow=true testid="t" /> },
    { <y::SubTabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="b" overflow=true fill=true /> }
        => { <l::SubTabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="b" overflow=true fill=true /> },
    { <y::SubTabs tabs={yew_tabs()} label="Sections" on_change={yew::Callback::noop()} value="none" /> }
        => { <l::SubTabs tabs=leptos_tabs() label="Sections" on_change=|_| {} value="none" /> },
    { <y::LinkTabs tabs={yew_tabs()} label="Pages"  /> }
        => { <l::LinkTabs tabs=leptos_tabs() label="Pages"  /> },
    { <y::LinkTabs tabs={yew_tabs()} label="Pages" value="b" testid="t" class="mine" small=true /> }
        => { <l::LinkTabs tabs=leptos_tabs() label="Pages" value="b" testid="t" class="mine" small=true /> },
    { <y::LinkTabs tabs={yew_tabs()} label="Pages" value="d" segmented=true fill=true /> }
        => { <l::LinkTabs tabs=leptos_tabs() label="Pages" value="d" segmented=true fill=true /> },
    { <y::LinkTabs tabs={yew_tabs()} label="Pages" value="a" stacked=true /> }
        => { <l::LinkTabs tabs=leptos_tabs() label="Pages" value="a" stacked=true /> },
}

same! { nav_lists:
    { <y::NavList items={yew_entries()} label="Settings"  /> }
        => { <l::NavList items=leptos_entries() label="Settings"  /> },
    { <y::NavList items={yew_entries()} label="Settings" value="a" fold=true class="mine" testid="t" /> }
        => { <l::NavList items=leptos_entries() label="Settings" value="a" fold=true class="mine" testid="t" /> },
    { <y::NavList items={yew_entries()} label="Settings" value="b" /> }
        => { <l::NavList items=leptos_entries() label="Settings" value="b" /> },
    { <y::NavList items={yew_entries()} label="Settings" value="c" /> }
        => { <l::NavList items=leptos_entries() label="Settings" value="c" /> },
}

same! { bottom_navs:
    { <y::BottomNav items={yew_sections(&[])} label="Sections"  /> }
        => { <l::BottomNav items=leptos_sections(&[]) label="Sections"  /> },
    { <y::BottomNav items={yew_sections(&[])} label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> }
        => { <l::BottomNav items=leptos_sections(&[]) label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> },
    { <y::BottomNav items={yew_sections(&[])} label="Sections" value="b" /> }
        => { <l::BottomNav items=leptos_sections(&[]) label="Sections" value="b" /> },
    { <y::BottomNav items={yew_sections(&["a", "c"])} label="Sections"  /> }
        => { <l::BottomNav items=leptos_sections(&["a", "c"]) label="Sections"  /> },
    { <y::BottomNav items={yew_sections(&["a", "c"])} label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> }
        => { <l::BottomNav items=leptos_sections(&["a", "c"]) label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> },
    { <y::BottomNav items={yew_sections(&["a", "c"])} label="Sections" value="b" /> }
        => { <l::BottomNav items=leptos_sections(&["a", "c"]) label="Sections" value="b" /> },
    { <y::BottomNav items={yew_sections(&["a", "b", "c", "d"])} label="Sections"  /> }
        => { <l::BottomNav items=leptos_sections(&["a", "b", "c", "d"]) label="Sections"  /> },
    { <y::BottomNav items={yew_sections(&["a", "b", "c", "d"])} label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> }
        => { <l::BottomNav items=leptos_sections(&["a", "b", "c", "d"]) label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> },
    { <y::BottomNav items={yew_sections(&["a", "b", "c", "d"])} label="Sections" value="b" /> }
        => { <l::BottomNav items=leptos_sections(&["a", "b", "c", "d"]) label="Sections" value="b" /> },
    { <y::BottomNav items={yew_sections(&["b"])} label="Sections"  /> }
        => { <l::BottomNav items=leptos_sections(&["b"]) label="Sections"  /> },
    { <y::BottomNav items={yew_sections(&["b"])} label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> }
        => { <l::BottomNav items=leptos_sections(&["b"]) label="Sections" value="d" max=9 more_label="The rest" class="mine" testid="t" /> },
    { <y::BottomNav items={yew_sections(&["b"])} label="Sections" value="b" /> }
        => { <l::BottomNav items=leptos_sections(&["b"]) label="Sections" value="b" /> },
    { <y::BottomNav items={yew_sections(&["a"])} label="Sections" more_icon={html! { <i /> }} /> }
        => { <l::BottomNav items=leptos_sections(&["a"]) label="Sections" more_icon=|| view! { <i /> } /> },
}

same! { app_shells:
    { <y::AppShell /> }
        => { <l::AppShell /> },
    { <y::AppShell start={html! { <b /> }} end={html! { <u /> }} nav={html! { <i /> }} class="mine" testid="t">{ "Page" }</y::AppShell> }
        => { <l::AppShell start=|| view! { <b /> } end=|| view! { <u /> } nav=|| view! { <i /> } class="mine" testid="t">"Page"</l::AppShell> },
}

same! { row_lists:
    { <y::RowList /> }
        => { <l::RowList /> },
    { <y::RowList divided=true boxed=true tag="ol" class="mine" testid="t"><li>{ "a" }</li></y::RowList> }
        => { <l::RowList divided=true boxed=true tag="ol" class="mine" testid="t"><li>"a"</li></l::RowList> },
    { <y::RowListItem name={icon()} /> }
        => { <l::RowListItem name=mark() /> },
    { <y::RowListItem name={icon()} detail={icon()} start={icon()} top=true tag="div" class="mine" testid="t">{ "end" }</y::RowListItem> }
        => { <l::RowListItem name=mark() detail=mark() start=mark() top=true tag="div" class="mine" testid="t">"end"</l::RowListItem> },
    { <y::PickRow name={icon()} /> }
        => { <l::PickRow name=mark() /> },
    { <y::PickRow name={icon()} detail={icon()} mark={icon()} current=true disabled=true class="mine" testid="t">{ "end" }</y::PickRow> }
        => { <l::PickRow name=mark() detail=mark() mark=mark() current=true disabled=true class="mine" testid="t">"end"</l::PickRow> },
}

same! { selections:
    { <y::SelectionBar count=0 label="None" /> }
        => { <l::SelectionBar count=0 label="None" /> },
    { <y::SelectionBar count=2 label="2 selected" inset=true sticky=true class="mine" testid="t" count_testid="c"><b /></y::SelectionBar> }
        => { <l::SelectionBar count=2 label="2 selected" inset=true sticky=true class="mine" testid="t" count_testid="c"><b /></l::SelectionBar> },
    { <y::SelectionBar count=0 label="Some" idle=false /> }
        => { <l::SelectionBar count=0 label="Some" idle=false /> },
    { <y::ActionRow /> }
        => { <l::ActionRow /> },
    { <y::ActionRow overlay=true nowrap=true class="mine" testid="t">{ "a" }</y::ActionRow> }
        => { <l::ActionRow overlay=true nowrap=true class="mine" testid="t">"a"</l::ActionRow> },
}

same! { sort_headers:
    { <y::SortHeader label="Name" /> }
        => { <l::SortHeader label="Name" /> },
    { <y::SortHeader label="Name" direction={y::SortDirection::Ascending} /> }
        => { <l::SortHeader label="Name" direction=l::SortDirection::Ascending /> },
    { <y::SortHeader label="Size" direction={y::SortDirection::Descending} numeric=true disabled=true class="mine" testid="t" /> }
        => { <l::SortHeader label="Size" direction=l::SortDirection::Descending numeric=true disabled=true class="mine" testid="t" /> },
}

same! { tables:
    { <y::Table head={icon()}><y::TableRow><y::TableCell>{ "a" }</y::TableCell></y::TableRow></y::Table> }
        => { <l::Table head=mark()><l::TableRow><l::TableCell>"a"</l::TableCell></l::TableRow></l::Table> },
    { <y::Table head={icon()} columns=4 fixed=true sticky=true cards=true foot=true stacked=true top=true framed=true bulk={icon()} label="Items" class="mine" testid="t"><y::TableRow><y::TableCell>{ "a" }</y::TableCell></y::TableRow></y::Table> }
        => { <l::Table head=mark() columns=4 fixed=true sticky=true cards=true foot=true stacked=true top=true framed=true bulk=slot() label="Items" class="mine" testid="t"><l::TableRow><l::TableCell>"a"</l::TableCell></l::TableRow></l::Table> },
    { <y::Table head={icon()} columns={[y::Col::fill(), y::Col::fill_min("8rem"), y::Col::auto(), y::Col::fit(), y::Col::fixed("6rem")]} fixed=true bulk={icon()} bulk_active=true empty={icon()}><y::TableRow><y::TableCell>{ "a" }</y::TableCell></y::TableRow></y::Table> }
        => { <l::Table head=mark() columns=[l::Col::fill(), l::Col::fill_min("8rem"), l::Col::auto(), l::Col::fit(), l::Col::fixed("6rem")] fixed=true bulk=slot() bulk_active=true empty=slot()><l::TableRow><l::TableCell>"a"</l::TableCell></l::TableRow></l::Table> },
    { <y::TableRow flagged=true tone={y::Tone::Warning} value="v" class="mine" testid="t" /> }
        => { <l::TableRow flagged=true tone=l::Tone::Warning value="v" class="mine" testid="t" /> },
    { <y::TableRow tone={y::Tone::Warning} /> }
        => { <l::TableRow tone=l::Tone::Warning /> },
}

same! { table_cells:
    { <y::TableCell /> }
        => { <l::TableCell /> },
    { <y::TableCell head=true>{ "a" }</y::TableCell> }
        => { <l::TableCell head=true>"a"</l::TableCell> },
    { <y::TableCell head=true hidden=true scope="colgroup">{ "a" }</y::TableCell> }
        => { <l::TableCell head=true hidden=true scope="colgroup">"a"</l::TableCell> },
    { <y::TableCell hidden=true>{ "a" }</y::TableCell> }
        => { <l::TableCell hidden=true>"a"</l::TableCell> },
    { <y::TableCell scope="row" numeric=true wrap=true title=true actions=true full=true cut=true colspan=2 width="6rem" tip="T" class="mine" testid="t">{ "a" }</y::TableCell> }
        => { <l::TableCell scope="row" numeric=true wrap=true title=true actions=true full=true cut=true colspan=2 width="6rem" tip="T" class="mine" testid="t">"a"</l::TableCell> },
    { <y::TableCell colspan=3 /> }
        => { <l::TableCell colspan=3 /> },
}

same! { property_lists:
    { <y::PropertyList /> }
        => { <l::PropertyList /> },
    { <y::PropertyList label="Card" boxed=true class="mine" testid="t"><y::PropertyRow label="A" /></y::PropertyList> }
        => { <l::PropertyList label="Card" boxed=true class="mine" testid="t"><l::PropertyRow label="A" /></l::PropertyList> },
    { <y::PropertyRow label="A" hint="Why" stacked=true id="i" class="mine" testid="t">{ "a" }</y::PropertyRow> }
        => { <l::PropertyRow label="A" hint="Why" stacked=true id="i" class="mine" testid="t">"a"</l::PropertyRow> },
}

same! { inline_edits:
    { <y::InlineEdit value="Fix" label="Title" on_commit={yew::Callback::noop()} /> }
        => { <l::InlineEdit value="Fix" label="Title" on_commit=|_| {} /> },
    { <y::InlineEdit value="" label="Title" on_commit={yew::Callback::noop()} /> }
        => { <l::InlineEdit value="" label="Title" on_commit=|_| {} /> },
    { <y::InlineEdit value="Fix" label="Title" display={icon()} draft="Fix it" on_commit={yew::Callback::noop()} multiline=true busy=true disabled=true class="mine" testid="t" /> }
        => { <l::InlineEdit value="Fix" label="Title" display=slot() draft="Fix it" on_commit=|_| {} multiline=true busy=true disabled=true class="mine" testid="t" /> },
    { <y::InlineEdit value="" label="Owner" display={icon()} placeholder="Nobody" on_commit={yew::Callback::noop()} /> }
        => { <l::InlineEdit value="" label="Owner" display=slot() placeholder="Nobody" on_commit=|_| {} /> },
}

same! { times:
    { <y::Time at=1000 now={1002} style={y::TimeStyle::Ago} /> }
        => { <l::Time at=1000 now=1002 style=l::TimeStyle::Ago /> },
    { <y::Time at=1000 now={1090} style={y::TimeStyle::Ago} /> }
        => { <l::Time at=1000 now=1090 style=l::TimeStyle::Ago /> },
    { <y::Time at=1000 now={400} style={y::TimeStyle::Ago} /> }
        => { <l::Time at=1000 now=400 style=l::TimeStyle::Ago /> },
    { <y::Time at=1000 now={1002} style={y::TimeStyle::Since} /> }
        => { <l::Time at=1000 now=1002 style=l::TimeStyle::Since /> },
    { <y::Time at=1000 now={1090} style={y::TimeStyle::Since} /> }
        => { <l::Time at=1000 now=1090 style=l::TimeStyle::Since /> },
    { <y::Time at=1000 now={400} style={y::TimeStyle::Since} /> }
        => { <l::Time at=1000 now=400 style=l::TimeStyle::Since /> },
    { <y::Time at=1000 now={1002} style={y::TimeStyle::Until} /> }
        => { <l::Time at=1000 now=1002 style=l::TimeStyle::Until /> },
    { <y::Time at=1000 now={1090} style={y::TimeStyle::Until} /> }
        => { <l::Time at=1000 now=1090 style=l::TimeStyle::Until /> },
    { <y::Time at=1000 now={400} style={y::TimeStyle::Until} /> }
        => { <l::Time at=1000 now=400 style=l::TimeStyle::Until /> },
    { <y::Time at=1000 now={1002} style={y::TimeStyle::Left} /> }
        => { <l::Time at=1000 now=1002 style=l::TimeStyle::Left /> },
    { <y::Time at=1000 now={1090} style={y::TimeStyle::Left} /> }
        => { <l::Time at=1000 now=1090 style=l::TimeStyle::Left /> },
    { <y::Time at=1000 now={400} style={y::TimeStyle::Left} /> }
        => { <l::Time at=1000 now=400 style=l::TimeStyle::Left /> },
    { <y::Time at=1000 now={1002} style={y::TimeStyle::At} /> }
        => { <l::Time at=1000 now=1002 style=l::TimeStyle::At /> },
    { <y::Time at=1000 now={1090} style={y::TimeStyle::At} /> }
        => { <l::Time at=1000 now=1090 style=l::TimeStyle::At /> },
    { <y::Time at=1000 now={400} style={y::TimeStyle::At} /> }
        => { <l::Time at=1000 now=400 style=l::TimeStyle::At /> },
    { <y::Time at=0 now=7300 end=true inline=true title="Then" class="mine" testid="t" /> }
        => { <l::Time at=0 now=7300 end=true inline=true title="Then" class="mine" testid="t" /> },
}

same! { drag_handles:
    { <y::DragHandle label="Move" /> }
        => { <l::DragHandle label="Move" /> },
    { <y::DragHandle label="Move" lifted=true disabled=true describedby="d" title="t" tip="p" class="mine" testid="t" /> }
        => { <l::DragHandle label="Move" lifted=true disabled=true describedby="d" title="t" tip="p" class="mine" testid="t" /> },
    { <y::ReorderHandle /> }
        => { <l::ReorderHandle /> },
    { <y::ReorderTreeHandle /> }
        => { <l::ReorderTreeHandle /> },
}

fn rows() -> Vec<l::ReorderRow> {
    vec![
        l::ReorderRow::new("a", "Alpha")
            .detail(|| "one")
            .end(mark()),
        l::ReorderRow::new("b", "Bravo"),
    ]
}

fn yew_rows() -> Vec<y::ReorderRow> {
    vec![
        y::ReorderRow::new("a", "Alpha")
            .detail(html! { "one" })
            .end(icon()),
        y::ReorderRow::new("b", "Bravo"),
    ]
}

fn items() -> Vec<l::ReorderItem> {
    let handle = || view! { <l::ReorderHandle class="grip" testid="h" /> };
    vec![
        l::ReorderItem::new("a", "Alpha")
            .picked(true)
            .current(true)
            .class("mine")
            .testid("t")
            .role("row")
            .data("data-shape", "round")
            .content(handle),
        l::ReorderItem::new("b", "Bravo")
            .picked(true)
            .disabled(true)
            .content(handle),
        l::ReorderItem::new("c", "Later")
            .fixed(true)
            .content(handle),
        l::ReorderItem::new("d", "End")
            .fixed(true)
            .lifted_only(true)
            .content(|| "Here"),
    ]
}

fn yew_items() -> Vec<yew::virtual_dom::VChild<y::ReorderItem>> {
    use yew::html_nested;
    let handle = || html! { <y::ReorderHandle class="grip" testid="h" /> };
    vec![
        html_nested! { <y::ReorderItem id="a" name="Alpha" picked=true current=true class="mine" testid="t" role="row" data={vec![("data-shape", "round".into())]}>{ handle() }</y::ReorderItem> },
        html_nested! { <y::ReorderItem id="b" name="Bravo" picked=true disabled=true>{ handle() }</y::ReorderItem> },
        html_nested! { <y::ReorderItem id="c" name="Later" fixed=true>{ handle() }</y::ReorderItem> },
        html_nested! { <y::ReorderItem id="d" name="End" fixed=true lifted_only=true>{ "Here" }</y::ReorderItem> },
    ]
}

same! { reorders:
    { <y::Reorder rows={yew_rows()} on_move={yew::Callback::noop()} /> }
        => { <l::Reorder rows=rows() on_move=|_| {} /> },
    { <y::Reorder rows={yew_rows()} on_move={yew::Callback::noop()} divided=true boxed=true titles=true tips=true body_drag=true class="mine" testid="t" /> }
        => { <l::Reorder rows=rows() on_move=|_| {} divided=true boxed=true titles=true tips=true body_drag=true class="mine" testid="t" /> },
    { <y::Reorder rows={yew_rows()} on_move={yew::Callback::noop()} disabled=true body_drag=true text={yew::Callback::from(|_| "Said".to_owned())} /> }
        => { <l::Reorder rows=rows() on_move=|_| {} disabled=true body_drag=true text=|_| "Said".to_owned() /> },
    { <y::Reorder on_move={yew::Callback::noop()}>{ for yew_items() }</y::Reorder> }
        => { <l::Reorder items=items() on_move=|_| {} /> },
    { <y::Reorder on_move={yew::Callback::noop()} grid=true body_drag=true role="rowgroup" tail={icon()} class="mine" testid="l">{ for yew_items() }</y::Reorder> }
        => { <l::Reorder items=items() on_move=|_| {} grid=true body_drag=true role="rowgroup" tail=mark() class="mine" testid="l" /> },
}

fn tree_items() -> Vec<l::ReorderItem> {
    let handle = || view! { <l::ReorderTreeHandle class="grip" testid="h" /> };
    vec![
        l::ReorderItem::new("a", "Alpha")
            .current(true)
            .class("mine")
            .testid("t")
            .data("data-shape", "round")
            .content(handle),
        l::ReorderItem::new("b", "Bravo")
            .disabled(true)
            .content(handle),
        l::ReorderItem::new("c", "Later")
            .fixed(true)
            .content(handle),
        l::ReorderItem::new("d", "End")
            .fixed(true)
            .lifted_only(true)
            .content(|| "Here"),
    ]
}

fn yew_tree_items() -> Vec<yew::virtual_dom::VChild<y::ReorderItem>> {
    use yew::html_nested;
    let handle = || html! { <y::ReorderTreeHandle class="grip" testid="h" /> };
    vec![
        html_nested! { <y::ReorderItem id="a" name="Alpha" current=true class="mine" testid="t" data={vec![("data-shape", "round".into())]}>{ handle() }</y::ReorderItem> },
        html_nested! { <y::ReorderItem id="b" name="Bravo" disabled=true>{ handle() }</y::ReorderItem> },
        html_nested! { <y::ReorderItem id="c" name="Later" fixed=true>{ handle() }</y::ReorderItem> },
        html_nested! { <y::ReorderItem id="d" name="End" fixed=true lifted_only=true>{ "Here" }</y::ReorderItem> },
    ]
}

same! { reorder_trees:
    { <y::ReorderTree on_move={yew::Callback::noop()}><y::ReorderList id="x">{ for yew_tree_items() }</y::ReorderList></y::ReorderTree> }
        => { <l::ReorderTree on_move=|_| {}><l::ReorderList id="x" items=tree_items() /></l::ReorderTree> },
    { <y::ReorderTree on_move={yew::Callback::noop()} titles=true tips=true body_drag=true class="mine" testid="t"><y::ReorderList id="x" name="X" across=true focusable=true class="own" testid="l">{ for yew_tree_items() }</y::ReorderList></y::ReorderTree> }
        => { <l::ReorderTree on_move=|_| {} titles=true tips=true body_drag=true class="mine" testid="t"><l::ReorderList id="x" name="X" across=true focusable=true class="own" testid="l" items=tree_items() /></l::ReorderTree> },
    { <y::ReorderTree on_move={yew::Callback::noop()} disabled=true body_drag=true><y::ReorderList id="x">{ for yew_tree_items() }</y::ReorderList><y::ReorderList id="y" /></y::ReorderTree> }
        => { <l::ReorderTree on_move=|_| {} disabled=true body_drag=true><l::ReorderList id="x" items=tree_items() /><l::ReorderList id="y" items=Vec::new() /></l::ReorderTree> },
}

same! { lane_lists:
    { <y::Lanes on_move={yew::Callback::noop()}><y::Lane id="a" name="Todo">{ for yew_tree_items() }</y::Lane><y::Lane id="b" name="Done" empty={icon()} /></y::Lanes> }
        => { <l::Lanes on_move=|_| {}><l::Lane id="a" name="Todo" items=tree_items() /><l::Lane id="b" name="Done" empty=mark() items=Vec::new() /></l::Lanes> },
    { <y::Lanes on_move={yew::Callback::noop()} body_drag=false tips=true disabled=true class="mine" testid="t"><y::Lane id="a" name="Todo" count=7 end={icon()} foot={icon()} current=true class="own" testid="l">{ for yew_tree_items() }</y::Lane></y::Lanes> }
        => { <l::Lanes on_move=|_| {} body_drag=false tips=true disabled=true class="mine" testid="t"><l::Lane id="a" name="Todo" count=7 end=mark() foot=mark() current=true class="own" testid="l" items=tree_items() /></l::Lanes> },
}

fn lane_heads() -> Vec<l::LaneHead> {
    vec![
        l::LaneHead::new("todo", "Todo"),
        l::LaneHead::new("done", "Done")
            .count(40)
            .current(true)
            .end(mark())
            .foot(mark())
            .class("own")
            .testid("d"),
    ]
}

fn yew_lane_heads() -> Vec<y::LaneHead> {
    vec![
        y::LaneHead::new("todo", "Todo"),
        y::LaneHead::new("done", "Done")
            .count(40)
            .current(true)
            .end(icon())
            .foot(icon())
            .class("own")
            .testid("d"),
    ]
}

fn groups() -> Vec<l::LaneGroup> {
    vec![
        l::LaneGroup::new("one", "One").cell(l::LaneCell::new("todo").items(tree_items())),
        l::LaneGroup::new("two", "Two")
            .count(9)
            .accent("#123456")
            .menu(mark())
            .end(mark())
            .class("own")
            .testid("g")
            .cell(
                l::LaneCell::new("done")
                    .count(5)
                    .class("cell")
                    .testid("c")
                    .items(tree_items()),
            ),
    ]
}

same! { grouped_lanes:
    { <y::GroupedLanes lanes={yew_lane_heads()} on_move={yew::Callback::noop()} class="mine" testid="t">
        <y::LaneGroup id="one" name="One"><y::LaneCell lane="todo">{ for yew_tree_items() }</y::LaneCell></y::LaneGroup>
        <y::LaneGroup id="two" name="Two" count=9 accent="#123456" menu={icon()} end={icon()} class="own" testid="g">
            <y::LaneCell lane="done" count=5 class="cell" testid="c">{ for yew_tree_items() }</y::LaneCell>
        </y::LaneGroup>
    </y::GroupedLanes> }
        => { <l::GroupedLanes lanes=lane_heads() groups=groups() on_move=|_| {} class="mine" testid="t" /> },
    { <y::GroupedLanes lanes={Vec::new()} on_move={yew::Callback::noop()}>{ for std::iter::empty::<yew::virtual_dom::VChild<y::LaneGroup>>() }</y::GroupedLanes> }
        => { <l::GroupedLanes lanes=Vec::new() groups=Vec::new() on_move=|_| {} /> },
}

same! { toasts:
    { <y::Toast>{ "Removed" }</y::Toast> } => { <l::Toast>"Removed"</l::Toast> },
    { <y::Toast tone={y::Tone::Danger} icon={Some(icon())} action="Undo" action_icon={Some(icon())}
        action_testid="undo" close_label="Shut" duration=0 shortcut=true class="mine" testid="t">{ "a" }</y::Toast> }
        => { <l::Toast tone=l::Tone::Danger icon=mark() action="Undo" action_icon=mark()
            action_testid="undo" close_label="Shut" duration=0_u32 shortcut=true class="mine" testid="t">"a"</l::Toast> },
    { <y::ToastHost raised=true class="mine" testid="t"><y::Toast tone={y::Tone::Neutral}>{ "a" }</y::Toast></y::ToastHost> }
        => { <l::ToastHost raised=true class="mine" testid="t"><l::Toast tone=l::Tone::Neutral>"a"</l::Toast></l::ToastHost> },
    { <y::ToastHost /> } => { <l::ToastHost /> },
}

same! { save_bars:
    { <y::SaveBar dirty=false /> } => { <l::SaveBar dirty=false /> },
    { <y::SaveBar dirty=true busy=true submit=true sticky=true on_discard={Some(yew::Callback::noop())}
        status={icon()} class="mine" testid="t"><b>{ "More" }</b></y::SaveBar> }
        => { <l::SaveBar dirty=true busy=true submit=true sticky=true on_discard=|_| ()
            status=mark() class="mine" testid="t"><b>"More"</b></l::SaveBar> },
    { <y::SaveBar dirty=true disabled=true label="L" save_label="S" discard_label="D"
        on_discard={Some(yew::Callback::noop())} /> }
        => { <l::SaveBar dirty=true disabled=true label="L" save_label="S" discard_label="D" on_discard=|_| () /> },
}

same! { drop_zones:
    { <y::DropZone on_files={yew::Callback::noop()} /> } => { <l::DropZone on_files=|_| () /> },
    { <y::DropZone accept="image/*" multiple=true pick="Choose" class="mine" testid="t" on_files={yew::Callback::noop()}>{ "a" }</y::DropZone> }
        => { <l::DropZone accept="image/*" multiple=true pick="Choose" class="mine" testid="t" on_files=|_| ()>"a"</l::DropZone> },
    { <y::DropZone busy="Saving" error="No" pick="Choose" tall=true on_files={yew::Callback::noop()} /> }
        => { <l::DropZone busy="Saving" error="No" pick="Choose" tall=true on_files=|_| () /> },
    { <y::DropZone error="Failed" on_files={yew::Callback::noop()} /> }
        => { <l::DropZone error="Failed" on_files=|_| () /> },
    { <y::DropZone error="Failed" disabled=true pick="Choose" on_files={yew::Callback::noop()} /> }
        => { <l::DropZone error="Failed" disabled=true pick="Choose" on_files=|_| () /> },
}

same! { steppers:
    { <y::Stepper label="N" min={0} max={100} value={0} on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=0 max=100 value=0 on_change=|_| () /> },
    { <y::Stepper label="N" min={-50} max={9} value={9} id="i" size={y::InputSize::Touch} invalid=true busy=true
        fill=true faint=true unit="ft" class="mine" testid="t" autofocus=true on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=-50 max=9 value=9 id="i" size=l::InputSize::Touch invalid=true busy=true
            fill=true faint=true unit="ft" class="mine" testid="t" autofocus=true on_change=|_| () /> },
    { <y::Stepper label="N" min={0} max={1000} value={250} decimals={2} pad={2} less_label="L" more_label="M"
        can_less=false on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=0 max=1000 value=250 decimals=2 pad=2 less_label="L" more_label="M"
            can_less=false on_change=|_| () /> },
    { <y::Stepper label="N" min={0} max={9} value={3} mixed=true placeholder="mixed" disabled=true on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=0 max=9 value=3 mixed=true placeholder="mixed" disabled=true on_change=|_| () /> },
    { <y::Stepper label="N" min={0} max={9} value={3} quiet=true mixed=true unit="ft" testid="t" on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=0 max=9 value=3 quiet=true mixed=true unit="ft" testid="t" on_change=|_| () /> },
    { <y::Stepper label="N" min={0} max={9} value={3} unit="ft" unit_apart=true on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=0 max=9 value=3 unit="ft" unit_apart=true on_change=|_| () /> },
    { <y::Stepper label="N" min={0} max={900} value={270} text="4 h 30 min" chars={11} on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=0 max=900 value=270 text="4 h 30 min" chars=11 on_change=|_| () /> },
    { <y::Stepper label="N" min={0} max={9} value={12} strict=true on_change={yew::Callback::noop()} /> }
        => { <l::Stepper label="N" min=0 max=9 value=12 strict=true on_change=|_| () /> },
    { <y::Field id="f" label={html! { "L" }} error="E"><y::Stepper label="N" min={0} max={9} value={3} on_change={yew::Callback::noop()} /></y::Field> }
        => { <l::Field id="f" label=|| "L" error="E"><l::Stepper label="N" min=0 max=9 value=3 on_change=|_| () /></l::Field> },
}

same! { quantities:
    { <y::QuantityField label="TTL" value={Some(7_200)} units={y::durations()} min={0} max={2_419_200} on_change={yew::Callback::noop()} /> }
        => { <l::QuantityField label="TTL" value=Some(7_200) units=l::durations() min=0 max=2_419_200 on_change=|_| () /> },
    { <y::QuantityField label="TTL" value={None::<i64>} off_label="Off" units={y::byte_sizes()} min={1} max={4096}
        id="i" size={y::InputSize::Small} invalid=true testid="t" unit_label="U" on_change={yew::Callback::noop()} /> }
        => { <l::QuantityField label="TTL" value=None off_label="Off" units=l::byte_sizes() min=1 max=4096
            id="i" size=l::InputSize::Small invalid=true testid="t" unit_label="U" on_change=|_| () /> },
    { <y::QuantityField label="TTL" value={Some(5)} units={Vec::<y::Unit>::new()} min={0} max={9} on_change={yew::Callback::noop()} /> }
        => { <l::QuantityField label="TTL" value=Some(5) units=Vec::new() min=0 max=9 on_change=|_| () /> },
}

same! { composers:
    { <y::Composer on_send={yew::Callback::noop()} /> } => { <l::Composer on_send=|_| () /> },
    { <y::Composer value="Hi there" attachments=true accept="image/*" send_icon={Some(icon())} send_tip="Send it"
        actions={icon()} send_hint=true placeholder="Say" field_testid="f" send_testid="s" class="mine" testid="t"
        on_send={yew::Callback::noop()} /> }
        => { <l::Composer value="Hi there" attachments=true accept="image/*" send_icon=slot() send_tip="Send it"
            actions=mark() send_hint=true placeholder="Say" field_testid="f" send_testid="s" class="mine" testid="t"
            on_send=|_| () /> },
    { <y::Composer value="Hi" send_icon={Some(icon())} send_icon_only=true send_attached=true send_label="Go"
        actions={icon()} enter_sends=false send_hint=true send_hint_label="sends" on_send={yew::Callback::noop()} /> }
        => { <l::Composer value="Hi" send_icon=slot() send_icon_only=true send_attached=true send_label="Go"
            actions=mark() enter_sends=false send_hint=true send_hint_label="sends" on_send=|_| () /> },
    { <y::Composer value="Hi" send_attached=true busy=true attachments=true on_send={yew::Callback::noop()} /> }
        => { <l::Composer value="Hi" send_attached=true busy=true attachments=true on_send=|_| () /> },
    { <y::Composer label="Reply" disabled=true on_send={yew::Callback::noop()} /> }
        => { <l::Composer label="Reply" disabled=true on_send=|_| () /> },
}

same! { seams:
    { <y::Seam start={html! { "a" }} end={html! { "b" }} at={0.25} on_change={yew::Callback::noop()} /> }
        => { <l::Seam start=|| "a" end=|| "b" at=0.25 on_change=|_| () /> },
    { <y::Seam start={icon()} end={icon()} at={1.5} axis={y::SeamAxis::Rows} label="Resize" class="mine" testid="t"
        on_change={yew::Callback::noop()} /> }
        => { <l::Seam start=mark() end=mark() at=1.5 axis=l::SeamAxis::Rows label="Resize" class="mine" testid="t"
            on_change=|_| () /> },
}

same! { split_views:
    { <y::SplitView list={html! { "a" }} /> } => { <l::SplitView list=|| "a" /> },
    { <y::SplitView list={html! { "a" }} empty={icon()} alone=true at={0.3} label="Resize" class="mine" testid="t" /> }
        => { <l::SplitView list=|| "a" empty=mark() alone=true at=0.3 label="Resize" class="mine" testid="t" /> },
    { <y::SplitView list={html! { "a" }} detail={Some(icon())} empty={html! { "b" }} alone=true /> }
        => { <l::SplitView list=|| "a" detail=slot() empty=|| "b" alone=true /> },
}

/// A manual of a page with a source, one under it with its own heading, and
/// one in another group.
struct Sample;

impl y::ManualSource for Sample {
    fn href(&self, route: &str) -> String {
        format!("#/manual/{route}")
    }

    fn page(&self, route: &str) -> Option<y::ManualPage<'_>> {
        let guide = y::ManualPage::new("Guide", "<p>Read <code>this</code> &amp; that.</p>");
        match route {
            "" => Some(y::ManualPage::new("Contents", "<h1>Contents</h1>").with_heading(true)),
            "guide" => Some(guide.with_blob("https://example.com/guide.md")),
            "guide/deep" => Some(y::ManualPage::new("Deep", "<h1>Deep</h1>").with_heading(true)),
            _ => None,
        }
    }

    fn navigation(&self) -> y::ManualNavigation<'_> {
        let deep = y::ManualItem::new("guide/deep", "Deep");
        let guide = y::ManualItem::new("guide", "Guide").with_children([deep]);
        let after = y::ManualItem::new("after", "After");
        [
            y::ManualGroup::new("Learning").with_items([guide, after.clone()]),
            y::ManualGroup::new("More").with_items([after]),
        ]
        .into_iter()
        .collect()
    }
}

static SAMPLE: Sample = Sample;

fn sample() -> y::ManualRef {
    y::ManualRef::from(&SAMPLE)
}

same! { manuals:
    { <y::Manual manual={sample()} route="" /> } => { <l::Manual manual=sample() route="" /> },
    { <y::Manual manual={sample()} route="guide" nav_label="N" source_label="S" class="mine" testid="t" /> }
        => { <l::Manual manual=sample() route="guide" nav_label="N" source_label="S" class="mine" testid="t" /> },
    { <y::Manual manual={sample()} route="guide/deep" /> }
        => { <l::Manual manual=sample() route="guide/deep" /> },
    { <y::Manual manual={sample()} route="nope" /> } => { <l::Manual manual=sample() route="nope" /> },
}

same! { manuals_that_load:
    { <y::Manual route="guide" /> } => { <l::Manual route="guide" /> },
    { <y::Manual manual={sample()} route="guide" state={y::LoadState::Loading} /> }
        => { <l::Manual manual=sample() route="guide" state=l::LoadState::Loading /> },
    { <y::Manual route="guide" state={y::LoadState::Error} error_cause="offline" on_retry={|_| ()} /> }
        => { <l::Manual route="guide" state=l::LoadState::Error error_cause="offline" on_retry=|_| () /> },
}

/// Says each message by its id and arguments.
#[derive(PartialEq)]
struct Ids;

impl y::l10n::Translate for Ids {
    fn translate(&self, message: &y::l10n::Message<'_>) -> Option<y::l10n::Text> {
        Some(format!("{} {:?}", message.id(), message.args()).into())
    }
}

#[test]
fn a_translator_words_a_manual() {
    use yew::prelude::ContextProvider;

    let translator = y::l10n::Translator::new(Ids);
    let theirs = yew(html! {
        <ContextProvider<y::l10n::Translator> context={translator.clone()}>
            <y::Manual manual={sample()} route="guide" />
        </ContextProvider<y::l10n::Translator>>
    });
    let ours = leptos(|| {
        l::l10n::provide_translator(move || translator.clone());
        view! { <l::Manual manual=sample() route="guide" /> }.into_any()
    });
    assert!(ours.contains("sockel-manual-contents"), "{ours}");
    assert_eq!(ours, theirs);
}

#[test]
fn manual_titles() {
    for (manual, route) in [
        (None, "guide"),
        (Some(&SAMPLE as &dyn y::ManualSource), "guide"),
        (Some(&SAMPLE), "nope"),
    ] {
        assert_eq!(
            l::manual_title(None, manual, route, "kick"),
            y::manual_title(None, manual, route, "kick")
        );
    }
}

same! { logs:
    { <y::LogView count=0 /> } => { <l::LogView count=0usize /> },
    { <y::LogView count=2 label="Transcript" jump_label="Down" live=true class="mine" testid="t">
        <y::LogRow row="a"><p>{ "One" }</p></y::LogRow>
        <y::LogRow row="b" />
    </y::LogView> }
        => { <l::LogView count=2usize label="Transcript" jump_label="Down" live=true class="mine" testid="t">
            <l::LogRow row="a"><p>"One"</p></l::LogRow>
            <l::LogRow row="b" />
        </l::LogView> },
}

same! { log_groups:
    { <y::LogGroup summary={icon()}><p>{ "Row" }</p></y::LogGroup> }
        => { <l::LogGroup summary=mark()><p>"Row"</p></l::LogGroup> },
    { <y::LogGroup summary={icon()} count={Some(3)} default_open=true class="mine" testid="t"><p>{ "Row" }</p></y::LogGroup> }
        => { <l::LogGroup summary=mark() count=3usize default_open=true class="mine" testid="t"><p>"Row"</p></l::LogGroup> },
    { <y::LogGroup summary={icon()} open={Some(false)} default_open=true><p>{ "Row" }</p></y::LogGroup> }
        => { <l::LogGroup summary=mark() open=false default_open=true><p>"Row"</p></l::LogGroup> },
}

fn yew_spans() -> std::rc::Rc<[y::CodeSpan]> {
    [
        y::CodeSpan::new(0..3, y::CodeToken::Keyword),
        y::CodeSpan::new(4..9, y::CodeToken::Class("own")),
        y::CodeSpan::new(12..13, y::CodeToken::Number),
    ]
    .into()
}

fn spans() -> Vec<l::CodeSpan> {
    vec![
        l::CodeSpan::new(0..3, l::CodeToken::Keyword),
        l::CodeSpan::new(4..9, l::CodeToken::Class("own")),
        l::CodeSpan::new(12..13, l::CodeToken::Number),
    ]
}

fn yew_marks() -> std::rc::Rc<[y::Diagnostic]> {
    [
        y::Diagnostic::new(4..9, y::Severity::Warning, "unused <price>"),
        y::Diagnostic::new(6..7, y::Severity::Error, ""),
        y::Diagnostic::new(13..13, y::Severity::Info, "add `;`"),
    ]
    .into()
}

fn marks() -> Vec<l::Diagnostic> {
    vec![
        l::Diagnostic::new(4..9, l::Severity::Warning, "unused <price>"),
        l::Diagnostic::new(6..7, l::Severity::Error, ""),
        l::Diagnostic::new(13..13, l::Severity::Info, "add `;`"),
    ]
}

same! { code_snippets:
    { <y::CodeSnippet code="a < b" /> } => { <l::CodeSnippet code="a < b" /> },
    { <y::CodeSnippet code="" /> } => { <l::CodeSnippet code="" /> },
    { <y::CodeSnippet code="let price = 1" spans={yew_spans()} marks={yew_marks()} class="mine" testid="t" /> }
        => { <l::CodeSnippet code="let price = 1" spans=spans() marks=marks() class="mine" testid="t" /> },
    { <y::CodeSnippet code="let price = 1" spans={yew_spans()} inline=true /> }
        => { <l::CodeSnippet code="let price = 1" spans=spans() inline=true /> },
}

same! { code_editors:
    { <y::CodeEditor value="" on_input={yew::Callback::noop()} /> }
        => { <l::CodeEditor value="" on_input=|_| () /> },
    { <y::CodeEditor value={"// a\nlet b = 1"} rows={8} label="Code" readonly=true
        spans={std::rc::Rc::from([y::CodeSpan::new(5..14, y::CodeToken::Name)])}
        diagnostics={std::rc::Rc::from([y::Diagnostic::new(5..8, y::Severity::Info, "i"), y::Diagnostic::new(9..10, y::Severity::Warning, "<w>")])}
        id="i" describedby="d" class="mine" testid="t" on_input={yew::Callback::noop()} /> }
        => { <l::CodeEditor value="// a\nlet b = 1" rows=8 label="Code" readonly=true
            spans=vec![l::CodeSpan::new(5..14, l::CodeToken::Name)]
            diagnostics=vec![l::Diagnostic::new(5..8, l::Severity::Info, "i"), l::Diagnostic::new(9..10, l::Severity::Warning, "<w>")]
            id="i" describedby="d" class="mine" testid="t" on_input=|_| () /> },
    { <y::CodeEditor value="let price = 1" spans={yew_spans()} diagnostics={yew_marks()} size={y::InputSize::Small}
        complete={yew::Callback::from(|_| None)} on_input={yew::Callback::noop()} /> }
        => { <l::CodeEditor value="let price = 1" spans=spans() diagnostics=marks() size=l::InputSize::Small
            complete=|_| None on_input=|_| () /> },
    { <y::Field id="f" label={html! { "L" }} error="E"><y::CodeEditor value="" on_input={yew::Callback::noop()} /></y::Field> }
        => { <l::Field id="f" label=|| "L" error="E"><l::CodeEditor value="" on_input=|_| () /></l::Field> },
}

const OLD: &str = "a\n\nc <d>\ne\nf\ng\nh\ni\nj\nk\nl\nm";
const NEW: &str = "a\n\nc & d\ne\nf\ng\nh\ni\nj\nk\nl\nm\n";

same! { text_diffs:
    { <y::TextDiff /> } => { <l::TextDiff /> },
    { <y::TextDiff old={OLD} new={NEW} context=1 label="a.rs" class="mine" testid="t" /> }
        => { <l::TextDiff old=OLD new=NEW context=1 label="a.rs" class="mine" testid="t" /> },
    { <y::TextDiff new={NEW} full=true /> } => { <l::TextDiff new=NEW full=true /> },
    { <y::TextDiff old="" /> } => { <l::TextDiff old="" /> },
    { <y::TextDiff old={"\0"} /> } => { <l::TextDiff old="\0" /> },
    { <y::TextDiff old={OLD} new={NEW} max_lines=2 /> } => { <l::TextDiff old=OLD new=NEW max_lines=2 /> },
    { <y::TextDiff old={OLD} new={NEW} max_bytes=2 /> } => { <l::TextDiff old=OLD new=NEW max_bytes=2 /> },
}

fn yew_changes() -> std::rc::Rc<[y::Change]> {
    [
        y::Change::new("a.rs", y::ChangeKind::Modified)
            .old_text(OLD)
            .new_text(NEW),
        y::Change::new("b.rs", y::ChangeKind::Renamed).from("c.rs"),
        y::Change::new("run", y::ChangeKind::Metadata)
            .detail("100644", "100755")
            .detail("a", "b"),
        y::Change::new("run", y::ChangeKind::TypeChanged),
        y::Change::new("new", y::ChangeKind::Added).new_text(""),
        y::Change::new("gone", y::ChangeKind::Removed),
    ]
    .into()
}

fn changes() -> Vec<l::Change> {
    vec![
        l::Change::new("a.rs", l::ChangeKind::Modified)
            .old_text(OLD)
            .new_text(NEW),
        l::Change::new("b.rs", l::ChangeKind::Renamed).from("c.rs"),
        l::Change::new("run", l::ChangeKind::Metadata)
            .detail("100644", "100755")
            .detail("a", "b"),
        l::Change::new("run", l::ChangeKind::TypeChanged),
        l::Change::new("new", l::ChangeKind::Added).new_text(""),
        l::Change::new("gone", l::ChangeKind::Removed),
    ]
}

same! { diff_views:
    { <y::DiffView changes={yew_changes()} context=1 label="Staged" class="mine" testid="t" /> }
        => { <l::DiffView changes=changes() context=1 label="Staged" class="mine" testid="t" /> },
    { <y::DiffView changes={std::rc::Rc::from([])} /> } => { <l::DiffView changes=Vec::new() /> },
    { <y::DiffView changes={std::rc::Rc::from([])} empty="Nothing" /> }
        => { <l::DiffView changes=Vec::new() empty="Nothing" /> },
}

/// A terminal with colours, a wide character and a prompt drawn.
macro_rules! written {
    ($krate:ident) => {{
        let handle = $krate::TerminalHandle::new(12, 3);
        handle.write("a\x1b[1;31mb\x1b[m日\r\n\x1b[2;7mfaint\x1b[m <c>");
        handle
    }};
}

same! { terminals:
    { <y::Terminal handle={written!(y)} /> } => { <l::Terminal handle=written!(l) /> },
    { <y::Terminal handle={written!(y)} title="Build" label="The build's output" class="mine" testid="t" /> }
        => { <l::Terminal handle=written!(l) title="Build" label="The build's output" class="mine" testid="t" /> },
    { <y::Terminal handle={written!(y)} title="Shell" prompt="$ " busy=true input_label="Line" /> }
        => { <l::Terminal handle=written!(l) title="Shell" prompt="$ " busy=true input_label="Line" /> },
}

const CAST: &str = "{\"version\": 2, \"width\": 12, \"height\": 2, \"title\": \"Demo\", \"theme\": \
    {\"fg\": \"#111111\", \"bg\": \"#eeeeee\", \"palette\": \
    \"#000000:#000001:#000002:#000003:#000004:#000005:#000006:#000007\"}}\n\
    [1, \"o\", \"a\\u001b[1;31mb\"]\n[92.5, \"o\", \"\\u001b[m日\"]";

fn yew_cast() -> std::rc::Rc<y::Cast> {
    std::rc::Rc::new(y::Cast::parse(CAST).unwrap())
}

fn leptos_cast() -> std::sync::Arc<l::Cast> {
    std::sync::Arc::new(l::Cast::parse(CAST).unwrap())
}

const SECOND: std::time::Duration = std::time::Duration::from_secs(1);

same! { cast_players:
    { <y::CastPlayer cast={yew_cast()} /> } => { <l::CastPlayer cast=leptos_cast() /> },
    { <y::CastPlayer cast={yew_cast()} at={SECOND} start={SECOND} idle_limit={2.0} speed={2.0} looped=true
        autoplay=true ignore_theme=true title="Given" label="Named" class="mine" testid="t" /> }
        => { <l::CastPlayer cast=leptos_cast() at=SECOND start=SECOND idle_limit=2.0 speed=2.0 looped=true
            autoplay=true ignore_theme=true title="Given" label="Named" class="mine" testid="t" /> },
    { <y::CastPlayer cast={yew_cast()} controls=false handle={y::CastPlayerHandle::new()} /> }
        => { <l::CastPlayer cast=leptos_cast() controls=false handle=l::CastPlayerHandle::new() /> },
}
