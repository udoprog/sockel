//! DropZone (`style/_drop.scss`).

use crate::l10n::id;
use crate::l10n::use_translator;
use crate::testid::with_testid;
use web_sys::{File, Node};
use yew::prelude::*;

use crate::drop_files::{
    DropState, Over, Refusal, dropped, entered, files_of, left, moved_over, page_drags, pastes,
    receive, zone_state,
};
use crate::l10n::label;
use crate::timer::Latest;
use crate::{Button, ButtonSize, class};

#[derive(Properties, Default, PartialEq)]
pub struct DropZoneProps {
    #[prop_or_default]
    pub class: Classes,
    /// The files taken, as for a file input's `accept`; empty takes anything.
    #[prop_or_default]
    pub accept: AttrValue,
    /// The largest file taken, in bytes.
    #[prop_or_default]
    pub max_size: Option<u64>,
    /// Takes more than the first file of a drop, paste or pick.
    #[prop_or_default]
    pub multiple: bool,
    /// What the overlay says while a file is dragged near.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// What it says of a file of a type it does not take.
    #[prop_or_default]
    pub reject: Option<AttrValue>,
    /// What it says of a file over `max_size`.
    #[prop_or_default]
    pub too_large: Option<AttrValue>,
    /// Set while a file taken is being worked on: what the overlay says
    /// meanwhile. The zone takes no other file then.
    #[prop_or_default]
    pub busy: Option<AttrValue>,
    /// What went wrong with the last file, said by the overlay until the
    /// app clears it.
    #[prop_or_default]
    pub error: Option<AttrValue>,
    /// Takes nothing and shows no overlay.
    #[prop_or_default]
    pub disabled: bool,
    /// Takes files pasted outside a text field as if dropped.
    #[prop_or_default]
    pub paste: bool,
    /// With `paste`, also takes files pasted into a text field inside the
    /// zone (a composer's own field); a paste there that carries no files
    /// stays the field's text.
    #[prop_or_default]
    pub paste_in_fields: bool,
    /// The zone may be taller than the screen: its label, larger, is kept
    /// on screen while the zone scrolls (`.sockel-tall` on the overlay and
    /// the label).
    #[prop_or_default]
    pub tall: bool,
    /// Shows a button with this label, which opens the file picker.
    #[prop_or_default]
    pub pick: Option<AttrValue>,
    /// The files taken, in order, from a drop, paste or pick.
    pub on_files: Callback<Vec<File>>,
    /// A file was refused, and why.
    #[prop_or_default]
    pub on_refused: Callback<Refusal>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// What the zone holds.
    #[prop_or_default]
    pub children: Html,
}

