//! The window a terminal's screen is drawn in (`style/_terminal.scss`), for
//! one an app writes to and one that plays a recording.

use leptos::attr::custom::custom_attribute;
use leptos::either::Either;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, text};
use crate::terminal_rows::{Rows, RunFace, run_face};
use crate::terminal_screen::Run;
use crate::testid::ATTR;

/// The window, its title bar over `children`.
#[component]
pub(crate) fn Window(
    #[prop(into)] class: Signal<String>,
    #[prop(into)] style: Signal<String>,
    title: MaybeProp<String>,
    label: Signal<String>,
    testid: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let click = move |e| {
        if let Some(on_click) = on_click {
            on_click.try_run(e);
        }
    };
    view! {
        <div class=move || get(class) role="group" aria-label=move || get(label)
            style=move || get(style) on:click={click} {..custom_attribute(ATTR, text(testid))}>
            <div class=class::TERMINAL_WINDOW>
                <div class=class::TERMINAL_BAR>
                    <span class=class::TERMINAL_TITLE>{text(title)}</span>
                </div>
                {children()}
            </div>
        </div>
    }
}

/// The rows, each drawn again only when its runs change.
#[component]
pub(crate) fn Screen(#[prop(into)] rows: Signal<Rows>) -> impl IntoView {
    let count = Memo::new(move |_| get(rows).len());
    let row = move |n: usize| {
        let runs = Memo::new(move |_| get(rows).get(n).cloned().unwrap_or_default());
        let runs = move || {
            let runs = runs.try_get().unwrap_or_default();
            runs.iter().map(run).collect_view()
        };
        view! { <div class=class::TERMINAL_ROW>{runs}</div> }
    };
    view! {
        <div class=class::TERMINAL_SCREEN>
            {move || (0..count.try_get().unwrap_or_default()).map(row).collect_view()}
        </div>
    }
}

fn run(run: &Run) -> impl IntoView + use<> {
    let text = run.text.clone();
    match run_face(run) {
        Some(RunFace { classes, style }) => {
            Either::Left(view! { <span class=classes.join(" ") style=style>{text}</span> })
        }
        None => Either::Right(text),
    }
}
