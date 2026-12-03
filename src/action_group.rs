//! ActionGroup (`style/_actions.scss`).

use crate::class;
use crate::testid::with_testid;
use yew::prelude::*;

#[derive(Properties, Default, PartialEq)]
pub struct ActionGroupProps {
    /// At the end of its row, or of its own line.
    #[prop_or_default]
    pub end: bool,
    /// Quiet icon actions, closer together.
    #[prop_or_default]
    pub quiet: bool,
    #[prop_or_default]
    pub nowrap: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

impl ActionGroupProps {
    /// Its classes, for markup that is not an [`ActionGroup`]: `end` at its
    /// row's end, `quiet` for quiet icon actions, `nowrap` on one line.
    pub fn classes(&self) -> Classes {
        classes!(
            class::ACTION_GROUP,
            self.end.then_some(class::END),
            self.quiet.then_some(class::QUIET),
            self.nowrap.then_some(class::NOWRAP)
        )
    }
}

/// The buttons that end a form, a panel or a section, the primary first.
#[function_component]
pub fn ActionGroup(props: &ActionGroupProps) -> Html {
    with_testid(
        html! {
            <div class={classes!(props.classes(), props.class.clone())}>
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
    fn modifiers_follow_the_props() {
        assert_eq!(
            names(ActionGroupProps::default().classes()),
            [class::ACTION_GROUP]
        );
        assert_eq!(
            names(
                ActionGroupProps {
                    end: true,
                    quiet: true,
                    nowrap: true,
                    ..Default::default()
                }
                .classes()
            ),
            [class::ACTION_GROUP, class::END, class::QUIET, class::NOWRAP]
        );
    }
}
