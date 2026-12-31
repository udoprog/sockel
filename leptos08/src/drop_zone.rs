//! DropZone (`style/_drop.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::DragEvent;
use leptos::html::{Div, Input};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{File, Node};

use crate::drop_files::{
    DropState, Over, Refusal, dropped, entered, files_of, left, moved_over, page_drags, pastes,
    receive, zone_state,
};
use crate::l10n::{id, use_phrases};
use crate::local::hold;
use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{Button, ButtonSize, class};

/// A zone's classes: `drop-zone`, its state and `disabled`.
pub fn drop_zone(state: DropState, disabled: bool) -> String {
    let state = match state {
        DropState::Idle => None,
        DropState::Dragging => Some(class::DRAGGING),
        DropState::Over => Some(class::OVER),
        DropState::Refused => Some(class::REFUSED),
        DropState::Busy => Some(class::BUSY),
        DropState::Error => Some(class::ERROR),
    };
    classes!(class::DROP_ZONE, state, disabled.then_some(class::DISABLED))
}

/// A target for files dropped on it, pasted, or picked with its button.
/// While a file is dragged over the page it is outlined, over it tinted,
/// and the state's message, a refusal, a busy or an error is drawn by an
/// overlay inside it: the zone has a border of its own at all times and the
/// overlay takes no room, so no state or message changes its size. A drag
/// that carries no files passes through untouched.
#[component]
pub fn DropZone(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The files taken, as for a file input's `accept`; empty takes anything.
    #[prop(into, optional)]
    accept: Signal<String>,
    /// The largest file taken, in bytes.
    #[prop(into, optional)]
    max_size: MaybeProp<u64>,
    /// Takes more than the first file of a drop, paste or pick.
    #[prop(into, optional)]
    multiple: Signal<bool>,
    /// What the overlay says while a file is dragged near.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// What it says of a file of a type it does not take.
    #[prop(into, optional)]
    reject: MaybeProp<String>,
    /// What it says of a file over `max_size`.
    #[prop(into, optional)]
    too_large: MaybeProp<String>,
    /// Set while a file taken is being worked on: what the overlay says
    /// meanwhile. The zone takes no other file then.
    #[prop(into, optional)]
    busy: MaybeProp<String>,
    /// What went wrong with the last file, said by the overlay until the
    /// app clears it.
    #[prop(into, optional)]
    error: MaybeProp<String>,
    /// Takes nothing and shows no overlay.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Takes files pasted outside a text field as if dropped.
    #[prop(into, optional)]
    paste: Signal<bool>,
    /// With `paste`, also takes files pasted into a text field inside the
    /// zone (a composer's own field); a paste there that carries no files
    /// stays the field's text.
    #[prop(into, optional)]
    paste_in_fields: Signal<bool>,
    /// The zone may be taller than the screen: its label, larger, is kept
    /// on screen while the zone scrolls (`.sockel-tall` on the overlay and
    /// the label).
    #[prop(into, optional)]
    tall: Signal<bool>,
    /// Shows a button with this label, which opens the file picker.
    #[prop(into, optional)]
    pick: MaybeProp<String>,
    /// The files taken, in order, from a drop, paste or pick.
    #[prop(into)]
    on_files: Callback<Vec<File>>,
    /// A file was refused, and why.
    #[prop(into, optional)]
    on_refused: Option<Callback<Refusal>>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// What the zone holds.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let phrases = use_phrases();
    let drop_label = phrases.label(label, id!("sockel-drop-zone-drop"));
    let reject = phrases.label(reject, id!("sockel-drop-zone-reject"));
    let too_large = phrases.label(too_large, id!("sockel-drop-zone-too-large"));
    let page_drag = RwSignal::new(false);
    let over = RwSignal::new(Over::No);
    let refused = RwSignal::new(None::<Refusal>);
    let zone = NodeRef::<Div>::new();
    let input = NodeRef::<Input>::new();
    let idle = move || get(disabled) || own(busy).is_some();
    let zone_node = move || {
        let zone = zone.try_get_untracked().flatten()?;
        zone.dyn_into::<Node>().ok()
    };

    let take = move |files: Vec<File>| {
        let first = receive(
            &accept.try_get_untracked().unwrap_or_default(),
            untrack(|| own(max_size)),
            multiple.try_get_untracked().unwrap_or_default(),
            files,
            |files| {
                on_files.try_run(files);
            },
            |why| {
                if let Some(on_refused) = on_refused {
                    on_refused.try_run(why);
                }
            },
        );
        refused.try_set(first);
    };

    let hears = Memo::new(move |_| !get(disabled));
    Effect::new(move |_| {
        if hears.try_get().unwrap_or_default() {
            hold(page_drags(move |near| {
                page_drag.try_set(near);
                if !near {
                    over.try_set(Over::No);
                }
            }));
        }
    });
    let hears_pastes = Memo::new(move |_| {
        let hears = get(paste) && !idle();
        hears.then(|| get(paste_in_fields))
    });
    Effect::new(move |_| {
        if let Some(in_fields) = hears_pastes.try_get().flatten() {
            hold(pastes(move || in_fields.then(zone_node).flatten(), take));
        }
    });

    let on_enter = move |e: DragEvent| {
        if let Some(now) = entered(&accept.try_get_untracked().unwrap_or_default(), &e) {
            refused.try_set(None);
            over.try_set(now);
        }
    };
    let on_over = move |e: DragEvent| {
        let accept = accept.try_get_untracked().unwrap_or_default();
        if let Some(now) = moved_over(&accept, untrack(idle), &e)
            && over.try_get_untracked() != Some(now)
        {
            over.try_set(now);
        }
    };
    let on_leave = move |e: DragEvent| {
        if left(zone_node().as_ref(), &e) {
            over.try_set(Over::No);
        }
    };
    let on_drop = move |e: DragEvent| {
        if let Some(files) = dropped(&e) {
            over.try_set(Over::No);
            page_drag.try_set(false);
            if !untrack(idle) {
                take(files);
            }
        }
    };

    let problem = move || {
        own(error).or_else(|| match refused.try_get().flatten()? {
            Refusal::Type => Some(get(reject)),
            Refusal::TooLarge => Some(get(too_large)),
        })
    };
    let shown = Memo::new(move |_| {
        let (busy, problem) = (own(busy), problem());
        let state = zone_state(
            get(disabled),
            busy.is_some(),
            problem.is_some(),
            over.try_get().unwrap_or_default(),
            page_drag.try_get().unwrap_or_default(),
        );
        let text = match state {
            DropState::Idle => None,
            DropState::Busy => busy,
            DropState::Error => problem,
            DropState::Refused => Some(get(reject)),
            DropState::Over | DropState::Dragging => Some(get(drop_label)),
        };
        (state, text)
    });
    let state = move || shown.try_get().unwrap_or_default().0;
    let classes = move || zone_classes(shown, disabled, class);
    let alert = move || state() == DropState::Error;
    let is_busy = move || state() == DropState::Busy;
    let tall = move || get(tall).then_some(class::TALL);
    let says = Memo::new(move |_| shown.try_get().unwrap_or_default().1.is_some());
    let overlay = move || {
        view! {
            <div class=move || classes!(class::DROP_ZONE_OVERLAY, tall())
                role=move || if alert() { "alert" } else { "status" }
                aria-hidden=move || (!alert() && !is_busy()).then_some("true")>
                <span class=move || {
                    classes!(class::DROP_ZONE_LABEL, tall(), is_busy().then_some(class::BUSY))
                }>
                    {move || shown.try_get().unwrap_or_default().1}
                </span>
            </div>
        }
    };

    let picks = Memo::new(move |_| own(pick).is_some());
    let picker = move || {
        view! {
            <div class=class::DROP_ZONE_PICK>
                <Button size=ButtonSize::Small disabled=Signal::derive(idle)
                    on_click=move |_| {
                        if let Some(input) = input.try_get_untracked().flatten() {
                            input.click();
                        }
                    }>
                    {text(pick)}
                </Button>
            </div>
            <input type="file" hidden=true accept=move || get(accept) multiple=is(multiple)
                node_ref=input
                on:change=move |_| {
                    if let Some(input) = input.try_get_untracked().flatten() {
                        take(files_of(input.files()));
                        // The same file can then be picked again.
                        input.set_value("");
                    }
                } />
        }
    };

    view! {
        <div node_ref=zone
            class={classes}
            on:dragenter=on_enter on:dragover=on_over on:dragleave=on_leave on:drop=on_drop
            on:pointerdown=move |_| { refused.try_set(None); }
            {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
            {move || picks.try_get().unwrap_or_default().then(picker)}
            {move || says.try_get().unwrap_or_default().then(overlay)}
        </div>
    }
}

/// The zone's classes in what `shown` says, its props read ahead of the memo
/// made of them.
fn zone_classes(
    shown: Memo<(DropState, Option<String>)>,
    disabled: Signal<bool>,
    class: MaybeProp<String>,
) -> String {
    let (disabled, class) = (get(disabled), own(class));
    let (state, _) = shown.try_get().unwrap_or_default();
    classes!(drop_zone(state, disabled), class)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watched::Watched;

    #[test]
    fn disabling_shows_while_the_state_stays() {
        let owner = Owner::new();
        owner.set();
        let off = RwSignal::new(false);
        let disabled = Signal::from(Memo::new(move |_| off.get()));
        let shown = Memo::new(move |_| {
            let state = zone_state(get(disabled), false, false, Over::No, false);
            (state, None)
        });
        let mut classes = Watched::new(|| zone_classes(shown, disabled, MaybeProp::default()));
        assert_eq!(classes.shown(), class::DROP_ZONE);
        off.set(true);
        assert_eq!(
            *classes.shown(),
            [class::DROP_ZONE, class::DISABLED].join(" ")
        );
    }

    #[test]
    fn state_is_a_modifier() {
        assert_eq!(drop_zone(DropState::Idle, false), class::DROP_ZONE);
        assert_eq!(
            drop_zone(DropState::Over, true),
            [class::DROP_ZONE, class::OVER, class::DISABLED].join(" ")
        );
    }
}
