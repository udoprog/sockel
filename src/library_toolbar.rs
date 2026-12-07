//! LibraryToolbar and FilterField (`style/_layout.scss`).

use crate::button::is_empty;
use crate::ids::next_id;
use crate::l10n::{CATALOG, id, label, use_phrases_with};
use crate::testid::with_testid;
use crate::{Button, Count, SearchField, class};
use yew::prelude::*;

#[derive(Properties, Default, PartialEq, Clone)]
pub struct LibraryToolbarProps {
    /// The search field's text.
    pub value: AttrValue,
    /// The field's placeholder and accessible name.
    pub label: AttrValue,
    /// The field's test id; the Filters toggle's is `<testid>-filters` and
    /// the filter row's `<testid>-filter-row`.
    pub testid: AttrValue,
    pub on_input: Callback<String>,
    /// The field takes the focus when its dialog or form opens
    /// (`data-autofocus`).
    #[prop_or_default]
    pub autofocus: bool,
    /// The search field's text input.
    #[prop_or_default]
    pub input_ref: Option<NodeRef>,
    /// Keys in the search field (see [`SearchField`]).
    #[prop_or_default]
    pub onkeydown: Option<Callback<KeyboardEvent>>,
    #[prop_or_default]
    pub class: Classes,
    /// How many filters narrow the list: the toggle's count. A filter
    /// holding its default (a status preset to "Open") is not counted.
    #[prop_or_default]
    pub active: usize,
    /// Whether the filter row is shown, for an app that keeps it; left out,
    /// the toolbar keeps it, starting open when `active` is above zero.
    #[prop_or_default]
    pub open: Option<bool>,
    /// The toggle was clicked: the open state wanted.
    #[prop_or_default]
    pub on_toggle: Callback<bool>,
    /// The toggle's label; the catalog's "Filters" when left out.
    #[prop_or_default]
    pub filters_label: Option<AttrValue>,
    /// The toggle's icon, which the app supplies (a sliders glyph).
    #[prop_or_default]
    pub filters_icon: Option<Html>,
    /// The filters: filter buttons, or [`FilterField`]s, in even columns.
    /// With none the toolbar is the search field alone.
    #[prop_or_default]
    pub children: Html,
}

