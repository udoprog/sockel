//! CastPlayer: a recorded terminal session played in a terminal's window
//! (`style/_cast-player.scss`, over `style/_terminal.scss`).

use std::fmt::{self, Write};
use std::rc::Rc;
use std::time::Duration;

use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::html::ImplicitClone;
use yew::prelude::*;

use crate::breakpoint::use_reduced_motion;
use crate::cast::{Cast, CastTheme};
use crate::cast_playback::{Jump, Pace, Playback, Shared, clock, due};
use crate::cast_screen::Screens;
use crate::class;
use crate::l10n::{Say, args, id, label, use_translator};
use crate::terminal_rows::{Rows, replace};
use crate::terminal_window::{Screen, Window};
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

/// Has the [`CastPlayer`]s it is given to play together: playing, pausing or
/// seeking in one does the same in all of them. Clones are the same handle.
///
/// A shorter recording holds its last screen until the longest ends, and every
/// seek bar has the longest's length. A player mounted later joins where the
/// others are, as does one whose `cast` changes; once none is left, the handle
/// is as new.
///
/// Give them all the same `speed`, `start` and `looped`: those of the player
/// that joined first go for all. One with `autoplay` starts them all.
///
/// ```
/// use std::rc::Rc;
/// use sockel_yew023::{Cast, CastPlayer, CastPlayerHandle};
/// use yew::prelude::*;
///
/// #[derive(Properties, PartialEq)]
/// struct Props {
///     live: Rc<Cast>,
///     plain: Rc<Cast>,
/// }
///
/// #[component]
/// fn Runs(props: &Props) -> Html {
///     let handle = use_state(CastPlayerHandle::new);
///     html! {
///         <>
///             <CastPlayer cast={&props.live} handle={&*handle} />
///             <CastPlayer cast={&props.plain} handle={&*handle} controls={false} />
///         </>
///     }
/// }
/// ```
#[derive(Clone, Default)]
pub struct CastPlayerHandle(Rc<Shared>);

impl CastPlayerHandle {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PartialEq for CastPlayerHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for CastPlayerHandle {}

impl ImplicitClone for CastPlayerHandle {}

impl fmt::Debug for CastPlayerHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(stringify!(CastPlayerHandle))
            .finish_non_exhaustive()
    }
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
    /// Plays it together with every other player that has the same handle.
    #[prop_or_default]
    pub handle: Option<CastPlayerHandle>,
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
    classes!(class::TERMINAL, class::CAST_PLAYER)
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

    html! {
        <Window class={classes!(cast_player(), props.class.clone())} size={cast.bounds()}
            colours={theme.map(colours)} {title} {label} testid={&props.testid}>
            <Player {cast} at={props.at} autoplay={props.autoplay && !still} {pace}
                controls={props.controls} on_playback={props.on_playback.clone()}
                handle={props.handle.clone()} />
        </Window>
    }
}

#[derive(Properties, PartialEq)]
struct PlayerProps {
    cast: Rc<Cast>,
    at: Option<Duration>,
    autoplay: bool,
    pace: Pace,
    controls: bool,
    on_playback: Callback<CastPlayback>,
    handle: Option<CastPlayerHandle>,
}

