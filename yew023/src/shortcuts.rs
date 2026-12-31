//! Shortcuts: keys an app binds with [`use_shortcut`], scoped by the active
//! layer ([`use_shortcut_layer`]) and skipped while typing, listed by a help
//! dialog made from the same registry ([`ShortcutHelp`]), and drawn as
//! keycaps by [`Kbd`] (`style/_shortcuts.scss`).
//!
//! The registry is the page's, not a context's: the page has one keyboard,
//! so one listener on the document serves every shortcut.

use std::cell::RefCell;
use std::rc::Rc;

use yew::prelude::*;

use crate::bindings::{bind, grouped, layer, listed, watch};
use crate::l10n::{Say, id, label, use_translator};
use crate::testid::with_testid;
use crate::timer::Timer;
use crate::{Chord, Dialog, Dismiss, Shortcut, class, is_apple, use_overlays};

/// What a shortcut's words are held as.
pub(crate) type Text = AttrValue;

/// Binds `shortcut` to `run` while the calling component is mounted. The
/// newest `run` is the one called, and the newest binding of a chord wins
/// where several apply. A press it takes has its default prevented; one
/// already prevented (a component handled it) or composing is left alone.
#[hook]
pub fn use_shortcut(shortcut: Shortcut, run: Callback<KeyboardEvent>) {
    let latest = use_memo((), |()| Rc::new(RefCell::new(Callback::noop())));
    *latest.borrow_mut() = run;
    let overlays = use_overlays();
    use_effect_with(shortcut, move |shortcut| {
        let run = Rc::new(move |e| {
            let run = latest.borrow().clone();
            run.emit(e);
        });
        let bound = bind(shortcut.clone(), run, overlays);
        move || drop(bound)
    });
}

/// Makes `name` the active layer while the calling component is mounted
/// and `active`: only its shortcuts, and `always` ones, apply until it is
/// gone. Layers stack; the newest is active.
#[hook]
pub fn use_shortcut_layer(name: AttrValue, active: bool) {
    use_effect_with((name, active), |(name, active)| {
        let layered = active.then(|| layer(name.clone()));
        move || drop(layered)
    });
}

/// The shortcuts that apply now (open overlays aside), oldest first, kept
/// current as bindings and layers come and go: what a help lists.
#[hook]
pub fn use_shortcut_list() -> Vec<Shortcut> {
    let list = use_state(listed);
    {
        let list = list.clone();
        use_effect_with((), move |()| {
            let watching = {
                let list = list.clone();
                watch(move || list.set(listed()))
            };
            // Bindings made in the same render as this one register in effects
            // of their own, which a state set here does not see through:
            // read the list again once they have all run.
            let refresh = Timer::start(0, move || list.set(listed()));
            move || drop((refresh, watching))
        });
    }
    (*list).clone()
}

/// A keycap's classes: `kbd`.
pub fn kbd() -> Classes {
    classes!(class::KBD)
}

#[derive(Properties, Default, PartialEq)]
pub struct KbdProps {
    /// The chord, as [`Chord::parse`] reads it.
    pub keys: AttrValue,
    /// Hidden from assistive technology, for keys drawn inside a control
    /// whose `aria-keyshortcuts` names them.
    #[prop_or_default]
    pub decorative: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A chord as keycaps (`<kbd>` of `<kbd>`s), each in a box of the line's
/// height: Apple's symbols there (⌘ ⇧), the catalog's words elsewhere
/// (Ctrl, Shift).
#[function_component]
pub fn Kbd(props: &KbdProps) -> Html {
    let phrases = use_translator();
    let caps = Chord::parse(&props.keys).caps(|id| phrases.say(id).to_string(), is_apple());
    with_testid(
        html! {
            <kbd class={classes!(kbd(), props.class.clone())}
                aria-hidden={props.decorative.then_some("true")}>
                { for caps.into_iter().map(|cap| html! { <kbd class={class::KBD_KEY}>{ cap }</kbd> }) }
            </kbd>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct ShortcutHelpProps {
    pub open: bool,
    /// Asked to close it (the owner sets `open` to false).
    pub on_dismiss: Callback<Dismiss>,
    /// Its title, else the catalog's.
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// What it says with no shortcuts, else the catalog's.
    #[prop_or_default]
    pub empty_label: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A dialog listing the shortcuts that apply where it was opened, made from
/// the registry, so it cannot drift from the keys: each chord beside what it
/// does, under its group's heading.
#[function_component]
pub fn ShortcutHelp(props: &ShortcutHelpProps) -> Html {
    let phrases = use_translator();
    let list = use_shortcut_list();
    let title = label(&phrases, &props.title, id!("sockel-shortcut-help-title"));
    let body = if list.is_empty() {
        html! {
            <p class={class::SHORTCUT_HELP_EMPTY}>
                { label(&phrases, &props.empty_label, id!("sockel-shortcut-help-none")) }
            </p>
        }
    } else {
        html! {
            <>{ for grouped(list).into_iter().map(|(group, items)| html! {
                <section class={class::SHORTCUT_HELP_GROUP}>
                    if let Some(group) = group {
                        <h3 class={class::SHORTCUT_HELP_HEADING}>{ group }</h3>
                    }
                    <dl class={class::SHORTCUT_HELP_LIST}>
                        { for items.into_iter().map(|s| html! {
                            <div class={class::SHORTCUT_HELP_ROW}>
                                <dt class={class::SHORTCUT_HELP_KEYS}>
                                    { for s.chords.iter().map(|c| html! {
                                        <Kbd keys={c.text()} />
                                    }) }
                                </dt>
                                <dd class={class::SHORTCUT_HELP_LABEL}>{ s.label.clone() }</dd>
                            </div>
                        }) }
                    </dl>
                </section>
            }) }</>
        }
    };
    html! {
        <Dialog open={props.open} on_dismiss={props.on_dismiss.clone()} {title}
            class={classes!(class::SHORTCUT_HELP, props.class.clone())}
            testid={props.testid.clone()}>
            <div class={class::SHORTCUT_HELP_BODY}>{ body }</div>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kbd_draws_each_key_in_its_own_cap() {
        #[function_component]
        fn Shown() -> Html {
            html! { <Kbd keys="Mod+k" decorative=true class={class::SMALL} /> }
        }
        let html = futures::executor::block_on(yew::LocalServerRenderer::<Shown>::new().render());
        assert!(
            html.contains(&format!("class=\"{} {}\"", class::KBD, class::SMALL)),
            "{html}"
        );
        assert!(html.contains("aria-hidden=\"true\""));
        assert_eq!(html.matches(class::KBD_KEY).count(), 2, "{html}");
    }
}
