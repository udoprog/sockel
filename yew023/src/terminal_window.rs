//! The window a terminal's screen is drawn in (`style/_terminal.scss`), for
//! one an app writes to and one that plays a recording.

use std::sync::Arc;

use yew::prelude::*;

use crate::class;
use crate::terminal_rows::{Rows, RunFace, run_face, window_style};
use crate::terminal_screen::{Run, Size};
use crate::testid::with_testid;

#[derive(Properties, PartialEq)]
pub(crate) struct WindowProps {
    pub class: Classes,
    pub size: Size,
    /// Declarations that follow the size's, each after its `;`.
    #[prop_or_default]
    pub colours: Option<String>,
    pub title: Option<AttrValue>,
    pub label: AttrValue,
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
    pub children: Html,
}

/// The window, its title bar over `children`.
#[function_component]
pub(crate) fn Window(props: &WindowProps) -> Html {
    let style = window_style(props.size, props.colours.as_deref());

    with_testid(
        html! {
            <div class={props.class.clone()} role="group" aria-label={&props.label} {style}
                onclick={props.onclick.clone()}>
                <div class={class::TERMINAL_WINDOW}>
                    <div class={class::TERMINAL_BAR}>
                        <span class={class::TERMINAL_TITLE}>{ props.title.clone() }</span>
                    </div>
                    { props.children.clone() }
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, PartialEq)]
pub(crate) struct ScreenProps {
    pub rows: Rows,
}

/// The rows, left alone when only what is around them changes.
#[function_component]
pub(crate) fn Screen(props: &ScreenProps) -> Html {
    html! {
        <div class={class::TERMINAL_SCREEN}>
            { for props.rows.iter().map(|runs| html! { <Row {runs} /> }) }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct RowProps {
    runs: Arc<Vec<Run>>,
}

/// A row of a terminal's screen, drawn again only when its runs change.
#[function_component]
fn Row(props: &RowProps) -> Html {
    html! { <div class={class::TERMINAL_ROW}>{ for props.runs.iter().map(run) }</div> }
}

fn run(run: &Run) -> Html {
    let text = run.text.clone();
    match run_face(run) {
        Some(RunFace { classes, style }) => {
            html! { <span class={Classes::from(classes)} {style}>{ text }</span> }
        }
        None => html! { { text } },
    }
}
