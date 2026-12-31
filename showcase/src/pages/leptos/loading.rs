use std::sync::Arc;

use leptos::prelude::*;
use sockel_leptos08::{
    Button, Loadable, LoadableProps, RowList, RowListItem, Skeleton, SkeletonShape, Spinner,
};

use super::Fields;
use crate::pages::loading::{LoadableShown, SkeletonShown, SpinnerShown};

/// The rows both pages show.
fn rows(count: Signal<usize>) -> impl IntoView {
    view! {
        <RowList divided=true>
            {move || {
                (1..=count.get())
                    .map(|n| {
                        view! { <RowListItem name=move || format!("Row {n}") /> }
                    })
                    .collect_view()
            }}
        </RowList>
    }
}

pub fn spinner(state: ArcRwSignal<SpinnerShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let words = set.get(|s| s.text.of("Saving your changes"));
    view! {
        <p>
            <Spinner label=set.get(|s| s.label.then(|| "Saving".to_owned())) />
            {move || format!(" {}", words.get())}
        </p>
        <Button busy=true>"Save"</Button>
    }
    .into_any()
}

pub fn skeleton(state: ArcRwSignal<SkeletonShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let count = set.get(|s| s.count);
    let compare = set.get(|s| s.compare);
    view! {
        <Skeleton shape=set.twin(|s| s.shape) count
            width=set.get(|s| (!s.width.is_empty()).then(|| s.width.to_owned())) />
        {move || compare.get().then(|| rows(count))}
    }
    .into_any()
}

pub fn loadable(state: ArcRwSignal<LoadableShown>, on: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let count = set.get(|s| s.rows);
    let shape = set.get(|s| (s.delay, s.custom, s.retry));
    (move || {
        let (delay, custom, retry) = shape.get();
        let mut props = LoadableProps::builder()
            .state(set.twin(|s| s.state))
            .rows(count)
            .empty_delay(delay)
            .error(set.get(|s| s.message.of("Could not load the items")))
            .retrying(set.get(|s| s.retrying))
            .build();
        props.placeholder = custom
            .then(|| ViewFn::from(|| view! { <Skeleton shape=SkeletonShape::Line count=4 /> }));
        props.on_retry = retry.then(|| Callback::new(move |_| on.run(())));
        props.children = Some(Arc::new(move || rows(count).into_any()));
        Loadable(props)
    })
    .into_any()
}
