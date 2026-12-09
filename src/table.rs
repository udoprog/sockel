//! Table, TableRow and TableCell (`style/_table.scss`).

use std::rc::Rc;

use crate::badge::Tone;
use crate::class;
use crate::testid::with_testid;
use yew::html::IntoPropValue;
use yew::prelude::*;

/// How a [`Table`]'s column is sized, one of its [`Columns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Col(Size);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Size {
    Fill(Option<AttrValue>),
    Auto,
    Fit,
    Fixed(AttrValue),
}

impl Col {
    /// Takes the free space, shared with the other `fill` columns.
    pub fn fill() -> Self {
        Self(Size::Fill(None))
    }

    /// Takes the free space, but never narrower than `min` (a CSS length).
    pub fn fill_min(min: impl Into<AttrValue>) -> Self {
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
    pub fn fixed(width: impl Into<AttrValue>) -> Self {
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
/// layout, or their sizes (`columns={[Col::fill(), Col::fit()]}`), which lay
/// the table out as a grid of them from the phone breakpoint up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Columns(Kind);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Count(usize),
    Sized(Rc<[Col]>),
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
        Self(Kind::Sized(Rc::from(cols)))
    }
}

impl IntoPropValue<Columns> for usize {
    fn into_prop_value(self) -> Columns {
        self.into()
    }
}

impl IntoPropValue<Columns> for Vec<Col> {
    fn into_prop_value(self) -> Columns {
        self.into()
    }
}

impl IntoPropValue<Columns> for &[Col] {
    fn into_prop_value(self) -> Columns {
        self.into()
    }
}

impl<const N: usize> IntoPropValue<Columns> for [Col; N] {
    fn into_prop_value(self) -> Columns {
        self.into()
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct TableProps {
    /// The heading cells ([`TableCell`] with `head`, or a [`SortHeader`](crate::SortHeader)).
    pub head: Html,
    /// The columns: how many, for the empty row to span, or how each is
    /// sized ([`Col`]), which lays the table out as a grid of them.
    #[prop_or_default]
    pub columns: Columns,
    /// Sizes the columns by the first row alone, so cells are cut (`cut`)
    /// instead of widening a column as data arrives or a sort changes. With
    /// sized columns, an `auto` column takes an equal share of the free space.
    #[prop_or_default]
    pub fixed: bool,
    /// Holds the head while the rows scroll, past `--table-max-height`.
    #[prop_or_default]
    pub sticky: bool,
    /// Below the phone breakpoint a row is a card: the head is for a screen
    /// reader only, the first cell on a line of its own (with the `actions`
    /// cell at its end, if any), empty cells gone.
    #[prop_or_default]
    pub cards: bool,
    /// With `cards`, the `actions` cell goes on a line under the row instead.
    #[prop_or_default]
    pub foot: bool,
    /// With `cards`, each cell after the first is a field, its label over its
    /// value, two to a line (a `full` one has its own).
    #[prop_or_default]
    pub stacked: bool,
    /// Tops the cells, for rows whose text runs on: each first line sits
    /// where a centred single line would, and a [`Checkbox`](crate::Checkbox)
    /// and the actions' small buttons line up with it.
    #[prop_or_default]
    pub top: bool,
    /// Draws the table as a card: bordered, rounded and raised on the
    /// surface, a faint band behind the headings, the last row's line the
    /// frame's own.
    #[prop_or_default]
    pub framed: bool,
    /// The bulk actions above the table. Given, its room is always kept.
    #[prop_or_default]
    pub bulk: Option<Html>,
    /// Shows the bulk actions; otherwise they are hidden and keep their room.
    #[prop_or_default]
    pub bulk_active: bool,
    /// Stands in the rows' place: an empty state (compact) or an error.
    #[prop_or_default]
    pub empty: Option<Html>,
    /// The table's name for a screen reader.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The rows ([`TableRow`]s).
    #[prop_or_default]
    pub children: Html,
}

/// A table's classes: `fixed` for columns sized by the first row.
pub fn table(fixed: bool) -> Classes {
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
    pub fn classes(&self) -> Classes {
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

impl TableProps {
    fn options(&self) -> TableBox {
        TableBox::default()
            .columns(self.columns.clone())
            .fixed(self.fixed)
            .cards(self.cards)
            .foot(self.foot)
            .top(self.top)
            .stacked(self.stacked)
    }
}

/// A table frame's classes: `framed` draws it as a card.
pub fn table_frame(framed: bool) -> Classes {
    classes!(class::TABLE_FRAME, framed.then_some(class::FRAMED))
}

/// A table wrap's classes: a scroll area, `sticky` capped in height.
pub fn table_wrap(sticky: bool) -> Classes {
    classes!(class::TABLE_WRAP, sticky.then_some(class::STICKY))
}

/// A bulk bar's classes: `idle` while hidden.
pub fn table_bulk(idle: bool) -> Classes {
    classes!(class::TABLE_BULK, idle.then_some(class::IDLE))
}

/// A table in a scroll area that keeps its scrollbar's room, with a bulk
/// actions slot reserved above it. Rows are at least `--control-height`
/// high and every line is a reserved border, so hover, the bulk bar and
/// sorting move no row; `fixed` also keeps the columns.
#[function_component]
pub fn Table(props: &TableProps) -> Html {
    let rows = match &props.empty {
        Some(empty) => html! {
            <tr role="row"><td role="cell" colspan={props.columns.len().to_string()} class={class::TABLE_EMPTY}>{ empty.clone() }</td></tr>
        },
        None => props.children.clone(),
    };

    with_testid(
        html! {
            <div class={classes!(table_frame(props.framed), props.class.clone())}>
                if let Some(bulk) = &props.bulk {
                    <div class={table_bulk(!props.bulk_active)} role="status">{ bulk.clone() }</div>
                }
                <div class={table_wrap(props.sticky)}>
                    <table class={props.options().classes()} style={props.options().style()}
                        role="table" aria-label={props.label.clone()}>
                        <thead role="rowgroup"><tr role="row">{ props.head.clone() }</tr></thead>
                        <tbody role="rowgroup">{ rows }</tbody>
                    </table>
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct TableRowProps {
    /// Marks the row's start edge, in the danger colour unless it has a `tone`.
    #[prop_or_default]
    pub flagged: bool,
    /// The `flagged` edge's tone: accent, success or warning. Any other is
    /// the danger colour.
    #[prop_or_default]
    pub tone: Tone,
    /// What the row stands for (`data-value`), for a test or script to find it by.
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The row's [`TableCell`]s.
    #[prop_or_default]
    pub children: Html,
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
    pub fn classes(&self) -> Classes {
        classes!(
            class::TABLE_ROW,
            self.flagged.then_some(class::FLAGGED),
            self.tone.class().filter(|_| self.flagged)
        )
    }
}

impl TableRowProps {
    fn options(&self) -> TableRowBox {
        TableRowBox::default().flagged(self.flagged).tone(self.tone)
    }
}

/// A table row, tinted on hover and focus.
#[function_component]
pub fn TableRow(props: &TableRowProps) -> Html {
    with_testid(
        html! {
            <tr role="row" class={classes!(props.options().classes(), props.class.clone())}
                data-value={props.value.clone()}>
                { props.children.clone() }
            </tr>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct TableCellProps {
    /// A heading cell (`th`).
    #[prop_or_default]
    pub head: bool,
    /// Figures of one width, to the end.
    #[prop_or_default]
    pub numeric: bool,
    /// Wraps its text, with room for it.
    #[prop_or_default]
    pub wrap: bool,
    /// A row's heading, in bold: a card's first line (with `cards`).
    #[prop_or_default]
    pub title: bool,
    /// A row's actions, to the end; at the end of a card's first line (`cards`).
    #[prop_or_default]
    pub actions: bool,
    /// Takes its card's whole line (with `cards`), as a chart needs.
    #[prop_or_default]
    pub full: bool,
    /// Its content for a screen reader only, as an actions column's heading
    /// needs: the cell keeps its box, so its row still spans the column, and
    /// its children go in a visually hidden span.
    #[prop_or_default]
    pub hidden: bool,
    /// The cells it spans (a span of grid columns, with sized columns).
    #[prop_or_default]
    pub colspan: Option<usize>,
    /// What a heading heads (`col` by default). Given on a cell that is not a
    /// `head`, it is a row's heading: a `th` with a cell's look (`row`,
    /// `colgroup`).
    #[prop_or_default]
    pub scope: Option<AttrValue>,
    /// One line, cut with an ellipsis; only holds a width in a `fixed` table.
    #[prop_or_default]
    pub cut: bool,
    /// The column's width (any CSS length), for a `fixed` table's first row.
    /// With sized columns, size the column with [`Col::fixed`] instead.
    #[prop_or_default]
    pub width: Option<AttrValue>,
    /// Its tooltip, shown by [`DataTips`](crate::DataTips) (`data-tip`).
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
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
    pub fn classes(&self) -> Classes {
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

impl TableCellProps {
    fn options(&self) -> TableCellBox {
        TableCellBox::default()
            .head(self.head)
            .numeric(self.numeric)
            .cut(self.cut)
            .wrap(self.wrap)
            .title(self.title)
            .actions(self.actions)
            .full(self.full)
    }
}

/// A cell of a row, or a heading (`head`) of the table's head.
#[function_component]
pub fn TableCell(props: &TableCellProps) -> Html {
    let class = classes!(props.options().classes(), props.class.clone());
    let style = cell_style(props.width.as_deref(), props.colspan);
    let colspan = props.colspan.map(|n| n.to_string());

    // Hidden content, never a hidden cell: a cell must not leave its row.
    let children = if props.hidden {
        html! { <span class={class::VISUALLY_HIDDEN}>{ props.children.clone() }</span> }
    } else {
        props.children.clone()
    };

    let scope = match &props.scope {
        Some(scope) => Some(scope.clone()),
        None if props.head => Some(AttrValue::Static("col")),
        None => None,
    };

    if let Some(scope) = scope {
        let role = header_role(&scope);
        with_testid(
            html! {
                <th {class} {style} {scope} {role} {colspan} data-tip={props.tip.clone()}>{ children }</th>
            },
            props.testid.clone(),
        )
    } else {
        with_testid(
            html! {
                <td {class} {style} role="cell" {colspan} data-tip={props.tip.clone()}>{ children }</td>
            },
            props.testid.clone(),
        )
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

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn frame_framed() {
        assert_eq!(names(table_frame(false)), [class::TABLE_FRAME]);
        assert_eq!(
            names(table_frame(true)),
            [class::TABLE_FRAME, class::FRAMED]
        );
    }

    #[test]
    fn fixed_is_a_modifier() {
        assert_eq!(names(table(false)), [class::TABLE]);
        assert_eq!(names(table(true)), [class::TABLE, class::FIXED]);
    }

    #[test]
    fn sticky_is_a_modifier() {
        assert_eq!(names(table_wrap(false)), [class::TABLE_WRAP]);
        assert_eq!(names(table_wrap(true)), [class::TABLE_WRAP, class::STICKY]);
    }

    #[test]
    fn an_idle_bulk_bar_keeps_its_room() {
        assert_eq!(names(table_bulk(false)), [class::TABLE_BULK]);
        assert_eq!(names(table_bulk(true)), [class::TABLE_BULK, class::IDLE]);
    }

    #[test]
    fn modes_are_modifiers() {
        assert_eq!(names(TableBox::default().classes()), [class::TABLE]);
        assert_eq!(
            names(
                TableBox::default()
                    .fixed(true)
                    .cards(true)
                    .foot(true)
                    .top(true)
                    .stacked(true)
                    .classes()
            ),
            [
                class::TABLE,
                class::FIXED,
                class::CARDS,
                class::FOOT,
                class::TOP,
                class::STACKED
            ]
        );
    }

    #[test]
    fn a_flagged_row_has_its_tone() {
        let row =
            |flagged, tone| names(TableRowBox::default().flagged(flagged).tone(tone).classes());
        assert_eq!(row(false, Tone::Warning), [class::TABLE_ROW]);
        assert_eq!(
            row(true, Tone::default()),
            [class::TABLE_ROW, class::FLAGGED]
        );
        assert_eq!(
            row(true, Tone::Warning),
            [class::TABLE_ROW, class::FLAGGED, class::WARNING]
        );
    }

    #[test]
    fn a_count_keeps_the_table_layout() {
        let columns = Columns::from(3);
        assert_eq!(columns.len(), 3);
        assert_eq!(columns.template(false), None);
        assert_eq!(Columns::default().len(), 1);

        let props = TableProps {
            columns,
            ..Default::default()
        };
        assert_eq!(names(props.options().classes()), [class::TABLE]);
        assert_eq!(props.options().style(), None);
    }

    #[test]
    fn sized_columns_are_a_grid_of_them() {
        let columns = Columns::from([
            Col::fill(),
            Col::fill_min("8rem"),
            Col::auto(),
            Col::fit(),
            Col::fixed("6rem"),
        ]);
        assert_eq!(columns.len(), 5);
        assert_eq!(
            columns.template(false).as_deref(),
            Some("minmax(0, 1fr) minmax(8rem, 1fr) auto max-content 6rem")
        );
        assert_eq!(
            columns.template(true).as_deref(),
            Some("minmax(0, 1fr) minmax(8rem, 1fr) minmax(0, 1fr) max-content 6rem")
        );

        let props = TableProps {
            columns: vec![Col::fill(), Col::fit()].into(),
            ..Default::default()
        };
        assert_eq!(
            names(props.options().classes()),
            [class::TABLE, class::GRID]
        );
        assert_eq!(
            props.options().style().as_deref(),
            Some("--table-columns: minmax(0, 1fr) max-content")
        );
    }

    #[test]
    fn a_span_is_a_span_of_grid_columns() {
        assert_eq!(cell_style(None, None), None);
        assert_eq!(
            cell_style(Some("6rem"), None).as_deref(),
            Some("width: 6rem")
        );
        assert_eq!(
            cell_style(None, Some(2)).as_deref(),
            Some("grid-column: span 2")
        );
        assert_eq!(
            cell_style(Some("6rem"), Some(2)).as_deref(),
            Some("width: 6rem; grid-column: span 2")
        );
    }

    #[test]
    fn a_heading_has_the_role_of_its_scope() {
        assert_eq!(header_role("col"), "columnheader");
        assert_eq!(header_role("colgroup"), "columnheader");
        assert_eq!(header_role("row"), "rowheader");
        assert_eq!(header_role("rowgroup"), "rowheader");
    }

    fn render(head: bool) -> String {
        #[function_component]
        fn Hidden(props: &HiddenProps) -> Html {
            html! { <TableCell head={props.head} hidden=true>{ "Actions" }</TableCell> }
        }

        #[derive(Properties, PartialEq)]
        struct HiddenProps {
            head: bool,
        }

        futures::executor::block_on(
            yew::LocalServerRenderer::<Hidden>::with_props(HiddenProps { head })
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn a_hidden_cell_keeps_its_box_and_hides_its_content() {
        let span = format!("<span class=\"{}\">Actions</span>", class::VISUALLY_HIDDEN);
        assert_eq!(
            render(true),
            format!(
                "<th scope=\"col\" role=\"columnheader\" class=\"{}\">{span}</th>",
                class::TABLE_HEAD_CELL
            )
        );
        assert_eq!(
            render(false),
            format!(
                "<td role=\"cell\" class=\"{}\">{span}</td>",
                class::TABLE_CELL
            )
        );
    }

    #[test]
    fn a_cell_has_its_parts_by_modifier() {
        assert_eq!(
            names(TableCellBox::default().classes()),
            [class::TABLE_CELL]
        );
        assert_eq!(
            names(
                TableCellBox::default()
                    .head(true)
                    .numeric(true)
                    .cut(true)
                    .wrap(true)
                    .title(true)
                    .actions(true)
                    .full(true)
                    .classes()
            ),
            [
                class::TABLE_HEAD_CELL,
                class::NUMERIC,
                class::TRUNCATE,
                class::WRAP,
                class::TITLE,
                class::ACTIONS,
                class::FULL
            ]
        );
        assert_eq!(
            names(TableCellBox::default().full(true).classes()),
            [class::TABLE_CELL, class::FULL]
        );
    }
}
