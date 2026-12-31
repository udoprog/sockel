//! SelectionBar and ActionRow (`style/_rows.scss`).

use crate::class;
use crate::testid::with_testid;
use yew::prelude::*;

#[derive(Properties, Default, PartialEq)]
pub struct SelectionBarProps {
    /// How many are picked; none leaves the bar's room, empty.
    pub count: usize,
    /// The count as text ("3 selected").
    pub label: AttrValue,
    /// Its sides level with a row list's rows.
    #[prop_or_default]
    pub inset: bool,
    /// Stays at the bottom of its scroll container.
    #[prop_or_default]
    pub sticky: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The count's test id, on its span.
    #[prop_or_default]
    pub count_testid: Option<AttrValue>,
    /// Whether nothing is picked, when `count` cannot say (a count shown as
    /// a phrase); `None` takes it from `count == 0`.
    #[prop_or_default]
    pub idle: Option<bool>,
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    /// The actions on the picked rows.
    #[prop_or_default]
    pub children: Html,
}

class_options! {
    /// A [`SelectionBar`]'s classes, for markup that is not one: `idle` while
    /// nothing is picked, `inset` and `sticky`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SelectionBarBox {
        pub idle: bool,
        pub inset: bool,
        pub sticky: bool,
    }
}

impl SelectionBarBox {
    pub fn classes(&self) -> Classes {
        classes!(
            class::SELECTION_BAR,
            self.idle.then_some(class::IDLE),
            self.inset.then_some(class::INSET),
            self.sticky.then_some(class::STICKY)
        )
    }
}

impl SelectionBarProps {
    fn options(&self) -> SelectionBarBox {
        SelectionBarBox::default()
            .idle(self.idle.unwrap_or(self.count == 0))
            .inset(self.inset)
            .sticky(self.sticky)
    }
}

/// The band under a list: the picked count, then the actions on them. It is
/// always in the page's flow at one height, hidden while nothing is picked,
/// so picking never moves the list.
#[function_component]
pub fn SelectionBar(props: &SelectionBarProps) -> Html {
    let count = with_testid(
        html! {
            <span class={class::SELECTION_BAR_COUNT} role="status">{ props.label.clone() }</span>
        },
        props.count_testid.clone(),
    );
    with_testid(
        html! {
            <div class={classes!(props.options().classes(), props.class.clone())}
                onkeydown={props.onkeydown.clone()}>
                { count }
                { props.children.clone() }
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct ActionRowProps {
    /// Over the end of the row it stands in, invisible and inert until the
    /// row is hovered or has focus.
    #[prop_or_default]
    pub overlay: bool,
    /// One line, never shrinking.
    #[prop_or_default]
    pub nowrap: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

class_options! {
    /// An [`ActionRow`]'s classes, for markup that is not one: `overlay` and
    /// `nowrap`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ActionRowBox {
        pub overlay: bool,
        pub nowrap: bool,
    }
}

impl ActionRowBox {
    pub fn classes(&self) -> Classes {
        classes!(
            class::ACTION_ROW,
            self.overlay.then_some(class::OVERLAY),
            self.nowrap.then_some(class::NOWRAP)
        )
    }
}

impl ActionRowProps {
    fn options(&self) -> ActionRowBox {
        ActionRowBox::default()
            .overlay(self.overlay)
            .nowrap(self.nowrap)
    }
}

/// The actions that act on what stands above or around them, wrapping when
/// crowded. As an overlay it takes no room: it lies over its row's end.
#[function_component]
pub fn ActionRow(props: &ActionRowProps) -> Html {
    with_testid(
        html! {
            <div class={classes!(props.options().classes(), props.class.clone())}>
                { props.children.clone() }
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
    fn selection_bar_modifiers() {
        assert_eq!(
            names(
                SelectionBarProps {
                    count: 1,
                    ..Default::default()
                }
                .options()
                .classes()
            ),
            [class::SELECTION_BAR]
        );
        assert_eq!(
            names(
                SelectionBarBox::default()
                    .idle(true)
                    .inset(true)
                    .sticky(true)
                    .classes()
            ),
            [
                class::SELECTION_BAR,
                class::IDLE,
                class::INSET,
                class::STICKY
            ]
        );
    }

    fn render(props: SelectionBarProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<SelectionBar>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn idle_comes_from_the_count_unless_given() {
        let idle = |count, idle| {
            render(SelectionBarProps {
                count,
                idle,
                label: "Some picked".into(),
                ..Default::default()
            })
            .contains(class::IDLE)
        };
        assert!(idle(0, None));
        assert!(!idle(2, None));
        assert!(!idle(0, Some(false)));
        assert!(idle(2, Some(true)));
    }

    #[test]
    fn the_count_takes_a_test_id() {
        let attr = crate::testid::ATTR;
        let html = render(SelectionBarProps {
            count: 1,
            label: "1 selected".into(),
            count_testid: Some("picked".into()),
            ..Default::default()
        });
        assert!(
            html.contains(&format!("{attr}=\"picked\">1 selected</span>")),
            "{html}"
        );
        let html = render(SelectionBarProps {
            count: 1,
            label: "1 selected".into(),
            ..Default::default()
        });
        assert!(!html.contains(attr), "{html}");
        // Unchanged from before the new props.
        assert_eq!(
            html,
            format!(
                "<div class=\"{}\"><span role=\"status\" class=\"{}\">1 selected</span></div>",
                class::SELECTION_BAR,
                class::SELECTION_BAR_COUNT
            )
        );
    }

    #[test]
    fn action_row_modifiers() {
        assert_eq!(
            names(ActionRowBox::default().classes()),
            [class::ACTION_ROW]
        );
        assert_eq!(
            names(ActionRowBox::default().overlay(true).nowrap(true).classes()),
            [class::ACTION_ROW, class::OVERLAY, class::NOWRAP]
        );
    }
}
