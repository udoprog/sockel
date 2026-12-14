//! CastPlayer: a recorded terminal session played in a terminal's window
//! (`style/_cast-player.scss`).

use std::fmt::Write;
use std::rc::Rc;
use std::time::Duration;

use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::breakpoint::use_reduced_motion;
use crate::cast::{Cast, CastTheme, Size};
use crate::cast_playback::{Jump, Pace, Playback, clock, due};
use crate::cast_screen::{Fit, Look, Paint, Run, Screens};
use crate::class;
use crate::l10n::{Say, args, id, label, use_translator};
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
    /// The bar with the play button, the seek bar and the time, at the
    /// window's foot.
    #[prop_or(true)]
    pub controls: bool,
    /// Told when it starts, pauses and ends. Seeking while it does not play
    /// ends it at the end, and else leaves it paused; dragging tells nothing
    /// until released.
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
/// screen: the recording's title, its rows as text that can be selected, a
/// button that plays it and a bar that seeks in it. It has the size of the
/// largest terminal in the recording, so the page holds still while it plays,
/// and its type shrinks to fit a narrower container.
///
/// While its controls have the focus, Space plays and pauses, the arrow keys
/// go five seconds back and forward, and Home and End to the start and the
/// end.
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
    /// The seek bar is held, and playback with it.
    Hold,
    Release,
    Seek(Duration),
    Jump(Jump),
    /// Whether the seek bar has the focus.
    Focus(bool),
}

/// The screen and the controls. While it plays, one timer waits for the next
/// change, then one animation frame draws all that is due by then.
struct Player {
    playback: Playback,
    screens: Screens,
    rows: Rc<Vec<Rc<Vec<Run>>>>,
    /// None until it is first played or sought in.
    state: Option<CastPlayback>,
    /// Playing because of `autoplay`, not the button.
    by_itself: bool,
    /// The place last drawn.
    place: Duration,
    /// The place assistive technology is told. A screen reader speaks each
    /// change of a focused seek bar, so it is then left alone as it plays.
    told: Duration,
    /// Where to seek at the next frame.
    asked: Option<Duration>,
    held: bool,
    /// Sought in since it was held.
    sought: bool,
    focused: bool,
    next: Option<Next>,
    toggle: Callback<MouseEvent>,
    onkeydown: Callback<KeyboardEvent>,
    tell: Callback<PlayerMsg>,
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
        let playback = Playback::new(cast.clone(), *pace);
        let place = playback.place(0.0);
        let mut player = Self {
            playback,
            screens: Screens::new(cast.clone()),
            rows: Rc::default(),
            state: None,
            by_itself: false,
            place,
            told: place,
            asked: None,
            held: false,
            sought: false,
            focused: false,
            next: None,
            toggle: ctx.link().callback(|_| PlayerMsg::Toggle),
            onkeydown: ctx.link().batch_callback(|e: KeyboardEvent| key(&e)),
            tell: ctx.link().callback(|msg| msg),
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
                if self.land(now) {
                    self.settle(ctx, now);
                }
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
                    self.frame(ctx);
                }
                false
            }
            PlayerMsg::Draw => {
                self.next = None;
                let now = now();
                if self.land(now) {
                    if self.held {
                        self.show(ctx, now);
                    } else {
                        self.settle(ctx, now);
                    }
                    return true;
                }
                self.state == Some(CastPlayback::Playing) && self.step(ctx, now)
            }
            PlayerMsg::Hold => {
                let now = now();
                self.held = true;
                self.sought = false;
                if self.state == Some(CastPlayback::Playing) {
                    if self.asked.is_none() {
                        self.next = None;
                    }
                    self.playback.stop(now);
                    self.show(ctx, now);
                }
                true
            }
            PlayerMsg::Release => {
                let now = now();
                let landed = self.land(now);
                let held = std::mem::take(&mut self.held);
                let sought = std::mem::take(&mut self.sought) || landed;

                if held && self.state == Some(CastPlayback::Playing) {
                    self.playback.resume(now);
                    self.step(ctx, now);
                } else if sought {
                    self.settle(ctx, now);
                }
                held || sought
            }
            PlayerMsg::Seek(place) => {
                self.ask(ctx, place);
                false
            }
            PlayerMsg::Jump(jump) => {
                let from = self.asked.unwrap_or_else(|| self.playback.place(now()));
                self.ask(ctx, self.playback.jump(from, jump));
                false
            }
            PlayerMsg::Focus(focused) => {
                self.focused = focused;
                false
            }
        }
    }

    fn changed(&mut self, ctx: &Context<Self>, old: &PlayerProps) -> bool {
        let props = ctx.props();
        let playing = self.state == Some(CastPlayback::Playing);

        if props.cast != old.cast {
            let focused = self.focused && props.controls;
            *self = <Self as Component>::create(ctx);
            self.focused = focused;
            if props.autoplay {
                self.autoplay(ctx);
            } else if playing {
                props.on_playback.emit(CastPlayback::Paused);
            }
            return true;
        }

        if props.pace != old.pace {
            let now = now();
            if self.land(now) {
                self.settle(ctx, now);
            }
            self.playback.set(props.pace, now);
            match self.state {
                Some(CastPlayback::Playing) => {
                    self.step(ctx, now);
                }
                Some(_) => {
                    self.show(ctx, now);
                }
                None => {
                    self.place = self.playback.place(now);
                    self.told = self.place;
                }
            }
        }
        if props.controls != old.controls {
            // A seek bar that is gone tells of no release or blur.
            if !props.controls {
                self.focused = false;
                ctx.link().send_message(PlayerMsg::Release);
            }
            if playing {
                self.step(ctx, now());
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
                <Screen rows={&self.rows} />
                if ctx.props().controls {
                    <div class={class::CAST_PLAYER_CONTROLS} onkeydown={&self.onkeydown}>
                        <PlayButton state={self.state} toggle={&self.toggle} />
                        <SeekBar place={self.asked.unwrap_or(self.place)} told={self.told}
                            length={self.playback.length()} tell={&self.tell} />
                    </div>
                }
            </>
        }
    }
}

