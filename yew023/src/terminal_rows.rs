//! The rows of a terminal's screen as they are drawn: the classes and the
//! style of each run, and of the window around them
//! (`style/_terminal.scss`).

use std::sync::Arc;

use crate::class;
use crate::terminal_screen::{Fit, Look, Paint, Run, Size};

pub(crate) type Rows = Arc<Vec<Arc<Vec<Run>>>>;

/// Puts `new` in the place of `rows`. Whether they differ.
pub(crate) fn replace(rows: &mut Rows, new: Vec<Vec<Run>>) -> bool {
    let changed = !new.iter().eq(rows.iter().map(|runs| &**runs));
    if changed {
        *rows = rows_of(new);
    }
    changed
}

pub(crate) fn rows_of(rows: Vec<Vec<Run>>) -> Rows {
    Arc::new(rows.into_iter().map(Arc::new).collect())
}

/// A window's style: its size, and then `colours`, declarations each after
/// its `;`.
pub(crate) fn window_style(size: Size, colours: Option<&str>) -> String {
    let Size { cols, rows } = size;
    let colours = colours.unwrap_or_default();
    format!("--terminal-cols: {cols}; --terminal-rows: {rows}{colours}")
}

/// What the element around a run has.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RunFace {
    pub classes: Vec<&'static str>,
    pub style: Option<String>,
}

/// None for a run that is its text alone.
pub(crate) fn run_face(run: &Run) -> Option<RunFace> {
    let Look {
        bold,
        italic,
        underline,
        strikethrough,
        ..
    } = run.look;

    if run.fit == Fit::Text && run.look == Look::default() {
        return None;
    }

    let classes = [
        Some(class::TERMINAL_RUN),
        match run.fit {
            Fit::Text => None,
            Fit::Cell => Some(class::CELL),
            Fit::Wide => Some(class::WIDE),
        },
        bold.then_some(class::BOLD),
        italic.then_some(class::ITALIC),
        underline.then_some(class::UNDERLINE),
        strikethrough.then_some(class::STRIKETHROUGH),
    ];
    Some(RunFace {
        classes: classes.into_iter().flatten().collect(),
        style: run_style(&run.look),
    })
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

    #[test]
    fn a_plain_run_is_its_text_alone() {
        let run = |look, fit| Run {
            text: "a".to_owned(),
            look,
            fit,
        };
        assert_eq!(run_face(&run(Look::default(), Fit::Text)), None);
        let bold = Look {
            bold: true,
            ..Look::default()
        };
        assert_eq!(
            run_face(&run(bold, Fit::Wide)),
            Some(RunFace {
                classes: vec![class::TERMINAL_RUN, class::WIDE, class::BOLD],
                style: None,
            })
        );
    }
}
