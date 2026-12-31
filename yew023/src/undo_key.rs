//! A toast's clock and its undo key.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::KeyboardEvent;

use crate::roving::typing;

/// What holds a toast's clock: the pointer over it, focus in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Holds {
    pub(crate) hover: bool,
    pub(crate) focus: bool,
}

impl Holds {
    pub(crate) fn held(self) -> bool {
        self.hover || self.focus
    }
}

/// Whether a key press is the undo shortcut outside a field.
pub(crate) fn is_undo(
    key: &str,
    ctrl: bool,
    meta: bool,
    shift: bool,
    alt: bool,
    typing: bool,
) -> bool {
    (ctrl || meta) && !shift && !alt && !typing && key.eq_ignore_ascii_case("z")
}

thread_local! {
    /// The toasts whose action the undo key runs, the newest last.
    static UNDOS: RefCell<Vec<Rc<()>>> = const { RefCell::new(Vec::new()) };
}

/// Ctrl/Cmd+Z on the document while held and the newest.
pub(crate) struct UndoKey {
    id: Rc<()>,
    closure: Closure<dyn Fn(KeyboardEvent)>,
}

impl UndoKey {
    pub(crate) fn new(act: impl Fn() + 'static) -> Option<Self> {
        let id = Rc::new(());
        let own = id.clone();
        let closure = Closure::<dyn Fn(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            let newest =
                || UNDOS.with_borrow(|all| all.last().is_some_and(|last| Rc::ptr_eq(last, &own)));
            if !e.repeat()
                && !e.default_prevented()
                && is_undo(
                    &e.key(),
                    e.ctrl_key(),
                    e.meta_key(),
                    e.shift_key(),
                    e.alt_key(),
                    typing(e.target()),
                )
                && newest()
            {
                e.prevent_default();
                // The next press is the one before's.
                UNDOS.with_borrow_mut(|all| all.pop());
                act();
            }
        });
        let document = web_sys::window()?.document()?;
        document
            .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())
            .ok()?;
        UNDOS.with_borrow_mut(|all| all.push(id.clone()));
        Some(Self { id, closure })
    }
}

impl Drop for UndoKey {
    fn drop(&mut self) {
        UNDOS.with_borrow_mut(|all| all.retain(|id| !Rc::ptr_eq(id, &self.id)));
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            _ = document.remove_event_listener_with_callback(
                "keydown",
                self.closure.as_ref().unchecked_ref(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_stops_while_the_pointer_or_focus_is_in() {
        let mut holds = Holds::default();
        assert!(!holds.held());
        holds.hover = true;
        assert!(holds.held());
        holds.focus = true;
        holds.hover = false;
        assert!(holds.held(), "focus alone still holds it");
        holds.focus = false;
        assert!(!holds.held());
    }

    #[test]
    fn undo_is_ctrl_or_cmd_z_outside_a_field() {
        assert!(is_undo("z", true, false, false, false, false));
        assert!(is_undo("Z", false, true, false, false, false));
        assert!(!is_undo("z", false, false, false, false, false));
        assert!(!is_undo("z", true, false, true, false, false), "redo");
        assert!(!is_undo("z", true, false, false, true, false));
        assert!(!is_undo("z", true, false, false, false, true), "typing");
        assert!(!is_undo("y", true, false, false, false, false));
    }
}
