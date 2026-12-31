//! Shortcuts: keys an app binds with [`use_shortcut`], scoped by the active
//! layer ([`use_shortcut_layer`]) and skipped while typing, listed by a help
//! dialog made from the same registry ([`ShortcutHelp`]), and drawn as
//! keycaps by [`Kbd`] (`style/_shortcuts.scss`).
//!
//! The registry is the page's, not a context's: the page has one keyboard,
//! so one listener on the document serves every shortcut.

use std::rc::Rc;

use leptos::attr::custom::custom_attribute;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use send_wrapper::SendWrapper;

use crate::bindings::{bind, grouped, layer, listed, watch};
use crate::l10n::{id, use_phrases};
use crate::local::hold;
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{Chord, Dialog, Dismiss, Shortcut, class, is_apple, use_overlays};

/// What a shortcut's words are held as.
pub(crate) type Text = String;

/// Binds `shortcut` to `run` while the calling component is mounted. The
/// newest binding of a chord wins where several apply. A press it takes has
/// its default prevented; one already prevented (a component handled it) or
/// composing is left alone.
pub fn use_shortcut<M>(
    shortcut: impl Into<Signal<Shortcut>>,
    run: impl IntoReactiveValue<Callback<KeyboardEvent>, M>,
) {
    let (shortcut, run) = (shortcut.into(), run.into_reactive_value());
    let overlays = SendWrapper::new(use_overlays());
    // Bound again it is the newest, so only for another shortcut.
    let shortcut = Memo::new(move |_| shortcut.try_get());
    Effect::new(move |_| {
        if let Some(shortcut) = shortcut.get() {
            let run = Rc::new(move |e| _ = run.try_run(e));
            hold(bind(shortcut, run, (*overlays).clone()));
        }
    });
}

/// Makes `name` the active layer while the calling component is mounted
/// and `active`: only its shortcuts, and `always` ones, apply until it is
/// gone. Layers stack; the newest is active.
pub fn use_shortcut_layer(name: impl Into<Signal<String>>, active: impl Into<Signal<bool>>) {
    let (name, active) = (name.into(), active.into());
    let layered = Memo::new(move |_| get(active).then(|| get(name)));
    Effect::new(move |_| {
        if let Some(name) = layered.get() {
            hold(layer(name));
        }
    });
}

/// The shortcuts that apply now (open overlays aside), oldest first, kept
/// current as bindings and layers come and go: what a help lists.
pub fn use_shortcut_list() -> Signal<Vec<Shortcut>> {
    let list = RwSignal::new(Vec::new());
    Effect::new(move |_| {
        hold(watch(move || _ = list.try_set(listed())));
        list.set(listed());
    });
    list.into()
}

/// A keycap's classes: `kbd`.
pub fn kbd() -> &'static str {
    class::KBD
}

/// A chord as keycaps (`<kbd>` of `<kbd>`s), each in a box of the line's
/// height: Apple's symbols there (⌘ ⇧), the catalog's words elsewhere
/// (Ctrl, Shift).
#[component]
pub fn Kbd(
    /// The chord, as [`Chord::parse`] reads it.
    #[prop(into)]
    keys: Signal<String>,
    /// Hidden from assistive technology, for keys drawn inside a control
    /// whose `aria-keyshortcuts` names them.
    #[prop(into, optional)]
    decorative: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let caps = move || {
        Chord::parse(&get(keys))
            .caps(|id| phrases.say(id), is_apple())
            .into_iter()
            .map(|cap| view! { <kbd class=class::KBD_KEY>{cap}</kbd> })
            .collect_view()
    };
    view! {
        <kbd class=move || classes!(kbd(), own(class))
            aria-hidden=move || get(decorative).then_some("true")
            {..custom_attribute(ATTR, text(testid))}>
            {caps}
        </kbd>
    }
}

/// A dialog listing the shortcuts that apply where it was opened, made from
/// the registry, so it cannot drift from the keys: each chord beside what it
/// does, under its group's heading.
#[component]
pub fn ShortcutHelp(
    #[prop(into)] open: Signal<bool>,
    /// Asked to close it (the owner sets `open` to false).
    #[prop(into)]
    on_dismiss: Callback<Dismiss>,
    /// Its title, else the catalog's.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// What it says with no shortcuts, else the catalog's.
    #[prop(into, optional)]
    empty_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let title = phrases.label(title, id!("sockel-shortcut-help-title"));
    let empty_label = phrases.label(empty_label, id!("sockel-shortcut-help-none"));
    let list = use_shortcut_list();
    let row = |shortcut: Shortcut| {
        let keys = shortcut
            .chords
            .iter()
            .map(|chord| view! { <Kbd keys=chord.text() /> });
        view! {
            <div class=class::SHORTCUT_HELP_ROW>
                <dt class=class::SHORTCUT_HELP_KEYS>{keys.collect_view()}</dt>
                <dd class=class::SHORTCUT_HELP_LABEL>{shortcut.label}</dd>
            </div>
        }
    };
    let body = move || {
        let list = get(list);
        if list.is_empty() {
            return view! {
                <p class=class::SHORTCUT_HELP_EMPTY>{move || get(empty_label)}</p>
            }
            .into_any();
        }
        let groups = grouped(list).into_iter().map(|(group, items)| {
            let heading =
                group.map(|group| view! { <h3 class=class::SHORTCUT_HELP_HEADING>{group}</h3> });
            view! {
                <section class=class::SHORTCUT_HELP_GROUP>
                    {heading}
                    <dl class=class::SHORTCUT_HELP_LIST>
                        {items.into_iter().map(row).collect_view()}
                    </dl>
                </section>
            }
        });
        groups.collect_view().into_any()
    };
    let class = Signal::derive(move || classes!(class::SHORTCUT_HELP, own(class)));
    view! {
        <Dialog open on_dismiss title class testid>
            <div class=class::SHORTCUT_HELP_BODY>{body}</div>
        </Dialog>
    }
}