impl Player {
    fn enter(&mut self, ctx: &Context<Self>, state: CastPlayback, now: f64) {
        self.state = Some(state);
        self.place = self.playback.place(now);
        self.told = self.place;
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
        if self.held {
            self.playback.stop(now);
        }
        self.enter(ctx, CastPlayback::Playing, now);
        self.step(ctx, now);
    }

    fn pause(&mut self, ctx: &Context<Self>, now: f64) {
        self.next = None;
        self.land(now);
        self.playback.stop(now);
        self.rest(ctx, now);
    }

    /// Draws where it stopped, paused there or ended.
    fn rest(&mut self, ctx: &Context<Self>, now: f64) {
        let state = if self.playback.ended(now) {
            CastPlayback::Ended
        } else {
            CastPlayback::Paused
        };
        self.show(ctx, now);
        if self.state != Some(state) {
            self.enter(ctx, state, now);
        }
    }

    /// Asks for an animation frame to draw in.
    fn frame(&mut self, ctx: &Context<Self>) {
        let link = ctx.link().clone();
        self.next = Frame::start(move || link.send_message(PlayerMsg::Draw))
            .map(|frame| Next::Frame { _frame: frame });
    }

    /// Seeks at the next frame, to the last place asked for by then.
    fn ask(&mut self, ctx: &Context<Self>, place: Duration) {
        self.asked = Some(place);
        if !matches!(self.next, Some(Next::Frame { .. })) {
            self.frame(ctx);
        }
    }

    /// Takes the playback to the place asked for, if any.
    fn land(&mut self, now: f64) -> bool {
        let Some(place) = self.asked.take() else {
            return false;
        };
        self.playback.seek(place, now);
        self.told = self.playback.place(now);
        self.sought = self.held;
        true
    }

    /// Goes on from the place sought.
    fn settle(&mut self, ctx: &Context<Self>, now: f64) {
        if self.state == Some(CastPlayback::Playing) {
            self.step(ctx, now);
        } else {
            self.rest(ctx, now);
        }
    }

