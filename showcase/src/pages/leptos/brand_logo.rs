use leptos::prelude::*;
use sockel_leptos08::{BrandLogo, Button, Cluster, Stack};

use super::Fields;
use crate::class;
use crate::pages::brand_logo::Shown;

pub fn brand_logo(state: ArcRwSignal<Shown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let style = set.get(|s| s.size);
    let src = set.get(|s| s.src.clone());
    let dark = MaybeProp::from(set.get(|s| s.dark.clone()));
    let theme = MaybeProp::from(set.get(|s| s.theme.map(super::Twin::twin)));
    view! {
        <Stack>
            <div style=move || (!style.get().is_empty()).then(|| style.get())>
                <Cluster>
                    <span class=class::OUTLINED>
                        <BrandLogo src dark alt="GitHub" theme />
                    </span>
                    <Button icon=move || view! { <BrandLogo src dark alt="" theme /> }>
                        "Source on GitHub"
                    </Button>
                </Cluster>
            </div>
        </Stack>
    }
    .into_any()
}
