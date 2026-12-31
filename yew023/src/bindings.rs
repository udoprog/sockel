//! The page's key bindings: the registry one listener on the document serves,
//! and the layers that say which of them apply.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::KeyboardEvent;

use crate::shortcuts::Text;
use crate::{Chord, Overlays};

/// A key binding: its chords, what it does (for the help) and where it
/// applies.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Shortcut {
    /// Any of these presses it; the help shows them all.
    pub chords: Vec<Chord>,
    /// What it does, as the help lists it.
    pub label: Text,
    /// The help's heading it is listed under; ungrouped ones come first.
    pub group: Option<Text>,
    /// The layer it belongs to; `None` is the page's base layer.
    pub layer: Option<Text>,
    /// It applies in every layer (help, a jump to the inbox), though not
    /// while an overlay is open.
    pub always: bool,
    /// It applies while typing in a field too (Mod+Enter, Escape).
    pub in_fields: bool,
    /// Left out of the help.
    pub hidden: bool,
    /// Off, as if not bound, while false.
    pub enabled: bool,
}

impl Shortcut {
    /// A binding of `chord` ([`Chord::parse`]'s text) doing `label`, in the
    /// base layer.
    #[must_use]
    pub fn new(chord: &str, label: impl Into<Text>) -> Self {
        Self {
            chords: vec![Chord::parse(chord)],
            label: label.into(),
            group: None,
            layer: None,
            always: false,
            in_fields: false,
            hidden: false,
            enabled: true,
        }
    }

    /// Another chord that presses it (`j` or `ArrowDown`).
    #[must_use]
    pub fn or(mut self, chord: &str) -> Self {
        self.chords.push(Chord::parse(chord));
        self
    }

    #[must_use]
    pub fn group(mut self, group: impl Into<Text>) -> Self {
        self.group = Some(group.into());
        self
    }

    #[must_use]
    pub fn layer(mut self, layer: impl Into<Text>) -> Self {
        self.layer = Some(layer.into());
        self
    }

    #[must_use]
    pub fn always(mut self, always: bool) -> Self {
        self.always = always;
        self
    }

    #[must_use]
    pub fn in_fields(mut self, in_fields: bool) -> Self {
        self.in_fields = in_fields;
        self
    }

    #[must_use]
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Whether a shortcut of `layer` (`always` in every one) applies while
/// `active` is the top layer (`None`: the base), with an overlay open or
/// not. An open overlay holds the base layer and `always` ones, and a
/// layer pushed from inside it keeps its own.
pub fn shortcut_applies(
    layer: Option<&str>,
    always: bool,
    active: Option<&str>,
    overlay_open: bool,
) -> bool {
    match layer {
        Some(layer) => active == Some(layer),
        None if always => !overlay_open,
        None => active.is_none() && !overlay_open,
    }
}

pub(crate) type Run = Rc<dyn Fn(KeyboardEvent)>;

type Watcher = Rc<dyn Fn()>;

struct Entry {
    id: u64,
    shortcut: Shortcut,
    run: Run,
    overlays: Overlays,
}

#[derive(Default)]
struct Registry {
    next: u64,
    entries: Vec<Entry>,
    layers: Vec<(u64, Text)>,
    watchers: Vec<(u64, Watcher)>,
    listener: Option<Closure<dyn Fn(KeyboardEvent)>>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
}

impl Registry {
    fn take_id(&mut self) -> u64 {
        self.next = self.next.wrapping_add(1);
        self.next
    }

    fn active(&self) -> Option<&str> {
        self.layers.last().map(|(_, name)| name.as_str())
    }

    /// The newest binding a press applies to.
    fn find(&self, e: &KeyboardEvent, typing: bool) -> Option<Run> {
        let active = self.active();
        self.entries
            .iter()
            .rev()
            .find(|entry| {
                let s = &entry.shortcut;
                s.enabled
                    && (s.in_fields || !typing)
                    && shortcut_applies(
                        s.layer.as_deref(),
                        s.always,
                        active,
                        entry.overlays.any_open(),
                    )
                    && s.chords.iter().any(|chord| chord.matches(e))
            })
            .map(|entry| entry.run.clone())
    }

    /// The bindings that apply now, overlays aside, in the help's order:
    /// the oldest first, one entry per label and chords.
    fn listed(&self) -> Vec<Shortcut> {
        let active = self.active();
        let mut out: Vec<Shortcut> = Vec::new();
        for entry in &self.entries {
            let s = &entry.shortcut;
            if s.enabled
                && !s.hidden
                && shortcut_applies(s.layer.as_deref(), s.always, active, false)
                && !out
                    .iter()
                    .any(|o| o.label == s.label && o.chords == s.chords)
            {
                out.push(s.clone());
            }
        }
        out
    }

