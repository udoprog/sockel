//! A cast's screen: the terminal emulated up to any of its events.

use avt::Terminal;

use crate::cast::{Cast, Change, Event};
use crate::held::CastRef;
use crate::terminal_screen::{Emulator, Run, Size, Work};

/// The work a terminal does before it stops, about the cells it writes: a
/// recording of tens of megabytes, and a few seconds of one made to take
/// forever. It is counted from the recording's start, so the screen after an
/// event is the same however it was reached.
const WORK: u64 = 1_000_000_000;

/// The snapshots kept, and the bytes they may take together.
const SNAPSHOTS: usize = 32;
const SNAPSHOT_BYTES: usize = 16 << 20;

/// The work between two snapshots, until there are too many.
const SPACING: u64 = 10_000_000;

/// The screen after any number of a cast's events. Going back starts from a
/// snapshot, so it costs no more than the work between two.
pub(crate) struct Screens {
    cast: CastRef,
    replay: Option<Replay>,
    /// In the order of their events.
    snapshots: Vec<Snapshot>,
    spacing: u64,
}

struct Snapshot {
    fed: usize,
    work: u64,
    size: (usize, usize),
    /// What draws the screen on a new terminal of that size.
    dump: String,
}

impl Screens {
    pub(crate) fn new(cast: CastRef) -> Self {
        Self {
            replay: Replay::new(&cast),
            cast,
            snapshots: Vec::new(),
            spacing: SPACING,
        }
    }

    /// Goes to the screen after the first `count` events.
    pub(crate) fn seek(&mut self, count: usize) {
        let fed = self.replay.as_ref().map_or(0, |replay| replay.fed);
        let after = self.snapshots.partition_point(|s| s.fed <= count);
        let nearest = after.checked_sub(1).and_then(|n| self.snapshots.get(n));

        if count < fed || nearest.is_some_and(|s| s.fed > fed) {
            self.replay = match nearest {
                Some(snapshot) => Replay::restore(snapshot),
                None => Replay::new(&self.cast),
            };
        }

        let Some(replay) = &mut self.replay else {
            return;
        };
        for Event { change, .. } in self.cast.events().iter().take(count).skip(replay.fed) {
            replay.apply(change);

            let last = self.snapshots.last().map_or(WORK, |s| s.work);
            if last.saturating_sub(replay.emulator.work.0) >= self.spacing {
                self.snapshots.push(replay.snapshot());
                while self.snapshots.len() > SNAPSHOTS
                    || self.snapshots.iter().map(|s| s.dump.len()).sum::<usize>() > SNAPSHOT_BYTES
                {
                    let mut kept = true;
                    self.snapshots.retain(|_| {
                        kept = !kept;
                        kept
                    });
                    self.spacing = self.spacing.saturating_mul(2);
                }
            }
        }
    }

    pub(crate) fn rows(&self) -> Vec<Vec<Run>> {
        self.replay.as_ref().map_or_else(Vec::new, Replay::rows)
    }
}

/// A terminal that a cast's events are fed to, in order.
struct Replay {
    emulator: Emulator,
    /// The events fed so far.
    fed: usize,
}

