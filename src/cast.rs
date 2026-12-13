//! Cast: an asciinema recording, parsed from its text.

use std::fmt;
use std::time::Duration;

use serde_json::Value;

/// The widest and tallest terminal drawn: a recording's larger sizes are cut
/// to it.
const MAX_COLS: u16 = 1000;
const MAX_ROWS: u16 = 500;

/// A terminal session recorded by [asciinema](https://asciinema.org), as a
/// [`CastPlayer`](crate::CastPlayer) draws it. The app has the text, fetched or
/// `include_str!`ed, and hands the parsed cast over in an `Rc`.
///
/// ```
/// let cast = sockel::Cast::parse(
///     r#"{"version": 2, "width": 80, "height": 24, "title": "A greeting"}
///     [0.5, "o", "hello\r\n"]
///     [1.5, "o", "world\r\n"]"#,
/// )?;
/// assert_eq!(cast.title(), Some("A greeting"));
/// assert_eq!(cast.duration().as_secs_f64(), 1.5);
/// # Ok::<(), sockel::CastError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cast {
    size: Size,
    bounds: Size,
    title: Option<String>,
    command: Option<String>,
    theme: Option<CastTheme>,
    idle_time_limit: Option<Duration>,
    duration: Duration,
    events: Vec<Event>,
}

/// A terminal's columns and rows, at least one of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Size {
    pub cols: u16,
    pub rows: u16,
}

impl Size {
    fn max(self, other: Self) -> Self {
        Self {
            cols: self.cols.max(other.cols),
            rows: self.rows.max(other.rows),
        }
    }
}

/// What changes the screen, and when from the recording's start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub at: Duration,
    pub change: Change,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Output(String),
    Resize(Size),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Reads `#rrggbb`.
    fn parse(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let [_, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
        Some(Self(r, g, b))
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

/// The colours of the terminal recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CastTheme {
    pub text: Rgb,
    pub ground: Rgb,
    /// Eight colours or sixteen.
    pub palette: Vec<Rgb>,
}

impl CastTheme {
    /// None unless every colour is one, so no half of a theme is mixed with
    /// the app's.
    fn parse(theme: &Value) -> Option<Self> {
        let colour = |key| Rgb::parse(theme.get(key)?.as_str()?);
        let palette = theme
            .get("palette")?
            .as_str()?
            .split(':')
            .map(Rgb::parse)
            .collect::<Option<Vec<_>>>()?;

        matches!(palette.len(), 8 | 16).then_some(Self {
            text: colour("fg")?,
            ground: colour("bg")?,
            palette,
        })
    }
}

/// Why a [`Cast`] could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CastError {
    /// What is wrong.
    pub kind: CastErrorKind,
    /// The line it is on, from 1, where it is on one: an event of a version 1
    /// recording is not.
    pub line: Option<usize>,
    detail: Option<String>,
}

/// What is wrong with a recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CastErrorKind {
    /// There is no text.
    Empty,
    /// It is not JSON.
    Json,
    /// It is JSON, but no asciicast of version 1, 2 or 3.
    Version,
    /// The header has no columns or no rows.
    Size,
    /// An event is not a time, a code and its data.
    Event,
    /// An event's time is negative or too large.
    Time,
    /// A resize is not to columns and rows, as in `80x24`.
    Resize,
}

impl CastError {
    fn new(kind: CastErrorKind, line: Option<usize>) -> Self {
        Self {
            kind,
            line,
            detail: None,
        }
    }

    /// `at` is the line the JSON starts on.
    fn json(error: &serde_json::Error, at: usize) -> Self {
        let place = format!(" at line {} column {}", error.line(), error.column());
        let detail = error.to_string();
        let detail = detail.strip_suffix(&place).unwrap_or(&detail);
        let line = at.saturating_add(error.line().saturating_sub(1));

        Self {
            detail: Some(format!("{detail}, at column {}", error.column())),
            ..Self::new(CastErrorKind::Json, Some(line))
        }
    }
}

