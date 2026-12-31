use leptos::prelude::*;
use sockel_leptos08::{
    Align, Button, ButtonSize, ButtonVariant, Checkbox, Cluster, Col, Columns, EmptyState,
    ErrorBox, Glyph, Icon, SortDirection, SortHeader, Table, TableCell, TableRow,
};
use sockel_yew023 as y;

use super::{Fields, Twin};
use crate::class;
use crate::pages::tables::{
    Asked, Column, HeaderShown, PARTS, Shown, Sort, TableShown, data, direction_of, sorted,
};

/// The sort a heading's press asks for, as the page keeps it.
fn sort(column: Column, next: Option<SortDirection>) -> Sort {
    let direction = match next? {
        SortDirection::Descending => y::SortDirection::Descending,
        _ => y::SortDirection::Ascending,
    };
    Some((column, direction))
}

fn chart(size: u32) -> impl IntoView {
    let parts = PARTS.map(|(part, share)| {
        view! {
            <span>{part}</span>
            <span class=class::BAR>
                <span class=class::BAR_FILL style=format!("width: {}%", share * 100 / 3)></span>
            </span>
            <span>{size * share / 6}</span>
        }
    });
    view! { <div class=class::BARS>{parts.into_iter().collect_view()}</div> }
}

pub fn table(state: ArcRwSignal<TableShown>, on_ask: Callback<Asked>) -> AnyView {
    let set = Fields::new(state);
    let direction = move |column| {
        MaybeProp::from(set.get(move |s| direction_of(s.sort, column).map(Twin::twin)))
    };
    let press = move |column| move |next| on_ask.run(Asked::Sort(sort(column, next)));
    let disabled = set.get(|s| s.disabled);
    let charted = set.get(|s| s.charted);
    let wrap = set.get(|s| s.wrap);
    let cut = set.get(|s| !s.wrap);
    let checks = set.get(|s| s.checks);
    let picked = set.get(|s| s.picked);
    let tone = set.twin(|s| s.tone);
    let parts_width = MaybeProp::from(set.get(|s| (!s.sized).then(|| "12rem".to_owned())));
    let actions_width = MaybeProp::from(set.get(|s| (!s.sized).then(|| "6rem".to_owned())));

    let head = move || {
        view! {
            <SortHeader label="Name" direction=direction(Column::Name) disabled
                on_sort=press(Column::Name) />
            <TableCell head=true>"Kind"</TableCell>
            <SortHeader label="Size" numeric=true first=SortDirection::Descending
                direction=direction(Column::Size) disabled on_sort=press(Column::Size) />
            {move || {
                charted.get().then(|| {
                    view! { <TableCell head=true width=parts_width>"Parts"</TableCell> }
                })
            }}
            <TableCell head=true hidden=true>"Actions"</TableCell>
        }
    };
    let title = move |name: String| {
        move || {
            let name = name.clone();
            if !checks.get() {
                return name.into_any();
            }
            view! {
                <Cluster nowrap=true align=Align::Top>
                    <Checkbox checked=picked label=format!("Pick {name}")
                        on_change=move |on| on_ask.run(Asked::Pick(on)) />
                    <span>{name}</span>
                </Cluster>
            }
            .into_any()
        }
    };
    let items = set.get(|s| sorted(data(s.count, s.name), s.sort));
    let rows = move || {
        let row = |(n, (name, kind, size)): (usize, (String, &'static str, u32))| {
            view! {
                <TableRow flagged=set.get(move |s| s.flagged && n == 1) tone>
                    <TableCell cut wrap title=true>{title(name)}</TableCell>
                    <TableCell cut=true>{kind}</TableCell>
                    <TableCell numeric=true>{size}</TableCell>
                    {move || {
                        charted.get().then(|| view! { <TableCell full=true>{chart(size)}</TableCell> })
                    }}
                    <TableCell actions=true width=actions_width>
                        <Button size=ButtonSize::Small>"Open"</Button>
                    </TableCell>
                </TableRow>
            }
        };
        items.get().into_iter().enumerate().map(row).collect_view()
    };
    let state = set.get(|s| match s.shown {
        Shown::Rows if s.count == 0 => Shown::Empty,
        shown => shown,
    });
    let empty = Signal::derive(move || match state.get() {
        Shown::Rows => None,
        Shown::Error => Some(ViewFn::from(|| {
            view! {
                <ErrorBox title="Could not load the rows" cause="TypeError: failed to fetch">
                    "The table is not available right now"
                </ErrorBox>
            }
        })),
        Shown::Empty => Some(ViewFn::from(|| {
            view! {
                <EmptyState compact=true title="No rows yet"
                    icon=|| view! { <Icon glyph=Glyph::Search /> } />
            }
        })),
    });
    let has_bulk = set.get(|s| s.bulk);
    let bulk = Signal::derive(move || {
        has_bulk.get().then(|| {
            ViewFn::from(move || {
                view! {
                    <span class=class::CONTROL_LABEL>
                        {move || picked.get().then_some("2 selected")}
                    </span>
                    <Button size=ButtonSize::Small variant=ButtonVariant::Danger>"Delete"</Button>
                }
            })
        })
    });
    let columns: Signal<Columns> = set.get(|s| match (s.sized, s.charted) {
        (true, true) => {
            let parts = Col::fixed("12rem");
            [Col::fill(), Col::auto(), Col::fit(), parts, Col::fit()].into()
        }
        (true, false) => [Col::fill(), Col::auto(), Col::fit(), Col::fit()].into(),
        (false, true) => 5.into(),
        (false, false) => 4.into(),
    });
    view! {
        <Table head columns fixed=set.get(|s| s.fixed) sticky=set.get(|s| s.sticky)
            cards=set.get(|s| s.cards) foot=set.get(|s| s.foot) stacked=set.get(|s| s.stacked)
            top=set.get(|s| s.top) framed=set.get(|s| s.framed) bulk
            bulk_active=set.get(|s| s.bulk && s.picked) empty label="Items">
            {rows}
        </Table>
    }
    .into_any()
}

pub fn sort_header(state: ArcRwSignal<HeaderShown>, on_sort: Callback<Sort>) -> AnyView {
    let set = Fields::new(state);
    let direction = move |column| {
        MaybeProp::from(set.get(move |s| direction_of(s.sort, column).map(Twin::twin)))
    };
    let press = move |column| move |next| on_sort.run(sort(column, next));
    let disabled = set.get(|s| s.disabled);
    let head = move || {
        view! {
            <SortHeader label=set.get(|s| s.label.clone()) numeric=set.get(|s| s.numeric)
                first=set.twin(|s| s.first) disabled direction=direction(Column::Name)
                on_sort=press(Column::Name) />
            <SortHeader label="Size" numeric=true disabled direction=direction(Column::Size)
                on_sort=press(Column::Size) />
        }
    };
    view! {
        <Table head columns=2 fixed=true label="Sort headings">
            <TableRow>
                <TableCell cut=true>"Item 1"</TableCell>
                <TableCell numeric=true>"1024"</TableCell>
            </TableRow>
        </Table>
    }
    .into_any()
}
