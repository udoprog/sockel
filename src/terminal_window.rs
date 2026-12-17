//! The window a terminal's screen is drawn in (`style/_terminal.scss`), for
//! one an app writes to and one that plays a recording.

use std::rc::Rc;

use yew::prelude::*;

use crate::class;
use crate::terminal_screen::{Fit, Look, Paint, Run, Size};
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
    let Size { cols, rows } = props.size;
    let colours = props.colours.as_deref().unwrap_or_default();
    let style = format!("--terminal-cols: {cols}; --terminal-rows: {rows}{colours}");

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

pub(crate) type Rows = Rc<Vec<Rc<Vec<Run>>>>;

/// Puts `new` in the place of `rows`. Whether they differ.
pub(crate) fn replace(rows: &mut Rows, new: Vec<Vec<Run>>) -> bool {
    let changed = !new.iter().eq(rows.iter().map(|runs| &**runs));
    if changed {
        *rows = Rc::new(new.into_iter().map(Rc::new).collect());
    }
    changed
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
    runs: Rc<Vec<Run>>,
}

/// A row of a terminal's screen, drawn again only when its runs change.
#[function_component]
fn Row(props: &RowProps) -> Html {
    html! { <div class={class::TERMINAL_ROW}>{ for props.runs.iter().map(run) }</div> }
}

fn run(run: &Run) -> Html {
    let text = run.text.clone();
    let Look {
        bold,
        italic,
        underline,
        strikethrough,
        ..
    } = run.look;

    if run.fit == Fit::Text && run.look == Look::default() {
        return html! { { text } };
    }

    let class = classes!(
        class::TERMINAL_RUN,
        match run.fit {
            Fit::Text => None,
            Fit::Cell => Some(class::CELL),
            Fit::Wide => Some(class::WIDE),
        },
        bold.then_some(class::BOLD),
        italic.then_some(class::ITALIC),
        underline.then_some(class::UNDERLINE),
        strikethrough.then_some(class::STRIKETHROUGH),
    );
    html! { <span {class} style={run_style(&run.look)}>{ text }</span> }
}

fn run_style(look: &Look) -> Option<String> {
    let mut text = look.text.map(css);
    let ground = look.ground.map(css);

    if look.faint {
        text = Some(format!(
            "color-mix(in srgb, {} 70%, {})",
            css(look.text.unwrap_or(Paint::Text)),
            css(look.ground.unwrap_or(Paint::Ground)),
        ));
    }
    let style = [("color", text), ("background-color", ground)]
        .into_iter()
        .filter_map(|(name, value)| Some(format!("{name}: {}", value?)))
        .collect::<Vec<_>>()
        .join("; ");
    (!style.is_empty()).then_some(style)
}

fn css(paint: Paint) -> String {
    match paint {
        Paint::Text => String::from("var(--terminal-text)"),
        Paint::Ground => String::from("var(--terminal-ground)"),
        Paint::Palette(n) => format!("var(--terminal-{n})"),
        Paint::Rgb(rgb) => rgb.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal_screen::Rgb;

    #[test]
    fn faint_text_is_mixed_into_its_background() {
        let style = |look| run_style(&look).unwrap();
        let faint = Look {
            faint: true,
            ..Look::default()
        };
        assert_eq!(
            style(faint),
            "color: color-mix(in srgb, var(--terminal-text) 70%, var(--terminal-ground))"
        );
        assert_eq!(
            style(Look {
                text: Some(Paint::Palette(2)),
                ground: Some(Paint::Rgb(Rgb(1, 2, 3))),
                ..faint
            }),
            "color: color-mix(in srgb, var(--terminal-2) 70%, #010203); background-color: #010203"
        );
        assert_eq!(run_style(&Look::default()), None);
    }
}
