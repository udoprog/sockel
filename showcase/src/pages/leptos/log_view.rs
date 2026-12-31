use leptos::prelude::*;
use sockel_leptos08::{LogGroup, LogRow, LogView};

use super::Fields;
use crate::class;
use crate::pages::conversation::{LogShown, TOOLS};

fn calls() -> AnyView {
    let summary = || format!("{} tool calls", TOOLS.len());
    view! {
        <LogGroup summary count=TOOLS.len()>
            {TOOLS.map(|tool| view! { <p class=class::LOG_ROW>{tool}</p> }).collect_view()}
        </LogGroup>
    }
    .into_any()
}

fn message(n: usize) -> AnyView {
    let text = format!("{n}. A message in the log, as the app renders it.");
    view! { <p class=class::LOG_ROW>{text}</p> }.into_any()
}

pub fn log_view(state: ArcRwSignal<LogShown>, on: Callback<bool>) -> AnyView {
    let set = Fields::new(state);
    let shown = set.get(|s| (s.first, s.last));
    let grouped = set.get(|s| s.grouped);
    let rows = move || {
        let (first, last) = shown.get();
        first..=last
    };
    view! {
        <LogView count=set.get(|s| s.last) label="Transcript" on_follow=on>
            <For each=rows key=|n| *n let:n>
                <LogRow row=n.to_string()>
                    {move || if grouped.get() && n % 5 == 0 { calls() } else { message(n) }}
                </LogRow>
            </For>
        </LogView>
    }
    .into_any()
}
