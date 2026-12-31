//! What a stepper does with its number, whatever it is drawn with.

/// The number in typed `text`, if it is one.
pub fn parse_number(text: &str) -> Option<i64> {
    parse_decimal(text, 0)
}

/// The number typed as `text` in units of the last of `decimals` digits:
/// at most that many after a point or comma (none, and no separator, for
/// 0), a sign allowed.
pub fn parse_decimal(text: &str, decimals: u8) -> Option<i64> {
    let text = text.trim();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (whole, part) = digits.split_once(['.', ',']).unwrap_or((digits, ""));

    if whole.is_empty() && part.is_empty()
        || part.len() > usize::from(decimals)
        || digits.len() != whole.len().saturating_add(part.len()) && decimals == 0
        || !whole
            .chars()
            .chain(part.chars())
            .all(|c| c.is_ascii_digit())
    {
        return None;
    }

    let scale = 10_i64.checked_pow(u32::from(decimals))?;
    let whole = if whole.is_empty() {
        0
    } else {
        whole.parse::<i64>().ok()?
    };
    let part = format!("{part:0<width$}", width = usize::from(decimals));
    let part = if part.is_empty() {
        0
    } else {
        part.parse::<i64>().ok()?
    };
    let value = whole.checked_mul(scale)?.checked_add(part)?;
    if negative {
        value.checked_neg()
    } else {
        Some(value)
    }
}

/// `value` as a stepper writes it: its last `decimals` digits after the
/// point, trailing zeros left out, and at least `pad` digits before it.
pub fn format_number(value: i64, decimals: u8, pad: u8) -> String {
    let scale = 10_u64.saturating_pow(u32::from(decimals));
    let sign = if value < 0 { "-" } else { "" };
    let abs = value.unsigned_abs();
    let whole = abs.checked_div(scale).unwrap_or_default();
    let part = abs.checked_rem(scale).unwrap_or_default();
    let whole = format!("{sign}{whole:0pad$}", pad = usize::from(pad));

    if part == 0 {
        return whole;
    }

    let part = format!("{part:0width$}", width = usize::from(decimals));
    format!("{whole}.{}", part.trim_end_matches('0'))
}

/// The characters the box of a stepper must hold for the bounds `min` and
/// `max`: the sign, the integer digits of the wider bound (at least `pad`),
/// and the separator with every one of `decimals` places, whatever trailing
/// zeros `format_number` leaves out. With no decimals, the longest of the
/// two as `format_number` writes them.
pub fn number_width(min: i64, max: i64, decimals: u8, pad: u8) -> usize {
    let scale = 10_i64.saturating_pow(u32::from(decimals));
    let one = |n: i64| {
        let whole = n
            .checked_div(scale)
            .unwrap_or_default()
            .saturating_mul(scale);
        let sign = usize::from(n < 0 && whole == 0);
        sign.saturating_add(format_number(whole, decimals, pad).len())
    };
    let places = if decimals == 0 {
        0
    } else {
        usize::from(decimals).saturating_add(1)
    };
    one(min).max(one(max)).saturating_add(places)
}

/// `value` moved by `delta` onto the nearest multiple of `snap` in that
/// direction, within `min..=max`: from 7, +5 onto 5s is 10 and -5 is 5.
pub fn step_by(value: i64, delta: i64, snap: i64, min: i64, max: i64) -> i64 {
    let snap = snap.max(1);
    let down_to = |n: i64| n.div_euclid(snap).saturating_mul(snap);
    let up_to = |n: i64| down_to(n.saturating_neg()).saturating_neg();
    let next = value.saturating_add(delta);
    // At least to the next multiple, for a `snap` longer than the step.
    let next = match delta {
        0 => down_to(next),
        1.. => down_to(next).max(down_to(value).saturating_add(snap)),
        _ => up_to(next).min(up_to(value).saturating_sub(snap)),
    };
    next.clamp(min, max.max(min))
}

/// As [`step_by`], but a step that would pass a bound is refused (`None`)
/// rather than stopped at it.
pub fn step_within(value: i64, delta: i64, snap: i64, min: i64, max: i64) -> Option<i64> {
    let next = step_by(value, delta, snap, i64::MIN, i64::MAX);
    (min..=max).contains(&next).then_some(next)
}

