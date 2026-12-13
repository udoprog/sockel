//! CastPlayer: a recorded terminal session played in a terminal's window
//! (`style/_cast-player.scss`).

use std::fmt::Write;
use std::rc::Rc;
use std::time::Duration;

use yew::prelude::*;

use crate::breakpoint::use_reduced_motion;
use crate::cast::{Cast, CastTheme, Size};
use crate::cast_playback::{Pace, Playback, due};
use crate::cast_screen::{Fit, Look, Paint, Run, Screens};
use crate::class;
use crate::l10n::{Say, id, label, use_translator};
use crate::testid::with_testid;
use crate::timer::{Frame, Timer};
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon};

/// What a [`CastPlayer`]'s playback came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CastPlayback {
    /// It started, or goes on.
    Playing,
    /// It stopped before the end.
    Paused,
    /// It reached the end, which one that is `looped` does not.
    Ended,
}

#[derive(Properties, PartialEq)]
pub struct CastPlayerProps {
    /// The recording, from [`Cast::parse`].
    pub cast: Rc<Cast>,
    /// The time the screen is shown at until it is first played, from the
    /// recording's start: its end when left out.
    #[prop_or_default]
    pub at: Option<Duration>,
    /// Plays by itself, unless the user asks for less motion
    /// (`prefers-reduced-motion`): the screen is then still until the button is
    /// pressed.
    #[prop_or_default]
    pub autoplay: bool,
    /// Starts again a moment after the end, for as long as it is not paused.
    #[prop_or_default]
    pub looped: bool,
    /// How many times faster than it was recorded it is played; one that is not
    /// above zero is 1.
    #[prop_or(1.0)]
    pub speed: f64,
    /// The longest pause, in seconds: longer ones are cut to it. The
    /// recording's own limit when left out or not above zero, else none.
    #[prop_or_default]
    pub idle_limit: Option<f64>,
    /// Where playing starts, each time, from the recording's start.
    #[prop_or_default]
    pub start: Duration,
    /// The bar with the play button, at the window's foot.
    #[prop_or(true)]
    pub controls: bool,
    /// Told when it starts, pauses and ends.
    #[prop_or_default]
    pub on_playback: Callback<CastPlayback>,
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
/// screen: the recording's title, its rows as text that can be selected, and a
/// button that plays it. It has the size of the largest terminal in the
/// recording, so the page holds still while it plays, and its type shrinks to
/// fit a narrower container.
#[function_component]
pub fn CastPlayer(props: &CastPlayerProps) -> Html {
    let phrases = use_translator();
    let still = use_reduced_motion();
    let cast = &props.cast;

    let title = props
        .title
        .clone()
        .or_else(|| cast.title().or(cast.command()).map(|t| t.to_owned().into()));
    let name = props.label.clone().or_else(|| title.clone());
    let label = label(&phrases, &name, id!("sockel-cast-player-label"));
    let theme = cast.theme().filter(|_| !props.ignore_theme);
    let pace = Pace {
        speed: props.speed,
        idle_limit: props.idle_limit,
        start: props.start,
        looped: props.looped,
    };

    with_testid(
        html! {
            <div class={classes!(cast_player(), props.class.clone())} role="group"
                aria-label={label} style={window_style(cast.bounds(), theme)}>
                <div class={class::CAST_PLAYER_WINDOW}>
                    <div class={class::CAST_PLAYER_BAR}>
                        <span class={class::CAST_PLAYER_TITLE}>{ title }</span>
                    </div>
                    <Player {cast} at={props.at} autoplay={props.autoplay && !still} {pace}
                        controls={props.controls} on_playback={props.on_playback.clone()} />
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, PartialEq)]
struct PlayerProps {
    cast: Rc<Cast>,
    at: Option<Duration>,
    autoplay: bool,
    pace: Pace,
    controls: bool,
    on_playback: Callback<CastPlayback>,
}

enum PlayerMsg {
    Autoplay,
    Toggle,
    Wake,
    Draw,
}

/// The screen and the controls. While it plays, one timer waits for the next
/// change, then one animation frame draws all that is due by then.
struct Player {
    playback: Playback,
    screens: Screens,
    rows: Vec<Rc<Vec<Run>>>,
    /// None until it is first played.
    state: Option<CastPlayback>,
    /// Playing because of `autoplay`, not the button.
    by_itself: bool,
    next: Option<Next>,
    toggle: Callback<MouseEvent>,
}

/// What it waits for, let go when dropped.
enum Next {
    Change { _timer: Timer },
    Frame { _frame: Frame },
}

impl Component for Player {
    type Message = PlayerMsg;
    type Properties = PlayerProps;

    fn create(ctx: &Context<Self>) -> Self {
        let PlayerProps { cast, pace, .. } = ctx.props();
        let mut player = Self {
            playback: Playback::new(cast.clone(), *pace),
            screens: Screens::new(cast.clone()),
            rows: Vec::new(),
            state: None,
            by_itself: false,
            next: None,
            toggle: ctx.link().callback(|_| PlayerMsg::Toggle),
        };
        player.draw_still(ctx);
        player
    }

    fn rendered(&mut self, ctx: &Context<Self>, first: bool) {
        // Not in `create`, which also runs on a server.
        if first && ctx.props().autoplay {
            ctx.link().send_message(PlayerMsg::Autoplay);
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: PlayerMsg) -> bool {
        match msg {
            PlayerMsg::Autoplay => {
                self.autoplay(ctx);
                true
            }
            PlayerMsg::Toggle => {
                let now = now();
                self.by_itself = false;
                match self.state {
                    Some(CastPlayback::Playing) => self.pause(ctx, now),
                    Some(CastPlayback::Paused) => {
                        self.playback.resume(now);
                        self.play(ctx, now);
                    }
                    None | Some(CastPlayback::Ended) => {
                        self.playback.start(now);
                        self.play(ctx, now);
                    }
                }
                true
            }
            PlayerMsg::Wake => {
                if self.state == Some(CastPlayback::Playing) {
                    let link = ctx.link().clone();
                    self.next = Frame::start(move || link.send_message(PlayerMsg::Draw))
                        .map(|frame| Next::Frame { _frame: frame });
                }
                false
            }
            PlayerMsg::Draw => self.state == Some(CastPlayback::Playing) && self.step(ctx, now()),
        }
    }

    fn changed(&mut self, ctx: &Context<Self>, old: &PlayerProps) -> bool {
        let props = ctx.props();
        let playing = self.state == Some(CastPlayback::Playing);

        if props.cast != old.cast {
            *self = <Self as Component>::create(ctx);
            if props.autoplay {
                self.autoplay(ctx);
            } else if playing {
                props.on_playback.emit(CastPlayback::Paused);
            }
            return true;
        }

        if props.pace != old.pace {
            let now = now();
            self.playback.set(props.pace, now);
            match self.state {
                Some(CastPlayback::Playing) => {
                    self.step(ctx, now);
                }
                Some(_) => {
                    self.draw(self.playback.due(now));
                }
                None => {}
            }
        }
        if props.at != old.at && self.state.is_none() {
            self.draw_still(ctx);
        }
        if props.autoplay && !old.autoplay {
            self.autoplay(ctx);
        } else if !props.autoplay && self.by_itself && playing {
            self.pause(ctx, now());
        }
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        html! {
            <>
                <div class={class::CAST_PLAYER_SCREEN}>
                    { for self.rows.iter().map(|runs| html! { <Row {runs} /> }) }
                </div>
                if ctx.props().controls {
                    <Controls state={self.state} toggle={&self.toggle} />
                }
            </>
        }
    }
}

impl Player {
    fn enter(&mut self, ctx: &Context<Self>, state: CastPlayback) {
        self.state = Some(state);
        ctx.props().on_playback.emit(state);
    }

    fn autoplay(&mut self, ctx: &Context<Self>) {
        if self.state.is_none() {
            let now = now();
            self.by_itself = true;
            self.playback.start(now);
            self.play(ctx, now);
        }
    }

    fn play(&mut self, ctx: &Context<Self>, now: f64) {
        self.enter(ctx, CastPlayback::Playing);
        self.step(ctx, now);
    }

    fn pause(&mut self, ctx: &Context<Self>, now: f64) {
        self.next = None;
        self.playback.stop(now);
        self.draw(self.playback.due(now));
        self.enter(
            ctx,
            if self.playback.ended(now) {
                CastPlayback::Ended
            } else {
                CastPlayback::Paused
            },
        );
    }

    /// Draws what is due and waits for what comes next. Whether anything
    /// changed.
    fn step(&mut self, ctx: &Context<Self>, at: f64) -> bool {
        if self.playback.ended(at) {
            self.pause(ctx, at);
            return true;
        }
        let changed = self.draw(self.playback.due(at));

        // Less the time the drawing took.
        let wait = self
            .playback
            .wait(at)
            .saturating_sub((now() - at).max(0.0) as u32);
        let link = ctx.link().clone();
        self.next = Timer::start(wait, move || link.send_message(PlayerMsg::Wake))
            .map(|timer| Next::Change { _timer: timer });
        changed
    }

    fn draw_still(&mut self, ctx: &Context<Self>) {
        let PlayerProps { cast, at, .. } = ctx.props();
        self.draw(due(cast, at.unwrap_or(Duration::MAX)));
    }

    /// Goes to the screen after `count` events. Whether it is another.
    fn draw(&mut self, count: usize) -> bool {
        self.screens.seek(count);
        let rows = self.screens.rows();
        let changed = !rows.iter().eq(self.rows.iter().map(|runs| &**runs));
        if changed {
            self.rows = rows.into_iter().map(Rc::new).collect();
        }
        changed
    }
}

/// The clock playback follows, in milliseconds.
fn now() -> f64 {
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or(0.0, |performance| performance.now())
}

#[derive(Properties, PartialEq)]
struct ControlsProps {
    state: Option<CastPlayback>,
    toggle: Callback<MouseEvent>,
}

#[function_component]
fn Controls(props: &ControlsProps) -> Html {
    let phrases = use_translator();
    let (glyph, words) = match props.state {
        Some(CastPlayback::Playing) => (Glyph::Pause, id!("sockel-cast-player-pause")),
        Some(CastPlayback::Ended) => (Glyph::Replay, id!("sockel-cast-player-replay")),
        None | Some(CastPlayback::Paused) => (Glyph::Play, id!("sockel-cast-player-play")),
    };

    html! {
        <div class={class::CAST_PLAYER_CONTROLS}>
            <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}
                icon={html! { <Icon {glyph} /> }} label={phrases.say(words).to_string()}
                onclick={&props.toggle} />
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
    html! { <div class={class::CAST_PLAYER_ROW}>{ for props.runs.iter().map(run) }</div> }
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
            autoplay: false,
            looped: false,
            speed: 1.0,
            idle_limit: None,
            start: Duration::ZERO,
            controls: false,
            on_playback: Callback::noop(),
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
    fn its_controls_are_there_before_it_plays() {
        for autoplay in [false, true] {
            let html = render(CastPlayerProps {
                controls: true,
                autoplay,
                ..props("", "hello")
            });
            let bar = html.split(class::CAST_PLAYER_CONTROLS).nth(1).unwrap();
            assert!(bar.contains("aria-label=\"Play\""), "{html}");
            // Nothing plays on a server: the still screen is there.
            assert!(html.contains("hello"), "{html}");
        }
        let html = render(props("", ""));
        assert!(!html.contains(class::CAST_PLAYER_CONTROLS), "{html}");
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
