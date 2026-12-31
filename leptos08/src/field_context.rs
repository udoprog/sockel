//! What a `Field` tells the control inside it.

use leptos::prelude::*;

use crate::props::{get, own};

/// The ids and state a `Field` hands the control inside it, read with
/// [`use_field`]. sockel's controls take them when their own `id`,
/// `describedby` and `invalid` are unset.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct FieldContext {
    /// The id the label's `for` names; unset in a group.
    pub id: MaybeProp<String>,
    /// The ids of the field's hint and error, as `field_describedby` gives
    /// them.
    pub describedby: MaybeProp<String>,
    /// The field shows an error.
    pub invalid: Signal<bool>,
}

impl FieldContext {
    /// A control's `id`, `describedby` and `invalid`: its own where set,
    /// else the field's.
    pub(crate) fn control(
        self,
        id: MaybeProp<String>,
        describedby: MaybeProp<String>,
        invalid: Signal<bool>,
    ) -> Self {
        Self {
            id: MaybeProp::derive(move || own(id).or_else(|| own(self.id))),
            describedby: MaybeProp::derive(move || {
                own(describedby).or_else(|| own(self.describedby))
            }),
            invalid: Signal::derive(move || get(invalid) || get(self.invalid)),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FieldSlot {
    pub(crate) field: Option<FieldContext>,
}

/// The `Field` around this component, for a control of its own.
pub fn use_field() -> Option<FieldContext> {
    use_context::<FieldSlot>().and_then(|slot| slot.field)
}