/// The number a `live` stepper reports as `text` is typed: one within
/// `min..=max` other than `value`; nothing when not `live`.
pub(crate) fn live_value(
    live: bool,
    text: &str,
    value: i64,
    decimals: u8,
    min: i64,
    max: i64,
) -> Option<i64> {
    parse_decimal(text, decimals).filter(|n| live && *n != value && (min..=max).contains(n))
}

/// What a step starts from: the number typed and not yet committed
/// (within the bounds), else `value`.
fn step_base(draft: Option<&str>, value: i64, decimals: u8, min: i64, max: i64) -> i64 {
    draft
        .and_then(|d| parse_decimal(d, decimals))
        .map_or(value, |n| n.clamp(min, max))
}

/// How far a key steps and onto what multiple, if it is one of a stepper's
/// step keys: the arrows step by `arrow` (onto no multiple) or else by
/// `step` onto multiples of `snap`; Page Up and Down ten times as far.
pub fn key_step(key: &str, step: i64, snap: i64, arrow: Option<i64>) -> Option<(i64, i64)> {
    let (by, snap) = match arrow {
        Some(arrow) => (arrow, 1),
        None => (step, snap),
    };

    Some(match key {
        "ArrowUp" => (by, snap),
        "ArrowDown" => (by.saturating_neg(), snap),
        "PageUp" => (by.saturating_mul(10), snap),
        "PageDown" => (by.saturating_mul(10).saturating_neg(), snap),
        _ => return None,
    })
}

/// The value to report as committed: `pending` (the last number stepped or
/// typed since the last commit), when it is not the one `committed` already.
pub(crate) fn commit_due(pending: Option<i64>, committed: Option<i64>) -> Option<i64> {
    pending.filter(|n| Some(*n) != committed)
}

/// How long after the last step, in milliseconds, `on_commit` waits.
pub(crate) const COMMIT_DELAY: u32 = 500;

/// A stepper's number and what it may become.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Count {
    pub(crate) value: i64,
    pub(crate) min: i64,
    pub(crate) max: i64,
    pub(crate) decimals: u8,
    pub(crate) strict: bool,
    pub(crate) live: bool,
}

/// What committing a draft does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Commit {
    /// It stays, marked.
    Keep,
    /// It is no number: the value shows again.
    Drop,
    /// It was told as it was typed.
    Told,
    Set(i64),
}

/// What a step does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Refused,
    /// It is the owner's to take.
    Owner,
    Set(i64),
}

impl Count {
    pub(crate) fn within(self, n: i64) -> bool {
        (self.min..=self.max).contains(&n)
    }

    /// The number shown: the one in `draft`, if it is one, else the value.
    pub(crate) fn typed(self, draft: Option<&str>) -> Option<i64> {
        draft.map_or(Some(self.value), |d| parse_decimal(d, self.decimals))
    }

    pub(crate) fn valid(self, draft: Option<&str>) -> bool {
        self.typed(draft).is_some_and(|n| self.within(n))
    }

    /// What a step starts from: what is typed, which a strict stepper takes
    /// as it is (a step from outside lands on the nearest bound).
    pub(crate) fn base(self, draft: Option<&str>) -> Option<i64> {
        if self.strict {
            self.typed(draft)
        } else {
            Some(step_base(
                draft,
                self.value,
                self.decimals,
                self.min,
                self.max,
            ))
        }
    }

    /// The number to report as `text` is typed.
    pub(crate) fn live(self, text: &str) -> Option<i64> {
        live_value(
            self.live,
            text,
            self.value,
            self.decimals,
            self.min,
            self.max,
        )
    }

    pub(crate) fn commit(self, draft: &str) -> Commit {
        match parse_decimal(draft, self.decimals) {
            Some(n) if !self.strict => Commit::Set(n.clamp(self.min, self.max)),
            Some(n) if !self.within(n) => Commit::Keep,
            Some(_) if self.live => Commit::Told,
            Some(n) => Commit::Set(n),
            None if self.strict => Commit::Keep,
            None => Commit::Drop,
        }
    }

    /// A step of `by` from [`base`](Self::base) onto multiples of `snap`,
    /// which an `owned` stepper leaves to its owner.
    pub(crate) fn step(self, base: Option<i64>, (by, snap): (i64, i64), owned: bool) -> Step {
        let (min, max) = (self.min, self.max);
        match base {
            None => Step::Refused,
            Some(base) if base < min => Step::Set(min),
            Some(base) if base > max => Step::Set(max),
            Some(_) if owned => Step::Owner,
            Some(base) if !self.strict => Step::Set(step_by(base, by, snap, min, max)),
            Some(base) => step_within(base, by, snap, min, max).map_or(Step::Refused, Step::Set),
        }
    }

