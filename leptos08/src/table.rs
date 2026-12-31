//! Table, TableRow and TableCell (`style/_table.scss`).

use std::sync::Arc;

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::Tone;
use crate::class;
use crate::props::{get, live, own, text};
use crate::testid::ATTR;

/// How a [`Table`]'s column is sized, one of its [`Columns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Col(Size);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Size {
    Fill(Option<String>),
    Auto,
    Fit,
    Fixed(String),
}

impl Col {
    /// Takes the free space, shared with the other `fill` columns.
    pub fn fill() -> Self {
        Self(Size::Fill(None))
    }

    /// Takes the free space, but never narrower than `min` (a CSS length).
    pub fn fill_min(min: impl Into<String>) -> Self {
        Self(Size::Fill(Some(min.into())))
    }

    /// Sized by its content, giving room when the table is narrow. In a
    /// `fixed` table, an equal share of the free space instead.
    pub fn auto() -> Self {
        Self(Size::Auto)
    }

    /// Hugs its content (actions, figures, dates).
    pub fn fit() -> Self {
        Self(Size::Fit)
    }

    /// Exactly `width` (a CSS length).
    pub fn fixed(width: impl Into<String>) -> Self {
        Self(Size::Fixed(width.into()))
    }

    fn track(&self, fixed: bool) -> String {
        match &self.0 {
            Size::Fill(min) => format!("minmax({}, 1fr)", min.as_deref().unwrap_or("0")),
            Size::Auto if fixed => "minmax(0, 1fr)".to_owned(),
            Size::Auto => "auto".to_owned(),
            Size::Fit => "max-content".to_owned(),
            Size::Fixed(width) => width.to_string(),
        }
    }
}

/// A [`Table`]'s columns: a count (`columns=3`), which keeps the table's own
/// layout, or their sizes (`columns=[Col::fill(), Col::fit()]`), which lay
/// the table out as a grid of them from the phone breakpoint up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Columns(Kind);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Count(usize),
    Sized(Arc<[Col]>),
}

impl Columns {
    /// How many columns there are.
    pub fn len(&self) -> usize {
        match &self.0 {
            Kind::Count(n) => *n,
            Kind::Sized(cols) => cols.len(),
        }
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The `grid-template-columns` of sized columns; none for a count.
    pub fn template(&self, fixed: bool) -> Option<String> {
        let Kind::Sized(cols) = &self.0 else {
            return None;
        };

        let tracks: Vec<String> = cols.iter().map(|c| c.track(fixed)).collect();
        Some(tracks.join(" "))
    }
}

impl Default for Columns {
    fn default() -> Self {
        Self(Kind::Count(1))
    }
}

impl From<usize> for Columns {
    fn from(n: usize) -> Self {
        Self(Kind::Count(n))
    }
}

impl From<Vec<Col>> for Columns {
    fn from(cols: Vec<Col>) -> Self {
        Self(Kind::Sized(cols.into()))
    }
}

impl From<&[Col]> for Columns {
    fn from(cols: &[Col]) -> Self {
        Self(Kind::Sized(cols.into()))
    }
}

impl<const N: usize> From<[Col; N]> for Columns {
    fn from(cols: [Col; N]) -> Self {
        Self(Kind::Sized(Arc::from(cols)))
    }
}

/// A [`Table`]'s `columns`: [`Columns`] or anything they are made from, or a
/// signal of them.
#[derive(Clone, Copy, Debug, Default)]
pub struct ColumnsProp {
    columns: Signal<Columns>,
}

impl<T: Into<Columns>> From<T> for ColumnsProp {
    fn from(columns: T) -> Self {
        Self {
            columns: Signal::stored(columns.into()),
        }
    }
}

impl From<Signal<Columns>> for ColumnsProp {
    fn from(columns: Signal<Columns>) -> Self {
        Self { columns }
    }
}

/// A table's classes: `fixed` for columns sized by the first row.
pub fn table(fixed: bool) -> String {
    classes!(class::TABLE, fixed.then_some(class::FIXED))
}

class_options! {
    /// A [`Table`]'s `<table>` element, for markup that is not a [`Table`]: its
    /// classes (`fixed`, `grid` for sized columns, and `cards`, `foot`,
    /// `stacked` and `top`) and, with sized columns, its style.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct TableBox {
        pub columns: Columns,
        pub fixed: bool,
        pub cards: bool,
        pub foot: bool,
        pub top: bool,
        pub stacked: bool,
    }
}

