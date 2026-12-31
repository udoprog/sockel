use leptos::children::ToChildren;
use leptos::prelude::*;
use sockel_leptos08::{
    Button, ButtonSize, EmptyState, EmptyStateProps, ErrorBox, ErrorBoxProps, Glyph, Icon, Notice,
    NoticeProps,
};

use super::Fields;
use crate::pages::notices::{CAUSE_LIST, EmptyShown, ErrorShown, ErrorTold, NoticeShown};

pub fn notice(state: ArcRwSignal<NoticeShown>, on: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let shape = set.get(|s| (s.open, s.icon, s.action, s.close));
    let words = set.get(|s| s.text.of("Your changes were saved"));
    (move || {
        let (open, icon, action, close) = shape.get();
        open.then(|| {
            let mut props = NoticeProps::builder()
                .tone(set.twin(|s| s.tone))
                .children(ToChildren::to_children(move || move || words.get()))
                .build();
            props.icon = icon.then(|| ViewFn::from(|| view! { <Icon glyph=Glyph::Check /> }));
            props.action = action
                .then(|| ViewFn::from(|| view! { <Button size=ButtonSize::Small>"Undo"</Button> }));
            props.on_dismiss = close.then(|| Callback::new(move |_| on.run(())));
            Notice(props)
        })
    })
    .into_any()
}

pub fn error_box(state: ArcRwSignal<ErrorShown>, on: Callback<ErrorTold>) -> AnyView {
    let set = Fields::new(state);
    let shape = set.get(|s| (s.retry, s.icon, s.dismiss));
    let words = set.get(|s| s.text.of("The list is not available right now"));
    (move || {
        let (retry, icon, dismiss) = shape.get();
        let mut props = ErrorBoxProps::builder()
            .title(set.get(|s| s.titled.then(|| "Could not load the items".to_owned())))
            .cause(set.get(|s| s.cause_text()))
            .causes(set.get(|s| {
                let causes = if s.causes { CAUSE_LIST } else { &[] };
                causes.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>()
            }))
            .retrying(set.get(|s| s.retrying))
            .children(ToChildren::to_children(move || move || words.get()))
            .build();
        props.on_retry = retry.then(|| Callback::new(move |_| on.run(ErrorTold::Retry)));
        props.icon = icon.then(|| ViewFn::from(|| "!"));
        props.on_dismiss = dismiss.then(|| Callback::new(move |_| on.run(ErrorTold::Dismiss)));
        ErrorBox(props)
    })
    .into_any()
}

pub fn empty_state(state: ArcRwSignal<EmptyShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let shape = set.get(|s| (s.icon, !s.hint_text().is_empty(), s.actions));
    let hint = set.get(|s| s.hint_text());
    (move || {
        let (icon, has_hint, actions) = shape.get();
        let mut props = EmptyStateProps::builder()
            .title(set.get(|s| s.title.of("No items yet")))
            .compact(set.get(|s| s.compact))
            .bare_icon(set.get(|s| s.bare_icon))
            .build();
        props.icon = icon.then(|| ViewFn::from(|| view! { <Icon glyph=Glyph::Search /> }));
        props.hint = has_hint.then(|| ViewFn::from(move || move || hint.get()));
        props.children = actions.then(|| {
            ToChildren::to_children(|| view! { <Button size=ButtonSize::Small>"Add item"</Button> })
        });
        EmptyState(props)
    })
    .into_any()
}
