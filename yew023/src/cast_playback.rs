//! Where a cast's playback is: its events on a timeline whose pauses are
//! held to a limit, and the place on it told from the clock, which players
//! that play together share.

use std::time::Duration;

use crate::cast::Cast;
use crate::held::{CastRef, Held, Tell};

/// How long a looping cast shows its end before it starts again, on its
/// timeline.
const HOLD: Duration = Duration::from_secs(1);

/// How far an arrow key seeks.
const STRIDE: Duration = Duration::from_secs(5);

/// The steps a seek bar moves in as a cast plays, about a pixel each.
const STEPS: u32 = 400;

/// What a [`CastPlayer`](crate::CastPlayer)'s playback came to.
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

/// A cast's events as they are played, each pause cut to a limit.
///
/// A time of the recording is one the cast names; a place is one on the
/// timeline.
struct Timeline {
    cast: CastRef,
    limit: Duration,
    /// Each event's place.
    places: Vec<Duration>,
    end: Duration,
}

impl Timeline {
    /// `limit` is in seconds, else the cast's own.
    fn new(cast: CastRef, limit: Option<f64>) -> Self {
        let limit = limit
            .and_then(|limit| Duration::try_from_secs_f64(limit).ok())
            .filter(|limit| !limit.is_zero())
            .or(cast.idle_time_limit().filter(|limit| !limit.is_zero()))
            .unwrap_or(Duration::MAX);

        let mut recorded = Duration::ZERO;
        let mut place = Duration::ZERO;
        let mut step = |at: Duration| {
            place = place.saturating_add(at.saturating_sub(recorded).min(limit));
            recorded = at;
            place
        };
        let places = cast.events().iter().map(|event| step(event.at)).collect();
        let end = step(cast.duration());

        Self {
            cast,
            limit,
            places,
            end,
        }
    }

    /// How many events are due at `place`, the ones at it too.
    fn due(&self, place: Duration) -> usize {
        self.places.partition_point(|at| *at <= place)
    }

    /// The last event's time and place, after `count` of them.
    fn last(&self, count: usize) -> (Duration, Duration) {
        count
            .checked_sub(1)
            .and_then(|n| Some((self.cast.events().get(n)?.at, *self.places.get(n)?)))
            .unwrap_or_default()
    }

    fn place(&self, time: Duration) -> Duration {
        let (at, place) = self.last(due(&self.cast, time));
        place
            .saturating_add(time.saturating_sub(at).min(self.limit))
            .min(self.end)
    }

    fn time(&self, place: Duration) -> Duration {
        if place >= self.end {
            return self.cast.duration();
        }
        let (at, last) = self.last(self.due(place));
        at.saturating_add(place.saturating_sub(last))
    }
}

/// How many of `cast`'s events are due at a time of the recording, the ones
/// at it too.
pub(crate) fn due(cast: &Cast, time: Duration) -> usize {
    cast.events().partition_point(|event| event.at <= time)
}

/// A place such as `1:32`, with hours where `length` has them.
pub(crate) fn clock(place: Duration, length: Duration) -> String {
    let secs = place.as_secs();
    let (hours, minutes, secs) = (secs / 3600, secs / 60, secs % 60);

    if length.as_secs() < 3600 {
        format!("{minutes}:{secs:02}")
    } else {
        format!("{hours}:{:02}:{secs:02}", minutes % 60)
    }
}

/// Where a key seeks to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Jump {
    Back,
    Forward,
    Start,
    End,
}

/// How a cast is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pace {
    pub speed: f64,
    /// The longest pause, in seconds.
    pub idle_limit: Option<f64>,
    /// Where playback starts, a time of the recording.
    pub start: Duration,
    pub looped: bool,
}

/// What players that play together share. Times called `now` are the page
/// clock's, in milliseconds.
pub(crate) type Shared = Held<Clock>;

/// Where the players are. It is as new once the last of them has left.
#[derive(Default)]
pub(crate) struct Clock {
    /// In the order they joined. The first one's pace is everyone's.
    seats: Vec<Seat>,
    next_id: u64,
    /// None until first played or sought in.
    state: Option<CastPlayback>,
    /// Playing because of `autoplay`, not a button.
    by_itself: bool,
    /// The place it was at when it last started or stopped.
    from: Duration,
    /// When it started, while it plays and no seek bar is held.
    since: Option<f64>,
    /// Sought in since a seek bar was held.
    sought: bool,
}

/// One player's part in the clock.
struct Seat {
    id: u64,
    part: Part,
    autoplay: bool,
    /// Its seek bar is held, and playback with it.
    held: bool,
    /// The changes of state it has not told of yet.
    news: Vec<CastPlayback>,
    /// Has it look at the clock again.
    wake: Tell,
}

/// What a player's recording and pace come to on its timeline.
#[derive(Clone, Copy)]
struct Part {
    start: Duration,
    end: Duration,
    speed: f64,
    looped: bool,
}

impl Part {
    fn new(timeline: &Timeline, pace: Pace) -> Self {
        Self {
            start: timeline.place(pace.start),
            end: timeline.end,
            speed: if pace.speed.is_finite() && pace.speed > 0.0 {
                pace.speed
            } else {
                1.0
            },
            looped: pace.looped,
        }
    }
}

