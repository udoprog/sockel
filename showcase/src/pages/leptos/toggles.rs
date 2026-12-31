use leptos::prelude::*;
use sockel_leptos08::{
    Avatar, Checkbox, Chip, ChipList, ChipProps, ChipToggle, Choice, ChoiceOption, Cluster, Gap,
    Glyph, Icon, OptionCard, Stack, TabItem, Table, TableCell, TableRow, Tabs,
};

use super::{Fields, Twin};
use crate::pages::toggles::{
    CARDS, CHECKBOX_TIP, CardsShown, CheckboxShown, ChipShown, ChipsShown, ChoiceShown, Content,
    Form, Lead, Mark, Place, option_labels,
};

pub fn checkbox(state: ArcRwSignal<CheckboxShown>, on_change: Callback<bool>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text.clone());
    let label = set.get(|s| s.text.is_empty().then(|| "Subscribe".to_owned()));
    let tip = set.get(|s| s.tip.then(|| CHECKBOX_TIP.to_owned()));
    let checked = set.get(|s| s.mark == Mark::On);
    let indeterminate = set.get(|s| s.mark == Mark::Mixed);
    let (disabled, invalid) = (set.get(|s| s.disabled), set.get(|s| s.invalid));
    let own = set.get(|s| s.own);
    let words = move || text.get();
    (move || {
        if own.get() {
            let mark = || {
                view! {
                    <svg viewBox="0 0 16 16" width="16" height="16" fill="currentColor">
                        <path d="M8 3l5 5-5 5-5-5z" />
                    </svg>
                }
            };
            view! {
                <Checkbox checked indeterminate disabled invalid mark on_change tip label>
                    {words}
                </Checkbox>
            }
            .into_any()
        } else {
            view! {
                <Checkbox checked indeterminate disabled invalid on_change tip label>
                    {words}
                </Checkbox>
            }
            .into_any()
        }
    })
    .into_any()
}

fn options(content: Content) -> Vec<ChoiceOption> {
    let glyphs = [Glyph::Plus, Glyph::Search, Glyph::Close];
    let labels = option_labels(content).into_iter().zip(glyphs).enumerate();
    let options = labels.map(|(i, (label, glyph))| {
        let option = ChoiceOption::new(format!("option-{i}"), label);
        let icon = move || view! { <Icon glyph /> };
        match content {
            Content::Icons => option.icon(icon),
            Content::IconOnly => option.icon_only(icon),
            Content::Disabled => option.disabled(i == 1),
            _ => option,
        }
    });
    options.collect()
}

pub fn choice(state: ArcRwSignal<ChoiceShown>, on_select: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let content = set.get(|s| s.content);
    let options = Signal::derive(move || options(content.get()));
    let on_change = move |value: String| {
        let at = value.strip_prefix("option-").and_then(|n| n.parse().ok());
        if let Some(at) = at {
            on_select.run(at);
        }
    };
    view! {
        <Choice value=set.get(|s| Some(format!("option-{}", s.selected))) options label="Range"
            fit=set.twin(|s| s.fit) small=set.get(|s| s.small) invalid=set.get(|s| s.invalid)
            disabled=set.get(|s| s.disabled) on_change />
    }
    .into_any()
}

pub fn chips(state: ArcRwSignal<ChipsShown>, on_toggle: Callback<(usize, bool)>) -> AnyView {
    let set = Fields::new(state);
    let shown = set.get(|s| s.on.len());
    let text = set.get(|s| s.text);
    let count = set.get(|s| s.count);
    let disabled = set.get(|s| s.disabled);
    let chip = move |n: usize| {
        let on = set.get(move |s| s.on.get(n).copied().unwrap_or_default());
        view! {
            <ChipToggle on count disabled on_toggle=move |on| on_toggle.run((n, on))>
                {move || text.get().of(&format!("Filter {}", n + 1))}
            </ChipToggle>
        }
    };
    view! {
        <ChipList label="Filters">
            {move || (0..shown.get()).map(chip).collect_view()}
        </ChipList>
    }
    .into_any()
}

