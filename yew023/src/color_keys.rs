//! What a grid of colours makes of a key, and what a native colour input
//! holds, whatever renders them.

use crate::listbox_keys::{ListKey, Listbox};

/// The value a native colour input holds for `value`: itself if it is
/// `#rrggbb`, else black.
pub fn color_input_value(value: &str) -> String {
    let hex = value.len() == 7
        && value
            .strip_prefix('#')
            .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_hexdigit()));
    if hex { value } else { "#000000" }.to_owned()
}

/// Read `key` at `now` (ms) on an open grid of `columns` over `pickable`:
/// Left and Right move by one, stopping at the ends; Up and Down by a row,
/// staying put where there is none. The rest is [`Listbox::key`]'s.
pub fn color_key(
    list: &mut Listbox,
    key: &str,
    alt: bool,
    columns: usize,
    pickable: &[usize],
    now: f64,
) -> ListKey {
    let columns = isize::try_from(columns.max(1)).unwrap_or(1);
    match key {
        "ArrowRight" => list.step(pickable, 1),
        "ArrowLeft" => list.step(pickable, -1),
        "ArrowDown" if !alt => list.step_within(pickable, columns),
        "ArrowUp" if !alt => list.step_within(pickable, columns.saturating_neg()),
        _ => return list.key(key, alt, pickable, now),
    }
    ListKey::Moved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_the_native_input_cannot_hold_is_black() {
        assert_eq!(color_input_value("#abcdef"), "#abcdef");
        assert_eq!(color_input_value("red"), "#000000");
        assert_eq!(color_input_value(""), "#000000");
        assert_eq!(color_input_value("#12345g"), "#000000");
    }

    #[test]
    fn the_arrows_pick_by_cell_and_row_and_enter_picks() {
        let pickable: Vec<usize> = (0..10).collect();
        let mut list = Listbox::default();
        list.set(Some(0));
        assert_eq!(
            color_key(&mut list, "ArrowRight", false, 4, &pickable, 0.0),
            ListKey::Moved
        );
        assert_eq!(list.active(), Some(1));
        assert_eq!(
            color_key(&mut list, "ArrowDown", false, 4, &pickable, 0.0),
            ListKey::Moved
        );
        assert_eq!(list.active(), Some(5));
        assert_eq!(
            color_key(&mut list, "ArrowDown", false, 4, &pickable, 0.0),
            ListKey::Moved
        );
        assert_eq!(list.active(), Some(9));
        // Stops at the end rather than wrapping.
        color_key(&mut list, "ArrowDown", false, 4, &pickable, 0.0);
        assert_eq!(list.active(), Some(9));
        assert_eq!(
            color_key(&mut list, "ArrowUp", false, 4, &pickable, 0.0),
            ListKey::Moved
        );
        assert_eq!(list.active(), Some(5));
        assert_eq!(
            color_key(&mut list, "ArrowLeft", false, 4, &pickable, 0.0),
            ListKey::Moved
        );
        assert_eq!(list.active(), Some(4));
        assert_eq!(
            color_key(&mut list, "Enter", false, 4, &pickable, 0.0),
            ListKey::Pick(4)
        );
        assert_eq!(
            color_key(&mut list, "ArrowUp", true, 4, &pickable, 0.0),
            ListKey::Pick(4)
        );
        assert_eq!(
            color_key(&mut list, "Home", false, 4, &pickable, 0.0),
            ListKey::Moved
        );
        assert_eq!(list.active(), Some(0));
        // Up from the top row stays put, as does Down into the short row's gap.
        color_key(&mut list, "ArrowRight", false, 4, &pickable, 0.0);
        color_key(&mut list, "ArrowUp", false, 4, &pickable, 0.0);
        assert_eq!(list.active(), Some(1));
        list.set(Some(7));
        color_key(&mut list, "ArrowDown", false, 4, &pickable, 0.0);
        assert_eq!(list.active(), Some(7));
        assert_eq!(
            color_key(&mut list, "x", false, 4, &pickable, 0.0),
            ListKey::Ignored
        );
    }
}