impl Clock {
    /// The longest timeline's length.
    fn end(&self) -> Duration {
        let ends = self.seats.iter().map(|seat| seat.part.end);
        ends.max().unwrap_or_default()
    }

    fn start(&self) -> Duration {
        self.seats
            .first()
            .map_or(Duration::ZERO, |seat| seat.part.start)
    }

    fn speed(&self) -> f64 {
        self.seats.first().map_or(1.0, |seat| seat.part.speed)
    }

    fn looped(&self) -> bool {
        // There is nothing to go round where the end is the start.
        self.seats.first().is_some_and(|seat| seat.part.looped) && self.start() < self.end()
    }

    fn seat(&mut self, id: u64) -> Option<&mut Seat> {
        self.seats.iter_mut().find(|seat| seat.id == id)
    }

    fn held(&self) -> bool {
        self.seats.iter().any(|seat| seat.held)
    }

    fn playing(&self) -> bool {
        self.state == Some(CastPlayback::Playing)
    }

    /// The place, which goes past the end while a looping cast shows it.
    fn run(&self, now: f64) -> Duration {
        let Some(since) = self.since else {
            return self.from;
        };
        let gone = (now - since).max(0.0) / 1000.0 * self.speed();
        let gone = Duration::try_from_secs_f64(gone).unwrap_or(Duration::MAX);
        let place = self.from.saturating_add(gone);

        let round = self.end().saturating_add(HOLD);
        if !self.looped() || place < round {
            return place;
        }
        let start = self.start();
        let into =
            place.saturating_sub(start).as_secs_f64() % round.saturating_sub(start).as_secs_f64();
        start.saturating_add(Duration::try_from_secs_f64(into).unwrap_or_default())
    }

    fn place(&self, now: f64) -> Duration {
        self.run(now).min(self.end())
    }

    fn ended(&self, now: f64) -> bool {
        !self.looped() && self.run(now) >= self.end()
    }

    fn enter(&mut self, state: CastPlayback) {
        if self.state != Some(state) {
            self.state = Some(state);
            for seat in &mut self.seats {
                seat.news.push(state);
            }
        }
    }

    /// Goes to a place, and on from there if it plays.
    fn go(&mut self, place: Duration, now: f64) {
        self.from = place;
        self.since = (self.playing() && !self.held()).then_some(now);
    }

    fn play(&mut self, place: Duration, now: f64) {
        self.enter(CastPlayback::Playing);
        self.go(place, now);
    }

    /// Stops, paused there or ended.
    fn rest(&mut self, now: f64) {
        let state = if self.ended(now) {
            CastPlayback::Ended
        } else {
            CastPlayback::Paused
        };
        self.from = self.place(now);
        self.since = None;
        self.enter(state);
    }

    /// Ends if it has played to the end.
    fn tick(&mut self, now: f64) {
        if self.since.is_some() && self.ended(now) {
            self.rest(now);
        }
    }

    fn seek(&mut self, place: Duration, now: f64) {
        self.go(place.min(self.end()), now);
        self.sought = self.held();
    }

    /// Goes on from the place sought.
    fn settle(&mut self, now: f64) {
        if self.playing() {
            self.tick(now);
        } else {
            self.rest(now);
        }
    }

    /// Goes on from `place` after the end may have moved.
    fn refit(&mut self, place: Duration, now: f64) {
        self.go(place, now);
        self.tick(now);
        if self.state == Some(CastPlayback::Ended) && place < self.end() {
            self.enter(CastPlayback::Paused);
        }
    }

    fn release(&mut self, id: u64, asked: Option<Duration>, now: f64) {
        if let Some(place) = asked {
            self.seek(place, now);
        }
        let held = self
            .seat(id)
            .is_some_and(|seat| std::mem::take(&mut seat.held));
        if self.held() {
            return;
        }
        let sought = std::mem::take(&mut self.sought) || asked.is_some();

        if held && self.playing() {
            self.go(self.from, now);
        } else if sought {
            self.settle(now);
        }
    }
}

/// A player's playback: its own timeline, on a clock it may share.
pub(crate) struct Playback {
    timeline: Timeline,
    shared: Shared,
    id: u64,
}

impl Playback {
    /// Joins those that share the clock, where they are. `wake` is called when
    /// another of them changed it. Ends with [`leave`](Self::leave).
    pub(crate) fn join(shared: Shared, cast: CastRef, pace: Pace, wake: Tell, now: f64) -> Self {
        let timeline = Timeline::new(cast, pace.idle_limit);
        let part = Part::new(&timeline, pace);
        let id = {
            let clock = &mut *shared.lock();
            let id = clock.next_id;
            clock.next_id = id.wrapping_add(1);
            let place = if clock.seats.is_empty() {
                part.start
            } else {
                clock.place(now)
            };
            // It starts with the others, but has not paused or ended.
            let news = clock.state.filter(|_| clock.playing());
            clock.seats.push(Seat {
                id,
                part,
                autoplay: false,
                held: false,
                news: news.into_iter().collect(),
                wake,
            });
            clock.refit(place, now);
            id
        };
        let playback = Self {
            timeline,
            shared,
            id,
        };
        playback.wake();
        playback
    }

