//! A cast player apart from what renders it: its screen, where its seek bar
//! is, and what it waits for as it plays.

use std::fmt::Write;
use std::mem;
use std::rc::Rc;
use std::time::Duration;

use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, KeyboardEvent};

use crate::cast::CastTheme;
use crate::cast_playback::{CastPlayback, Jump, Pace, Playback, Shared, due};
use crate::cast_screen::Screens;
use crate::held::{CastRef, Tell};
use crate::terminal_rows::{Rows, replace};
use crate::timer::{Frame, Timer};

/// What a player is given.
#[derive(Clone, PartialEq)]
pub(crate) struct Setup {
    pub cast: CastRef,
    /// The time shown until it is first played, else the end.
    pub at: Option<Duration>,
    pub autoplay: bool,
    pub pace: Pace,
    pub controls: bool,
    /// The clock of those it plays together with.
    pub shared: Option<Shared>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Msg {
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

/// Has a player told a message later: not from within the call, as the player
/// may be at work and a timer may not be dropped inside its own callback.
pub(crate) type Post = Rc<dyn Fn(Msg)>;

/// What the controls show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Bar {
    pub state: Option<CastPlayback>,
    pub place: Duration,
    /// The place assistive technology is told.
    pub told: Duration,
    pub length: Duration,
}

/// The screen and the controls. While it plays, one timer waits for the next
/// change, then one animation frame draws all that is due by then.
pub(crate) struct Player {
    setup: Setup,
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
    /// What the app is to be told, in order.
    news: Vec<CastPlayback>,
    post: Post,
}

/// What it waits for, let go when dropped.
enum Next {
    Change { _timer: Timer },
    Frame { _frame: Frame },
}

impl Player {
    /// Joins the clock, and waits for nothing yet, as on a server. Ends with
    /// [`leave`](Self::leave).
    pub(crate) fn new(setup: Setup, post: Post, now: f64) -> Self {
        let wake = {
            let post = post.clone();
            Tell::new(move || post(Msg::Sync))
        };
        let shared = setup.shared.clone().unwrap_or_default();
        let playback = Playback::join(shared, setup.cast.clone(), setup.pace, wake, now);
        let place = playback.place(now);
        let mut player = Self {
            length: playback.length(),
            playback,
            screens: Screens::new(setup.cast.clone()),
            rows: Rows::default(),
            place,
            told: place,
            asked: None,
            focused: false,
            next: None,
            news: Vec::new(),
            post,
            setup,
        };
        player.draw(now);
        player
    }

    /// What it is to be told once it is mounted.
    pub(crate) fn mounted(&self) -> Option<Msg> {
        if self.setup.autoplay {
            Some(Msg::Autoplay)
        } else {
            self.playback.state().map(|_| Msg::Sync)
        }
    }

    pub(crate) fn leave(&self, now: f64) {
        self.playback.leave(now);
    }

    pub(crate) fn rows(&self) -> &Rows {
        &self.rows
    }

    pub(crate) fn bar(&self) -> Bar {
        Bar {
            state: self.playback.state(),
            place: self.asked.unwrap_or(self.place),
            told: self.told,
            length: self.length,
        }
    }

    /// The changes of playback to tell the app of, since it was last asked.
    pub(crate) fn take_news(&mut self) -> Vec<CastPlayback> {
        mem::take(&mut self.news)
    }

    /// Whether anything shown is to be rendered again.
    pub(crate) fn update(&mut self, msg: Msg, now: f64) -> bool {
        match msg {
            Msg::Autoplay => self.playback.autoplay(self.setup.autoplay, now),
            Msg::Sync => return self.sync(now),
            Msg::Toggle => {
                let asked = self.asked.take();
                self.playback.toggle(asked, now);
            }
            Msg::Wake => {
                if self.playback.runs() {
                    self.frame();
                }
                return false;
            }
            Msg::Draw => {
                self.next = None;
                let landed = self.land(now);
                return self.sync(now) || landed;
            }
            Msg::Hold => self.playback.hold(now),
            Msg::Release => self.release(now),
            Msg::Seek(place) => {
                self.ask(place);
                return false;
            }
            Msg::Jump(jump) => {
                let from = self.asked.unwrap_or_else(|| self.playback.place(now));
                self.ask(self.playback.jump(from, jump));
                return false;
            }
            Msg::Focus(focused) => {
                self.focused = focused;
                return false;
            }
        }
        self.sync(now);
        true
    }

