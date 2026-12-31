//! ActionGroup (`style/_actions.scss`).

use leptos::prelude::*;

use crate::class;
use crate::props::{get, own, tagged};

class_options! {
    /// An [`ActionGroup`]'s classes, for markup that is not one: `end` at its
    /// row's end, `quiet` for quiet icon actions, `nowrap` on one line.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ActionGroupBox {
        pub end: bool,
        pub quiet: bool,
        pub nowrap: bool,
    }
}

impl ActionGroupBox {
    pub fn classes(&self) -> String {
        classes!(
            class::ACTION_GROUP,
            self.end.then_some(class::END),
            self.quiet.then_some(class::QUIET),
            self.nowrap.then_some(class::NOWRAP)
        )
    }
}

/// The buttons that end a form, a panel or a section, the primary first.
#[component]
pub fn ActionGroup(
    /// At the end of its row, or of its own line.
    #[prop(into, optional)]
    end: Signal<bool>,
    /// Quiet icon actions, closer together.
    #[prop(into, optional)]
    quiet: Signal<bool>,
    #[prop(into, optional)] nowrap: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = ActionGroupBox::default()
            .end(get(end))
            .quiet(get(quiet))
            .nowrap(get(nowrap));
        classes!(options.classes(), own(class))
    };
    tagged("div", classes, testid, children)
}