    /// Leaves the others to go on.
    pub(crate) fn leave(&self, now: f64) {
        let left = {
            let clock = &mut *self.shared.lock();
            clock.release(self.id, None, now);
            let place = clock.place(now);
            let left = clock
                .seats
                .iter()
                .position(|seat| seat.id == self.id)
                .map(|n| clock.seats.remove(n));

            if clock.seats.is_empty() {
                *clock = Clock::default();
            } else {
                clock.refit(place.min(clock.end()), now);
                if clock.state == Some(CastPlayback::Paused) {
                    clock.rest(now);
                }
            }
            left
        };
        // Outside the borrow, as it frees a callback.
        drop(left);
        self.wake();
    }

    fn wake(&self) {
        let others: Vec<_> = self
            .shared
            .lock()
            .seats
            .iter()
            .filter(|seat| seat.id != self.id)
            .map(|seat| seat.wake.clone())
            .collect();
        for wake in others {
            wake.now();
        }
    }

    fn change(&self, f: impl FnOnce(&mut Clock)) {
        f(&mut self.shared.lock());
        self.wake();
    }

    /// Goes on at another pace, from the same time of the recording where this
    /// player's pace is everyone's.
    pub(crate) fn set(&mut self, pace: Pace, now: f64) {
        let timeline = Timeline::new(self.timeline.cast.clone(), pace.idle_limit);
        let old = std::mem::replace(&mut self.timeline, timeline);
        let (timeline, id) = (&self.timeline, self.id);

        self.change(|clock| {
            let mut place = clock.place(now);
            if clock.seats.first().is_some_and(|seat| seat.id == id) {
                // A longer one may be past this one's end.
                let past = place.saturating_sub(old.end);
                place = timeline.place(old.time(place)).saturating_add(past);
            }
            if let Some(seat) = clock.seat(id) {
                seat.part = Part::new(timeline, pace);
            }
            clock.refit(place, now);
        });
    }

    /// What the play button does, after going to the place `asked` for.
    pub(crate) fn toggle(&self, asked: Option<Duration>, now: f64) {
        self.change(|clock| {
            if let Some(place) = asked {
                clock.seek(place, now);
                clock.settle(now);
            }
            clock.by_itself = false;
            match clock.state {
                Some(CastPlayback::Playing) => clock.rest(now),
                Some(CastPlayback::Paused) => clock.play(clock.from, now),
                None | Some(CastPlayback::Ended) => clock.play(clock.start(), now),
            }
        });
    }

    /// Whether this player is to play by itself. Any that is starts them all,
    /// and they stop once none is.
    pub(crate) fn autoplay(&self, on: bool, now: f64) {
        self.change(|clock| {
            if let Some(seat) = clock.seat(self.id) {
                seat.autoplay = on;
            }
            if on && clock.state.is_none() {
                clock.by_itself = true;
                clock.play(clock.start(), now);
            } else if clock.by_itself
                && clock.playing()
                && !clock.seats.iter().any(|seat| seat.autoplay)
            {
                clock.rest(now);
            }
        });
    }

    pub(crate) fn seek(&self, place: Duration, now: f64) {
        self.change(|clock| {
            clock.seek(place, now);
            if !clock.held() {
                clock.settle(now);
            }
        });
    }

    /// Holds playback while this player's seek bar is.
    pub(crate) fn hold(&self, now: f64) {
        self.change(|clock| {
            if !clock.held() {
                clock.sought = false;
            }
            let place = clock.place(now);
            if let Some(seat) = clock.seat(self.id) {
                seat.held = true;
            }
            clock.go(place, now);
        });
    }

    /// Lets go of the seek bar, at the place `asked` for.
    pub(crate) fn release(&self, asked: Option<Duration>, now: f64) {
        self.change(|clock| clock.release(self.id, asked, now));
    }

    /// Ends if it has played to the end, and takes the changes of state since
    /// it was last called, in their order.
    pub(crate) fn news(&self, now: f64) -> Vec<CastPlayback> {
        let (ended, news) = {
            let clock = &mut *self.shared.lock();
            let state = clock.state;
            clock.tick(now);
            let ended = clock.state != state;
            let news = clock
                .seat(self.id)
                .map(|seat| std::mem::take(&mut seat.news));
            (ended, news.unwrap_or_default())
        };
        if ended {
            self.wake();
        }
        news
    }

    pub(crate) fn state(&self) -> Option<CastPlayback> {
        self.shared.lock().state
    }

    /// Whether the clock runs: it plays, and no seek bar is held.
    pub(crate) fn runs(&self) -> bool {
        self.shared.lock().since.is_some()
    }

    /// Whether it was neither played nor sought in yet.
    pub(crate) fn is_still(&self) -> bool {
        let clock = self.shared.lock();
        clock.state.is_none() && !clock.sought
    }

    /// Where `jump` leads from `place`.
    pub(crate) fn jump(&self, place: Duration, jump: Jump) -> Duration {
        let end = self.length();
        match jump {
            Jump::Back => place.saturating_sub(STRIDE),
            Jump::Forward => place.saturating_add(STRIDE).min(end),
            Jump::Start => Duration::ZERO,
            Jump::End => end,
        }
    }

    /// The longest timeline's length.
    pub(crate) fn length(&self) -> Duration {
        self.shared.lock().end()
    }

    pub(crate) fn place(&self, now: f64) -> Duration {
        self.shared.lock().place(now)
    }

    /// How many events are due.
    pub(crate) fn due(&self, now: f64) -> usize {
        self.timeline.due(self.place(now))
    }

