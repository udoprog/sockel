//! What a list whose rows move says, whatever renders it.

use crate::Str;
use crate::l10n::{Args, Id, id};

/// What a [`Reorder`](crate::Reorder) says: a handle's name, its hint and the
/// announcements. Positions count from 1; `carried` counts the other picked
/// rows that go with the lifted one. New kinds may be added: an app's
/// `text` falls back to [`use_reorder_text`](crate::use_reorder_text) (the app's language) for the ones
/// it does not know.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ReorderText {
    Handle {
        name: Str,
    },
    Hint,
    Lifted {
        name: Str,
        position: usize,
        count: usize,
    },
    /// Lifted with other picked rows.
    LiftedCarrying {
        name: Str,
        carried: usize,
        position: usize,
        count: usize,
    },
    Moving {
        name: Str,
        position: usize,
        count: usize,
    },
    /// Moving to land next to a fixed row, `fixed` its name.
    MovingBeside {
        name: Str,
        fixed: Str,
        position: usize,
        count: usize,
    },
    Dropped {
        name: Str,
        position: usize,
        count: usize,
    },
    /// Dropped next to a fixed row, `fixed` its name.
    DroppedBeside {
        name: Str,
        fixed: Str,
        position: usize,
        count: usize,
    },
    /// Dropped with other picked rows.
    DroppedCarrying {
        name: Str,
        carried: usize,
        position: usize,
        count: usize,
    },
    /// Let go on a place outside the list (`on_drop_page`), `page` its
    /// `data-sort-page` value.
    DroppedOnPage {
        name: Str,
        carried: usize,
        page: Str,
    },
    /// Moved past the list's end by a key (`on_past_end`): to the next page
    /// (`down`) or the previous one.
    DroppedPastEnd {
        name: Str,
        carried: usize,
        down: bool,
    },
    Cancelled {
        name: Str,
        position: usize,
        count: usize,
    },
}

/// The catalog's English text of a [`ReorderText`], whatever language the app
/// is in. In a component use [`use_reorder_text`](crate::use_reorder_text)
/// for the app's own.
pub fn reorder_text(text: &ReorderText) -> String {
    phrase(text, None, |id, args| id.en().render(args))
}

