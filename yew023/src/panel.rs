//! Panel: a bordered ground over a list or a view, holding its filters or a
//! short form (`style/_panel.scss`).

use crate::class;
use crate::testid::with_testid;
use yew::prelude::*;

/// What a panel stands on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PanelGround {
    /// A sunken ground inside a ring.
    #[default]
    Sunk,
    /// A rounded accent tint: one line of a form, as a chip.
    Tint,
    /// No ground or ring, only the spacing.
    Bare,
}

#[derive(Properties, Default, PartialEq)]
pub struct PanelProps {
    #[prop_or_default]
    pub ground: PanelGround,
    /// One row that wraps, rather than a column.
    #[prop_or_default]
    pub line: bool,
    /// Centred in its column.
    #[prop_or_default]
    pub centered: bool,
    /// In `--text-sm` type (`class::SMALL`).
    #[prop_or_default]
    pub small: bool,
    /// What the panel holds, for assistive technology (a `group`'s name).
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

class_options! {
    /// A [`Panel`]'s classes, for markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct PanelBox {
        pub ground: PanelGround,
        pub line: bool,
        pub centered: bool,
        pub small: bool,
    }
}

impl PanelProps {
    fn options(&self) -> PanelBox {
        PanelBox::default()
            .ground(self.ground)
            .line(self.line)
            .centered(self.centered)
            .small(self.small)
    }
}

impl PanelBox {
    pub fn classes(&self) -> Classes {
        let ground = match self.ground {
            PanelGround::Sunk => None,
            PanelGround::Tint => Some(class::TINT),
            PanelGround::Bare => Some(class::BARE),
        };

        classes!(
            class::PANEL_BOX,
            self.line.then_some(class::LINE),
            ground,
            self.centered.then_some(class::CENTER),
            self.small.then_some(class::SMALL)
        )
    }
}

/// As wide as what it holds, never wider than its column.
#[function_component]
pub fn Panel(props: &PanelProps) -> Html {
    let role = props.label.is_some().then_some("group");

    with_testid(
        html! {
            <div {role} aria-label={props.label.clone()}
                class={classes!(props.options().classes(), props.class.clone())}>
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

    fn panel(ground: PanelGround, line: bool, centered: bool) -> Classes {
        PanelBox::default()
            .ground(ground)
            .line(line)
            .centered(centered)
            .classes()
    }

    #[test]
    fn a_panel_names_only_what_differs_from_its_defaults() {
        assert_eq!(
            names(panel(PanelGround::Sunk, false, false)),
            [class::PANEL_BOX]
        );
        assert_eq!(
            names(panel(PanelGround::Sunk, true, false)),
            [class::PANEL_BOX, class::LINE]
        );
        assert_eq!(
            names(panel(PanelGround::Tint, true, false)),
            [class::PANEL_BOX, class::LINE, class::TINT]
        );
        assert_eq!(
            names(panel(PanelGround::Bare, false, true)),
            [class::PANEL_BOX, class::BARE, class::CENTER]
        );
    }
}