enum PlayerMsg {
    Autoplay,
    /// Another player sharing the clock changed it, or this one joined it.
    Sync,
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
    rows: Rows,
    /// The place last drawn.
    place: Duration,
    /// The place assistive technology is told. A screen reader speaks each
    /// change of a focused seek bar, so it is then left alone as it plays.
    told: Duration,
    /// The length last drawn.
    length: Duration,
    /// Where to seek at the next frame.
    asked: Option<Duration>,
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
        let PlayerProps {
            cast, pace, handle, ..
        } = ctx.props();
        let shared = handle
            .as_ref()
            .map_or_else(Rc::default, |handle| handle.0.clone());
        let now = now();
        let wake = ctx.link().callback(|()| PlayerMsg::Sync);
        let playback = Playback::join(shared, cast.clone(), *pace, wake, now);
        let place = playback.place(now);
        let mut player = Self {
            length: playback.length(),
            playback,
            screens: Screens::new(cast.clone()),
            rows: Rows::default(),
            place,
            told: place,
            asked: None,
            focused: false,
            next: None,
            toggle: ctx.link().callback(|_| PlayerMsg::Toggle),
            onkeydown: ctx.link().batch_callback(|e: KeyboardEvent| key(&e)),
            tell: ctx.link().callback(|msg| msg),
        };
        player.draw(ctx, now);
        player
    }

    fn rendered(&mut self, ctx: &Context<Self>, first: bool) {
        // Not in `create`, which also runs on a server.
        if first && ctx.props().autoplay {
            ctx.link().send_message(PlayerMsg::Autoplay);
        } else if first && self.playback.state().is_some() {
            ctx.link().send_message(PlayerMsg::Sync);
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: PlayerMsg) -> bool {
        let now = now();
        match msg {
            PlayerMsg::Autoplay => self.playback.autoplay(ctx.props().autoplay, now),
            PlayerMsg::Sync => return self.sync(ctx, now),
            PlayerMsg::Toggle => {
                let asked = self.asked.take();
                self.playback.toggle(asked, now);
            }
            PlayerMsg::Wake => {
                if self.playback.runs() {
                    self.frame(ctx);
                }
                return false;
            }
            PlayerMsg::Draw => {
                self.next = None;
                let landed = self.land(now);
                return self.sync(ctx, now) || landed;
            }
            PlayerMsg::Hold => self.playback.hold(now),
            PlayerMsg::Release => self.release(now),
            PlayerMsg::Seek(place) => {
                self.ask(ctx, place);
                return false;
            }
            PlayerMsg::Jump(jump) => {
                let from = self.asked.unwrap_or_else(|| self.playback.place(now));
                self.ask(ctx, self.playback.jump(from, jump));
                return false;
            }
            PlayerMsg::Focus(focused) => {
                self.focused = focused;
                return false;
            }
        }
        self.sync(ctx, now);
        true
    }

    fn changed(&mut self, ctx: &Context<Self>, old: &PlayerProps) -> bool {
        let props = ctx.props();
        let now = now();

        if props.cast != old.cast || props.handle != old.handle {
            self.rejoin(ctx, now);
            return true;
        }
        if props.pace != old.pace {
            self.land(now);
            self.playback.set(props.pace, now);
        }
        if !props.controls && old.controls {
            // A seek bar that is gone tells of no release or blur.
            self.focused = false;
            self.release(now);
        }
        if props.autoplay != old.autoplay {
            self.playback.autoplay(props.autoplay, now);
        }
        self.sync(ctx, now);
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        html! {
            <>
                <Screen rows={&self.rows} />
                if ctx.props().controls {
                    <div class={class::CAST_PLAYER_CONTROLS} onkeydown={&self.onkeydown}>
                        <PlayButton state={self.playback.state()} toggle={&self.toggle} />
                        <SeekBar place={self.asked.unwrap_or(self.place)} told={self.told}
                            length={self.length} tell={&self.tell} />
                    </div>
                }
            </>
        }
    }

    fn destroy(&mut self, _: &Context<Self>) {
        self.playback.leave(now());
    }
}

impl Player {
    /// Starts over with another recording or clock, where others on that clock
    /// are.
    fn rejoin(&mut self, ctx: &Context<Self>, now: f64) {
        let props = ctx.props();
        let playing = self.playback.state() == Some(CastPlayback::Playing);
        let focused = self.focused && props.controls;

        self.playback.leave(now);
        *self = <Self as Component>::create(ctx);
        self.focused = focused;

        if playing {
            match self.playback.state() {
                // It plays on.
                Some(CastPlayback::Playing) => _ = self.playback.news(now),
                None if props.autoplay => {}
                state => props
                    .on_playback
                    .emit(state.unwrap_or(CastPlayback::Paused)),
            }
        }
        if props.autoplay {
            self.playback.autoplay(true, now);
        }
        self.sync(ctx, now);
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
        true
    }

    fn release(&mut self, now: f64) {
        let asked = self.asked.take();
        self.playback.release(asked, now);
        if asked.is_some() {
            self.told = self.playback.place(now);
        }
    }

    /// Draws where the clock is, tells the app what became of it and waits for
    /// what comes next. Whether anything changed.
    fn sync(&mut self, ctx: &Context<Self>, at: f64) -> bool {
        let props = ctx.props();
        let news = self.playback.news(at);
        let runs = self.playback.runs();
        let place = self.playback.place(at);
        let length = self.playback.length();

        let moved = (self.place, self.length) != (place, length);
        (self.place, self.length) = (place, length);
        if !(self.focused && runs) || !news.is_empty() {
            self.told = place;
        }
        let drawn = self.draw(ctx, at);

        // A frame that is to seek is left to do so.
        if self.asked.is_none() {
            self.next = None;
            if runs {
                self.wait(ctx, at);
            }
        }
        for state in &news {
            props.on_playback.emit(*state);
        }
        drawn || props.controls && (moved || !news.is_empty())
    }

