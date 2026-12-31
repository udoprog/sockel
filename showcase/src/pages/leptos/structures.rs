use leptos::prelude::*;
use sockel_leptos08::{Panel, Seam, Toolbar, ToolbarPart, ToolbarSpacer};

use super::{Fields, joined};
use crate::class;
use crate::pages::structures::{BandShown, PanelShown, SeamShown, SeamTold};

pub fn seam(state: ArcRwSignal<SeamShown>, on: Callback<SeamTold>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text);
    let pane = move |name: &'static str| move || view! { <div class=class::SAMPLE>{move || text.get().of(name)}</div> };
    view! {
        <Seam class=class::SEAM_BOX at=set.get(|s| s.at)
            on_change=move |share| on.run(SeamTold::Changed(share))
            on_settle=move |share| on.run(SeamTold::Settled(share))
            axis=set.twin(|s| s.axis) min=set.get(|s| s.min) max=set.get(|s| s.max)
            start=pane("Start pane") end=pane("End pane") />
    }
    .into_any()
}

pub fn tool_band(state: ArcRwSignal<BandShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let tools = set.get(|s| (s.count, s.text, s.disabled, s.small));
    let part = move |name: &'static str, ruled: Signal<bool>| {
        view! {
            <ToolbarPart ruled>
                {move || {
                    let (count, text, disabled, small) = tools.get();
                    let small = if small { class::SMALL } else { "" };
                    (1..=count)
                        .map(|n| {
                            view! {
                                <button type="button" disabled=disabled
                                    class=joined(&[class::BUTTON, small])>
                                    <span class=class::LABEL_TEXT>
                                        {text.of(&format!("{name} {n}"))}
                                    </span>
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </ToolbarPart>
        }
    };
    let ruled = set.get(|s| s.ruled);
    view! {
        <Toolbar label="Showcase band" band=set.get(|s| s.band) chrome=set.get(|s| s.chrome)
            search=set.get(|s| s.search)>
            {part("View", Signal::stored(false))}
            {part("Edit", ruled)}
            <ToolbarSpacer />
            {part("End", ruled)}
        </Toolbar>
    }
    .into_any()
}

pub fn panel(state: ArcRwSignal<PanelShown>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let fields = set.get(|s| (s.count, s.text, s.disabled));
    view! {
        <Panel label="Filters" ground=set.twin(|s| s.ground) line=set.get(|s| s.line)
            centered=set.get(|s| s.centered) small=set.get(|s| s.small)>
            {move || {
                let (count, text, disabled) = fields.get();
                (1..=count)
                    .map(|n| {
                        view! {
                            <label class=class::CONTROL_LABEL>
                                <input type="checkbox" disabled=disabled />
                                " "
                                {text.of(&format!("Filter {n}"))}
                            </label>
                        }
                    })
                    .collect_view()
            }}
        </Panel>
    }
    .into_any()
}
