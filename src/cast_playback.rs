//! Where a cast's playback is: its events on a timeline whose pauses are
//! held to a limit, and the place on it told from the clock.

use std::rc::Rc;
use std::time::Duration;

use crate::cast::Cast;

/// How long a looping cast shows its end before it starts again, on its
/// timeline.
const HOLD: Duration = Duration::from_secs(1);

/// How far an arrow key seeks.
const STRIDE: Duration = Duration::from_secs(5);

/// The steps a seek bar moves in as a cast plays, about a pixel each.
const STEPS: u32 = 400;

/// A cast's events as they are played, each pause cut to a limit.
///
/// A time of the recording is one the cast names; a place is one on the
/// timeline.
struct Timeline {
    cast: Rc<Cast>,
    limit: Duration,
    /// Each event's place.
    places: Vec<Duration>,
    end: Duration,
}

impl Timeline {
    /// `limit` is in seconds, else the cast's own.
    fn new(cast: Rc<Cast>, limit: Option<f64>) -> Self {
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

/// A cast's playback. Times called `now` are the clock's, in milliseconds.
pub(crate) struct Playback {
    timeline: Timeline,
    start: Duration,
    speed: f64,
    looped: bool,
    /// The place it was at when it last started or stopped.
    from: Duration,
    /// When it started, while it plays.
    since: Option<f64>,
}

impl Playback {
    pub(crate) fn new(cast: Rc<Cast>, pace: Pace) -> Self {
        let timeline = Timeline::new(cast, pace.idle_limit);
        let start = timeline.place(pace.start);

        Self {
            start,
            speed: if pace.speed.is_finite() && pace.speed > 0.0 {
                pace.speed
            } else {
                1.0
            },
            // There is nothing to go round where the end is the start.
            looped: pace.looped && start < timeline.end,
            from: start,
            since: None,
            timeline,
        }
    }

    /// Goes on at another pace from the same time of the recording.
    pub(crate) fn set(&mut self, pace: Pace, now: f64) {
        let time = self.timeline.time(self.place(now));
        let since = self.since.map(|_| now);

        *self = Self::new(self.timeline.cast.clone(), pace);
        self.from = self.timeline.place(time);
        self.since = since;
    }

    /// Plays from the start.
    pub(crate) fn start(&mut self, now: f64) {
        self.from = self.start;
        self.since = Some(now);
    }

    /// Plays from where it stopped.
    pub(crate) fn resume(&mut self, now: f64) {
        self.since = Some(now);
    }

    pub(crate) fn stop(&mut self, now: f64) {
        self.from = self.place(now);
        self.since = None;
    }

    /// Goes to a place, and on from there if it plays.
    pub(crate) fn seek(&mut self, place: Duration, now: f64) {
        self.from = place.min(self.timeline.end);
        self.since = self.since.map(|_| now);
    }

    /// Where `jump` leads from `place`.
    pub(crate) fn jump(&self, place: Duration, jump: Jump) -> Duration {
        let end = self.timeline.end;
        match jump {
            Jump::Back => place.saturating_sub(STRIDE),
            Jump::Forward => place.saturating_add(STRIDE).min(end),
            Jump::Start => Duration::ZERO,
            Jump::End => end,
        }
    }

    /// The timeline's length.
    pub(crate) fn length(&self) -> Duration {
        self.timeline.end
    }

    /// The place, which goes past the end while a looping cast shows it.
    fn run(&self, now: f64) -> Duration {
        let Some(since) = self.since else {
            return self.from;
        };
        let gone = (now - since).max(0.0) / 1000.0 * self.speed;
        let gone = Duration::try_from_secs_f64(gone).unwrap_or(Duration::MAX);
        let place = self.from.saturating_add(gone);

        let round = self.timeline.end.saturating_add(HOLD);
        if !self.looped || place < round {
            return place;
        }
        let into = place.saturating_sub(self.start).as_secs_f64()
            % round.saturating_sub(self.start).as_secs_f64();
        self.start
            .saturating_add(Duration::try_from_secs_f64(into).unwrap_or_default())
    }

    pub(crate) fn place(&self, now: f64) -> Duration {
        self.run(now).min(self.timeline.end)
    }

    /// How many events are due.
    pub(crate) fn due(&self, now: f64) -> usize {
        self.timeline.due(self.place(now))
    }

    pub(crate) fn ended(&self, now: f64) -> bool {
        !self.looped && self.run(now) >= self.timeline.end
    }

    /// The milliseconds until the screen next changes, or the end.
    pub(crate) fn wait(&self, now: f64) -> u32 {
        let run = self.run(now);
        let end = self.timeline.end;
        let next = match self.timeline.places.get(self.timeline.due(run)) {
            Some(place) => *place,
            None if run < end => end,
            None => end.saturating_add(HOLD),
        };
        self.until(run, next)
    }

    /// The milliseconds until a seek bar has moved a step or its time is
    /// another, which neither is while a looping cast shows its end.
    pub(crate) fn wait_bar(&self, now: f64) -> Option<u32> {
        let run = self.run(now);
        let end = self.timeline.end;
        let step = end.checked_div(STEPS).unwrap_or_default();
        let second = Duration::from_secs(run.as_secs().saturating_add(1));

        (run < end).then(|| self.until(run, run.saturating_add(step).min(second).min(end)))
    }

    fn until(&self, run: Duration, next: Duration) -> u32 {
        // Saturates, for a wait too long to count: it is then looked at again.
        (next.saturating_sub(run).as_secs_f64() * 1000.0 / self.speed).ceil() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACE: Pace = Pace {
        speed: 1.0,
        idle_limit: None,
        start: Duration::ZERO,
        looped: false,
    };

    /// A cast with output at `times`, and an input event at `end`.
    fn cast(limit: &str, times: &[f64], end: f64) -> Rc<Cast> {
        let mut text = format!("{{\"version\": 2, \"width\": 9, \"height\": 2{limit}}}");
        for time in times {
            text.push_str(&format!("\n[{time}, \"o\", \"x\"]"));
        }
        text.push_str(&format!("\n[{end}, \"i\", \"x\"]"));
        Rc::new(Cast::parse(&text).unwrap())
    }

    fn secs(seconds: f64) -> Duration {
        Duration::from_secs_f64(seconds)
    }

    fn playback(cast: &Rc<Cast>, pace: Pace) -> Playback {
        let mut playback = Playback::new(cast.clone(), pace);
        playback.start(0.0);
        playback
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
        let mut playback = playback(&cast, PACE);
        playback.stop(1500.0);
        assert_eq!(playback.due(9000.0), 1);
        assert!(!playback.ended(9000.0));
        playback.resume(9000.0);
        assert_eq!(playback.wait(9000.0), 500);
        playback.start(9000.0);
        assert_eq!(playback.due(9000.0), 0);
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
        let mut playback = playback(&cast, PACE);
        playback.seek(secs(2.5), 100.0);
        assert_eq!(playback.due(100.0), 2);
        assert_eq!(playback.wait(100.0), 500);

        // Stopped, it stays where it is put.
        playback.stop(100.0);
        playback.seek(secs(1.5), 200.0);
        assert_eq!(playback.place(9000.0), secs(1.5));
        playback.seek(Duration::MAX, 200.0);
        assert_eq!(playback.place(200.0), secs(3.0));
        assert!(playback.ended(200.0));
        playback.seek(secs(1.0), 200.0);
        assert!(!playback.ended(200.0));

        // Before the first play too.
        let mut playback = Playback::new(cast, PACE);
        playback.seek(secs(1.5), 0.0);
        playback.resume(50.0);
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
        playback.stop(99_000.0);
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

        let none = Rc::new(Cast::parse("{\"version\": 2, \"width\": 9, \"height\": 2}").unwrap());
        let playback = playback(&none, looped);
        assert!(playback.ended(0.0));
        assert_eq!(playback.due(0.0), 0);
    }
}
