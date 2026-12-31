//! The units of a quantity.

use crate::Str;
use crate::numbers::number_width;

/// A unit of a [`QuantityField`](crate::QuantityField): its label and how many base units it is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Unit {
    pub label: Str,
    pub factor: i64,
}

impl Unit {
    #[must_use]
    pub fn new(label: impl Into<Str>, factor: i64) -> Self {
        Self {
            label: label.into(),
            factor: factor.max(1),
        }
    }
}

/// Seconds, minutes, hours, days and weeks, in seconds. Labels are English
/// abbreviations; an app localizing them builds its own [`Unit`]s.
pub fn durations() -> Vec<Unit> {
    vec![
        Unit::new("s", 1),
        Unit::new("min", 60),
        Unit::new("h", 3_600),
        Unit::new("d", 86_400),
        Unit::new("w", 604_800),
    ]
}

/// Bytes, KiB, MiB and GiB, in bytes.
pub fn byte_sizes() -> Vec<Unit> {
    vec![
        Unit::new("B", 1),
        Unit::new("KiB", 1 << 10),
        Unit::new("MiB", 1 << 20),
        Unit::new("GiB", 1 << 30),
    ]
}

/// The index of the largest of `units` (ascending) that divides `value`
/// exactly, so it reads as the fewest digits; the smallest when none does,
/// and for 0.
pub fn readable_unit(value: i64, units: &[Unit]) -> usize {
    if value == 0 {
        return 0;
    }
    units
        .iter()
        .rposition(|unit| value.checked_rem(unit.factor) == Some(0))
        .unwrap_or(0)
}

/// The least and greatest whole numbers of `factor` within `min..=max`.
pub fn unit_bounds(min: i64, max: i64, factor: i64) -> (i64, i64) {
    let factor = factor.max(1);
    let lo = min.saturating_neg().div_euclid(factor).saturating_neg();
    (lo, max.div_euclid(factor))
}

/// The base value after `value` is shown in `factor`: itself when it
/// divides, else rounded to the nearest whole number of `factor` within
/// `min..=max` (to the bound when no whole number fits).
pub fn convert(value: i64, factor: i64, min: i64, max: i64) -> i64 {
    let factor = factor.max(1);
    if value.checked_rem(factor) == Some(0) {
        return value.clamp(min, max.max(min));
    }
    let (lo, hi) = unit_bounds(min, max, factor);
    let n = value.saturating_add(factor / 2).div_euclid(factor);

    if lo <= hi {
        n.clamp(lo, hi).saturating_mul(factor)
    } else {
        n.saturating_mul(factor).clamp(min, max.max(min))
    }
}

/// The base value of `n` whole numbers of `factor`, clamped to `min..=max`.
pub fn to_base(n: i64, factor: i64, min: i64, max: i64) -> i64 {
    n.saturating_mul(factor).clamp(min, max.max(min))
}

/// The characters a number has room for in any of `units`.
pub(crate) fn number_room(units: &[Unit], min: i64, max: i64) -> u8 {
    let room = |unit: &Unit| {
        let (lo, hi) = unit_bounds(min, max, unit.factor);
        number_width(lo, hi.max(lo), 0, 0)
    };
    let room = units.iter().map(room).max().unwrap_or(1);
    u8::try_from(room).unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_dividing_unit_is_the_most_readable() {
        let units = durations();
        assert_eq!(readable_unit(90, &units), 0);
        assert_eq!(readable_unit(120, &units), 1);
        assert_eq!(readable_unit(7_200, &units), 2);
        assert_eq!(readable_unit(172_800, &units), 3);
        assert_eq!(readable_unit(1_209_600, &units), 4);
        assert_eq!(readable_unit(0, &units), 0);
        assert_eq!(readable_unit(-3_600, &units), 2);
        let coarse = [Unit::new("min", 60), Unit::new("h", 3_600)];
        assert_eq!(readable_unit(90, &coarse), 0);
    }

    #[test]
    fn bounds_in_a_unit_are_whole_numbers_inside_the_range() {
        assert_eq!(unit_bounds(0, 100, 60), (0, 1));
        assert_eq!(unit_bounds(30, 200, 60), (1, 3));
        assert_eq!(unit_bounds(30, 50, 60), (1, 0));
    }

    #[test]
    fn a_unit_change_keeps_the_value_that_divides() {
        assert_eq!(convert(7_200, 3_600, 0, 1_000_000), 7_200);
        assert_eq!(convert(7_200, 60, 0, 1_000_000), 7_200);
    }

    #[test]
    fn a_unit_change_rounds_and_clamps_what_does_not_divide() {
        assert_eq!(convert(5_400, 3_600, 0, 1_000_000), 7_200);
        assert_eq!(convert(5_399, 3_600, 0, 1_000_000), 3_600);
        assert_eq!(convert(5_400, 3_600, 0, 4_000), 3_600);
        assert_eq!(convert(100, 3_600, 60, 1_000_000), 3_600);
        assert_eq!(convert(90, 3_600, 60, 100), 60);
        assert_eq!(convert(5_400, 3_600, 0, 3_700), 3_600);
    }

    #[test]
    fn a_settled_number_is_told_in_base_units_within_the_range() {
        assert_eq!(to_base(2, 3_600, 0, 1_000_000), 7_200);
        assert_eq!(to_base(5, 3_600, 0, 10_000), 10_000);
        assert_eq!(to_base(-1, 60, 0, 100), 0);
        assert_eq!(to_base(i64::MAX, 60, 0, 100), 100);
    }

    #[test]
    fn the_ready_made_unit_sets_ascend_from_one() {
        for units in [durations(), byte_sizes()] {
            assert_eq!(units[0].factor, 1);
            assert!(units.windows(2).all(|w| w[0].factor < w[1].factor));
        }
    }
}
