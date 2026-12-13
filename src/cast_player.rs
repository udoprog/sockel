//! CastPlayer: a recorded terminal session drawn as a terminal's window
//! (`style/_cast-player.scss`).

use std::fmt::Write;
use std::rc::Rc;
use std::time::Duration;

use yew::prelude::*;

use crate::cast::{Cast, CastTheme, Size};
use crate::cast_screen::{Emulator, Fit, Look, Paint, Run};
use crate::class;
use crate::l10n::{id, label, use_translator};
use crate::testid::with_testid;

#[derive(Properties, PartialEq)]
pub struct CastPlayerProps {
    /// The recording, from [`Cast::parse`].
    pub cast: Rc<Cast>,
    /// The time the screen is shown at, from the recording's start: its end
    /// when left out.
    #[prop_or_default]
    pub at: Option<Duration>,
    /// The title bar's text, else the recording's title, else its command.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// The window's accessible name, else its title, else the catalog's.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// Keeps the app's terminal colours where the recording has its own.
    #[prop_or_default]
    pub ignore_theme: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A cast player's classes.
pub fn cast_player() -> Classes {
    classes!(class::CAST_PLAYER)
}

/// A terminal session recorded by asciinema, as a window over the terminal's
/// screen: the recording's title, then its rows as text that can be selected.
/// It has the size of the largest terminal in the recording, so the page
/// holds still whatever the screen shows, and its type shrinks to fit a
/// narrower container.
#[function_component]
pub fn CastPlayer(props: &CastPlayerProps) -> Html {
    let phrases = use_translator();
    let cast = &props.cast;
    let screen = use_memo((cast.clone(), props.at), |(cast, at)| {
        let mut emulator = Emulator::new(cast)?;
        emulator.advance(cast, at.unwrap_or(Duration::MAX));
        Some(
            emulator
                .rows()
                .iter()
                .map(|runs| row(runs))
                .collect::<Html>(),
        )
    });

    let title = props
        .title
        .clone()
        .or_else(|| cast.title().or(cast.command()).map(|t| t.to_owned().into()));
    let name = props.label.clone().or_else(|| title.clone());
    let label = label(&phrases, &name, id!("sockel-cast-player-label"));
    let theme = cast.theme().filter(|_| !props.ignore_theme);

    with_testid(
        html! {
            <div class={classes!(cast_player(), props.class.clone())} role="group"
                aria-label={label} style={window_style(cast.bounds(), theme)}>
                <div class={class::CAST_PLAYER_WINDOW}>
                    <div class={class::CAST_PLAYER_BAR}>
                        <span class={class::CAST_PLAYER_TITLE}>{ title }</span>
                    </div>
                    <div class={class::CAST_PLAYER_SCREEN}>{ (*screen).clone() }</div>
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

fn row(runs: &[Run]) -> Html {
    html! { <div class={class::CAST_PLAYER_ROW}>{ for runs.iter().map(run) }</div> }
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
        class::CAST_PLAYER_RUN,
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

/// The window's size in cells, and the recording's colours over the app's.
fn window_style(size: Size, theme: Option<&CastTheme>) -> String {
    let Size { cols, rows } = size;
    let mut style = format!("--cast-player-cols: {cols}; --cast-player-rows: {rows}");

    if let Some(theme) = theme {
        let _ = write!(
            style,
            "; --terminal-text: {}; --terminal-ground: {}",
            theme.text, theme.ground
        );
        // Eight colours are the bright ones too.
        for (n, colour) in theme.palette.iter().cycle().take(16).enumerate() {
            let _ = write!(style, "; --terminal-{n}: {colour}");
        }
    }
    style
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

    fn render(props: CastPlayerProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<CastPlayer>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props(header: &str, output: &str) -> CastPlayerProps {
        let text = format!(
            "{{\"version\": 2, \"width\": 12, \"height\": 2{header}}}\n{}",
            serde_json::json!([1, "o", output])
        );
        CastPlayerProps {
            cast: Rc::new(Cast::parse(&text).unwrap()),
            at: None,
            title: None,
            label: None,
            ignore_theme: false,
            class: Classes::new(),
            testid: None,
        }
    }

    const THEME: &str = ", \"theme\": {\"fg\": \"#111111\", \"bg\": \"#eeeeee\", \
         \"palette\": \"#000000:#000001:#000002:#000003:#000004:#000005:#000006:#000007\"}";

    #[test]
    fn its_classes() {
        assert_eq!(cast_player().to_string(), class::CAST_PLAYER);
    }

    #[test]
    fn a_frame() {
        let html = render(CastPlayerProps {
            testid: Some("cast".into()),
            ..props(", \"title\": \"Demo\"", "a\x1b[1;31mb\x1b[m日")
        });
        assert_eq!(
            html,
            "<div role=\"group\" aria-label=\"Demo\" \
             style=\"--cast-player-cols: 12; --cast-player-rows: 2\" \
             class=\"sockel-cast-player\" data-testid=\"cast\">\
             <div class=\"sockel-cast-player-window\">\
             <div class=\"sockel-cast-player-bar\">\
             <span class=\"sockel-cast-player-title\">Demo</span></div>\
             <div class=\"sockel-cast-player-screen\">\
             <div class=\"sockel-cast-player-row\">a\
             <span style=\"color: var(--terminal-1)\" \
             class=\"sockel-cast-player-run sockel-bold\">b</span>\
             <span class=\"sockel-cast-player-run sockel-wide\">日</span>\
             <span style=\"color: var(--terminal-ground); background-color: var(--terminal-text)\" \
             class=\"sockel-cast-player-run\"> </span></div>\
             <div class=\"sockel-cast-player-row\"></div></div></div></div>"
        );
    }

    #[test]
    fn it_is_shown_at_a_time() {
        let before = render(CastPlayerProps {
            at: Some(Duration::ZERO),
            ..props("", "hello")
        });
        assert!(!before.contains("hello"), "{before}");
        assert!(render(props("", "hello")).contains("hello"));
    }

    #[test]
    fn its_title_and_name() {
        let both = ", \"title\": \"Recorded\", \"command\": \"make\"";
        let html = render(props(both, ""));
        assert!(html.contains("aria-label=\"Recorded\""), "{html}");
        let html = render(props(", \"command\": \"make\"", ""));
        assert!(html.contains(">make</span>"), "{html}");
        let html = render(CastPlayerProps {
            title: Some("Given".into()),
            label: Some("Named".into()),
            ..props(both, "")
        });
        assert!(html.contains(">Given</span>"), "{html}");
        assert!(html.contains("aria-label=\"Named\""), "{html}");
        let html = render(props("", ""));
        assert!(html.contains("aria-label=\"Terminal recording\""), "{html}");
    }

    #[test]
    fn the_recording_s_colours_unless_ignored() {
        let html = render(props(THEME, ""));
        for set in [
            "--terminal-text: #111111;",
            "--terminal-ground: #eeeeee;",
            "--terminal-1: #000001;",
            "--terminal-9: #000001;",
            "--terminal-15: #000007\"",
        ] {
            assert!(html.contains(set), "{set}: {html}");
        }
        let html = render(CastPlayerProps {
            ignore_theme: true,
            ..props(THEME, "")
        });
        assert!(!html.contains("--terminal-1:"), "{html}");
    }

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
                ground: Some(Paint::Rgb(crate::cast::Rgb(1, 2, 3))),
                ..faint
            }),
            "color: color-mix(in srgb, var(--terminal-2) 70%, #010203); background-color: #010203"
        );
        assert_eq!(run_style(&Look::default()), None);
    }

    #[test]
    fn output_is_text_not_markup() {
        let html = render(props("", "<b>&\x1b[?25l"));
        assert!(html.contains("&lt;b&gt;&amp;"), "{html}");
    }
}