    /// Whether the button in the direction of `dir` steps, when its owner
    /// says it `may`: outside its bounds it steps back onto the nearest.
    pub(crate) fn can(self, draft: Option<&str>, dir: i64, may: bool) -> bool {
        let room = |n| if dir < 0 { n > self.min } else { n < self.max };
        self.base(draft).is_some_and(room) && (may || !self.valid(draft))
    }

    /// The characters the number has room for, `placeholder` too.
    pub(crate) fn chars(self, pad: u8, placeholder: Option<&str>) -> usize {
        number_width(self.min, self.max, self.decimals, pad)
            .max(placeholder.map_or(0, |p| p.chars().count()))
    }

    /// The keyboard a touch screen shows.
    pub(crate) fn inputmode(self) -> &'static str {
        if self.min < 0 {
            "text"
        } else if self.decimals > 0 {
            "decimal"
        } else {
            "numeric"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snap_longer_than_the_step_still_moves() {
        assert_eq!(step_by(5, 1, 5, 0, 60), 10);
        assert_eq!(step_by(7, 1, 5, 0, 60), 10);
        assert_eq!(step_by(5, -1, 5, 0, 60), 0);
        assert_eq!(step_by(7, -1, 5, 0, 60), 5);
        assert_eq!(step_by(-7, 1, 5, -60, 60), -5);
        // A step longer than the snap is as before.
        assert_eq!(step_by(7, 5, 5, 0, 60), 10);
        assert_eq!(step_by(7, -5, 5, 0, 60), 5);
    }

    #[test]
    fn a_commit_is_due_for_a_number_not_yet_committed() {
        assert_eq!(commit_due(Some(5), Some(4)), Some(5));
        assert_eq!(commit_due(Some(5), None), Some(5));
        assert_eq!(commit_due(Some(5), Some(5)), None);
        assert_eq!(commit_due(None, Some(5)), None);
    }

    #[test]
    fn a_live_stepper_reports_numbers_within_its_bounds_as_typed() {
        assert_eq!(live_value(true, "12", 7, 0, 0, 100), Some(12));
        assert_eq!(live_value(true, "7", 7, 0, 0, 100), None);
        assert_eq!(live_value(true, "150", 7, 0, 0, 100), None);
        assert_eq!(live_value(true, "", 7, 0, 0, 100), None);
        assert_eq!(live_value(false, "12", 7, 0, 0, 100), None);
    }

    #[test]
    fn a_step_starts_from_what_is_typed() {
        assert_eq!(step_base(Some("3"), 0, 0, 0, 100), 3);
        assert_eq!(step_base(Some("150"), 0, 0, 0, 100), 100);
        assert_eq!(step_base(Some("x"), 7, 0, 0, 100), 7);
        assert_eq!(step_base(None, 7, 0, 0, 100), 7);
    }

    #[test]
    fn typed_text_is_a_number_or_nothing() {
        assert_eq!(parse_number(" 12 "), Some(12));
        assert_eq!(parse_number("-3"), Some(-3));
        assert_eq!(parse_number("1."), None);
        assert_eq!(parse_number(""), None);
    }

    #[test]
    fn width_counts_every_decimal_place() {
        let wide = |n, decimals| format_number(n, decimals, 0).len();
        assert_eq!(number_width(0, 100, 2, 0), 4);
        assert!(number_width(0, 100, 2, 0) >= wide(7, 2));
        assert!(number_width(0, 100, 2, 0) >= wide(100, 2).max("1.00".len()));
        assert_eq!(number_width(0, 10_000, 2, 0), 6);
        assert_eq!(number_width(-50, 50, 2, 0), 5);
        assert_eq!(number_width(-50, 50, 1, 0), 4);
        assert_eq!(number_width(0, 100, 0, 0), 3);
        assert_eq!(number_width(-5, 120, 0, 0), 3);
        assert_eq!(number_width(1, 12, 0, 3), 3);
    }

    #[test]
    fn numbers_are_written_and_read_with_their_decimals() {
        assert_eq!(format_number(12, 0, 0), "12");
        assert_eq!(format_number(3, 0, 2), "03");
        assert_eq!(format_number(150, 2, 0), "1.5");
        assert_eq!(format_number(5, 2, 0), "0.05");
        assert_eq!(format_number(-200, 2, 0), "-2");

        assert_eq!(parse_decimal("1.5", 2), Some(150));
        assert_eq!(parse_decimal("1,25", 2), Some(125));
        assert_eq!(parse_decimal("1.", 2), Some(100));
        assert_eq!(parse_decimal(".5", 2), Some(50));
        assert_eq!(parse_decimal("1.5", 0), None);
        assert_eq!(parse_decimal("1.", 0), None);
        assert_eq!(parse_decimal("1.234", 2), None);
        assert_eq!(parse_decimal("x", 0), None);
        assert_eq!(parse_decimal("-", 0), None);
    }

    #[test]
    fn steps_snap_in_their_direction() {
        assert_eq!(step_by(3, 5, 5, 0, 100), 5);
        assert_eq!(step_by(7, -5, 5, 0, 100), 5);
        assert_eq!(step_by(-3, -5, 5, -100, 100), -5);
        assert_eq!(step_by(98, 5, 5, 0, 100), 100);
        assert_eq!(key_step("ArrowUp", 5, 5, None), Some((5, 5)));
        assert_eq!(key_step("PageDown", 5, 5, Some(1)), Some((-10, 1)));
        assert_eq!(key_step("Home", 5, 5, None), None);
    }

    #[test]
    fn a_step_within_refuses_to_pass_a_bound() {
        assert_eq!(step_within(3, 1, 1, 1, 10), Some(4));
        assert_eq!(step_within(7, -5, 5, 0, 100), Some(5));
        assert_eq!(step_within(98, 5, 5, 0, 100), Some(100));
        assert_eq!(step_within(97, 5, 1, 0, 100), None);
        assert_eq!(step_within(1, -1, 1, 1, 10), None);
        assert_eq!(step_within(10, 1, 1, 1, 10), None);
    }

    const COUNT: Count = Count {
        value: 7,
        min: 0,
        max: 100,
        decimals: 0,
        strict: false,
        live: false,
    };

    const STRICT: Count = Count {
        strict: true,
        ..COUNT
    };

    #[test]
    fn a_commit_clamps_unless_strict() {
        assert_eq!(COUNT.commit("150"), Commit::Set(100));
        assert_eq!(COUNT.commit("12"), Commit::Set(12));
        assert_eq!(COUNT.commit("x"), Commit::Drop);
        assert_eq!(STRICT.commit("150"), Commit::Keep);
        assert_eq!(STRICT.commit("x"), Commit::Keep);
        assert_eq!(STRICT.commit("12"), Commit::Set(12));
        let live = Count {
            live: true,
            ..STRICT
        };
        assert_eq!(live.commit("12"), Commit::Told);
    }

    #[test]
    fn a_step_from_outside_lands_on_the_nearest_bound() {
        let step = |count: Count, draft, by, owned| count.step(count.base(draft), by, owned);
        assert_eq!(step(STRICT, Some("150"), (1, 1), false), Step::Set(100));
        assert_eq!(step(STRICT, Some("-5"), (1, 1), true), Step::Set(0));
        assert_eq!(step(STRICT, Some("x"), (1, 1), false), Step::Refused);
        assert_eq!(step(STRICT, None, (200, 1), false), Step::Refused);
        assert_eq!(step(COUNT, None, (200, 1), false), Step::Set(100));
        assert_eq!(step(COUNT, None, (1, 1), true), Step::Owner);
    }

    #[test]
    fn steps_before_a_render_all_start_from_what_was_typed() {
        let base = Count { value: 1, ..COUNT }.base(Some("5"));
        assert_eq!(COUNT.step(base, (1, 1), false), Step::Set(6));
        assert_eq!(COUNT.step(base, (1, 1), false), Step::Set(6));
    }

    #[test]
    fn a_button_steps_while_there_is_room_and_it_may() {
        assert!(COUNT.can(None, 1, true));
        assert!(!COUNT.can(None, 1, false));
        assert!(!COUNT.can(Some("100"), 1, true));
        assert!(STRICT.can(Some("150"), -1, false));
        assert!(!STRICT.can(Some("x"), -1, true));
    }
}