impl TableBox {
    pub fn classes(&self) -> String {
        classes!(
            table(self.fixed),
            self.template().is_some().then_some(class::GRID),
            self.cards.then_some(class::CARDS),
            self.foot.then_some(class::FOOT),
            self.top.then_some(class::TOP),
            self.stacked.then_some(class::STACKED)
        )
    }

    /// Its style with sized columns: their `--table-columns`.
    pub fn style(&self) -> Option<String> {
        self.template()
            .map(|template| format!("--table-columns: {template}"))
    }

    fn template(&self) -> Option<String> {
        self.columns.template(self.fixed)
    }
}

/// A table frame's classes: `framed` draws it as a card.
pub fn table_frame(framed: bool) -> String {
    classes!(class::TABLE_FRAME, framed.then_some(class::FRAMED))
}

/// A table wrap's classes: a scroll area, `sticky` capped in height.
pub fn table_wrap(sticky: bool) -> String {
    classes!(class::TABLE_WRAP, sticky.then_some(class::STICKY))
}

/// A bulk bar's classes: `idle` while hidden.
pub fn table_bulk(idle: bool) -> String {
    classes!(class::TABLE_BULK, idle.then_some(class::IDLE))
}

/// A table in a scroll area that keeps its scrollbar's room, with a bulk
/// actions slot reserved above it. Rows are at least `--control-height`
/// high and every line is a reserved border, so hover, the bulk bar and
/// sorting move no row; `fixed` also keeps the columns.
#[component]
pub fn Table(
    /// The heading cells ([`TableCell`] with `head`, or a [`SortHeader`](crate::SortHeader)).
    #[prop(into)]
    head: ViewFn,
    /// The columns: how many, for the empty row to span, or how each is
    /// sized ([`Col`]), which lays the table out as a grid of them.
    #[prop(into, optional)]
    columns: ColumnsProp,
    /// Sizes the columns by the first row alone, so cells are cut (`cut`)
    /// instead of widening a column as data arrives or a sort changes. With
    /// sized columns, an `auto` column takes an equal share of the free space.
    #[prop(into, optional)]
    fixed: Signal<bool>,
    /// Holds the head while the rows scroll, past `--table-max-height`.
    #[prop(into, optional)]
    sticky: Signal<bool>,
    /// Below the phone breakpoint a row is a card: the head is for a screen
    /// reader only, the first cell on a line of its own (with the `actions`
    /// cell at its end, if any), empty cells gone.
    #[prop(into, optional)]
    cards: Signal<bool>,
    /// With `cards`, the `actions` cell goes on a line under the row instead.
    #[prop(into, optional)]
    foot: Signal<bool>,
    /// With `cards`, each cell after the first is a field, its label over its
    /// value, two to a line (a `full` one has its own).
    #[prop(into, optional)]
    stacked: Signal<bool>,
    /// Tops the cells, for rows whose text runs on: each first line sits
    /// where a centred single line would, and a `Checkbox` and the actions'
    /// small buttons line up with it.
    #[prop(into, optional)]
    top: Signal<bool>,
    /// Draws the table as a card: bordered, rounded and raised on the
    /// surface, a faint band behind the headings, the last row's line the
    /// frame's own.
    #[prop(into, optional)]
    framed: Signal<bool>,
    /// The bulk actions above the table. Given, its room is always kept.
    #[prop(into, optional)]
    bulk: MaybeProp<ViewFn>,
    /// Shows the bulk actions; otherwise they are hidden and keep their room.
    #[prop(into, optional)]
    bulk_active: Signal<bool>,
    /// Stands in the rows' place while it is set: an empty state (compact)
    /// or an error.
    #[prop(into, optional)]
    empty: MaybeProp<ViewFn>,
    /// The table's name for a screen reader.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The rows ([`TableRow`]s).
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let columns = columns.columns;
    let options = Memo::new(move |_| {
        TableBox::default()
            .columns(get(columns))
            .fixed(get(fixed))
            .cards(get(cards))
            .foot(get(foot))
            .top(get(top))
            .stacked(get(stacked))
    });
    let slot = |slot: MaybeProp<ViewFn>| move || own(slot).map(|view| view.run());
    let no_rows = Memo::new(move |_| own(empty).is_some());
    let rows = move || {
        if !no_rows.get() {
            return children.as_ref().map(|children| children()).into_any();
        }
        view! {
            <tr role="row">
                <td role="cell" colspan=move || get(columns).len().to_string()
                    class=class::TABLE_EMPTY>
                    {slot(empty)}
                </td>
            </tr>
        }
        .into_any()
    };
    let has_bulk = Memo::new(move |_| own(bulk).is_some());
    let bulk = move || {
        has_bulk.get().then(|| {
            view! {
                <div class=move || table_bulk(!get(bulk_active)) role="status">{slot(bulk)}</div>
            }
        })
    };
    view! {
        <div class=move || classes!(table_frame(get(framed)), own(class)) {..custom_attribute(ATTR, text(testid))}>
            {bulk}
            <div class=move || table_wrap(get(sticky))>
                <table class=move || options.with(TableBox::classes)
                    style=move || options.with(TableBox::style) role="table" aria-label=text(label)>
                    <thead role="rowgroup"><tr role="row">{live(head)}</tr></thead>
                    <tbody role="rowgroup">{rows}</tbody>
                </table>
            </div>
        </div>
    }
}

