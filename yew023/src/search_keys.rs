//! What a searched list is sized by, and where paging leaves its active
//! option, whatever renders it.

/// How many options a fitting list is sized by.
const SIZED_BY: usize = 8;

/// The options whose label and detail are longest, in order: what a fitting
/// list is sized by. East Asian characters count as two. With `detail_below`
/// the longer of the two counts, the detail's smaller text as 3/4.
pub(crate) fn longest<'a>(
    options: impl Iterator<Item = (&'a str, Option<&'a str>)>,
    detail_below: bool,
) -> Vec<usize> {
    let length = |text: &str| -> usize {
        text.chars()
            .map(|c| if c >= '\u{1100}' { 2 } else { 1 })
            .sum()
    };
    let mut sized: Vec<(usize, usize)> = options
        .enumerate()
        .map(|(i, (label, detail))| {
            let detail = detail.map_or(0, length);
            let label = length(label);
            let length = if detail_below {
                label.saturating_mul(4).max(detail.saturating_mul(3))
            } else {
                label.saturating_add(detail)
            };
            (length, i)
        })
        .collect();
    sized.sort_by_key(|&(length, _)| std::cmp::Reverse(length));
    sized.truncate(SIZED_BY);
    let mut longest: Vec<usize> = sized.into_iter().map(|(_, i)| i).collect();
    longest.sort_unstable();
    longest
}

/// The option to make active once the page asked for when there were `from`
/// options is in: the first new one, else the last of `pickable`.
pub(crate) fn after_more(pickable: &[usize], from: usize) -> Option<usize> {
    pickable
        .iter()
        .find(|&&i| i >= from)
        .or(pickable.last())
        .copied()
}