    /// Goes on with another setup.
    pub(crate) fn change(&mut self, setup: Setup, now: f64) {
        let old = mem::replace(&mut self.setup, setup);

        if self.setup.cast != old.cast || self.setup.shared != old.shared {
            self.rejoin(now);
            return;
        }
        if self.setup.pace != old.pace {
            self.land(now);
            self.playback.set(self.setup.pace, now);
        }
        if !self.setup.controls && old.controls {
            // A seek bar that is gone tells of no release or blur.
            self.focused = false;
            self.release(now);
        }
        if self.setup.autoplay != old.autoplay {
            self.playback.autoplay(self.setup.autoplay, now);
        }
        self.sync(now);
    }

    /// Starts over with another recording or clock, where others on that clock
    /// are.
    fn rejoin(&mut self, now: f64) {
        let playing = self.playback.state() == Some(CastPlayback::Playing);
        let focused = self.focused && self.setup.controls;
        let autoplay = self.setup.autoplay;
        let news = self.take_news();

        self.playback.leave(now);
        *self = Self::new(self.setup.clone(), self.post.clone(), now);
        self.focused = focused;
        self.news = news;

        if playing {
            match self.playback.state() {
                // It plays on.
                Some(CastPlayback::Playing) => _ = self.playback.news(now),
                None if autoplay => {}
                state => self.news.push(state.unwrap_or(CastPlayback::Paused)),
            }
        }
        if autoplay {
            self.playback.autoplay(true, now);
        }
        self.sync(now);
    }

    /// Asks for an animation frame to draw in.
    fn frame(&mut self) {
        let post = self.post.clone();
        self.next =
            Frame::start(move || post(Msg::Draw)).map(|frame| Next::Frame { _frame: frame });
    }

