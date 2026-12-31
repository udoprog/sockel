//! RowList, RowListItem and PickRow (`style/_rows.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::MouseEvent;
use leptos::html::custom;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, is, live, own, tagged, text};
use crate::testid::ATTR;

class_options! {
    /// A [`RowList`]'s classes, for markup that is not one: `divided` draws
    /// lines between rows, `boxed` a surface.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct RowListBox {
        pub divided: bool,
        pub boxed: bool,
    }
}

impl RowListBox {
    pub fn classes(&self) -> String {
        classes!(
            class::ROW_LIST,
            self.divided.then_some(class::DIVIDED),
            self.boxed.then_some(class::BOXED)
        )
    }
}

/// A column of rows. Divided, the lines are borders every row reserves, so
/// dividing the list or not moves nothing.
#[component]
pub fn RowList(
    /// Lines between the rows, drawn in the rows' own reserved borders.
    #[prop(into, optional)]
    divided: Signal<bool>,
    /// A bordered, rounded surface around the rows.
    #[prop(into, optional)]
    boxed: Signal<bool>,
    #[prop(default = "ul")] tag: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The rows ([`RowListItem`]s, or an empty state).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = RowListBox::default()
            .divided(get(divided))
            .boxed(get(boxed));
        classes!(options.classes(), own(class))
    };
    tagged(tag, classes, testid, children)
}

/// A row list item's classes: `top` for a tall row.
pub fn row_list_item(top: bool) -> String {
    classes!(class::ROW_LIST_ITEM, top.then_some(class::TOP))
}

/// A row of a [`RowList`]: a name and detail that take the room, then what
/// ends the row. At least `--control-height` high, as a compact empty state.
/// Events, such as `on:pointerdown`, reach it as `on:`.
#[component]
pub fn RowListItem(
    /// The row's name, one line, cut: a link or plain text.
    #[prop(into)]
    name: ViewFn,
    /// A line under the name, cut.
    #[prop(into, optional)]
    detail: Option<ViewFn>,
    /// What begins the row, before the name: a drag handle, a mark.
    #[prop(into, optional)]
    start: Option<ViewFn>,
    /// Parts to the top, and the name wraps: a tall row.
    #[prop(into, optional)]
    top: Signal<bool>,
    #[prop(default = "li")] tag: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// What ends the row: an [`ActionRow`](crate::ActionRow), a checkbox.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let detail = detail.map(|detail| {
        view! { <span class=class::ROW_LIST_DETAIL>{live(detail)}</span> }
    });
    let content = view! {
        {start.map(live)}
        <div class=class::ROW_LIST_MAIN>
            <span class=class::ROW_LIST_NAME>{live(name)}</span>
            {detail}
        </div>
        {children.map(|children| children())}
    };
    custom(tag)
        .class(move || classes!(row_list_item(get(top)), own(class)))
        .add_any_attr(custom_attribute(ATTR, text(testid)))
        .child(content)
}

/// A pick row's classes.
pub fn pick_row() -> String {
    class::PICK_ROW.to_owned()
}

/// A row that is one press, choosing the thing it names. Chosen, hovered,
/// focused or disabled it keeps its box. Other events, such as `on:dblclick`
/// and `on:keydown`, reach it as `on:`.
#[component]
pub fn PickRow(
    #[prop(into)] name: ViewFn,
    #[prop(into, optional)] detail: Option<ViewFn>,
    /// The chosen row (`aria-current`), marked by its background alone.
    #[prop(into, optional)]
    current: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Before the name: an icon or an avatar.
    #[prop(into, optional)]
    mark: Option<ViewFn>,
    #[prop(into, optional)] on_click: Option<Callback<MouseEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// What ends the row, after the name and detail.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let click = move |e: MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.try_run(e);
        }
    };
    let mark = mark.map(|mark| {
        view! { <span class=class::PICK_ROW_MARK aria-hidden="true">{live(mark)}</span> }
    });
    let detail = detail.map(|detail| {
        view! { <span class=class::PICK_ROW_DETAIL>{live(detail)}</span> }
    });
    view! {
        <button type="button" class=move || classes!(pick_row(), own(class))
            aria-current=move || get(current).then_some("true") disabled=is(disabled)
            on:click={click} {..custom_attribute(ATTR, text(testid))}>
            {mark}
            <span class=class::PICK_ROW_NAME>{live(name)}</span>
            {detail}
            {children.map(|children| children())}
        </button>
    }
}
