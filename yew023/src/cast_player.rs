//! CastPlayer: a recorded terminal session played in a terminal's window
//! (`style/_cast-player.scss`, over `style/_terminal.scss`).

use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use web_sys::HtmlInputElement;
use yew::html::ImplicitClone;
use yew::prelude::*;

use crate::breakpoint::use_reduced_motion;
use crate::cast::Cast;
use crate::cast_playback::{CastPlayback, Pace, Shared, clock};
use crate::cast_state::{
    Bar, Msg, Player as State, Setup, bar_style, colours, key, millis, now, sought,
};
use crate::class;
use crate::l10n::{Say, args, id, label, use_translator};
use crate::terminal_window::{Screen, Window};
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon};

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
#[derive(Clone, Default, PartialEq, Eq)]
pub struct CastPlayerHandle {
    shared: Shared,
}

impl CastPlayerHandle {
    pub fn new() -> Self {
        Self::default()
    }
}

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
    let setup = Setup {
        cast: cast.clone(),
        at: props.at,
        autoplay: props.autoplay && !still,
        pace: Pace {
            speed: props.speed,
            idle_limit: props.idle_limit,
            start: props.start,
            looped: props.looped,
        },
        controls: props.controls,
        shared: props.handle.as_ref().map(|handle| handle.shared.clone()),
    };

    html! {
        <Window class={classes!(cast_player(), props.class.clone())} size={cast.bounds()}
            colours={theme.map(colours)} {title} {label} testid={&props.testid}>
            <Player {setup} on_playback={props.on_playback.clone()} />
        </Window>
    }
}

#[derive(Properties, PartialEq)]
struct PlayerProps {
    setup: Setup,
    on_playback: Callback<CastPlayback>,
}

/// The screen and the controls.
struct Player {
    state: State,
    toggle: Callback<MouseEvent>,
    onkeydown: Callback<KeyboardEvent>,
    tell: Callback<Msg>,
}

impl Component for Player {
    type Message = Msg;
    type Properties = PlayerProps;

    fn create(ctx: &Context<Self>) -> Self {
        let link = ctx.link().clone();
        let post = Rc::new(move |msg| link.send_message(msg));
        Self {
            state: State::new(ctx.props().setup.clone(), post, now()),
            toggle: ctx.link().callback(|_| Msg::Toggle),
            onkeydown: ctx.link().batch_callback(|e: KeyboardEvent| key(&e)),
            tell: ctx.link().callback(|msg| msg),
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, first: bool) {
        // Not in `create`, which also runs on a server.
        if first && let Some(msg) = self.state.mounted() {
            ctx.link().send_message(msg);
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Msg) -> bool {
        let changed = self.state.update(msg, now());
        self.tell_news(ctx);
        changed
    }

    fn changed(&mut self, ctx: &Context<Self>, _: &PlayerProps) -> bool {
        self.state.change(ctx.props().setup.clone(), now());
        self.tell_news(ctx);
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let bar = self.state.bar();
        html! {
            <>
                <Screen rows={self.state.rows()} />
                if ctx.props().setup.controls {
                    <div class={class::CAST_PLAYER_CONTROLS} onkeydown={&self.onkeydown}>
                        <PlayButton state={bar.state} toggle={&self.toggle} />
                        <SeekBar {bar} tell={&self.tell} />
                    </div>
                }
            </>
        }
    }

    fn destroy(&mut self, _: &Context<Self>) {
        self.state.leave(now());
    }
}

impl Player {
    fn tell_news(&mut self, ctx: &Context<Self>) {
        for playback in self.state.take_news() {
            ctx.props().on_playback.emit(playback);
        }
    }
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
    bar: Bar,
    tell: Callback<Msg>,
}

/// The seek bar, in milliseconds, and the time beside it.
#[function_component]
fn SeekBar(props: &SeekBarProps) -> Html {
    let phrases = use_translator();
    let SeekBarProps { bar, tell } = props;
    let Bar {
        place,
        told,
        length,
        ..
    } = *bar;
    let total = clock(length, length);
    let words = phrases.say_with(
        id!("sockel-cast-player-place"),
        &args([("elapsed", clock(told, length)), ("total", total.clone())]),
    );

    let oninput =
        tell.reform(|e: InputEvent| sought(&e.target_unchecked_into::<HtmlInputElement>()));
    let onpointerdown = {
        let tell = tell.clone();
        Callback::from(move |e: PointerEvent| {
            if e.button() == 0 {
                tell.emit(Msg::Hold);
            }
        })
    };
    let release = tell.reform(|_: PointerEvent| Msg::Release);

    // Without a `step`, assistive technology moves it by a share of its length
    // rather than by a millisecond.
    html! {
        <>
            <input type="range" class={class::CAST_PLAYER_SEEK} min="0"
                max={millis(length).to_string()}
                value={millis(place).to_string()} aria-label={phrases.say(id!("sockel-cast-player-seek"))}
                aria-valuetext={words}
                style={bar_style(place, length)}
                {oninput} {onpointerdown} onpointerup={release.clone()} onpointercancel={release}
                onchange={tell.reform(|_: Event| Msg::Release)}
                onfocus={tell.reform(|_: FocusEvent| Msg::Focus(true))}
                onblur={tell.reform(|_: FocusEvent| Msg::Focus(false))} />
            <span class={class::CAST_PLAYER_TIME}>
                <span class={class::CAST_PLAYER_ELAPSED} data-room={total.clone()}>
                    { clock(place, length) }
                </span>
                { " / " }{ total }
            </span>
        </>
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