    /// Seeks at the next frame, to the last place asked for by then.
    fn ask(&mut self, place: Duration) {
        self.asked = Some(place);
        if !matches!(self.next, Some(Next::Frame { .. })) {
            self.frame();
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

    /// Draws where the clock is, notes what became of it for the app and waits
    /// for what comes next. Whether anything changed.
    fn sync(&mut self, at: f64) -> bool {
        let news = self.playback.news(at);
        let runs = self.playback.runs();
        let place = self.playback.place(at);
        let length = self.playback.length();

        let moved = (self.place, self.length) != (place, length);
        (self.place, self.length) = (place, length);
        if !(self.focused && runs) || !news.is_empty() {
            self.told = place;
        }
        let drawn = self.draw(at);

        // A frame that is to seek is left to do so.
        if self.asked.is_none() {
            self.next = None;
            if runs {
                self.wait(at);
            }
        }
        let changed = drawn || self.setup.controls && (moved || !news.is_empty());
        self.news.extend(news);
        changed
    }

    fn wait(&mut self, at: f64) {
        let mut wait = self.playback.wait(at);
        if self.setup.controls {
            wait = wait.min(self.playback.wait_bar(at).unwrap_or(u32::MAX));
        }
        // Less the time the drawing took.
        let wait = wait.saturating_sub((now() - at).max(0.0) as u32);
        let post = self.post.clone();
        self.next =
            Timer::start(wait, move || post(Msg::Wake)).map(|timer| Next::Change { _timer: timer });
    }

    /// Draws the place playback is at, or `at` until there is one. Whether the
    /// screen is another.
    fn draw(&mut self, now: f64) -> bool {
        self.screens.seek(if self.playback.is_still() {
            due(&self.setup.cast, self.setup.at.unwrap_or(Duration::MAX))
        } else {
            self.playback.due(now)
        });
        replace(&mut self.rows, self.screens.rows())
    }
}

/// What a key pressed in the controls does, the browser's own use of it
/// prevented.
pub(crate) fn key(e: &KeyboardEvent) -> Option<Msg> {
    if e.ctrl_key() || e.alt_key() || e.meta_key() || e.shift_key() {
        return None;
    }
    let seek_bar = e
        .target()
        .is_some_and(|target| target.has_type::<HtmlInputElement>());
    let msg = match e.key().as_str() {
        // The button takes it as a click.
        " " if !seek_bar => return None,
        " " => (!e.repeat()).then_some(Msg::Toggle),
        "ArrowLeft" => Some(Msg::Jump(Jump::Back)),
        "ArrowRight" => Some(Msg::Jump(Jump::Forward)),
        // As on any slider; elsewhere they scroll the page.
        "ArrowDown" if seek_bar => Some(Msg::Jump(Jump::Back)),
        "ArrowUp" if seek_bar => Some(Msg::Jump(Jump::Forward)),
        "Home" => Some(Msg::Jump(Jump::Start)),
        "End" => Some(Msg::Jump(Jump::End)),
        _ => return None,
    };
    e.prevent_default();
    msg
}

/// Where the seek bar was moved to.
pub(crate) fn sought(input: &HtmlInputElement) -> Msg {
    let millis = input.value_as_number();
    Msg::Seek(Duration::try_from_secs_f64(millis / 1000.0).unwrap_or_default())
}

/// A place on the seek bar, in milliseconds: rounded up, so that the end is
/// the bar's end.
pub(crate) fn millis(place: Duration) -> u128 {
    place.as_nanos().div_ceil(1_000_000)
}

/// The seek bar's style, filled to `place`.
pub(crate) fn bar_style(place: Duration, length: Duration) -> String {
    let (at, max) = (millis(place), millis(length).max(1));
    format!("--cast-player-at: calc({at} / {max})")
}

/// The clock playback follows, in milliseconds. Nothing plays on a server,
/// which has none.
pub(crate) fn now() -> f64 {
    if cfg!(not(target_arch = "wasm32")) {
        return 0.0;
    }
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or(0.0, |performance| performance.now())
}

/// The recording's colours over the app's, each after a `;`.
pub(crate) fn colours(theme: &CastTheme) -> String {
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
    use crate::Cast;

    /// One that writes `text` after a second.
    fn setup(text: &str) -> Setup {
        let cast =
            format!("{{\"version\": 2, \"width\": 9, \"height\": 1}}\n[1, \"o\", \"{text}\"]");
        Setup {
            cast: CastRef::new(Cast::parse(&cast).unwrap()),
            at: None,
            autoplay: false,
            pace: Pace {
                speed: 1.0,
                idle_limit: None,
                start: Duration::ZERO,
                looped: false,
            },
            controls: true,
            shared: None,
        }
    }

    fn player(setup: Setup) -> Player {
        Player::new(setup, Rc::new(|_| ()), 0.0)
    }

    /// Plays with the seek bar held: only a browser has the timers of one that
    /// runs.
    fn play(player: &mut Player) {
        player.update(Msg::Hold, 0.0);
        player.update(Msg::Toggle, 0.0);
    }

    fn text(player: &Player) -> String {
        let runs = player.rows().iter().flat_map(|row| row.iter());
        runs.map(|run| run.text.trim()).collect()
    }

    #[test]
    fn a_player_shows_the_end_until_it_is_played() {
        let mut player = player(setup("one"));
        assert_eq!(text(&player), "one");
        assert_eq!(player.bar().state, None);

        play(&mut player);
        assert_eq!(text(&player), "");
        assert_eq!(player.bar().state, Some(CastPlayback::Playing));
        assert_eq!(player.take_news(), [CastPlayback::Playing]);
        assert_eq!(player.take_news(), []);
    }

    #[test]
    fn another_cast_stops_the_one_that_plays() {
        let mut player = player(setup("one"));
        player.change(setup("two"), 0.0);
        assert_eq!(text(&player), "two");
        assert_eq!(player.take_news(), []);

        play(&mut player);
        player.change(setup("one"), 10.0);
        assert_eq!(text(&player), "one");
        let news = [CastPlayback::Playing, CastPlayback::Paused];
        assert_eq!(player.take_news(), news);
    }
}
