//! LibraryToolbar and FilterField (`style/_layout.scss`).

use leptos::attr::aria_controls;
use leptos::attr::custom::custom_attribute;
use leptos::ev::KeyboardEvent;
use leptos::html::Input;
use leptos::prelude::*;

use crate::ids::next_id;
use crate::l10n::{id, use_phrases};
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{Button, ButtonProps, Count, SearchField, SearchFieldProps, class};

/// A list's [`SearchField`], which grows, and a Filters toggle that shows
/// its filters in even columns below, their labels level: a picked filter
/// never moves anything. The toggle counts the filters in
/// use (`active`).
#[component]
pub fn LibraryToolbar(
    /// The search field's text.
    #[prop(into)]
    value: Signal<String>,
    /// The field's placeholder and accessible name.
    #[prop(into)]
    label: Signal<String>,
    /// The field's test id; the Filters toggle's is `<testid>-filters` and
    /// the filter row's `<testid>-filter-row`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
    #[prop(into)] on_input: Callback<String>,
    /// The field takes the focus when its dialog or form opens
    /// (`data-autofocus`).
    #[prop(optional)]
    autofocus: bool,
    /// The search field's text input.
    #[prop(optional)]
    input_ref: NodeRef<Input>,
    /// Keys in the search field (see [`SearchField`]).
    #[prop(into, optional)]
    on_keydown: Option<Callback<KeyboardEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// How many filters narrow the list: the toggle's count. A filter
    /// holding its default (a status preset to "Open") is not counted.
    #[prop(into, optional)]
    active: Signal<usize>,
    /// Whether the filter row is shown, for an app that keeps it; left out,
    /// the toolbar keeps it, starting open when `active` is above zero.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// The toggle was clicked: the open state wanted.
    #[prop(into, optional)]
    on_toggle: Option<Callback<bool>>,
    /// The toggle's label; the catalog's "Filters" when left out.
    #[prop(into, optional)]
    filters_label: MaybeProp<String>,
    /// The toggle's icon, which the app supplies (a sliders glyph).
    #[prop(into, optional)]
    filters_icon: Option<ViewFn>,
    /// The filters: filter buttons, or [`FilterField`]s, in even columns.
    /// With none the toolbar is the search field alone.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let filters_label = use_phrases().label(filters_label, id!("sockel-library-toolbar-filters"));
    let mut search = SearchFieldProps::builder()
        .class(class::LIBRARY_SEARCH)
        .value(value)
        .label(label)
        .testid(testid)
        .on_input(on_input)
        .autofocus(autofocus)
        .input_ref(input_ref)
        .build();
    search.on_keydown = on_keydown;
    let search = SearchField(search);
    let classes = move || classes!(class::LIBRARY_TOOLBAR, own(class));
    let Some(children) = children else {
        return view! { <div class={classes}>{search}</div> }.into_any();
    };

    let row = next_id("library-filters");
    let kept = RwSignal::new(untrack(|| get(active)) > 0);
    let is_open = Memo::new(move |_| own(open).unwrap_or_else(|| kept.get()));
    let toggle = move |_| {
        let to = !is_open.try_get_untracked().unwrap_or_default();
        if untrack(|| own(open)).is_none() {
            kept.try_set(to);
        }
        if let Some(on_toggle) = on_toggle {
            on_toggle.try_run(to);
        }
    };
    let part = move |part: &'static str| {
        MaybeProp::derive(move || {
            let testid = own(testid).filter(|testid| !testid.is_empty());
            testid.map(|testid| format!("{testid}-{part}"))
        })
    };
    let count = Signal::derive(move || u32::try_from(get(active)).unwrap_or(u32::MAX));
    let mut button = ButtonProps::builder()
        .class(class::LIBRARY_FILTERS_TOGGLE)
        .selected(is_open)
        .expanded(is_open)
        .after(move || view! { <Count value=count max=9 hide_zero=true inherit=true /> })
        .testid(part("filters"))
        .on_click(toggle)
        .children(Box::new(move || (move || get(filters_label)).into_any()))
        .build();
    button.icon = filters_icon;
    view! {
        <div class={classes}>
            <div class=class::LIBRARY_TOOLBAR_HEAD>
                {search}
                {Button(button).add_any_attr(aria_controls(row.clone()))}
            </div>
            <div id=row class=class::LIBRARY_FILTERS hidden=move || !is_open.get()
                {..custom_attribute(ATTR, text(part("filter-row")))}>
                {children()}
            </div>
        </div>
    }
    .into_any()
}

/// A filter of a [`LibraryToolbar`] with its label above it, both as wide as
/// their column (`--filter-width` elsewhere).
#[component]
pub fn FilterField(
    /// The short noun shown above the filter (System, Kind, Status). It is
    /// drawn for the eye only: give the filter the same accessible name.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The filter: one filter button, or a `Switch`.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=move || classes!(class::FILTER_FIELD, own(class))>
            <span class=class::FILTER_FIELD_LABEL aria-hidden="true">{move || get(label)}</span>
            <div class=class::FILTER_FIELD_CONTROL>{children.map(|children| children())}</div>
        </div>
    }
}