impl Replay {
    /// The terminal as `cast` starts.
    fn new(cast: &Cast) -> Option<Self> {
        Some(Self {
            emulator: Emulator::new(cast.size(), Work(WORK))?,
            fed: 0,
        })
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            fed: self.fed,
            work: self.emulator.work.0,
            size: self.emulator.terminal.size(),
            dump: self.emulator.terminal.dump(),
        }
    }

    fn restore(snapshot: &Snapshot) -> Option<Self> {
        let (cols, rows) = snapshot.size;
        let mut terminal = Terminal::new(cols, rows).ok()?;
        terminal.feed(&snapshot.dump);

        Some(Self {
            emulator: Emulator {
                terminal,
                work: Work(snapshot.work),
            },
            fed: snapshot.fed,
        })
    }

    fn apply(&mut self, change: &Change) {
        let Emulator { terminal, work } = &mut self.emulator;
        match change {
            Change::Output(text) => {
                self.emulator.feed(text);
            }
            Change::Resize(Size { cols, rows }) if work.left() => {
                terminal.resize_with((*cols).into(), (*rows).into(), work);
            }
            Change::Resize(..) => {}
        }
        self.fed = self.fed.saturating_add(1);
    }

    fn rows(&self) -> Vec<Vec<Run>> {
        self.emulator.rows()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal_screen::{Fit, tests::text};

    fn cast(cols: u64, rows: u64, events: &[(&str, &str)]) -> Cast {
        let mut text = format!("{{\"version\": 2, \"width\": {cols}, \"height\": {rows}}}");
        for (n, (code, data)) in events.iter().enumerate() {
            text.push_str(&format!("\n{}", serde_json::json!([n, code, data])));
        }
        Cast::parse(&text).unwrap()
    }

    /// The screen after `count` events, fed one by one.
    fn after(cast: &Cast, count: usize) -> Vec<Vec<Run>> {
        let mut replay = Replay::new(cast).unwrap();
        for event in cast.events().iter().take(count) {
            replay.apply(&event.change);
        }
        replay.rows()
    }

    #[test]
    fn a_screen_after_some_events() {
        let cast = CastRef::new(cast(10, 2, &[("o", "a"), ("o", "b"), ("o", "\r\nc")]));
        assert_eq!(text(&after(&cast, 0)), [" ", ""]);
        assert_eq!(text(&after(&cast, 1)), ["a ", ""]);
        assert_eq!(text(&after(&cast, 3)), ["ab", "c "]);

        let mut screens = Screens::new(cast.clone());
        for count in [0, 2, 2, 3, 1, 9, 0] {
            screens.seek(count);
            assert_eq!(screens.rows(), after(&cast, count), "{count}");
        }
    }

    #[test]
    fn a_resize_changes_the_rows() {
        let cast = cast(10, 2, &[("o", "a"), ("r", "20x4"), ("r", "5x1")]);
        assert_eq!(after(&cast, 1).len(), 2);
        assert_eq!(after(&cast, 2).len(), 4);
        assert_eq!(after(&cast, 3).len(), 1);
    }

    /// Goes through `cast` with a snapshot after every event, then back to
    /// each from its end, and on from there.
    fn goes_back_to_every_event(cast: Cast) {
        let cast = CastRef::new(cast);
        let count = cast.events().len();
        let straight: Vec<_> = (0..=count).map(|n| after(&cast, n)).collect();
        let mut screens = Screens::new(cast.clone());
        screens.spacing = 0;

        screens.seek(count);
        for (n, screen) in straight.iter().enumerate().rev() {
            screens.seek(n);
            assert_eq!(screens.rows(), *screen, "back to {n}: {:?}", cast.events());
        }
        for snapshot in &screens.snapshots {
            let mut replay = Replay::restore(snapshot).unwrap();
            for (event, screen) in cast
                .events()
                .iter()
                .zip(straight.iter().skip(1))
                .skip(snapshot.fed)
            {
                replay.apply(&event.change);
                assert_eq!(
                    replay.rows(),
                    *screen,
                    "from {} to {}: {:?}",
                    snapshot.fed,
                    replay.fed,
                    cast.events()
                );
            }
        }
    }

    #[test]
    fn going_back_gives_the_screen_of_playing_through() {
        goes_back_to_every_event(cast(
            12,
            4,
            &[
                ("o", "\x1b[1;31mred\x1b[m 日本 e\u{301}"),
                ("o", "\r\nlong enough to wrap here"),
                ("o", "\x1b[?25l"),
                ("r", "20x6"),
                ("o", "\x1b[2;4r\x1b[3;5H\x1b[7minverse"),
                ("o", "\x1b[?1049h\x1b[2J\x1b[Halternate"),
                ("o", "\x1b[?25h\x1b[38;2;1;2;3mhalf an escape \x1b[3"),
                ("o", "2mgreen"),
                ("r", "9x3"),
                ("o", "\x1b(0lqk\x1b(B"),
                ("o", "\x1b[?1049l"),
                ("o", "back"),
                ("r", "12x4"),
                ("o", "\n\n\n\nscrolled"),
            ],
        ));
    }

    #[test]
    fn the_snapshots_are_few() {
        let line = format!("{}\r\n", "x".repeat(40));
        let events = vec![("o", line.as_str()); 2_000];
        let cast = CastRef::new(cast(40, 5, &events));
        let mut screens = Screens::new(cast.clone());
        screens.spacing = 1;
        screens.seek(2_000);

        let kept = screens.snapshots.len();
        assert!((SNAPSHOTS / 2 - 1..=SNAPSHOTS).contains(&kept), "{kept}");
        // None is far from the one before it.
        let fed = screens.snapshots.iter().map(|s| s.fed);
        let gaps = fed.clone().zip(fed.skip(1)).map(|(a, b)| b - a);
        assert!(gaps.max() <= Some(2_000 / (SNAPSHOTS / 2) + 1));

        screens.seek(700);
        assert_eq!(screens.rows(), after(&cast, 700));
        // Coming this way again takes none of them twice.
        screens.seek(2_000);
        assert!(screens.snapshots.is_sorted_by(|a, b| a.fed < b.fed));
    }

    /// However often a recording goes round, its work starts over with it.
    #[test]
    fn a_round_does_not_use_up_the_next_one_s_work() {
        let cast = CastRef::new(cast(10, 2, &[("o", "a"), ("o", "\x1b[2J"), ("o", "b")]));
        let mut screens = Screens::new(cast);
        let mut left = Vec::new();
        for _ in 0..3 {
            screens.seek(3);
            left.push(screens.replay.as_ref().unwrap().emulator.work.0);
            screens.seek(0);
            assert_eq!(screens.replay.as_ref().unwrap().emulator.work.0, WORK);
        }
        assert!(left.iter().all(|n| *n == left[0] && *n < WORK), "{left:?}");
    }

    #[test]
    fn a_recording_made_to_take_forever_stops() {
        let clears = "\x1b[999Bx\x1b[2J\x1b[999S".repeat(20_000);
        let cast = cast(1000, 500, &[("o", &clears), ("r", "10x10"), ("o", "later")]);
        let mut replay = Replay::new(&cast).unwrap();
        replay.emulator.work = Work(10_000_000);
        for event in cast.events() {
            replay.apply(&event.change);
        }
        assert!(!replay.emulator.work.left());
        assert_eq!(replay.rows().len(), 500);
    }

    /// Any output and resizes leave a screen whose runs fill no more than
    /// its columns.
    #[test]
    fn arbitrary_output_keeps_to_the_cells() {
        const PIECES: &[&str] = &[
            "a",
            "日",
            "e\u{301}",
            "\u{301}",
            "👩\u{200d}💻",
            "\n",
            "\r",
            "\t",
            "\x08",
            "\x1b[",
            "\x1b]0;",
            "\x07",
            "9",
            "99999",
            ";",
            "H",
            "J",
            "K",
            "L",
            "M",
            "P",
            "S",
            "T",
            "X",
            "b",
            "r",
            "m",
            "@",
            "\x1b[?1049h",
            "\x1b[?1049l",
            "\x1b[?6h",
            "\x1bM",
            "\x1bc",
            "\x1b7",
            "\x1b8",
            "\x1b(0",
            "\u{9b}",
            "─",
        ];
        let mut seed = 1u32;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize % n
        };

        for _ in 0..300 {
            let mut events = Vec::new();
            for _ in 0..10 {
                let text = (0..next(40)).map(|_| PIECES[next(PIECES.len())]).collect();
                events.push(("o", text));
                events.push(("r", format!("{}x{}", next(30), next(10))));
            }
            let events: Vec<_> = events
                .iter()
                .map(|(c, t): &(_, String)| (*c, &t[..]))
                .collect();
            let cast = cast(20, 5, &events);
            let mut replay = Replay::new(&cast).unwrap();
            for event in cast.events() {
                replay.apply(&event.change);
                let (cols, rows) = replay.emulator.terminal.size();
                let drawn = replay.rows();
                assert_eq!(drawn.len(), rows);
                for runs in drawn {
                    let cells: usize = runs
                        .iter()
                        .map(|run| match run.fit {
                            Fit::Text => run.text.chars().count(),
                            Fit::Cell => 1,
                            Fit::Wide => 2,
                        })
                        .sum();
                    assert!(cells <= cols, "{runs:?}");
                }
            }
            goes_back_to_every_event(cast);
        }
    }
}