    /// The milliseconds until the screen next changes, or the end.
    pub(crate) fn wait(&self, now: f64) -> u32 {
        let clock = self.shared.lock();
        let run = clock.run(now);
        let end = clock.end();
        let next = match self.timeline.places.get(self.timeline.due(run)) {
            Some(place) => *place,
            None if run < end => end,
            None => end.saturating_add(HOLD),
        };
        until(run, next, clock.speed())
    }

    /// The milliseconds until a seek bar has moved a step or its time is
    /// another, which neither is while a looping cast shows its end.
    pub(crate) fn wait_bar(&self, now: f64) -> Option<u32> {
        let clock = self.shared.lock();
        let run = clock.run(now);
        let end = clock.end();
        let step = end.checked_div(STEPS).unwrap_or_default();
        let second = Duration::from_secs(run.as_secs().saturating_add(1));
        let next = run.saturating_add(step).min(second).min(end);

        (run < end).then(|| until(run, next, clock.speed()))
    }
}

fn until(run: Duration, next: Duration, speed: f64) -> u32 {
    // Saturates, for a wait too long to count: it is then looked at again.
    (next.saturating_sub(run).as_secs_f64() * 1000.0 / speed).ceil() as u32
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use CastPlayback::{Ended, Paused, Playing};

    const PACE: Pace = Pace {
        speed: 1.0,
        idle_limit: None,
        start: Duration::ZERO,
        looped: false,
    };

    /// A cast with output at `times`, and an input event at `end`.
    fn cast(limit: &str, times: &[f64], end: f64) -> CastRef {
        let mut text = format!("{{\"version\": 2, \"width\": 9, \"height\": 2{limit}}}");
        for time in times {
            text.push_str(&format!("\n[{time}, \"o\", \"x\"]"));
        }
        text.push_str(&format!("\n[{end}, \"i\", \"x\"]"));
        CastRef::new(Cast::parse(&text).unwrap())
    }

    fn secs(seconds: f64) -> Duration {
        Duration::from_secs_f64(seconds)
    }

    fn join(shared: &Shared, cast: &CastRef, pace: Pace, now: f64) -> Playback {
        Playback::join(shared.clone(), cast.clone(), pace, Tell::new(|| ()), now)
    }

    /// One on its own, not played yet.
    fn alone(cast: &CastRef, pace: Pace) -> Playback {
        join(&Shared::default(), cast, pace, 0.0)
    }

    fn playback(cast: &CastRef, pace: Pace) -> Playback {
        let playback = alone(cast, pace);
        playback.toggle(None, 0.0);
        playback
    }

    impl Playback {
        fn ended(&self, now: f64) -> bool {
            self.shared.lock().ended(now)
        }
    }

    #[test]
    fn a_pause_is_held_to_the_limit() {
        let places = |limit: &str, given| {
            let timeline = Timeline::new(cast(limit, &[3.0, 3.5, 10.0], 20.0), given);
            let mut places = timeline.places.clone();
            places.push(timeline.end);
            places.iter().map(Duration::as_secs_f64).collect::<Vec<_>>()
        };
        let own = ", \"idle_time_limit\": 2";
        assert_eq!(places("", None), [3.0, 3.5, 10.0, 20.0]);
        assert_eq!(places(own, None), [2.0, 2.5, 4.5, 6.5]);
        assert_eq!(places(own, Some(1.0)), [1.0, 1.5, 2.5, 3.5]);
        assert_eq!(places(own, Some(100.0)), [3.0, 3.5, 10.0, 20.0]);

        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(places(own, Some(bad)), places(own, None), "{bad}");
            assert_eq!(places("", Some(bad)), places("", None), "{bad}");
        }
        assert_eq!(places(", \"idle_time_limit\": 0", None), places("", None));
    }

    #[test]
    fn a_time_has_a_place_and_back() {
        let timeline = Timeline::new(cast("", &[3.0, 3.5, 10.0], 20.0), Some(2.0));
        for (time, place) in [
            (0.0, 0.0),
            (1.0, 1.0),
            (3.0, 2.0),
            (3.25, 2.25),
            (11.0, 5.5),
        ] {
            assert_eq!(timeline.place(secs(time)), secs(place), "{time}");
            assert_eq!(timeline.time(secs(place)), secs(time), "{place}");
        }
        // In what was cut from a pause, it is at the pause's end.
        assert_eq!(timeline.place(secs(9.0)), secs(4.5));
        assert_eq!(timeline.place(secs(99.0)), timeline.end);
        assert_eq!(timeline.time(timeline.end), secs(20.0));
        assert_eq!(timeline.time(Duration::MAX), secs(20.0));
    }

    #[test]
    fn it_follows_the_clock() {
        let cast = cast("", &[1.0, 2.0, 2.0, 4.0], 5.0);
        let playback = playback(&cast, PACE);
        for (now, due, wait) in [
            (0.0, 0, 1000),
            (999.5, 0, 1),
            // An event due just now is drawn.
            (1000.0, 1, 1000),
            (2000.0, 3, 2000),
            (4500.0, 4, 500),
        ] {
            assert_eq!(playback.due(now), due, "{now}");
            assert_eq!(playback.wait(now), wait, "{now}");
            assert!(!playback.ended(now));
        }
        assert!(playback.ended(5000.0));
        assert_eq!(playback.due(1e300), 4);
        // A clock gone back is no time gone.
        assert_eq!(playback.due(-9000.0), 0);
    }

    /// Waking when told to, whatever the clock's fractions, reaches every
    /// event and the end in as many steps.
    #[test]
    fn its_waits_lead_to_the_end() {
        let times: Vec<f64> = (1..50).map(|n| f64::from(n) / 7.0).collect();
        let cast = cast("", &times, 8.0);
        for speed in [0.3, 1.0, 7.7] {
            let playback = playback(&cast, Pace { speed, ..PACE });
            let mut now = 0.0;
            let mut steps = 0;
            while !playback.ended(now) {
                let due = playback.due(now);
                now += f64::from(playback.wait(now));
                assert!(playback.due(now) > due || playback.ended(now), "{now}");
                steps += 1;
            }
            assert!(steps <= 50, "{speed}: {steps}");
        }
    }

    #[test]
    fn a_bad_speed_is_one() {
        let cast = cast("", &[1.0], 2.0);
        for speed in [0.0, -2.0, f64::NAN, f64::INFINITY] {
            let playback = playback(&cast, Pace { speed, ..PACE });
            assert_eq!(playback.wait(0.0), 1000, "{speed}");
        }
        // The slowest and the fastest wait, and end, all the same.
        let slow = playback(
            &cast,
            Pace {
                speed: f64::MIN_POSITIVE,
                ..PACE
            },
        );
        assert_eq!(slow.wait(0.0), u32::MAX);
        let fast = playback(
            &cast,
            Pace {
                speed: f64::MAX,
                ..PACE
            },
        );
        assert!(fast.ended(1.0));
    }

    #[test]
    fn it_stops_and_goes_on() {
        let cast = cast("", &[1.0, 2.0], 3.0);
        let playback = playback(&cast, PACE);
        playback.toggle(None, 1500.0);
        assert_eq!(playback.due(9000.0), 1);
        assert!(!playback.ended(9000.0));
        playback.toggle(None, 9000.0);
        assert_eq!(playback.wait(9000.0), 500);
        assert_eq!(playback.news(9000.0), [Playing, Paused, Playing]);
        assert_eq!(playback.news(10_500.0), [Ended]);
        // From the end, it starts over.
        playback.toggle(None, 20_000.0);
        assert_eq!(playback.due(20_000.0), 0);
        assert_eq!(playback.news(20_000.0), [Playing]);
    }

    #[test]
    fn a_clock_has_hours_where_the_length_does() {
        let clock = |place, length| super::clock(secs(place), secs(length));
        assert_eq!(clock(0.0, 0.0), "0:00");
        assert_eq!(clock(7.9, 92.0), "0:07");
        assert_eq!(clock(92.0, 92.0), "1:32");
        assert_eq!(clock(3599.9, 3599.9), "59:59");
        assert_eq!(clock(7.0, 3600.0), "0:00:07");
        assert_eq!(clock(3723.0, 40_000.0), "1:02:03");
        let most = super::clock(Duration::MAX, Duration::MAX);
        assert_eq!(most, "5124095576030431:00:15");
    }

    #[test]
    fn a_jump_keeps_to_the_timeline() {
        let cast = cast("", &[1.0, 9.0], 12.0);
        let playback = playback(&cast, PACE);
        let jump = |place, jump| playback.jump(secs(place), jump).as_secs_f64();
        assert_eq!(jump(6.0, Jump::Back), 1.0);
        assert_eq!(jump(3.0, Jump::Back), 0.0);
        assert_eq!(jump(6.0, Jump::Forward), 11.0);
        assert_eq!(jump(8.0, Jump::Forward), 12.0);
        assert_eq!(jump(8.0, Jump::Start), 0.0);
        assert_eq!(jump(8.0, Jump::End), 12.0);
    }

    #[test]
    fn it_seeks_whether_it_plays_or_not() {
        let cast = cast("", &[1.0, 2.0], 3.0);
        let playback = playback(&cast, PACE);
        playback.seek(secs(2.5), 100.0);
        assert_eq!(playback.due(100.0), 2);
        assert_eq!(playback.wait(100.0), 500);

        // Stopped, it stays where it is put.
        playback.toggle(None, 100.0);
        playback.seek(secs(1.5), 200.0);
        assert_eq!(playback.place(9000.0), secs(1.5));
        playback.seek(Duration::MAX, 200.0);
        assert_eq!(playback.place(200.0), secs(3.0));
        assert_eq!(playback.state(), Some(Ended));
        playback.seek(secs(1.0), 200.0);
        assert_eq!(playback.state(), Some(Paused));

        // Before the first play too.
        let playback = alone(&cast, PACE);
        assert!(playback.is_still());
        playback.seek(secs(1.5), 0.0);
        playback.toggle(None, 50.0);
        assert_eq!(playback.place(550.0), secs(2.0));
    }

    #[test]
    fn a_bar_is_woken_for_each_step_and_second() {
        // A step of a quarter of a second.
        let cast = cast("", &[1.0], 100.0);
        let playback = playback(&cast, PACE);
        assert_eq!(playback.wait_bar(0.0), Some(250));
        assert_eq!(playback.wait_bar(900.0), Some(100));
        assert_eq!(playback.wait_bar(99_900.0), Some(100));
        assert_eq!(playback.wait_bar(100_000.0), None);

        let looped = Pace {
            looped: true,
            speed: 2.0,
            ..PACE
        };
        let playback = super::tests::playback(&cast, looped);
        assert_eq!(playback.wait_bar(0.0), Some(125));
        assert_eq!(playback.wait_bar(50_100.0), None);
        assert_eq!(playback.place(50_100.0), secs(100.0));
    }

    #[test]
    fn a_change_of_pace_keeps_the_place() {
        let cast = cast("", &[1.0, 9.0], 10.0);
        let mut playback = playback(&cast, PACE);
        let fast = Pace { speed: 2.0, ..PACE };
        playback.set(fast, 3000.0);
        assert_eq!(playback.place(3000.0), secs(3.0));
        assert_eq!(playback.place(4000.0), secs(5.0));

        // Two seconds into a pause of eight, cut to four and then to one.
        playback.set(PACE, 3000.0);
        let limited = |limit| Pace {
            idle_limit: Some(limit),
            ..PACE
        };
        playback.set(limited(4.0), 3000.0);
        assert_eq!(playback.timeline.time(playback.place(3000.0)), secs(3.0));
        assert_eq!(playback.wait(3000.0), 2000);
        playback.set(limited(1.0), 3000.0);
        assert_eq!(playback.due(3000.0), 2);

        // At the end it stays there.
        playback.toggle(None, 99_000.0);
        playback.set(PACE, 99_000.0);
        assert_eq!(playback.place(99_000.0), secs(10.0));
    }

    #[test]
    fn it_starts_where_asked() {
        let cast = cast("", &[1.0, 9.0], 10.0);
        let from = |start| Pace { start, ..PACE };
        let limited = Pace {
            idle_limit: Some(2.0),
            ..from(secs(9.5))
        };
        assert_eq!(playback(&cast, from(secs(5.0))).place(0.0), secs(5.0));
        assert_eq!(playback(&cast, limited).place(0.0), secs(3.5));
        assert!(playback(&cast, from(Duration::MAX)).ended(0.0));
    }

    #[test]
    fn a_loop_shows_its_end_and_starts_again() {
        let cast = cast("", &[1.0, 2.0, 4.0], 4.0);
        let pace = Pace {
            looped: true,
            start: secs(1.5),
            ..PACE
        };
        let playback = playback(&cast, pace);
        assert_eq!(playback.due(2500.0), 3);
        assert_eq!(playback.wait(2500.0), 1000);
        // Rounds of 2.5 and 1 second, however many have gone.
        for round in [1.0, 2.0, 1000.0] {
            let now = round * 3500.0 + 1.0;
            assert_eq!(playback.due(now), 1, "{round}");
            assert_eq!(playback.due(now + 500.0), 2, "{round}");
            assert_eq!(playback.due(now + 2500.0), 3, "{round}");
            assert!(!playback.ended(now + 2500.0));
        }
        assert!(playback.wait(f64::MAX) > 0);
    }

    #[test]
    fn nothing_to_loop_over_ends() {
        let looped = Pace {
            looped: true,
            ..PACE
        };
        assert!(playback(&cast("", &[], 0.0), looped).ended(0.0));
        assert!(playback(&cast("", &[0.0], 0.0), looped).ended(0.0));
        let late = Pace {
            start: secs(9.0),
            ..looped
        };
        assert!(playback(&cast("", &[1.0], 2.0), late).ended(0.0));

        let none =
            CastRef::new(Cast::parse("{\"version\": 2, \"width\": 9, \"height\": 2}").unwrap());
        let playback = playback(&none, looped);
        assert!(playback.ended(0.0));
        assert_eq!(playback.due(0.0), 0);
    }

    /// One of 4 seconds and one of 10 on one clock, not played yet.
    fn pair() -> (Shared, Playback, Playback) {
        pair_at(PACE)
    }

    fn pair_at(pace: Pace) -> (Shared, Playback, Playback) {
        let shared = Shared::default();
        let short = join(&shared, &cast("", &[1.0, 2.0], 4.0), pace, 0.0);
        let long = join(&shared, &cast("", &[3.0, 9.0], 10.0), pace, 0.0);
        (shared, short, long)
    }

    #[test]
    fn the_shorter_waits_for_the_longer() {
        let (_, short, long) = pair();
        short.toggle(None, 0.0);
        for playback in [&short, &long] {
            assert_eq!(playback.length(), secs(10.0));
            assert_eq!(playback.place(5000.0), secs(5.0));
            assert_eq!(playback.news(5000.0), [Playing]);
            assert_eq!(playback.jump(secs(8.0), Jump::End), secs(10.0));
        }
        // It holds its last screen, with nothing to wake for but the end.
        assert_eq!((short.due(5000.0), short.wait(5000.0)), (2, 5000));
        assert_eq!((long.due(5000.0), long.wait(5000.0)), (1, 4000));

        // Whichever sees the end first, each is told once.
        assert_eq!(short.news(10_000.0), [Ended]);
        assert_eq!(long.news(10_001.0), [Ended]);
        assert_eq!(short.news(10_002.0), []);

        // Either starts both over.
        long.toggle(None, 20_000.0);
        assert_eq!(short.place(21_000.0), secs(1.0));
        assert_eq!(short.news(21_000.0), [Playing]);
    }

    #[test]
    fn each_is_told_of_every_change_in_order() {
        let (_, short, long) = pair();
        short.toggle(None, 0.0);
        long.toggle(None, 100.0);
        short.toggle(None, 200.0);
        for playback in [&short, &long] {
            assert_eq!(playback.news(200.0), [Playing, Paused, Playing]);
            assert_eq!(playback.news(200.0), []);
            assert_eq!(playback.place(300.0), secs(0.2));
        }
    }

    #[test]
    fn a_change_wakes_the_others() {
        let shared = Shared::default();
        let cast = cast("", &[1.0], 4.0);
        let woken = std::rc::Rc::new(Cell::new(0));
        // One may look at the clock as soon as it is told.
        let wake = {
            let (woken, shared) = (woken.clone(), shared.clone());
            Tell::new(move || {
                shared.lock().tick(0.0);
                woken.set(woken.get() + 1);
            })
        };
        let first = Playback::join(shared.clone(), cast.clone(), PACE, wake, 0.0);
        first.toggle(None, 0.0);
        first.seek(secs(1.0), 0.0);
        assert_eq!(woken.take(), 0);

        let mut second = join(&shared, &cast, PACE, 0.0);
        assert_eq!(woken.take(), 1);
        second.toggle(None, 0.0);
        second.autoplay(true, 0.0);
        second.hold(0.0);
        second.seek(secs(2.0), 0.0);
        second.release(None, 0.0);
        second.set(PACE, 0.0);
        assert_eq!(woken.take(), 6);
        second.toggle(None, 0.0);
        woken.take();
        second.news(1000.0);
        assert_eq!(woken.take(), 0);
        second.news(2000.0);
        assert_eq!(woken.take(), 1);
        second.leave(2000.0);
        assert_eq!(woken.take(), 1);
    }

    #[test]
    fn a_seek_in_one_moves_both() {
        let (_, short, long) = pair();
        short.toggle(None, 0.0);
        // Past the shorter one's end, from its own bar.
        short.seek(secs(9.5), 1000.0);
        assert_eq!((short.due(1000.0), long.due(1000.0)), (2, 2));
        assert_eq!(long.place(1250.0), secs(9.75));
        long.seek(secs(1.5), 2000.0);
        assert_eq!((short.due(2000.0), long.due(2000.0)), (1, 0));

        long.toggle(None, 2000.0);
        short.seek(secs(3.0), 3000.0);
        assert_eq!(
            (short.place(9000.0), long.place(9000.0)),
            (secs(3.0), secs(3.0))
        );
        long.seek(Duration::MAX, 9000.0);
        assert_eq!(short.news(9000.0), [Playing, Paused, Ended]);
    }

    #[test]
    fn a_held_bar_holds_both() {
        let (_, short, long) = pair();
        long.toggle(None, 0.0);
        short.hold(1000.0);
        assert!(!long.runs());
        assert_eq!(long.place(5000.0), secs(1.0));
        short.seek(secs(10.0), 5000.0);
        assert_eq!(long.news(5000.0), [Playing]);
        short.seek(secs(2.0), 6000.0);

        // Until both are let go of.
        long.hold(6000.0);
        short.release(None, 7000.0);
        assert!(!long.runs());
        long.release(Some(secs(3.0)), 8000.0);
        assert_eq!(short.place(9000.0), secs(4.0));
        assert_eq!(short.news(9000.0), [Playing]);
    }

    #[test]
    fn a_drag_before_the_first_play_shows_in_both() {
        let (_, short, long) = pair();
        short.hold(0.0);
        assert!(long.is_still());
        short.seek(secs(3.5), 0.0);
        assert!(!long.is_still());
        assert_eq!((long.due(0.0), long.state()), (1, None));
        assert_eq!(long.news(0.0), []);
        short.release(None, 0.0);
        assert_eq!(long.news(0.0), [Paused]);
    }

    #[test]
    fn one_joins_where_the_others_are() {
        let (shared, short, long) = pair();
        let cast = cast("", &[1.0, 2.0], 20.0);
        let before = join(&shared, &cast, PACE, 0.0);
        assert_eq!(before.news(0.0), []);
        before.leave(0.0);

        short.toggle(None, 0.0);
        let late = join(&shared, &cast, PACE, 1500.0);
        assert_eq!((late.place(1500.0), late.due(1500.0)), (secs(1.5), 1));
        assert_eq!(late.news(1500.0), [Playing]);
        assert_eq!(short.place(2500.0), secs(2.5));
        assert_eq!(short.length(), secs(20.0));
        late.leave(2500.0);

        // It has not paused nor ended itself.
        long.toggle(None, 3000.0);
        let late = join(&shared, &cast, PACE, 4000.0);
        assert_eq!(
            (late.state(), late.place(9000.0)),
            (Some(Paused), secs(3.0))
        );
        assert_eq!(late.news(9000.0), []);
        late.leave(9000.0);

        // What was the end no longer is.
        short.seek(secs(10.0), 9000.0);
        assert_eq!(long.news(9000.0), [Playing, Paused, Ended]);
        let late = join(&shared, &cast, PACE, 9000.0);
        assert_eq!(long.news(9000.0), [Paused]);
        late.toggle(None, 9000.0);
        assert_eq!(long.place(10_000.0), secs(11.0));
    }

    #[test]
    fn the_others_go_on_when_one_leaves() {
        let (shared, short, long) = pair();
        short.toggle(None, 0.0);
        long.leave(1000.0);
        assert_eq!(short.length(), secs(4.0));
        assert_eq!(short.place(2000.0), secs(2.0));
        assert_eq!(short.news(4000.0), [Playing, Ended]);

        // Past what is the end without it.
        for play in [true, false] {
            let long = join(&shared, &cast("", &[], 10.0), PACE, 5000.0);
            long.seek(secs(8.0), 5000.0);
            if play {
                long.toggle(None, 5000.0);
            }
            short.news(5000.0);
            long.leave(6000.0);
            assert_eq!(short.news(6000.0), [Ended], "{play}");
            assert_eq!(short.place(6000.0), secs(4.0), "{play}");
        }

        // The first to join.
        let (_, short, long) = pair();
        short.toggle(None, 0.0);
        short.leave(1000.0);
        assert_eq!(long.place(2000.0), secs(2.0));
    }

    #[test]
    fn one_that_leaves_lets_go_of_its_bar() {
        let (_, short, long) = pair();
        short.toggle(None, 0.0);
        long.hold(1000.0);
        long.seek(secs(2.0), 1000.0);
        long.leave(5000.0);
        assert_eq!(short.place(6000.0), secs(3.0));
        assert_eq!(short.news(6000.0), [Playing]);

        let (_, short, long) = pair();
        long.hold(0.0);
        long.seek(secs(2.0), 0.0);
        long.leave(0.0);
        assert_eq!(short.news(0.0), [Paused]);
        assert_eq!(short.place(0.0), secs(2.0));
    }

    #[test]
    fn it_is_as_new_once_all_have_left() {
        let (shared, short, long) = pair();
        short.toggle(None, 0.0);
        short.leave(1000.0);
        long.leave(1000.0);
        let again = join(&shared, &cast("", &[1.0], 4.0), PACE, 2000.0);
        assert!(again.is_still());
        assert_eq!(
            (again.place(3000.0), again.length()),
            (Duration::ZERO, secs(4.0))
        );
        assert_eq!(again.news(3000.0), []);
    }

    #[test]
    fn a_loop_goes_by_the_longest() {
        let (shared, short, long) = pair_at(Pace {
            looped: true,
            start: secs(1.0),
            ..PACE
        });
        long.toggle(None, 0.0);
        // Rounds of 9 and 1 second.
        for now in [500.0, 10_500.0, 100_500.0] {
            assert_eq!((short.place(now), long.place(now)), (secs(1.5), secs(1.5)));
            assert_eq!((short.due(now), long.due(now)), (1, 0), "{now}");
            assert_eq!((short.due(now + 4000.0), long.due(now + 4000.0)), (2, 1));
        }
        assert_eq!(short.wait(109_500.0), 500);
        assert_eq!(short.news(109_500.0), [Playing]);

        // Another length moves no one.
        let late = join(&shared, &cast("", &[], 30.0), PACE, 104_000.0);
        assert_eq!(short.place(104_000.0), secs(5.0));
        late.leave(106_000.0);
        assert_eq!(short.place(106_000.0), secs(7.0));
    }

    #[test]
    fn the_first_one_s_pace_goes_for_all() {
        let fast = Pace { speed: 2.0, ..PACE };
        let (_, mut short, mut long) = pair();
        short.toggle(None, 0.0);
        long.set(fast, 1000.0);
        assert_eq!(long.place(2000.0), secs(2.0));
        short.set(fast, 2000.0);
        assert_eq!(long.place(3000.0), secs(4.0));
        assert_eq!(long.wait(3000.0), 2500);
        short.leave(3000.0);
        assert_eq!(long.place(4000.0), secs(6.0));
    }

    #[test]
    fn another_limit_keeps_the_time() {
        let limited = Pace {
            idle_limit: Some(1.0),
            ..PACE
        };
        // Both get it, one after the other.
        let (_, mut short, mut long) = pair();
        short.seek(secs(3.0), 0.0);
        short.set(limited, 0.0);
        long.set(limited, 0.0);
        assert_eq!((short.length(), long.length()), (secs(3.0), secs(3.0)));
        assert_eq!((short.due(0.0), long.due(0.0)), (2, 2));

        // Past its own end, it stays as far past it.
        let (_, mut short, long) = pair();
        long.seek(secs(6.0), 0.0);
        short.set(limited, 0.0);
        assert_eq!(long.place(0.0), secs(5.0));
    }

    #[test]
    fn one_playing_by_itself_starts_all() {
        let (_, short, long) = pair();
        long.autoplay(true, 0.0);
        short.autoplay(true, 500.0);
        assert_eq!(short.place(1000.0), secs(1.0));
        assert_eq!(short.news(1000.0), [Playing]);

        // They stop once neither is to, unless a button started them.
        long.autoplay(false, 1000.0);
        assert!(short.runs());
        short.autoplay(false, 1000.0);
        assert_eq!(long.news(1000.0), [Playing, Paused]);
        long.autoplay(true, 1000.0);
        assert!(!long.runs());
        long.toggle(None, 1000.0);
        long.autoplay(false, 1000.0);
        assert!(short.runs());
    }
}
