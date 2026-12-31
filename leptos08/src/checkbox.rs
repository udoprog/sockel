//! Checkbox (`style/_checkbox.scss`).

use crate::props::{get, is, live, own, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon, class};
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

/// A checkbox's classes: `checkbox`, and `disabled`.
pub fn checkbox(disabled: bool) -> String {
    classes!(class::CHECKBOX, disabled.then_some(class::DISABLED))
}

/// A native checkbox drawn in a fixed `--check-size` box, with the check or
/// minus glyph over it: the box is the same checked, unchecked,
/// indeterminate, hovered or focused. Controlled: it shows `checked`.
#[component]
pub fn Checkbox(
    #[prop(into)] checked: Signal<bool>,
    /// Neither on nor off, as a parent of a partly chosen list; drawn with
    /// a minus and set as the input's DOM property. A click still reports
    /// the new `checked`.
    #[prop(into, optional)]
    indeterminate: Signal<bool>,
    /// Drawn in place of the check while `checked`, in the accent on an
    /// outlined box, as for one held on by something else. Decorative: the
    /// input still reads as checked.
    #[prop(into, optional)]
    mark: Option<ViewFn>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Wrong (`aria-invalid`): the box's border in `--danger`.
    #[prop(into, optional)]
    invalid: Signal<bool>,
    #[prop(into)] on_change: Callback<bool>,
    /// The accessible name, when there is no text or a field supplies it.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// A tip for `DataTips` (`data-tip` on the label).
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    /// A native hover hint (`title` on the label).
    #[prop(into, optional)]
    title: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The text beside the box.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let has_mark = mark.is_some();
    let marked = move || has_mark && get(checked) && !get(indeterminate);
    let glyph = Memo::new(move |_| {
        if get(indeterminate) {
            Some(Glyph::Minus)
        } else {
            (get(checked) && !has_mark).then_some(Glyph::Check)
        }
    });
    let own_mark = move || {
        mark.clone().filter(|_| marked()).map(|mark| {
            view! { <span class=class::CHECKBOX_OWN aria-hidden="true">{live(mark)}</span> }
        })
    };
    let on_input = move |e: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&e);
        let next = input.checked();
        // The browser toggled it; it shows what the owner says.
        input.set_checked(checked.try_get_untracked().unwrap_or_default());
        input.set_indeterminate(indeterminate.try_get_untracked().unwrap_or_default());
        on_change.try_run(next);
    };
    view! {
        <label class=move || classes!(checkbox(get(disabled)), own(class)) data-tip=text(tip)
            title=text(title)>
            <span class=class::CHECKBOX_MARK>
                <input type="checkbox"
                    class=move || classes!(class::CHECKBOX_INPUT, marked().then_some(class::PLAIN))
                    checked=is(checked) prop:checked=is(checked)
                    prop:indeterminate=is(indeterminate)
                    disabled=is(disabled)
                    aria-invalid=move || get(invalid).then_some("true")
                    aria-label=text(label)
                    on:change={on_input}
                    {..custom_attribute(ATTR, text(testid))} />
                {move || glyph.get().map(|glyph| view! { <Icon glyph class=class::CHECKBOX_GLYPH /> })}
                {own_mark}
            </span>
            {children.map(|children| view! { <span class=class::CHECKBOX_LABEL>{children()}</span> })}
        </label>
    }
}