/// `text` by `say`, the catalog. Of a row in a named `list` (a
/// [`ReorderList`](crate::ReorderList)'s `name`), the announcements that place
/// it say the list's name too.
pub(crate) fn phrase(
    text: &ReorderText,
    list: Option<&str>,
    say: impl Fn(Id, &Args<'_>) -> String,
) -> String {
    let (id, id_in) = phrase_ids(text);
    let mut args = phrase_args(text);
    match list.zip(id_in) {
        Some((list, id_in)) => {
            args.set("list", list);
            say(id_in, &args)
        }
        None => say(id, &args),
    }
}

/// A text's message, and its message naming the list a row is placed in,
/// if it has one.
fn phrase_ids(text: &ReorderText) -> (Id, Option<Id>) {
    use ReorderText as T;
    match text {
        T::Handle { .. } => (id!("sockel-reorder-handle"), None),
        T::Hint => (id!("sockel-reorder-hint"), None),
        T::Lifted { .. } => (
            id!("sockel-reorder-lifted"),
            Some(id!("sockel-reorder-lifted-in")),
        ),
        T::LiftedCarrying { .. } => (
            id!("sockel-reorder-lifted-carrying"),
            Some(id!("sockel-reorder-lifted-carrying-in")),
        ),
        T::Moving { .. } => (
            id!("sockel-reorder-moving"),
            Some(id!("sockel-reorder-moving-in")),
        ),
        T::MovingBeside { .. } => (
            id!("sockel-reorder-moving-beside"),
            Some(id!("sockel-reorder-moving-beside-in")),
        ),
        T::Dropped { .. } => (
            id!("sockel-reorder-dropped"),
            Some(id!("sockel-reorder-dropped-in")),
        ),
        T::DroppedBeside { .. } => (
            id!("sockel-reorder-dropped-beside"),
            Some(id!("sockel-reorder-dropped-beside-in")),
        ),
        T::DroppedCarrying { .. } => (
            id!("sockel-reorder-dropped-carrying"),
            Some(id!("sockel-reorder-dropped-carrying-in")),
        ),
        T::DroppedOnPage { carried: 0, .. } => (id!("sockel-reorder-dropped-page"), None),
        T::DroppedOnPage { .. } => (id!("sockel-reorder-dropped-page-carrying"), None),
        T::DroppedPastEnd {
            carried: 0,
            down: true,
            ..
        } => (id!("sockel-reorder-dropped-next"), None),
        T::DroppedPastEnd {
            carried: 0,
            down: false,
            ..
        } => (id!("sockel-reorder-dropped-previous"), None),
        T::DroppedPastEnd { down: true, .. } => (id!("sockel-reorder-dropped-next-carrying"), None),
        T::DroppedPastEnd { down: false, .. } => {
            (id!("sockel-reorder-dropped-previous-carrying"), None)
        }
        T::Cancelled { .. } => (
            id!("sockel-reorder-cancelled"),
            Some(id!("sockel-reorder-cancelled-in")),
        ),
    }
}

fn phrase_args(text: &ReorderText) -> Args<'_> {
    let mut args = Args::new();
    match text {
        ReorderText::Handle { name } => {
            args.set("name", name.as_str());
        }
        ReorderText::Hint => {}
        ReorderText::Lifted {
            name,
            position,
            count,
        }
        | ReorderText::Moving {
            name,
            position,
            count,
        }
        | ReorderText::Dropped {
            name,
            position,
            count,
        }
        | ReorderText::Cancelled {
            name,
            position,
            count,
        } => {
            args.set("name", name.as_str())
                .set("position", *position)
                .set("count", *count);
        }
        ReorderText::LiftedCarrying {
            name,
            carried,
            position,
            count,
        }
        | ReorderText::DroppedCarrying {
            name,
            carried,
            position,
            count,
        } => {
            args.set("name", name.as_str())
                .set("carried", *carried)
                .set("position", *position)
                .set("count", *count);
        }
        ReorderText::MovingBeside {
            name,
            fixed,
            position,
            count,
        }
        | ReorderText::DroppedBeside {
            name,
            fixed,
            position,
            count,
        } => {
            args.set("name", name.as_str())
                .set("fixed", fixed.as_str())
                .set("position", *position)
                .set("count", *count);
        }
        ReorderText::DroppedOnPage {
            name,
            carried,
            page,
        } => {
            args.set("name", name.as_str())
                .set("carried", *carried)
                .set("page", page.as_str());
        }
        ReorderText::DroppedPastEnd { name, carried, .. } => {
            args.set("name", name.as_str()).set("carried", *carried);
        }
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_announcements_name_the_row_and_its_place() {
        let name = Str::from("Alpha");
        assert_eq!(
            reorder_text(&ReorderText::Handle { name: name.clone() }),
            "Move Alpha"
        );
        assert_eq!(
            reorder_text(&ReorderText::Lifted {
                name: name.clone(),
                position: 1,
                count: 4
            }),
            "Alpha lifted, position 1 of 4"
        );
        assert_eq!(
            reorder_text(&ReorderText::Dropped {
                name,
                position: 3,
                count: 4
            }),
            "Moved Alpha to 3 of 4"
        );
    }

    #[test]
    fn the_announcements_name_the_fixed_row_the_carried_rows_and_the_page() {
        let name = Str::from("Alpha");
        assert_eq!(
            reorder_text(&ReorderText::MovingBeside {
                name: name.clone(),
                fixed: "Done".into(),
                position: 2,
                count: 4
            }),
            "Alpha, position 2 of 4, next to Done"
        );
        assert_eq!(
            reorder_text(&ReorderText::LiftedCarrying {
                name: name.clone(),
                carried: 2,
                position: 1,
                count: 4
            }),
            "Alpha and 2 more lifted, position 1 of 4"
        );
        assert_eq!(
            reorder_text(&ReorderText::DroppedOnPage {
                name: name.clone(),
                carried: 0,
                page: "3".into()
            }),
            "Moved Alpha to page 3"
        );
        assert_eq!(
            reorder_text(&ReorderText::DroppedOnPage {
                name: name.clone(),
                carried: 1,
                page: "3".into()
            }),
            "Moved Alpha and 1 more to page 3"
        );
        for (carried, down, text) in [
            (0, true, "Moved Alpha to the next page"),
            (0, false, "Moved Alpha to the previous page"),
            (2, true, "Moved Alpha and 2 more to the next page"),
            (2, false, "Moved Alpha and 2 more to the previous page"),
        ] {
            let name = name.clone();
            let said = ReorderText::DroppedPastEnd {
                name,
                carried,
                down,
            };
            assert_eq!(reorder_text(&said), text);
        }
        let text = ReorderText::DroppedBeside {
            name,
            fixed: "Done".into(),
            position: 3,
            count: 4,
        };
        assert_eq!(
            phrase(&text, Some("Later"), |id, args| id.en().render(args)),
            "Moved Alpha to Later, 3 of 4, next to Done"
        );
    }
}