    /// Draws what is due and waits for what comes next. Whether anything
    /// changed.
    fn step(&mut self, ctx: &Context<Self>, at: f64) -> bool {
        if self.held {
            return self.show(ctx, at);
        }
        if self.playback.ended(at) {
            self.pause(ctx, at);
            return true;
        }
        let changed = self.show(ctx, at);

        let mut wait = self.playback.wait(at);
        if ctx.props().controls {
            wait = wait.min(self.playback.wait_bar(at).unwrap_or(u32::MAX));
        }
        // Less the time the drawing took.
        let wait = wait.saturating_sub((now() - at).max(0.0) as u32);
        let link = ctx.link().clone();
        self.next = Timer::start(wait, move || link.send_message(PlayerMsg::Wake))
            .map(|timer| Next::Change { _timer: timer });
        changed
    }

    fn draw_still(&mut self, ctx: &Context<Self>) {
        let PlayerProps { cast, at, .. } = ctx.props();
        self.draw(due(cast, at.unwrap_or(Duration::MAX)));
    }

    /// Draws the place playback is at. Whether what is shown is another.
    fn show(&mut self, ctx: &Context<Self>, now: f64) -> bool {
        let place = self.playback.place(now);
        let moved = std::mem::replace(&mut self.place, place) != place;
        let playing = self.state == Some(CastPlayback::Playing) && !self.held;
        if !(self.focused && playing) {
            self.told = place;
        }
        self.draw(self.playback.due(now)) || moved && ctx.props().controls
    }

    /// Goes to the screen after `count` events. Whether it is another.
    fn draw(&mut self, count: usize) -> bool {
        self.screens.seek(count);
        let rows = self.screens.rows();
        let changed = !rows.iter().eq(self.rows.iter().map(|runs| &**runs));
        if changed {
            self.rows = Rc::new(rows.into_iter().map(Rc::new).collect());
        }
        changed
    }
}

/// What a key pressed in the controls does, the browser's own use of it
/// prevented.
fn key(e: &KeyboardEvent) -> Option<PlayerMsg> {
    if e.ctrl_key() || e.alt_key() || e.meta_key() || e.shift_key() {
        return None;
    }
    let seek_bar = e
        .target()
        .is_some_and(|target| target.has_type::<HtmlInputElement>());
    let msg = match e.key().as_str() {
        // The button takes it as a click.
        " " if !seek_bar => return None,
        " " => (!e.repeat()).then_some(PlayerMsg::Toggle),
        "ArrowLeft" => Some(PlayerMsg::Jump(Jump::Back)),
        "ArrowRight" => Some(PlayerMsg::Jump(Jump::Forward)),
        // As on any slider; elsewhere they scroll the page.
        "ArrowDown" if seek_bar => Some(PlayerMsg::Jump(Jump::Back)),
        "ArrowUp" if seek_bar => Some(PlayerMsg::Jump(Jump::Forward)),
        "Home" => Some(PlayerMsg::Jump(Jump::Start)),
        "End" => Some(PlayerMsg::Jump(Jump::End)),
        _ => return None,
    };
    e.prevent_default();
    msg
}

/// The clock playback follows, in milliseconds.
fn now() -> f64 {
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or(0.0, |performance| performance.now())
}

#[derive(Properties, PartialEq)]
struct PlayButtonProps {
    state: Option<CastPlayback>,
    toggle: Callback<MouseEvent>,
}

#[function_component]
fn PlayButton(props: &PlayButtonProps) -> Html {
    let phrases = use_translator();
    let (glyph, words) = match props.state {
        Some(CastPlayback::Playing) => (Glyph::Pause, id!("sockel-cast-player-pause")),
        Some(CastPlayback::Ended) => (Glyph::Replay, id!("sockel-cast-player-replay")),
        None | Some(CastPlayback::Paused) => (Glyph::Play, id!("sockel-cast-player-play")),
    };

    html! {
        <Button variant={ButtonVariant::Quiet} size={ButtonSize::Small}
            icon={html! { <Icon {glyph} /> }} label={phrases.say(words).to_string()}
            onclick={&props.toggle} />
    }
}