    fn wait(&mut self, ctx: &Context<Self>, at: f64) {
        let mut wait = self.playback.wait(at);
        if ctx.props().controls {
            wait = wait.min(self.playback.wait_bar(at).unwrap_or(u32::MAX));
        }
        // Less the time the drawing took.
        let wait = wait.saturating_sub((now() - at).max(0.0) as u32);
        let link = ctx.link().clone();
        self.next = Timer::start(wait, move || link.send_message(PlayerMsg::Wake))
            .map(|timer| Next::Change { _timer: timer });
    }

    /// Draws the place playback is at, or `at` until there is one. Whether the
    /// screen is another.
    fn draw(&mut self, ctx: &Context<Self>, now: f64) -> bool {
        let PlayerProps { cast, at, .. } = ctx.props();
        self.screens.seek(if self.playback.is_still() {
            due(cast, at.unwrap_or(Duration::MAX))
        } else {
            self.playback.due(now)
        });
        replace(&mut self.rows, self.screens.rows())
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

/// The clock playback follows, in milliseconds. Nothing plays on a server,
/// which has none.
fn now() -> f64 {
    if cfg!(not(target_arch = "wasm32")) {
        return 0.0;
    }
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
    let millis = |place: &Duration| place.as_nanos().div_ceil(1_000_000);
    let (at, max) = (millis(place), millis(length));
    let total = clock(*length, *length);
    let words = phrases.say_with(
        id!("sockel-cast-player-place"),
        &args([("elapsed", clock(*told, *length)), ("total", total.clone())]),
    );

    let oninput = tell.reform(|e: InputEvent| {
        let millis = e
            .target_unchecked_into::<HtmlInputElement>()
            .value_as_number();
        PlayerMsg::Seek(Duration::try_from_secs_f64(millis / 1000.0).unwrap_or_default())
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
                style={format!("--cast-player-at: calc({at} / {})", max.max(1))}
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

/// The recording's colours over the app's.
fn colours(theme: &CastTheme) -> String {
    let mut style = format!(
        "; --terminal-text: {}; --terminal-ground: {}",
        theme.text, theme.ground
    );
    // Eight colours are the bright ones too.
    for (n, colour) in theme.palette.iter().cycle().take(16).enumerate() {
        let _ = write!(style, "; --terminal-{n}: {colour}");
    }
    style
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
            handle: None,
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
        let both = [class::TERMINAL, class::CAST_PLAYER].join(" ");
        assert_eq!(cast_player().to_string(), both);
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
             style=\"--terminal-cols: 12; --terminal-rows: 2\" \
             class=\"sockel-terminal sockel-cast-player\" data-testid=\"cast\">\
             <div class=\"sockel-terminal-window\">\
             <div class=\"sockel-terminal-bar\">\
             <span class=\"sockel-terminal-title\">Demo</span></div>\
             <div class=\"sockel-terminal-screen\">\
             <div class=\"sockel-terminal-row\">a\
             <span style=\"color: var(--terminal-1)\" \
             class=\"sockel-terminal-run sockel-bold\">b</span>\
             <span class=\"sockel-terminal-run sockel-wide\">日</span>\
             <span style=\"color: var(--terminal-ground); background-color: var(--terminal-text)\" \
             class=\"sockel-terminal-run\"> </span></div>\
             <div class=\"sockel-terminal-row\"></div></div></div></div>"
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
            "style=\"--cast-player-at: calc(7000 / 92500)\"",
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
    fn output_is_text_not_markup() {
        let html = render(props("", "<b>&\x1b[?25l"));
        assert!(html.contains("&lt;b&gt;&amp;"), "{html}");
    }

    #[test]
    fn a_handle_is_compared_by_identity() {
        let handle = CastPlayerHandle::new();
        assert_eq!(handle, handle.clone());
        assert_ne!(handle, CastPlayerHandle::new());
        assert_eq!(format!("{handle:?}"), "CastPlayerHandle { .. }");
    }

    #[test]
    fn a_handle_changes_nothing_for_one() {
        let alone = || CastPlayerProps {
            controls: true,
            ..props("", "hello")
        };
        let with = CastPlayerProps {
            handle: Some(CastPlayerHandle::new()),
            ..alone()
        };
        assert_eq!(render(with), render(alone()));
    }
}
