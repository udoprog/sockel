//! How a picker's options are searched and ranked, whatever renders them.

/// What an option is searched by.
pub(crate) struct Searched<'a> {
    pub(crate) label: &'a str,
    pub(crate) detail: Option<&'a str>,
    pub(crate) keywords: Option<&'a str>,
    pub(crate) group: Option<&'a str>,
    /// Listed whatever it reads like.
    pub(crate) found: bool,
}

/// The indices of the `options` in which every word of `query` is found, the
/// best matches first, those of one group together; all of them for a blank
/// one.
pub(crate) fn ranked<O>(
    options: &[O],
    query: &str,
    searched: impl Fn(&O) -> Searched<'_>,
) -> Vec<usize> {
    let needle = query.trim().to_lowercase();
    let words: Vec<&str> = needle.split_whitespace().collect();
    let Some(first) = words.first() else {
        return (0..options.len()).collect();
    };
    let mut found: Vec<(u8, usize)> = options
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            let o = searched(o);
            let label = o.label.to_lowercase();
            let detail = o.detail.unwrap_or_default().to_lowercase();
            let keywords = o.keywords.unwrap_or_default().to_lowercase();
            let has = |w: &&str| label.contains(w) || detail.contains(w) || keywords.contains(w);
            if !words.iter().all(has) {
                return o.found.then_some((2, i));
            }
            let mut starts = label.split(|c: char| !c.is_alphanumeric());
            let rank = if label.starts_with(&needle) {
                0
            } else if starts.any(|w| w.starts_with(first)) {
                1
            } else {
                2
            };
            Some((rank, i))
        })
        .collect();
    found.sort();
    let mut groups: Vec<(Option<&str>, Vec<usize>)> = Vec::new();
    for (_, i) in found {
        let group = options.get(i).and_then(|o| searched(o).group);
        match groups.iter_mut().find(|(g, _)| *g == group) {
            Some((_, members)) => members.push(i),
            None => groups.push((group, vec![i])),
        }
    }
    groups
        .into_iter()
        .flat_map(|(_, members)| members)
        .collect()
}
