//! Disclosure (`style/_disclosure.scss`).

use crate::testid::with_testid;
use crate::{Glyph, HeadLevel, Icon, class};
use yew::prelude::*;

#[derive(Properties, Default, PartialEq)]
pub struct DisclosureProps {
    pub title: Html,
    /// What the section holds, beside the title while it is shut.
    #[prop_or_default]
    pub summary: Option<Html>,
    /// Controls at the row's end, outside the toggle.
    #[prop_or_default]
    pub actions: Html,
    /// Whether the body shows, held by the caller (who sets it from
    /// `on_toggle`). Ignored with `default_open`.
    #[prop_or_default]
    pub open: bool,
    /// Holds its own state, starting open or shut as given: a section the
    /// app need not track. `open` is then ignored; `on_toggle` still hears
    /// each change.
    #[prop_or_default]
    pub default_open: Option<bool>,
    /// Called with the state a press asks for.
    #[prop_or_default]
    pub on_toggle: Callback<bool>,
    /// The body's id, which the toggle's `aria-controls` names.
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    /// The toggle in a heading of this level, its title at a list head's
    /// size: a section whose title is a heading.
    #[prop_or_default]
    pub level: Option<HeadLevel>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

/// A disclosure's toggle: `heading` when it is in one.
pub fn disclosure_summary(heading: bool) -> Classes {
    classes!(class::DISCLOSURE_SUMMARY, heading.then_some(class::HEADING))
}

/// A disclosure's classes: `disclosure`, and `open` while its body shows.
pub fn disclosure(open: bool) -> Classes {
    classes!(class::DISCLOSURE, open.then_some(class::OPEN))
}

/// A summary row that toggles its body (`aria-expanded`). The row is one
/// height shut or open: the mark turns inside its box, and the summary
/// is cut to one line, so only the body adds height.
#[function_component]
pub fn Disclosure(props: &DisclosureProps) -> Html {
    let held = use_state(|| props.default_open.unwrap_or_default());
    let own = props.default_open.is_some();
    let open = if own { *held } else { props.open };

    let onclick = {
        let on_toggle = props.on_toggle.clone();
        Callback::from(move |_: MouseEvent| {
            if own {
                held.set(!open);
            }
            on_toggle.emit(!open)
        })
    };
    let detail =
        props.summary.as_ref().filter(|_| !open).map(
            |summary| html! { <span class={class::DISCLOSURE_DETAIL}>{ summary.clone() }</span> },
        );

    let summary = html! {
        <button type="button" class={disclosure_summary(props.level.is_some())}
            aria-expanded={open.to_string()}
            aria-controls={open.then(|| props.id.clone()).flatten()}
            disabled={props.disabled} {onclick}>
            <span class={classes!(class::DISCLOSURE_MARK, open.then_some(class::OPEN))} aria-hidden="true">
                <Icon glyph={Glyph::ChevronRight} />
            </span>
            <span class={class::DISCLOSURE_TITLE}>{ props.title.clone() }</span>
            { detail }
        </button>
    };
    let heading = match props.level {
        Some(level) => html! {
            <@{level.tag()} class={class::DISCLOSURE_HEADING}>{ summary }</@>
        },
        None => summary,
    };

    with_testid(
        html! {
            <div class={classes!(disclosure(open), props.class.clone())}>
                <div class={class::DISCLOSURE_HEAD}>
                    { heading }
                    <span class={class::DISCLOSURE_ACTIONS}>{ props.actions.clone() }</span>
                </div>
                if open {
                    <div class={class::DISCLOSURE_BODY} id={props.id.clone()}>{ props.children.clone() }</div>
                }
            </div>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn a_heading_toggle_is_a_modifier() {
        assert_eq!(
            names(disclosure_summary(false)),
            [class::DISCLOSURE_SUMMARY]
        );
        assert_eq!(
            names(disclosure_summary(true)),
            [class::DISCLOSURE_SUMMARY, class::HEADING]
        );
    }

    fn render(props: DisclosureProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Disclosure>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn default_open_overrides_open() {
        let html = render(yew::props!(DisclosureProps {
            title: html! { "Title" },
            default_open: Some(true),
            children: html! { "Body" }
        }));
        assert!(html.contains("Body"), "{html}");
        assert!(html.contains("aria-expanded=\"true\""), "{html}");

        let html = render(yew::props!(DisclosureProps {
            title: html! { "Title" },
            open: true,
            default_open: Some(false),
            children: html! { "Body" }
        }));
        assert!(!html.contains("Body"), "{html}");

        let html = render(yew::props!(DisclosureProps {
            title: html! { "Title" },
            open: true,
            children: html! { "Body" }
        }));
        assert!(html.contains("Body"), "{html}");
    }

    #[test]
    fn open_is_a_modifier() {
        assert_eq!(names(disclosure(false)), [class::DISCLOSURE]);
        assert_eq!(names(disclosure(true)), [class::DISCLOSURE, class::OPEN]);
    }
}