class_options! {
    /// A [`TableRow`]'s classes, for markup that is not one: `flagged`, and
    /// with it its `tone`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct TableRowBox {
        pub flagged: bool,
        pub tone: Tone,
    }
}

impl TableRowBox {
    pub fn classes(&self) -> String {
        classes!(
            class::TABLE_ROW,
            self.flagged.then_some(class::FLAGGED),
            self.tone.class().filter(|_| self.flagged)
        )
    }
}

/// A table row, tinted on hover and focus.
#[component]
pub fn TableRow(
    /// Marks the row's start edge, in the danger colour unless it has a `tone`.
    #[prop(into, optional)]
    flagged: Signal<bool>,
    /// The `flagged` edge's tone: accent, success or warning. Any other is
    /// the danger colour.
    #[prop(into, optional)]
    tone: Signal<Tone>,
    /// What the row stands for (`data-value`), for a test or script to find it by.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The row's [`TableCell`]s.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = TableRowBox::default().flagged(get(flagged)).tone(get(tone));
        classes!(options.classes(), own(class))
    };
    view! {
        <tr role="row" class={classes} data-value=text(value) {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
        </tr>
    }
}

class_options! {
    /// A [`TableCell`]'s classes, for markup that is not one: a heading's or a
    /// cell's, `numeric`, `cut`, `wrap`, `title`, `actions` and `full`. Not
    /// `hidden`, which is not on the cell: wrap its content in a span of
    /// `sockel-visually-hidden` instead.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct TableCellBox {
        pub head: bool,
        pub numeric: bool,
        pub cut: bool,
        pub wrap: bool,
        pub title: bool,
        pub actions: bool,
        pub full: bool,
    }
}

impl TableCellBox {
    pub fn classes(&self) -> String {
        classes!(
            if self.head {
                class::TABLE_HEAD_CELL
            } else {
                class::TABLE_CELL
            },
            self.numeric.then_some(class::NUMERIC),
            self.cut.then_some(class::TRUNCATE),
            self.wrap.then_some(class::WRAP),
            self.title.then_some(class::TITLE),
            self.actions.then_some(class::ACTIONS),
            self.full.then_some(class::FULL)
        )
    }
}

