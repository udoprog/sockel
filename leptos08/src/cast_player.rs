//! CastPlayer: a recorded terminal session played in a terminal's window
//! (`style/_cast-player.scss`, over `style/_terminal.scss`).

use std::cell::RefCell;
use std::fmt;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::Duration;

use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::breakpoint::use_reduced_motion;
use crate::cast::Cast;
use crate::cast_playback::{CastPlayback, Pace, Shared, clock};
use crate::cast_state::{Bar, Msg, Player, Setup, bar_style, colours, key, millis, now, sought};
use crate::class;
use crate::l10n::{args, id, use_phrases};
use crate::local::Local;
use crate::props::{get, own};
use crate::terminal_rows::{Rows, window_style};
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
/// use std::sync::Arc;
///
/// use leptos::prelude::*;
/// use sockel_leptos08::{Cast, CastPlayer, CastPlayerHandle};
///
/// #[component]
/// fn Runs(live: Arc<Cast>, plain: Arc<Cast>) -> impl IntoView {
///     let handle = CastPlayerHandle::new();
///     view! {
///         <CastPlayer cast=live handle=handle.clone() />
///         <CastPlayer cast=plain handle controls=false />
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

impl fmt::Debug for CastPlayerHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(stringify!(CastPlayerHandle))
            .finish_non_exhaustive()
    }
}