#[derive(Properties, PartialEq)]
struct SeekBarProps {
    place: Duration,
    /// The place assistive technology is told.
    told: Duration,
    length: Duration,
    tell: Callback<PlayerMsg>,
}

/// The seek bar, in milliseconds, and the time beside it.
#[function_component]
fn SeekBar(props: &SeekBarProps) -> Html {
    let phrases = use_translator();
    let SeekBarProps {
        place,
        told,
        length,
        tell,
    } = props;
    // Rounded up, so that the end is the bar's end.
    let millis = |place: &Duration| (place.as_secs_f64() * 1000.0).ceil();
    let (at, max) = (millis(place), millis(length));
    let total = clock(*length, *length);
    let words = phrases.say_with(
        id!("sockel-cast-player-place"),
        &args([("elapsed", clock(*told, *length)), ("total", total.clone())]),
    );

    let oninput = tell.reform(|e: InputEvent| {
        let millis = e.target_unchecked_into::<HtmlInputElement>().value();
        let secs = millis.parse::<f64>().unwrap_or_default() / 1000.0;
        PlayerMsg::Seek(Duration::try_from_secs_f64(secs).unwrap_or_default())
    });
    let onpointerdown = {
        let tell = tell.clone();
        Callback::from(move |e: PointerEvent| {
            if e.button() == 0 {
                tell.emit(PlayerMsg::Hold);
            }
        })
    };
    let release = tell.reform(|_: PointerEvent| PlayerMsg::Release);

    // Without a `step`, assistive technology moves it by a share of its length
    // rather than by a millisecond.
    html! {
        <>
            <input type="range" class={class::CAST_PLAYER_SEEK} min="0" max={max.to_string()}
                value={at.to_string()} aria-label={phrases.say(id!("sockel-cast-player-seek"))}
                aria-valuetext={words}
                style={format!("--cast-player-at: {:.4}", at / max.max(1.0))}
                {oninput} {onpointerdown} onpointerup={release.clone()} onpointercancel={release}
                onchange={tell.reform(|_: Event| PlayerMsg::Release)}
                onfocus={tell.reform(|_: FocusEvent| PlayerMsg::Focus(true))}
                onblur={tell.reform(|_: FocusEvent| PlayerMsg::Focus(false))} />
            <span class={class::CAST_PLAYER_TIME}>
                <span class={class::CAST_PLAYER_ELAPSED} data-room={total.clone()}>
                    { clock(*place, *length) }
                </span>
                { " / " }{ total }
            </span>
        </>
    }
}

#[derive(Properties, PartialEq)]
struct ScreenProps {
    rows: Rc<Vec<Rc<Vec<Run>>>>,
}

/// The rows, left alone when only the controls change.
#[function_component]
fn Screen(props: &ScreenProps) -> Html {
    html! {
        <div class={class::CAST_PLAYER_SCREEN}>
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
    fn its_seek_bar_says_the_time() {
        let text = "{\"version\": 2, \"width\": 12, \"height\": 2}\n[92.5, \"o\", \"x\"]";
        let at = |start, idle_limit| {
            render(CastPlayerProps {
                cast: Rc::new(Cast::parse(text).unwrap()),
                controls: true,
                start: Duration::from_secs(start),
                idle_limit,
                ..props("", "")
            })
        };
        let html = at(7, None);
        for part in [
            "type=\"range\"",
            "min=\"0\"",
            "max=\"92500\"",
            "value=\"7000\"",
            "aria-label=\"Seek\"",
            "aria-valuetext=\"0:07 of 1:32\"",
            "data-room=\"1:32\" class=\"sockel-cast-player-elapsed\">0:07</span> / 1:32</span>",
        ] {
            assert!(html.contains(part), "{part}: {html}");
        }
        // The time is the one it is played in.
        let html = at(0, Some(4.0));
        assert!(html.contains("aria-valuetext=\"0:00 of 0:04\""), "{html}");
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
