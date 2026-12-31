use leptos::prelude::*;
use sockel_leptos08::{ActionGroup, Cluster, IconButton};

use super::{Fields, joined};
use crate::class;
use crate::pages::actions::{Group, IconShown};

fn icon() -> impl IntoView {
    view! {
        <svg class=class::SVG_ICON viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"
            fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round">
            <path d="M8 3v10M3 8h10" />
        </svg>
    }
}

pub fn action_group(state: ArcRwSignal<Group>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let buttons = set.get(|s| (s.quiet, s.count, s.text));
    let in_row = set.get(|s| s.in_row);
    let group = move || {
        view! {
            <ActionGroup end=set.get(|s| s.end) quiet=set.get(|s| s.quiet)
                nowrap=set.get(|s| s.nowrap)>
                {move || {
                    let (quiet, count, text) = buttons.get();
                    (1..=count)
                        .map(|n| {
                            let class = if quiet {
                                joined(&[class::BUTTON, class::GHOST, sockel_leptos08::class::ICON])
                            } else {
                                joined(&[class::BUTTON, if n == 1 { class::PRIMARY } else { "" }])
                            };
                            let label = (!quiet).then(|| {
                                view! {
                                    <span class=class::LABEL_TEXT>
                                        {text.of(&format!("Action {n}"))}
                                    </span>
                                }
                            });
                            view! {
                                <IconButton class title=format!("Action {n}")>
                                    {icon()}
                                    {label}
                                </IconButton>
                            }
                        })
                        .collect_view()
                }}
            </ActionGroup>
        }
    };

    (move || {
        if in_row.get() {
            view! {
                <Cluster class=class::OUTLINED>
                    <span>"Saved two minutes ago"</span>
                    {group()}
                </Cluster>
            }
            .into_any()
        } else {
            view! { <div class=class::OUTLINED>{group()}</div> }.into_any()
        }
    })
    .into_any()
}

pub fn icon_button(state: ArcRwSignal<IconShown>, on: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let shape = set.get(|s| (s.trailing, s.alone(), s.text));
    let status = set.get(|s| s.status());
    view! {
        <Cluster>
            <IconButton class=set.get(|s| s.class()) trailing=set.get(|s| s.trailing)
                disabled=set.get(|s| s.disabled)
                dialog=set.get(|s| s.dialog.then_some(s.open)) title="Add an item"
                label=set.get(|s| s.named.then(|| "Add an item to the list".to_owned()))
                on_click=move |_| on.run(())>
                {move || {
                    let (trailing, alone, text) = shape.get();
                    let label = (!alone).then(|| {
                        view! { <span class=class::LABEL_TEXT>{text.of("Add an item")}</span> }
                    });
                    if trailing {
                        view! { {label} {icon()} }.into_any()
                    } else {
                        view! { {icon()} {label} }.into_any()
                    }
                }}
            </IconButton>
            <span class=class::CONTROL_LABEL>{move || status.get()}</span>
        </Cluster>
    }
    .into_any()
}