/// A list's [`SearchField`], which grows, and a Filters toggle that shows
/// its filters in even columns below, their labels level: a picked filter
/// never moves anything. The toggle counts the filters in
/// use (`active`).
#[function_component]
pub fn LibraryToolbar(props: &LibraryToolbarProps) -> Html {
    let phrases = use_phrases_with(&CATALOG);
    let id = use_state(|| next_id("library-filters"));
    let kept = use_state(|| props.active > 0);
    let filtered = !is_empty(&props.children);

    let search = html! {
        <SearchField class={class::LIBRARY_SEARCH} value={props.value.clone()}
            label={props.label.clone()} testid={props.testid.clone()}
            on_input={props.on_input.clone()} autofocus={props.autofocus}
            input_ref={props.input_ref.clone()} onkeydown={props.onkeydown.clone()} />
    };

    if !filtered {
        return html! {
            <div class={classes!(class::LIBRARY_TOOLBAR, props.class.clone())}>
                { search }
            </div>
        };
    }

    let open = props.open.unwrap_or(*kept);
    let onclick = {
        let kept = kept.clone();
        let controlled = props.open.is_some();
        let on_toggle = props.on_toggle.clone();
        Callback::from(move |_: MouseEvent| {
            if !controlled {
                kept.set(!open);
            }
            on_toggle.emit(!open);
        })
    };
    let toggle_label = label(
        &phrases,
        &props.filters_label,
        id!("sockel-library-toolbar-filters"),
    );
    let active = u32::try_from(props.active).unwrap_or(u32::MAX);
    let testid = (!props.testid.is_empty()).then_some(&props.testid);

    let row = with_testid(
        html! {
            <div id={(*id).clone()} class={class::LIBRARY_FILTERS} hidden={!open}>
                { props.children.clone() }
            </div>
        },
        testid.map(|t| format!("{t}-filter-row")),
    );

    html! {
        <div class={classes!(class::LIBRARY_TOOLBAR, props.class.clone())}>
            <div class={class::LIBRARY_TOOLBAR_HEAD}>
                { search }
                <Button class={class::LIBRARY_FILTERS_TOGGLE} icon={props.filters_icon.clone()}
                    selected={open} expanded={Some(open)} controls={Some((*id).clone())}
                    after={html! { <Count value={active} max={9} hide_zero=true inherit=true /> }}
                    testid={testid.map(|t| AttrValue::from(format!("{t}-filters")))} {onclick}>
                    { toggle_label }
                </Button>
            </div>
            { row }
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct FilterFieldProps {
    /// The short noun shown above the filter (System, Kind, Status). It is
    /// drawn for the eye only: give the filter the same accessible name.
    pub label: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    /// The filter: one filter button, or a `Switch`.
    #[prop_or_default]
    pub children: Html,
}

/// A filter of a [`LibraryToolbar`] with its label above it, both as wide as
/// their column (`--filter-width` elsewhere).
#[function_component]
pub fn FilterField(props: &FilterFieldProps) -> Html {
    html! {
        <div class={classes!(class::FILTER_FIELD, props.class.clone())}>
            <span class={class::FILTER_FIELD_LABEL} aria-hidden="true">{ props.label.clone() }</span>
            <div class={class::FILTER_FIELD_CONTROL}>{ props.children.clone() }</div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render<C: BaseComponent>(props: C::Properties) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn toolbar(active: usize, open: Option<bool>, children: Html) -> String {
        render::<LibraryToolbar>(yew::props!(LibraryToolbarProps {
            value: "",
            label: "Search",
            testid: "books",
            on_input: Callback::noop(),
            active,
            open,
            children,
        }))
    }

    fn filter() -> Html {
        html! { <button class={class::FILTER_PICKER}>{ "Kind" }</button> }
    }

    #[test]
    fn search_alone_without_filters() {
        let html = toolbar(0, None, html! {});
        assert!(!html.contains(class::LIBRARY_FILTERS), "{html}");
        assert!(!html.contains(class::LIBRARY_TOOLBAR_HEAD), "{html}");
        let html = toolbar(0, None, html! { { for (0..0).map(|_| filter()) } });
        assert!(!html.contains(class::LIBRARY_FILTERS), "{html}");
    }

    #[test]
    fn filters_sit_behind_a_closed_toggle() {
        let html = toolbar(0, None, filter());
        assert!(html.contains(class::LIBRARY_FILTERS_TOGGLE), "{html}");
        assert!(html.contains("aria-expanded=\"false\""), "{html}");
        assert!(html.contains("hidden"), "{html}");
        assert!(html.contains(">Filters<"), "{html}");
        assert!(html.contains("data-testid=\"books-filters\""), "{html}");
        assert!(html.contains("data-testid=\"books-filter-row\""), "{html}");
        assert!(!html.contains(class::SELECTED), "{html}");
    }

    #[test]
    fn a_filter_in_use_opens_it_and_counts() {
        let html = toolbar(2, None, filter());
        assert!(html.contains("aria-expanded=\"true\""), "{html}");
        assert!(html.contains(class::SELECTED), "{html}");
        assert!(!html.contains(" hidden"), "{html}");
        assert!(html.contains(">2</span>"), "{html}");
        assert!(html.contains(class::INHERIT), "{html}");
    }

    #[test]
    fn the_app_may_keep_it() {
        let html = toolbar(2, Some(false), filter());
        assert!(html.contains("aria-expanded=\"false\""), "{html}");
        let html = toolbar(0, Some(true), filter());
        assert!(html.contains("aria-expanded=\"true\""), "{html}");
    }

    #[test]
    fn a_field_labels_its_filter() {
        let html = render::<FilterField>(yew::props!(FilterFieldProps {
            label: "System",
            children: filter(),
        }));
        assert!(html.contains(class::FILTER_FIELD_LABEL), "{html}");
        assert!(html.contains(">System<"), "{html}");
        assert!(
            html.contains(&format!("\"{}\"><button", class::FILTER_FIELD_CONTROL)),
            "{html}"
        );
    }
}