pub fn chip(state: ArcRwSignal<ChipShown>, on_remove: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text.clone());
    let shape = set.get(|s| (s.form, s.lead, s.removable, s.trim));
    let place = set.get(|s| s.place);
    let chip = move || {
        let (form, lead, removable, trim) = shape.get();
        let words = move || text.get();
        let mut props = ChipProps::builder()
            .trim(trim)
            .children(ToChildren::to_children(move || words))
            .build();
        match form {
            Form::Item if removable => {
                props.on_remove = Some(Callback::new(move |_| on_remove.run(())));
            }
            Form::Item => {}
            Form::Link => props.href = Some(Signal::stored("#chip-item".to_owned())),
            Form::Button => props.on_click = Some(Callback::new(|_| ())),
        }
        match lead {
            Lead::None => {}
            Lead::Media => {
                props.media = Some((|| view! { <Avatar name="Ada Lovelace" /> }).into());
            }
            Lead::Icon => {
                props.icon = Some((|| view! { <Icon glyph=Glyph::Search /> }).into());
            }
        }
        Chip(props)
    };
    (move || match place.get() {
        Place::List => view! { <ChipList label="People">{chip}</ChipList> }.into_any(),
        Place::Table => {
            let head = || {
                view! {
                    <TableCell head=true>"Name"</TableCell>
                    <TableCell head=true>"Author"</TableCell>
                    <TableCell head=true>"Status"</TableCell>
                }
            };
            view! {
                <Table columns=3 cards=true head>
                    <TableRow>
                        <TableCell title=true>"Notes on the engine"</TableCell>
                        <TableCell>{chip}</TableCell>
                        <TableCell>"Draft"</TableCell>
                    </TableRow>
                </Table>
            }
            .into_any()
        }
    })
    .into_any()
}

pub fn option_cards(state: ArcRwSignal<CardsShown>, on: Callback<(usize, bool)>) -> AnyView {
    let set = Fields::new(state);
    let kind = set.get(|s| s.kind.twin());
    let (disabled, invalid) = (set.get(|s| s.disabled), set.get(|s| s.invalid));
    let card = move |(i, &(label, description)): (usize, &'static (&'static str, &'static str))| {
        let checked = set.get(move |s| s.checked.get(i).copied().unwrap_or_default());
        let description = set.get(move |s| {
            let description = s.text.of(description);
            (!description.is_empty()).then_some(description)
        });
        view! {
            <OptionCard kind=kind.get() value=label checked label description disabled invalid
                on_change=move |checked| on.run((i, checked)) />
        }
    };
    view! {
        <Stack>{move || CARDS.iter().enumerate().map(card).collect_view()}</Stack>
    }
    .into_any()
}

/// Tabs `segmented` beside a Choice and a Choice of `multiple`.
pub fn segmented(theme: ArcRwSignal<&'static str>, _: Callback<()>) -> AnyView {
    let theme = theme.get_untracked();
    let tab = RwSignal::new("profile".to_owned());
    let pick = RwSignal::new("nearest".to_owned());
    let mode = RwSignal::new("write".to_owned());
    let marks = RwSignal::new(vec!["bold".to_owned()]);
    let on_mark = move |value: String| {
        marks.update(|marks| match marks.iter().position(|mark| *mark == value) {
            Some(at) => {
                marks.remove(at);
            }
            None => marks.push(value),
        });
    };
    let tabs = vec![
        TabItem::new("profile", "Profile"),
        TabItem::new("web", "Web"),
        TabItem::new("history", "History"),
    ];
    let steps = vec![
        ChoiceOption::new("nearest", "Nearest"),
        ChoiceOption::new("two", "Two steps"),
    ];
    let modes = vec![
        ChoiceOption::new("write", "Write"),
        ChoiceOption::new("preview", "Preview"),
    ];
    let styles = vec![
        ChoiceOption::new("bold", "Bold"),
        ChoiceOption::new("italic", "Italic"),
        ChoiceOption::new("code", "Code"),
    ];
    view! {
        <Cluster gap=Gap::Medium>
            <Tabs label=format!("Segmented tabs, {theme}") tabs segmented=true value=tab
                on_change=move |next| tab.set(next) />
            <Choice label=format!("Neighbours, {theme}") options=steps value=pick
                on_change=move |next| pick.set(next) />
            <Choice label=format!("Editor, {theme}") options=modes small=true value=mode
                on_change=move |next| mode.set(next) />
            <Choice label=format!("Marks, {theme}") options=styles multiple=true values=marks
                on_change=on_mark />
        </Cluster>
    }
    .into_any()
}