/// A cast player's classes.
pub fn cast_player() -> String {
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
#[component]
pub fn CastPlayer(
    /// The recording, from [`Cast::parse`].
    #[prop(into)]
    cast: Signal<Arc<Cast>>,
    /// The time the screen is shown at until it is first played, from the
    /// recording's start: its end when left out.
    #[prop(into, optional)]
    at: MaybeProp<Duration>,
    /// Plays by itself, unless the user asks for less motion
    /// (`prefers-reduced-motion`): the screen is then still until the button is
    /// pressed.
    #[prop(into, optional)]
    autoplay: Signal<bool>,
    /// Starts again a moment after the end, for as long as it is not paused.
    #[prop(into, optional)]
    looped: Signal<bool>,
    /// How many times faster than it was recorded it is played; one that is not
    /// above zero is 1.
    #[prop(into, default = 1.0.into())]
    speed: Signal<f64>,
    /// The longest pause, in seconds: longer ones are cut to it. The
    /// recording's own limit when left out or not above zero, else none.
    #[prop(into, optional)]
    idle_limit: MaybeProp<f64>,
    /// Where playing starts, each time, from the recording's start.
    #[prop(into, optional)]
    start: Signal<Duration>,
    /// The bar with the play button, the seek bar and the time, at the
    /// window's foot.
    #[prop(into, default = true.into())]
    controls: Signal<bool>,
    /// Told when it starts, pauses and ends. Seeking while it does not play
    /// ends it at the end, and else leaves it paused; dragging tells nothing
    /// until released.
    #[prop(into, optional)]
    on_playback: Option<Callback<CastPlayback>>,
    /// Plays it together with every other player that has the same handle.
    #[prop(into, optional)]
    handle: MaybeProp<CastPlayerHandle>,
    /// The title bar's text, else the recording's title, else its command.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// The window's accessible name, else its title, else the catalog's.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Keeps the app's terminal colours where the recording has its own.
    #[prop(into, optional)]
    ignore_theme: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let still = use_reduced_motion();

    let title = MaybeProp::derive(move || {
        own(title).or_else(|| {
            let cast = cast.try_get()?;
            cast.title().or(cast.command()).map(str::to_owned)
        })
    });
    let name = MaybeProp::derive(move || own(label).or_else(|| own(title)));
    let label = phrases.label(name, id!("sockel-cast-player-label"));
    let style = Signal::derive(move || {
        let ignored = get(ignore_theme);
        let Some(cast) = cast.try_get() else {
            return String::new();
        };
        let theme = cast.theme().filter(|_| !ignored);
        window_style(cast.bounds(), theme.map(colours).as_deref())
    });
    let setup = Memo::new(move |_| {
        Some(Setup {
            cast: cast.try_get()?,
            at: own(at),
            autoplay: get(autoplay) && !get(still),
            pace: Pace {
                speed: get(speed),
                idle_limit: own(idle_limit),
                start: get(start),
                looped: get(looped),
            },
            controls: get(controls),
            shared: own(handle).map(|handle| handle.shared),
        })
    });

    let rows = RwSignal::new(Rows::default());
    let bar = RwSignal::new(Bar::default());
    let deck = Local::<Rc<Deck>>::empty();
    if let Some(mut setup) = untrack(move || setup.try_get()).flatten() {
        // Nothing plays on a server, so there it joins no others.
        if !cfg!(target_arch = "wasm32") {
            setup.shared = None;
        }
        deck.put(Some(Deck::new(setup, rows, bar, on_playback)));
    }
    Effect::new(move |before: Option<()>| {
        if let Some(setup) = setup.try_get().flatten()
            && let Some(deck) = deck.get()
        {
            deck.run(|player, now| {
                player.change(setup, now);
                if before.is_none()
                    && let Some(msg) = player.mounted()
                {
                    player.update(msg, now);
                }
                true
            });
        }
    });

    let tell = move |msg: Msg| {
        if let Some(deck) = deck.get() {
            deck.tell(msg);
        }
    };
    let keydown = move |e: KeyboardEvent| {
        if let Some(msg) = key(&e) {
            tell(msg);
        }
    };
    let controlled = Memo::new(move |_| get(controls));
    let bar = move || {
        view! {
            <div class=class::CAST_PLAYER_CONTROLS on:keydown=keydown>
                {play_button(bar, tell)}
                {seek_bar(bar, tell)}
            </div>
        }
    };

    view! {
        <Window class=Signal::derive(move || classes!(cast_player(), own(class))) style title label
            testid>
            <Screen rows />
            {move || controlled.try_get().unwrap_or_default().then(bar)}
        </Window>
    }
}

/// A mounted player, and what it shows as signals.
struct Deck {
    player: RefCell<Player>,
    rows: RwSignal<Rows>,
    bar: RwSignal<Bar>,
    on_playback: Option<Callback<CastPlayback>>,
}

impl Deck {
    fn new(
        setup: Setup,
        rows: RwSignal<Rows>,
        bar: RwSignal<Bar>,
        on_playback: Option<Callback<CastPlayback>>,
    ) -> Rc<Self> {
        let deck = Rc::new_cyclic(|deck: &Weak<Self>| {
            let deck = deck.clone();
            let post = move |msg| {
                let deck = deck.clone();
                spawn_local(async move {
                    if let Some(deck) = deck.upgrade() {
                        deck.tell(msg);
                    }
                });
            };
            Self {
                player: RefCell::new(Player::new(setup, Rc::new(post), now())),
                rows,
                bar,
                on_playback,
            }
        });
        deck.run(|_, _| true);
        deck
    }

    fn tell(&self, msg: Msg) {
        self.run(|player, now| player.update(msg, now));
    }

    /// Changes the player with `f`, which says whether to show it again.
    fn run(&self, f: impl FnOnce(&mut Player, f64) -> bool) {
        let (shown, news) = {
            let Ok(mut player) = self.player.try_borrow_mut() else {
                return;
            };
            let changed = f(&mut player, now());
            let shown = changed.then(|| (player.rows().clone(), player.bar()));
            (shown, player.take_news())
        };
        if let Some((rows, bar)) = shown {
            let same = |was: &Rows| Arc::ptr_eq(was, &rows);
            if self.rows.try_with_untracked(same) == Some(false) {
                self.rows.try_set(rows);
            }
            if self.bar.try_get_untracked().is_some_and(|was| was != bar) {
                self.bar.try_set(bar);
            }
        }
        if let Some(on_playback) = self.on_playback {
            for playback in news {
                untrack(|| on_playback.try_run(playback));
            }
        }
    }
}

impl Drop for Deck {
    fn drop(&mut self) {
        self.player.get_mut().leave(now());
    }
}

fn play_button(
    bar: RwSignal<Bar>,
    tell: impl Fn(Msg) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let phrases = use_phrases();
    let state = Memo::new(move |_| bar.try_get().unwrap_or_default().state);
    let state = move || state.try_get().flatten();
    let glyph = Signal::derive(move || match state() {
        Some(CastPlayback::Playing) => Glyph::Pause,
        Some(CastPlayback::Ended) => Glyph::Replay,
        None | Some(CastPlayback::Paused) => Glyph::Play,
    });
    let label = Signal::derive(move || {
        phrases.say(match state() {
            Some(CastPlayback::Playing) => id!("sockel-cast-player-pause"),
            Some(CastPlayback::Ended) => id!("sockel-cast-player-replay"),
            None | Some(CastPlayback::Paused) => id!("sockel-cast-player-play"),
        })
    });

    view! {
        <Button variant=ButtonVariant::Quiet size=ButtonSize::Small icon=move || view! { <Icon glyph /> }
            label on_click=move |_| tell(Msg::Toggle) />
    }
}

/// The seek bar, in milliseconds, and the time beside it.
fn seek_bar(
    bar: RwSignal<Bar>,
    tell: impl Fn(Msg) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let phrases = use_phrases();
    let node = NodeRef::<html::Input>::new();
    let bar = move || bar.try_get().unwrap_or_default();
    let total = Memo::new(move |_| {
        let length = bar().length;
        clock(length, length)
    });
    let total = move || total.try_get().unwrap_or_default();
    let elapsed = Memo::new(move |_| {
        let bar = bar();
        clock(bar.place, bar.length)
    });
    let words = Memo::new(move |_| {
        let bar = bar();
        phrases.say_with(
            id!("sockel-cast-player-place"),
            &args([
                ("elapsed", clock(bar.told, bar.length)),
                ("total", clock(bar.length, bar.length)),
            ]),
        )
    });
    let range = move || {
        let bar = bar();
        (
            millis(bar.place).to_string(),
            millis(bar.length).to_string(),
        )
    };
    // The length first, as a value past it is cut to it.
    let (at, max) = untrack(range);
    Effect::new(move |_| {
        let (at, max) = range();
        if let Some(input) = node.try_get().flatten() {
            if input.max() != max {
                input.set_max(&max);
            }
            if input.value() != at {
                input.set_value(&at);
            }
        }
    });
    let input = move |_| {
        if let Some(input) = node.try_get_untracked().flatten() {
            tell(sought(&input));
        }
    };
    let press = move |e: PointerEvent| {
        if e.button() == 0 {
            tell(Msg::Hold);
        }
    };

    // Without a `step`, assistive technology moves it by a share of its length
    // rather than by a millisecond.
    view! {
        <input node_ref=node type="range" class=class::CAST_PLAYER_SEEK min="0" max=max value=at
            aria-label=move || phrases.say(id!("sockel-cast-player-seek"))
            aria-valuetext=move || words.try_get().unwrap_or_default()
            style=move || bar_style(bar().place, bar().length)
            on:input=input on:pointerdown=press on:pointerup=move |_| tell(Msg::Release)
            on:pointercancel=move |_| tell(Msg::Release) on:change=move |_| tell(Msg::Release)
            on:focus=move |_| tell(Msg::Focus(true)) on:blur=move |_| tell(Msg::Focus(false)) />
        <span class=class::CAST_PLAYER_TIME>
            <span class=class::CAST_PLAYER_ELAPSED data-room=total>
                {move || elapsed.try_get().unwrap_or_default()}
            </span>
            {move || format!(" / {}", total())}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use std::pin::Pin;

    use any_spawner::{CustomExecutor, Executor};

    use super::*;
    use crate::cast_playback::Playback;
    use crate::held::{CastRef, Tell};

    #[test]
    fn its_classes() {
        let both = [class::TERMINAL, class::CAST_PLAYER].join(" ");
        assert_eq!(cast_player(), both);
    }

    #[test]
    fn a_handle_is_compared_by_identity() {
        let handle = CastPlayerHandle::new();
        assert_eq!(handle, handle.clone());
        assert_ne!(handle, CastPlayerHandle::new());
        assert_eq!(format!("{handle:?}"), "CastPlayerHandle { .. }");
    }

    /// Runs no effects, as on a server: tested beside an app for the browser,
    /// Leptos spawns them.
    struct Idle;

    impl CustomExecutor for Idle {
        fn spawn(&self, _: Pin<Box<dyn Future<Output = ()> + Send>>) {}
        fn spawn_local(&self, _: Pin<Box<dyn Future<Output = ()>>>) {}
        fn poll_local(&self) {}
    }

    /// Nothing leaves a clock on a server, so nothing may join it.
    #[test]
    fn a_server_render_leaves_the_handle_as_new() {
        let _ = Executor::init_custom_executor(Idle);
        let text = "{\"version\": 2, \"width\": 9, \"height\": 2}\n[4, \"o\", \"x\"]";
        let cast = Arc::new(Cast::parse(text).unwrap());
        let handle = CastPlayerHandle::new();
        let owner = Owner::new();
        let html = owner.with(|| {
            let handle = handle.clone();
            view! { <CastPlayer cast handle /> }.to_html()
        });
        assert!(html.contains("max=\"4000\""), "{html}");
        let other = Playback::join(
            handle.shared.clone(),
            CastRef::new(Cast::parse("{\"version\": 2, \"width\": 9, \"height\": 2}").unwrap()),
            PACE,
            Tell::new(|| ()),
            0.0,
        );
        assert_eq!(other.length(), Duration::ZERO);
    }

    const PACE: Pace = Pace {
        speed: 1.0,
        idle_limit: None,
        start: Duration::ZERO,
        looped: false,
    };
}
