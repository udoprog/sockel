use leptos::prelude::*;
use sockel_leptos08::{Avatar, Cluster, Image};

use super::{Fields, Twin};
use crate::pages::media::{AvatarShown, ImageShown};

pub fn image(state: ArcRwSignal<ImageShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let shape = set.get(|s| (s.ratio, s.lazy));
    let src = MaybeProp::from(set.get(|s| s.src.map(str::to_owned)));
    let alt = set.get(|s| s.alt.of("A picture"));
    let class = set.get(|s| s.width.to_owned());
    (move || {
        let (ratio, lazy) = shape.get();
        view! { <Image ratio=ratio.twin() src alt lazy class /> }
    })
    .into_any()
}

pub fn avatar(state: ArcRwSignal<AvatarShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let name = set.get(|s| s.name.to_owned());
    let src = MaybeProp::from(set.get(|s| s.src.map(str::to_owned)));
    let size = set.twin(|s| s.size);
    view! {
        <Cluster>
            <Avatar name src size />
            <Avatar name src size />
        </Cluster>
    }
    .into_any()
}
