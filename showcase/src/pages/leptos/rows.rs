use leptos::prelude::*;
use sockel_leptos08::{
    ActionRow, Button, ButtonSize, ButtonVariant, Card, CardGrid, Checkbox, EmptyState, ErrorBox,
    Glyph, Icon, Inset, PickRow, PickRowProps, RowList, RowListItem, RowListItemProps,
    SelectionBar,
};

use super::Fields;
use crate::controls::Text;
use crate::pages::rows::{ActionsShown, BarShown, GridShown, PickShown, RowsShown, Shown};

fn small(label: String, variant: ButtonVariant) -> impl IntoView {
    view! { <Button size=ButtonSize::Small variant>{label}</Button> }
}

fn words(text: Text, short: &str) -> ViewFn {
    let text = text.of(short);
    ViewFn::from(move || text.clone())
}

fn detail(text: Text, short: &str) -> Option<ViewFn> {
    (text != Text::Empty).then(|| words(text, short))
}

pub fn row_list(state: ArcRwSignal<RowsShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let divided = set.get(|s| s.divided);
    let boxed = set.get(|s| s.boxed);
    let top = set.get(|s| s.top);
    let actions = set.get(|s| s.actions);
    let overlay = set.get(|s| s.overlay);
    let shown = set.get(|s| (s.shown, s.count, s.name, s.detail));
    let end = move || {
        actions.get().then(|| {
            view! {
                <ActionRow overlay nowrap=true>
                    {small("Edit".to_owned(), ButtonVariant::Secondary)}
                    {small("Delete".to_owned(), ButtonVariant::Danger)}
                </ActionRow>
            }
        })
    };
    let body = move || match shown.get() {
        (Shown::Rows, count @ 1.., name, text) => (1..=count)
            .map(|n| {
                let mut row = RowListItemProps::builder()
                    .name(words(name, &format!("Row {n}")))
                    .top(top)
                    .children(ToChildren::to_children(move || end))
                    .build();
                row.detail = detail(text, "Updated today");
                RowListItem(row)
            })
            .collect_view()
            .into_any(),
        (Shown::Error, ..) => view! {
            <ErrorBox title="Could not load the rows" cause="TypeError: failed to fetch">
                "The list is not available right now"
            </ErrorBox>
        }
        .into_any(),
        _ => view! {
            <li>
                <EmptyState compact=true title="No rows yet"
                    icon=|| view! { <Icon glyph=Glyph::Search /> } />
            </li>
        }
        .into_any(),
    };
    view! { <RowList divided boxed>{body}</RowList> }.into_any()
}

pub fn pick_rows(state: ArcRwSignal<PickShown>, on_pick: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let disabled = set.get(|s| s.disabled);
    let trailing = set.get(|s| s.trailing);
    let shown = set.get(|s| (s.name, s.detail, s.mark));
    let rows = move || {
        let (name, text, mark) = shown.get();
        (0..3)
            .map(|n| {
                let end = move || {
                    trailing
                        .get()
                        .then(|| view! { <Icon glyph=Glyph::ChevronRight /> })
                };
                let mut row = PickRowProps::builder()
                    .name(words(name, &format!("Choice {}", n + 1)))
                    .current(set.get(move |s| s.current == Some(n)))
                    .disabled(disabled)
                    .on_click(move |_| on_pick.run(n))
                    .children(ToChildren::to_children(move || end))
                    .build();
                row.detail = detail(text, "Details");
                row.mark = mark.then(|| ViewFn::from(|| view! { <Icon glyph=Glyph::Plus /> }));
                PickRow(row)
            })
            .collect_view()
    };
    view! { <Card inset=Inset::Flush>{rows}</Card> }.into_any()
}

pub fn selection_bar(state: ArcRwSignal<BarShown>, on_picked: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let count = set.get(|s| s.picked);
    let rows = (0..5)
        .map(|n| {
            let on_change = move |on| {
                let picked = count.get_untracked();
                on_picked.run(if on {
                    picked + 1
                } else {
                    picked.saturating_sub(1)
                });
            };
            view! {
                <RowListItem name=words(Text::Short, &format!("Row {}", n + 1))>
                    <Checkbox checked=set.get(move |s| n < s.picked) on_change
                        label=format!("Pick row {}", n + 1) />
                </RowListItem>
            }
        })
        .collect_view();
    let disabled = set.get(|s| s.disabled);
    view! {
        <RowList divided=true boxed=true>{rows}</RowList>
        <SelectionBar count label=set.get(|s| s.label.clone()) inset=set.get(|s| s.inset)
            sticky=set.get(|s| s.sticky) idle=set.get(|s| s.shown_idle.then_some(false))>
            <Button size=ButtonSize::Small busy=set.get(|s| s.busy) disabled>"Move"</Button>
            <Button size=ButtonSize::Small variant=ButtonVariant::Danger disabled>"Delete"</Button>
        </SelectionBar>
    }
    .into_any()
}

pub fn action_row(state: ArcRwSignal<ActionsShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let shown = set.get(|s| (s.count, s.text));
    let buttons = move || {
        let (count, text) = shown.get();
        (1..=count)
            .map(|n| small(text.of(&format!("Action {n}")), ButtonVariant::Secondary))
            .collect_view()
    };
    view! {
        <RowList divided=true boxed=true>
            <RowListItem name=|| "A row with actions">
                <ActionRow overlay=set.get(|s| s.overlay) nowrap=set.get(|s| s.nowrap)>
                    {buttons}
                </ActionRow>
            </RowListItem>
            <RowListItem name=|| "Another row" />
        </RowList>
    }
    .into_any()
}

pub fn card_grid(state: ArcRwSignal<GridShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let shown = set.get(|s| (s.count, s.text, s.mixed));
    let cards = move || {
        let (count, text, mixed) = shown.get();
        (1..=count)
            .map(|n| {
                let mut body = text.of(&format!("Card {n}"));
                if mixed && n % 2 == 0 {
                    body.push_str(" and a second line of text");
                }
                view! { <Card tag="li" inset=Inset::Compact>{body}</Card> }
            })
            .collect_view()
    };
    view! {
        <CardGrid size=set.twin(|s| s.size)>{cards}</CardGrid>
        {move || (shown.get().0 == 0).then(|| view! { <EmptyState title="No cards yet" /> })}
    }
    .into_any()
}
