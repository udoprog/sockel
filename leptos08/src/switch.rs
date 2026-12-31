//! Switch (`style/_switch.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use sockel_core::testid::ATTR;

use crate::class;
use crate::{Glyph, Icon};

/// A button with `role="switch"`: a track and a thumb of fixed size, the
/// thumb moved by transform, so on, off, busy, hovered and focused are the
/// same box.
///
/// It is controlled: a click asks for the other state through `on_change`,
/// and the switch follows `on`.
///
/// ```
/// use leptos::prelude::*;
/// use sockel_leptos08::Switch;
///
/// #[component]
/// fn Notifications() -> impl IntoView {
///     let (on, set_on) = signal(false);
///     view! { <Switch on on_change=move |next| set_on.set(next)>"Notifications"</Switch> }
/// }
/// ```
#[component]
pub fn Switch(
    /// Classes of the app's own, after the switch's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(into)] on: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Applying the change: a spinner in the thumb, which keeps its place;
    /// a busy switch ignores clicks (`aria-busy`).
    #[prop(into, optional)]
    busy: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into)] on_change: Callback<bool>,
    /// The accessible name, when there is no text or a field supplies it.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// A tip for `DataTips` (`data-tip`).
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    /// A native hover hint (`title`).
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// The text beside the switch.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    // The `try_` reads: the plain ones panic once the app has disposed of a
    // signal it passed.
    let is = |signal: Signal<bool>| move || signal.try_get().unwrap_or_default();
    let text = |prop: MaybeProp<String>| move || prop.try_get().flatten();
    let (is_on, is_busy, is_invalid) = (is(on), is(busy), is(invalid));

    let classes = move || {
        let mut out = String::from(class::SWITCH);
        let own = class.try_get().flatten();
        let parts = [
            is_on().then_some(class::ON),
            is_invalid().then_some(class::INVALID),
            own.as_deref().filter(|own| !own.is_empty()),
        ];
        for part in parts.into_iter().flatten() {
            out.push(' ');
            out.push_str(part);
        }
        out
    };
    let on_click = move |_| {
        let read = |signal: Signal<bool>| signal.try_get_untracked().unwrap_or_default();
        if !read(busy) && !read(disabled) {
            on_change.try_run(!read(on));
        }
    };

    view! {
        <button type="button" role="switch" class=classes
            aria-checked=move || is_on().to_string()
            aria-busy=move || is_busy().then_some("true")
            aria-invalid=move || is_invalid().then_some("true")
            aria-label=text(label)
            disabled=is(disabled)
            data-tip=text(tip)
            title=text(title)
            on:click={on_click}
            {..custom_attribute(ATTR, text(testid))}>
            <span class=class::SWITCH_TRACK>
                <span class=class::SWITCH_THUMB>
                    {move || is_busy().then(|| view! { <Icon glyph=Glyph::Spinner /> })}
                </span>
            </span>
            {children.map(|children| view! { <span class=class::SWITCH_LABEL>{children()}</span> })}
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINE: &str = "app-mine";

    fn render<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
        Owner::new().with(|| view().into_view().to_html())
    }

    #[test]
    fn a_switch_is_a_switch_with_its_state() {
        let html = render(|| view! { <Switch on=true busy=true on_change=|_| {} /> });
        assert!(html.contains("role=\"switch\""), "{html}");
        assert!(html.contains("aria-checked=\"true\""), "{html}");
        assert!(html.contains("aria-busy=\"true\""), "{html}");
        assert!(html.contains(class::SPIN), "{html}");
        assert!(!html.contains(class::SWITCH_LABEL), "{html}");
    }

    #[test]
    fn a_switch_marks_on_and_invalid_and_keeps_a_passed_class() {
        let html = render(
            || view! { <Switch on=true invalid=true class=MINE on_change=|_| {}>"Sync"</Switch> },
        );
        let classes = [class::SWITCH, class::ON, class::INVALID, MINE].join(" ");
        assert!(html.contains(&format!("class=\"{classes}\"")), "{html}");
        assert!(html.contains(class::SWITCH_LABEL), "{html}");
        assert!(html.contains("Sync"), "{html}");
    }

    #[test]
    fn unset_attributes_are_left_out() {
        let html = render(|| view! { <Switch on=false on_change=|_| {} /> });
        for name in [
            "aria-busy",
            "aria-invalid",
            "aria-label",
            "disabled",
            "data-tip",
            "title",
            ATTR,
        ] {
            assert!(!html.contains(name), "{name} in {html}");
        }
        let html = render(
            || view! { <Switch on=false tip="Live" title="Hint" testid="sync" on_change=|_| {} /> },
        );
        for want in [
            "data-tip=\"Live\"",
            "title=\"Hint\"",
            &format!("{ATTR}=\"sync\""),
        ] {
            assert!(html.contains(want), "{want} in {html}");
        }
    }
}