impl fmt::Display for CastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(line) = self.line {
            write!(f, "line {line}: ")?;
        }
        f.write_str(match self.kind {
            CastErrorKind::Empty => "the recording is empty",
            CastErrorKind::Json => "not valid JSON",
            CastErrorKind::Version => "not an asciicast of version 1, 2 or 3",
            CastErrorKind::Size => "the header has no terminal size",
            CastErrorKind::Event => "not an event: a time, a code and its data",
            CastErrorKind::Time => "the event's time is negative or too large",
            CastErrorKind::Resize => "the resize is not to columns and rows",
        })?;
        match &self.detail {
            Some(detail) => write!(f, ": {detail}"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for CastError {}

/// A `(line, text)` per line with something on it; a line starting with `#`
/// is a comment.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    (1..)
        .zip(text.lines())
        .map(|(n, line)| (n, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
}

impl Cast {
    /// Reads an asciicast of version 1, 2 or 3. One cut short in its last line
    /// is what came before it; codes and header fields it does not know are
    /// passed over.
    pub fn parse(text: &str) -> Result<Self, CastError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines = lines(text);
        let (at, first) = lines
            .next()
            .ok_or_else(|| CastError::new(CastErrorKind::Empty, None))?;

        // Version 1 is one object, on one line or over many.
        let header = match serde_json::from_str::<Value>(first) {
            Ok(header) => header,
            Err(..) => serde_json::from_str(text).map_err(|e| CastError::json(&e, 1))?,
        };

        match header.get("version").and_then(Value::as_u64) {
            Some(1) => Self::v1(&header, at),
            Some(2) => Self::v2(&header, at, lines),
            Some(3) => Self::v3(&header, at, lines),
            _ => Err(CastError::new(CastErrorKind::Version, Some(at))),
        }
    }

    /// The recording's title.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// The command recorded, where it was not the shell.
    pub fn command(&self) -> Option<&str> {
        self.command.as_deref()
    }

    /// The time of the last event.
    pub fn duration(&self) -> Duration {
        self.duration
    }

    /// The longest pause the recording asks to be played with.
    pub fn idle_time_limit(&self) -> Option<Duration> {
        self.idle_time_limit
    }

    /// The terminal's size at the start.
    pub(crate) fn size(&self) -> Size {
        self.size
    }

    /// The most columns and the most rows the terminal has at any time.
    pub(crate) fn bounds(&self) -> Size {
        self.bounds
    }

    pub(crate) fn theme(&self) -> Option<&CastTheme> {
        self.theme.as_ref()
    }

    /// In the order of their times.
    pub(crate) fn events(&self) -> &[Event] {
        &self.events
    }

    fn v1(header: &Value, at: usize) -> Result<Self, CastError> {
        let size = size(header.get("width"), header.get("height"), at)?;
        let mut cast = Self::new(header, size, None);
        let stdout = header.get("stdout").and_then(Value::as_array);
        let mut now = Duration::ZERO;

        for (n, event) in (1..).zip(stdout.into_iter().flatten()) {
            let fail = |kind| CastError {
                detail: Some(format!("number {n} of `stdout`")),
                ..CastError::new(kind, None)
            };
            let [delay, data, ..] = event.as_array().map_or(&[][..], Vec::as_slice) else {
                return Err(fail(CastErrorKind::Event));
            };
            now = now.saturating_add(time(delay).map_err(fail)?);
            cast.push(now, "o", data).map_err(fail)?;
        }
        Ok(cast)
    }

    fn v2<'a>(
        header: &Value,
        at: usize,
        lines: impl Iterator<Item = (usize, &'a str)>,
    ) -> Result<Self, CastError> {
        let size = size(header.get("width"), header.get("height"), at)?;
        let mut cast = Self::new(header, size, header.get("theme"));
        // A time before the last one's is held at it.
        cast.read(lines, |now, time| now.max(time))?;
        Ok(cast)
    }

    fn v3<'a>(
        header: &Value,
        at: usize,
        lines: impl Iterator<Item = (usize, &'a str)>,
    ) -> Result<Self, CastError> {
        let term = header.get("term");
        let get = |key| term.and_then(|term| term.get(key));
        let size = size(get("cols"), get("rows"), at)?;
        let mut cast = Self::new(header, size, get("theme"));
        cast.read(lines, Duration::saturating_add)?;
        Ok(cast)
    }

    fn new(header: &Value, size: Size, theme: Option<&Value>) -> Self {
        let text = |key| {
            let text = header.get(key)?.as_str()?.trim();
            (!text.is_empty()).then(|| text.to_owned())
        };

        Self {
            size,
            bounds: size,
            title: text("title"),
            command: text("command"),
            theme: theme.and_then(CastTheme::parse),
            idle_time_limit: header.get("idle_time_limit").and_then(|v| time(v).ok()),
            duration: Duration::ZERO,
            events: Vec::new(),
        }
    }

    /// Reads an event per line; `step` is an event's time from the last one's
    /// and the time it names.
    fn read<'a>(
        &mut self,
        lines: impl Iterator<Item = (usize, &'a str)>,
        step: fn(Duration, Duration) -> Duration,
    ) -> Result<(), CastError> {
        let mut lines = lines.peekable();

        while let Some((n, line)) = lines.next() {
            let event = match serde_json::from_str::<Vec<Value>>(line) {
                Ok(event) => event,
                Err(e) if e.is_eof() && lines.peek().is_none() => break,
                Err(e) if e.is_data() => {
                    return Err(CastError::new(CastErrorKind::Event, Some(n)));
                }
                Err(e) => return Err(CastError::json(&e, n)),
            };
            let fail = |kind| CastError::new(kind, Some(n));
            let [at, Value::String(code), data, ..] = event.as_slice() else {
                return Err(fail(CastErrorKind::Event));
            };
            let now = step(self.duration, time(at).map_err(fail)?);
            self.push(now, code, data).map_err(fail)?;
        }
        Ok(())
    }

    fn push(&mut self, at: Duration, code: &str, data: &Value) -> Result<(), CastErrorKind> {
        let change = match code {
            "o" => {
                let data = data.as_str().ok_or(CastErrorKind::Event)?;
                Some(Change::Output(data.to_owned()))
            }
            "r" => {
                let data = data.as_str().ok_or(CastErrorKind::Event)?;
                let size = resize(data).ok_or(CastErrorKind::Resize)?;
                self.bounds = self.bounds.max(size);
                Some(Change::Resize(size))
            }
            _ => None,
        };

        self.duration = at;
        self.events
            .extend(change.map(|change| Event { at, change }));
        Ok(())
    }
}

/// The header's size, none when it names no columns or no rows.
fn size(cols: Option<&Value>, rows: Option<&Value>, at: usize) -> Result<Size, CastError> {
    let side = |value: Option<&Value>| value.and_then(Value::as_u64).filter(|&side| side > 0);
    side(cols)
        .zip(side(rows))
        .map(|(cols, rows)| clamp(cols, rows))
        .ok_or_else(|| CastError::new(CastErrorKind::Size, Some(at)))
}

fn clamp(cols: u64, rows: u64) -> Size {
    let side = |side: u64, most: u16| u16::try_from(side).unwrap_or(most).clamp(1, most);
    Size {
        cols: side(cols, MAX_COLS),
        rows: side(rows, MAX_ROWS),
    }
}

/// Reads a resize's `80x24`.
fn resize(data: &str) -> Option<Size> {
    let (cols, rows) = data.split_once('x')?;
    let side = |side: &str| {
        // A number too long for a `u64` is one all the same.
        (!side.is_empty() && side.bytes().all(|b| b.is_ascii_digit()))
            .then(|| side.parse().unwrap_or(u64::MAX))
    };
    Some(clamp(side(cols)?, side(rows)?))
}

/// A number of seconds from zero.
fn time(value: &Value) -> Result<Duration, CastErrorKind> {
    let seconds = value.as_f64().ok_or(CastErrorKind::Event)?;
    Duration::try_from_secs_f64(seconds).map_err(|_| CastErrorKind::Time)
}

#[cfg(test)]
mod tests {
    use super::*;

    const V1: &str = r#"{
        "version": 1,
        "width": 80,
        "height": 24,
        "duration": 3.5,
        "command": "/bin/sh",
        "title": null,
        "stdout": [
            [0.5, "one"],
            [3, "two"]
        ]
    }"#;

    fn kind(text: &str) -> (CastErrorKind, Option<usize>) {
        let error = Cast::parse(text).unwrap_err();
        (error.kind, error.line)
    }

    fn v2(events: &str) -> String {
        format!("{{\"version\": 2, \"width\": 80, \"height\": 24}}\n{events}")
    }

    fn v3(events: &str) -> String {
        format!("{{\"version\": 3, \"term\": {{\"cols\": 80, \"rows\": 24}}}}\n{events}")
    }

    /// The outputs, each with its time in milliseconds.
    fn output(cast: &Cast) -> Vec<(u128, &str)> {
        cast.events()
            .iter()
            .filter_map(|event| match &event.change {
                Change::Output(text) => Some((event.at.as_millis(), text.as_str())),
                Change::Resize(..) => None,
            })
            .collect()
    }

    #[test]
    fn version_1_times_are_from_the_last_event() {
        let cast = Cast::parse(V1).unwrap();
        assert_eq!(output(&cast), [(500, "one"), (3500, "two")]);
        assert_eq!(cast.size(), Size { cols: 80, rows: 24 });
        assert_eq!(cast.command(), Some("/bin/sh"));
        assert_eq!(cast.title(), None);
        assert_eq!(cast.duration(), Duration::from_millis(3500));
        // On one line as well.
        assert_eq!(Cast::parse(&V1.replace('\n', " ")).unwrap(), cast);
    }

    #[test]
    fn version_2_times_are_from_the_start() {
        let cast = Cast::parse(
            "{\"version\": 2, \"width\": 100, \"height\": 30, \"title\": \"Build\", \
              \"idle_time_limit\": 2.5, \"env\": {\"TERM\": \"xterm\"}, \"new\": [1]}\r\n\
             [0.5, \"o\", \"one\"]\r\n\r\n\
             [3, \"o\", \"two\"]\r\n\
             [2, \"o\", \"held\"]\r\n",
        )
        .unwrap();
        assert_eq!(output(&cast), [(500, "one"), (3000, "two"), (3000, "held")]);
        assert_eq!(cast.title(), Some("Build"));
        assert_eq!(cast.idle_time_limit(), Some(Duration::from_millis(2500)));
    }

    #[test]
    fn version_3_times_are_from_the_last_event_of_any_code() {
        let cast = Cast::parse(&v3("# a comment\n\
             [0.5, \"o\", \"one\"]\n\
             [1, \"i\", \"x\"]\n\
             [1, \"m\", \"\"]\n\
             [1, \"?\", {\"of\": \"another kind\"}]\n\
             [1, \"o\", \"two\"]\n\
             [0.25, \"x\", \"0\"]\n"))
        .unwrap();
        assert_eq!(output(&cast), [(500, "one"), (4500, "two")]);
        assert_eq!(cast.duration(), Duration::from_millis(4750));
    }

    #[test]
    fn the_bounds_are_the_largest_of_each_side() {
        let cast = Cast::parse(&v3("[0, \"r\", \"100x10\"]\n[0, \"r\", \"20x40\"]")).unwrap();
        assert_eq!(cast.size(), Size { cols: 80, rows: 24 });
        assert_eq!(
            cast.bounds(),
            Size {
                cols: 100,
                rows: 40
            }
        );
    }

    #[test]
    fn one_cut_short_is_what_came_before() {
        let whole = v2("[0.5, \"o\", \"one\"]\n[1, \"o\", \"two \\u00e9\"]");
        let start = whole.find("\n[1").unwrap() + 2;
        for end in start..whole.len() {
            let cast = Cast::parse(&whole[..end]).unwrap();
            assert_eq!(output(&cast), [(500, "one")], "{}", &whole[..end]);
        }
        // Only the last line may be.
        assert_eq!(
            kind(&v2("[0.5, \"o\", \"on\n[1, \"o\", \"two\"]")),
            (CastErrorKind::Json, Some(2))
        );
    }

    #[test]
    fn bad_input_is_an_error_with_its_line() {
        use CastErrorKind::*;

        for (text, expected) in [
            ("", (Empty, None)),
            ("\u{feff} \n# only this\n", (Empty, None)),
            ("hello", (Json, Some(1))),
            ("{\"version\": 2,\n\"width\": }", (Json, Some(2))),
            ("[]", (Version, Some(1))),
            ("{\"version\": 4}", (Version, Some(1))),
            ("{\"version\": \"2\"}", (Version, Some(1))),
            ("{\"version\": 1}", (Size, Some(1))),
            ("{\"version\": 2, \"width\": 80}", (Size, Some(1))),
            (
                "{\"version\": 2, \"width\": 0, \"height\": 0}",
                (Size, Some(1)),
            ),
            (
                "{\"version\": 2, \"width\": -80, \"height\": 24}",
                (Size, Some(1)),
            ),
            (
                "{\"version\": 3, \"width\": 80, \"height\": 24}",
                (Size, Some(1)),
            ),
            (
                "{\"version\": 1, \"width\": 8, \"height\": 2, \"stdout\": [[-1, \"\"]]}",
                (Time, None),
            ),
            (
                "{\"version\": 1, \"width\": 8, \"height\": 2, \"stdout\": [3]}",
                (Event, None),
            ),
            (&v2("{\"o\": 1}"), (Event, Some(2))),
            (&v2("[]"), (Event, Some(2))),
            (&v2("[1, \"o\"]"), (Event, Some(2))),
            (&v2("[1, \"o\", 3]"), (Event, Some(2))),
            (&v2("[\"1\", \"o\", \"\"]"), (Event, Some(2))),
            (&v2("[-1, \"o\", \"\"]"), (Time, Some(2))),
            (&v2("[1e300, \"o\", \"\"]"), (Time, Some(2))),
            (&v2("[1e999, \"o\", \"\"]"), (Json, Some(2))),
            (&v2("[NaN, \"o\", \"\"]"), (Json, Some(2))),
            (&v2("\n[0, \"r\", \"80\"]"), (Resize, Some(3))),
            (&v2("[0, \"r\", \"80x\"]"), (Resize, Some(2))),
            (&v2("[0, \"r\", \"-80x+24\"]"), (Resize, Some(2))),
            (&v2("[0, \"r\", \"80x24x2\"]"), (Resize, Some(2))),
        ] {
            assert_eq!(kind(text), expected, "{text}");
        }
        // Nested past what the JSON parser follows.
        assert_eq!(kind(&"[".repeat(1 << 20)).0, Json);
    }

    #[test]
    fn an_error_says_what_and_where() {
        let says = |text: &str| Cast::parse(text).unwrap_err().to_string();
        assert_eq!(
            says(&v2("[0, \"r\", \"wide\"]")),
            "line 2: the resize is not to columns and rows"
        );
        assert_eq!(
            says(&v2("[0 \"o\", \"\"]")),
            "line 2: not valid JSON: expected `,` or `]`, at column 4"
        );
        assert_eq!(
            says("{\"version\": 1, \"width\": 8, \"height\": 2, \"stdout\": [[0, \"\"], []]}"),
            "not an event: a time, a code and its data: number 2 of `stdout`"
        );
    }

    #[test]
    fn huge_sizes_and_times_are_cut() {
        let most = Size {
            cols: MAX_COLS,
            rows: MAX_ROWS,
        };
        let cast =
            Cast::parse("{\"version\": 2, \"width\": 1000000000, \"height\": 70000}").unwrap();
        assert_eq!(cast.size(), most);

        let huge = "9".repeat(40);
        let cast = Cast::parse(&v3(&format!("[0, \"r\", \"{huge}x{huge}\"]"))).unwrap();
        assert_eq!(cast.bounds(), most);

        let cast = Cast::parse(&v3("[0, \"r\", \"0x0\"]")).unwrap();
        assert_eq!(
            cast.events()[0].change,
            Change::Resize(Size { cols: 1, rows: 1 })
        );

        let cast = Cast::parse(&v3(&"[1.8e19, \"o\", \"\"]\n".repeat(3))).unwrap();
        assert_eq!(cast.duration(), Duration::MAX);
    }

    #[test]
    fn a_theme_is_taken_whole_or_not_at_all() {
        let theme = |fg: &str, palette: &str| {
            let text = format!(
                "{{\"version\": 2, \"width\": 8, \"height\": 2, \"theme\": \
                 {{\"fg\": \"{fg}\", \"bg\": \"#000000\", \"palette\": \"{palette}\"}}}}"
            );
            Cast::parse(&text).unwrap().theme
        };
        let eight = ["#0a0b0C"; 8].join(":");
        let found = theme("#ffffff", &eight).unwrap();
        assert_eq!(found.text, Rgb(255, 255, 255));
        assert_eq!(found.palette, [Rgb(10, 11, 12); 8]);
        assert_eq!(found.palette[0].to_string(), "#0a0b0c");
        assert!(theme("#ffffff", &[&eight[..]; 2].join(":")).is_some());

        for bad in [
            "", "red", "#fff", "#+12345", "#12345é", "#fff;}x", "#fffffff",
        ] {
            assert_eq!(theme(bad, &eight), None, "{bad}");
            assert_eq!(theme("#ffffff", &eight.replacen("#0a0b0C", bad, 1)), None);
        }
        assert_eq!(theme("#ffffff", "#000000"), None);
    }
}
