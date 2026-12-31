//! Panel: a bordered ground over a list or a view, holding its filters or a
//! short form (`style/_panel.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, own, text};
use crate::testid::ATTR;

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

impl PanelBox {
    pub fn classes(&self) -> String {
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
#[component]
pub fn Panel(
    #[prop(into, optional)] ground: Signal<PanelGround>,
    /// One row that wraps, rather than a column.
    #[prop(into, optional)]
    line: Signal<bool>,
    /// Centred in its column.
    #[prop(into, optional)]
    centered: Signal<bool>,
    /// In `--text-sm` type (`class::SMALL`).
    #[prop(into, optional)]
    small: Signal<bool>,
    /// What the panel holds, for assistive technology (a `group`'s name).
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = PanelBox::default()
            .ground(get(ground))
            .line(get(line))
            .centered(get(centered))
            .small(get(small));
        classes!(options.classes(), own(class))
    };
    view! {
        <div role=move || own(label).map(|_| "group") aria-label=text(label) class={classes}
            {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
        </div>
    }
}