/// A cell of a row, or a heading (`head`) of the table's head.
#[component]
pub fn TableCell(
    /// A heading cell (`th`).
    #[prop(optional)]
    head: bool,
    /// Figures of one width, to the end.
    #[prop(into, optional)]
    numeric: Signal<bool>,
    /// Wraps its text, with room for it.
    #[prop(into, optional)]
    wrap: Signal<bool>,
    /// A row's heading, in bold: a card's first line (with `cards`).
    #[prop(into, optional)]
    title: Signal<bool>,
    /// A row's actions, to the end; at the end of a card's first line (`cards`).
    #[prop(into, optional)]
    actions: Signal<bool>,
    /// Takes its card's whole line (with `cards`), as a chart needs.
    #[prop(into, optional)]
    full: Signal<bool>,
    /// Its content for a screen reader only, as an actions column's heading
    /// needs: the cell keeps its box, so its row still spans the column, and
    /// its children go in a visually hidden span.
    #[prop(optional)]
    hidden: bool,
    /// The cells it spans (a span of grid columns, with sized columns).
    #[prop(into, optional)]
    colspan: MaybeProp<usize>,
    /// What a heading heads (`col` by default). Given on a cell that is not a
    /// `head`, it is a row's heading: a `th` with a cell's look (`row`,
    /// `colgroup`).
    #[prop(into, optional)]
    scope: Option<String>,
    /// One line, cut with an ellipsis; only holds a width in a `fixed` table.
    #[prop(into, optional)]
    cut: Signal<bool>,
    /// The column's width (any CSS length), for a `fixed` table's first row.
    /// With sized columns, size the column with [`Col::fixed`] instead.
    #[prop(into, optional)]
    width: MaybeProp<String>,
    /// Its tooltip, shown by `DataTips` (`data-tip`).
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = TableCellBox::default()
            .head(head)
            .numeric(get(numeric))
            .cut(get(cut))
            .wrap(get(wrap))
            .title(get(title))
            .actions(get(actions))
            .full(get(full));
        classes!(options.classes(), own(class))
    };
    let style = move || cell_style(own(width).as_deref(), own(colspan));
    let span = move || own(colspan).map(|n| n.to_string());
    let children = children.map(|children| children());
    // Hidden content, never a hidden cell: a cell must not leave its row.
    let content = if hidden {
        view! { <span class=class::VISUALLY_HIDDEN>{children}</span> }.into_any()
    } else {
        children.into_any()
    };
    let testid = custom_attribute(ATTR, text(testid));
    match scope.or_else(|| head.then(|| "col".to_owned())) {
        Some(scope) => {
            let role = header_role(&scope);
            view! {
                <th class={classes} style={style} scope=scope role=role colspan={span}
                    data-tip=text(tip) {..testid}>
                    {content}
                </th>
            }
            .into_any()
        }
        None => view! {
            <td class={classes} style={style} role="cell" colspan={span} data-tip=text(tip)
                {..testid}>
                {content}
            </td>
        }
        .into_any(),
    }
}

/// A heading's role by its scope, explicit since a grid table's cells may
/// lose their table semantics.
fn header_role(scope: &str) -> &'static str {
    match scope {
        "row" | "rowgroup" => "rowheader",
        _ => "columnheader",
    }
}

/// A cell's style: its `width`, and its `colspan` as a span of grid columns
/// (which a table that is not a grid ignores).
fn cell_style(width: Option<&str>, colspan: Option<usize>) -> Option<String> {
    let width = width.map(|w| format!("width: {w}"));
    let span = colspan.map(|n| format!("grid-column: span {n}"));

    match (width, span) {
        (Some(width), Some(span)) => Some(format!("{width}; {span}")),
        (width, span) => width.or(span),
    }
}
