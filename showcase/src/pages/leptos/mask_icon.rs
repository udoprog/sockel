use leptos::prelude::*;
use sockel_leptos08::{Cluster, IconButton, MaskIcon, Stack, mask_icon_style};

use super::{Fields, joined};
use crate::class;
use crate::pages::mask_icon::{SET, Shown, data_url, url_of};

pub fn mask_icons(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let pick = set.get(|s| s.pick);
    let size = set.get(|s| s.size);
    let label = MaybeProp::from(set.get(|s| s.labelled.then(|| s.pick.to_owned())));
    let url = Signal::derive(move || url_of(pick.get()));
    let style = move || (!size.get().is_empty()).then(|| size.get());
    let call = move || {
        let path = format!("icons/{}.svg", pick.get());
        format!(
            "mask_icon_style(\"{path}\") → \"{}\"",
            mask_icon_style(&path)
        )
    };
    let all = SET
        .iter()
        .map(|(stem, svg)| {
            view! {
                <span class=class::OUTLINED style=style title=*stem>
                    <MaskIcon url=data_url(svg) />
                </span>
            }
        })
        .collect_view();
    view! {
        <Stack>
            <code class=class::CLASS_CALL>{call}</code>
            <Cluster>{all}</Cluster>
            <div style=style>
                <Cluster>
                    <span>
                        <MaskIcon url label />
                    </span>
                    <IconButton class=joined(&[class::BUTTON, class::PRIMARY])>
                        <MaskIcon url />
                        <span class=class::LABEL_TEXT>{move || pick.get()}</span>
                    </IconButton>
                    <IconButton
                        class=joined(&[class::BUTTON, class::GHOST, sockel_leptos08::class::ICON])
                        title=Signal::derive(move || pick.get().to_owned())>
                        <MaskIcon url label />
                    </IconButton>
                </Cluster>
            </div>
        </Stack>
    }
    .into_any()
}