    fn watchers(&self) -> Vec<Watcher> {
        self.watchers.iter().map(|(_, w)| w.clone()).collect()
    }
}

/// Tells whoever lists the shortcuts that they changed, once the registry
/// is released.
fn changed(watchers: Vec<Watcher>) {
    for watcher in watchers {
        watcher();
    }
}

fn on_key(e: KeyboardEvent) {
    if e.default_prevented() || e.is_composing() {
        return;
    }
    let typing = crate::roving::typing(e.target());
    let found = REGISTRY.with_borrow(|r| r.find(&e, typing));
    if let Some(run) = found {
        e.prevent_default();
        run(e);
    }
}

fn document() -> Option<web_sys::Document> {
    web_sys::window()?.document()
}

/// A binding, for as long as this is held.
pub(crate) struct Bound {
    id: u64,
}

/// Binds `shortcut` to `run`, not while one of `overlays` is open.
pub(crate) fn bind(shortcut: Shortcut, run: Run, overlays: Overlays) -> Bound {
    let (id, watchers) = REGISTRY.with_borrow_mut(|r| {
        let id = r.take_id();
        r.entries.push(Entry {
            id,
            shortcut,
            run,
            overlays,
        });
        if r.listener.is_none()
            && let Some(document) = document()
        {
            let listener = Closure::<dyn Fn(KeyboardEvent)>::new(on_key);
            if document
                .add_event_listener_with_callback("keydown", listener.as_ref().unchecked_ref())
                .is_ok()
            {
                r.listener = Some(listener);
            }
        }
        (id, r.watchers())
    });
    changed(watchers);
    Bound { id }
}

impl Drop for Bound {
    fn drop(&mut self) {
        let id = self.id;
        let watchers = REGISTRY.try_with(|r| {
            let mut r = r.borrow_mut();
            r.entries.retain(|e| e.id != id);
            if r.entries.is_empty()
                && let Some(listener) = r.listener.take()
                && let Some(document) = document()
            {
                _ = document.remove_event_listener_with_callback(
                    "keydown",
                    listener.as_ref().unchecked_ref(),
                );
            }
            r.watchers()
        });
        changed(watchers.unwrap_or_default());
    }
}

/// An active layer, for as long as this is held.
pub(crate) struct Layered {
    id: u64,
}

/// Makes `name` the active layer.
pub(crate) fn layer(name: Text) -> Layered {
    let (id, watchers) = REGISTRY.with_borrow_mut(|r| {
        let id = r.take_id();
        r.layers.push((id, name));
        (id, r.watchers())
    });
    changed(watchers);
    Layered { id }
}

impl Drop for Layered {
    fn drop(&mut self) {
        let watchers = REGISTRY.try_with(|r| {
            let mut r = r.borrow_mut();
            r.layers.retain(|(o, _)| *o != self.id);
            r.watchers()
        });
        changed(watchers.unwrap_or_default());
    }
}

/// Being told of changes, for as long as this is held.
pub(crate) struct Watching {
    id: u64,
}

/// Calls `changed` as bindings and layers come and go.
pub(crate) fn watch(changed: impl Fn() + 'static) -> Watching {
    REGISTRY.with_borrow_mut(|r| {
        let id = r.take_id();
        r.watchers.push((id, Rc::new(changed)));
        Watching { id }
    })
}

impl Drop for Watching {
    fn drop(&mut self) {
        _ = REGISTRY.try_with(|r| r.borrow_mut().watchers.retain(|(o, _)| *o != self.id));
    }
}

/// The bindings that apply now, open overlays aside, oldest first.
pub(crate) fn listed() -> Vec<Shortcut> {
    REGISTRY.with_borrow(Registry::listed)
}

/// The shortcuts grouped by their `group`, ungrouped first.
pub(crate) fn grouped(list: Vec<Shortcut>) -> Vec<(Option<Text>, Vec<Shortcut>)> {
    let mut groups: Vec<(Option<Text>, Vec<Shortcut>)> = Vec::new();
    for s in list {
        match groups.iter_mut().find(|(g, _)| *g == s.group) {
            Some((_, items)) => items.push(s),
            None => groups.push((s.group.clone(), vec![s])),
        }
    }
    groups.sort_by_key(|(g, _)| g.is_some());
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_holds_the_base_and_an_overlay_holds_both() {
        assert!(shortcut_applies(None, false, None, false));
        assert!(!shortcut_applies(None, false, Some("dialog"), false));
        assert!(!shortcut_applies(None, false, None, true));
        assert!(shortcut_applies(
            Some("dialog"),
            false,
            Some("dialog"),
            true
        ));
        assert!(!shortcut_applies(Some("dialog"), false, None, false));
        assert!(shortcut_applies(None, true, Some("dialog"), false));
        assert!(!shortcut_applies(None, true, None, true));
    }

    #[test]
    fn the_help_groups_ungrouped_first() {
        let list = vec![
            Shortcut::new("j", "Down").group("Move"),
            Shortcut::new("?", "Help"),
            Shortcut::new("k", "Up").group("Move"),
        ];
        let groups = grouped(list);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, None);
        assert_eq!(groups[1].1.len(), 2);
    }
}