/// A zone's classes: `drop-zone`, its state and `disabled`.
pub fn drop_zone(state: DropState, disabled: bool) -> Classes {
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
#[function_component]
pub fn DropZone(props: &DropZoneProps) -> Html {
    let phrases = use_translator();
    let drop_label = label(&phrases, &props.label, id!("sockel-drop-zone-drop"));
    let reject = label(&phrases, &props.reject, id!("sockel-drop-zone-reject"));
    let page_drag = use_state_eq(|| false);
    let over = use_state_eq(|| Over::No);
    let refused = use_state_eq(|| None::<Refusal>);
    let zone = use_node_ref();
    let input = use_node_ref();
    let idle = props.disabled || props.busy.is_some();

    let take = {
        let accept = props.accept.clone();
        let max_size = props.max_size;
        let multiple = props.multiple;
        let on_files = props.on_files.clone();
        let on_refused = props.on_refused.clone();
        let refused = refused.clone();

        Callback::from(move |files: Vec<File>| {
            refused.set(receive(
                &accept,
                max_size,
                multiple,
                files,
                |files| on_files.emit(files),
                |why| on_refused.emit(why),
            ));
        })
    };

    {
        let page_drag = page_drag.clone();
        let over = over.clone();
        // The listener outlives the render that made it.
        let latest = use_memo((), |()| Latest::new(Callback::<Vec<File>>::noop()));
        latest.set(take.clone());
        let zone = zone.clone();

        use_effect_with(
            (props.disabled, props.paste, props.paste_in_fields, idle),
            move |&(disabled, paste, paste_in_fields, idle)| {
                let mut listeners = Vec::new();

                if !disabled {
                    listeners.extend(page_drags(move |near| {
                        page_drag.set(near);

                        if !near {
                            over.set(Over::No);
                        }
                    }));

                    if paste && !idle {
                        listeners.extend(pastes(
                            move || paste_in_fields.then(|| zone.get()).flatten(),
                            {
                                let latest = latest.clone();
                                move |files| latest.get().emit(files)
                            },
                        ));
                    }
                }

                move || drop(listeners)
            },
        );
    }

    let ondragenter = {
        let over = over.clone();
        let refused = refused.clone();
        let accept = props.accept.clone();

        Callback::from(move |event: DragEvent| {
            if let Some(now) = entered(&accept, &event) {
                refused.set(None);
                over.set(now);
            }
        })
    };

    let ondragover = {
        let over = over.clone();
        let accept = props.accept.clone();

        Callback::from(move |event: DragEvent| {
            if let Some(now) = moved_over(&accept, idle, &event) {
                over.set(now);
            }
        })
    };

    let ondragleave = {
        let over = over.clone();
        let zone = zone.clone();

        Callback::from(move |event: DragEvent| {
            if left(zone.cast::<Node>().as_ref(), &event) {
                over.set(Over::No);
            }
        })
    };

    let ondrop = {
        let over = over.clone();
        let page_drag = page_drag.clone();
        let take = take.clone();

        Callback::from(move |event: DragEvent| {
            let Some(files) = dropped(&event) else {
                return;
            };

            over.set(Over::No);
            page_drag.set(false);

            if !idle {
                take.emit(files);
            }
        })
    };

    let onpointerdown = {
        let refused = refused.clone();
        Callback::from(move |_: PointerEvent| refused.set(None))
    };

    let onpick = {
        let input = input.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(input) = input.cast::<web_sys::HtmlInputElement>() {
                input.click();
            }
        })
    };

    let onchange = {
        let take = take.clone();
        Callback::from(move |event: Event| {
            let input = event.target_unchecked_into::<web_sys::HtmlInputElement>();
            take.emit(files_of(input.files()));
            // The same file can then be picked again.
            input.set_value("");
        })
    };

    let problem = props.error.clone().or_else(|| {
        refused.map(|why| match why {
            Refusal::Type => reject.clone(),
            Refusal::TooLarge => label(
                &phrases,
                &props.too_large,
                id!("sockel-drop-zone-too-large"),
            ),
        })
    });

    let state = zone_state(
        props.disabled,
        props.busy.is_some(),
        problem.is_some(),
        *over,
        *page_drag,
    );
    let text = match state {
        DropState::Idle => None,
        DropState::Busy => props.busy.clone(),
        DropState::Error => problem,
        DropState::Refused => Some(reject),
        DropState::Over | DropState::Dragging => Some(drop_label),
    };
    let alert = matches!(state, DropState::Error);
    let tall = props.tall.then_some(class::TALL);

    with_testid(
        html! {
            <div ref={zone} class={classes!(drop_zone(state, props.disabled), props.class.clone())}
                {ondragenter} {ondragover} {ondragleave} {ondrop} {onpointerdown}>
                { props.children.clone() }
                if let Some(pick) = &props.pick {
                    <div class={class::DROP_ZONE_PICK}>
                        <Button size={ButtonSize::Small} disabled={props.disabled || props.busy.is_some()}
                            onclick={onpick}>
                            { pick.clone() }
                        </Button>
                    </div>
                    <input type="file" hidden=true accept={props.accept.clone()}
                        multiple={props.multiple} {onchange} ref={input} />
                }
                if let Some(text) = text {
                    <div class={classes!(class::DROP_ZONE_OVERLAY, tall)}
                        role={if alert { "alert" } else { "status" }}
                        aria-hidden={(!alert && state != DropState::Busy).then_some("true")}>
                        <span class={classes!(class::DROP_ZONE_LABEL, tall,
                            (state == DropState::Busy).then_some(class::BUSY))}>{ text }</span>
                    </div>
                }
            </div>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn state_is_a_modifier() {
        assert_eq!(names(drop_zone(DropState::Idle, false)), [class::DROP_ZONE]);
        for (state, modifier) in [
            (DropState::Dragging, class::DRAGGING),
            (DropState::Over, class::OVER),
            (DropState::Refused, class::REFUSED),
            (DropState::Busy, class::BUSY),
            (DropState::Error, class::ERROR),
        ] {
            assert_eq!(names(drop_zone(state, false)), [class::DROP_ZONE, modifier]);
        }
    }

    #[test]
    fn disabled_is_a_modifier() {
        assert_eq!(
            names(drop_zone(DropState::Idle, true)),
            [class::DROP_ZONE, class::DISABLED]
        );
    }

    fn render(props: DropZoneProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<DropZone>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn tall_and_busy_mark_the_overlay_and_label() {
        let busy = || Some(AttrValue::Static("Saving"));
        let html = render(yew::props!(DropZoneProps {
            tall: true,
            busy: busy(),
            on_files: Callback::noop(),
        }));
        let overlay = format!("{} {}", class::DROP_ZONE_OVERLAY, class::TALL);
        let label = format!("{} {} {}", class::DROP_ZONE_LABEL, class::TALL, class::BUSY);
        assert!(html.contains(&overlay), "{html}");
        assert!(html.contains(&label), "{html}");

        let html = render(yew::props!(DropZoneProps {
            busy: busy(),
            on_files: Callback::noop(),
        }));
        assert!(!html.contains(class::TALL), "{html}");
    }
}
