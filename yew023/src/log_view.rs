//! LogView and LogGroup: an append-only scroll that follows its end, with a
//! jump back to the latest and groups folded to one row; the app renders
//! the rows (`style/_log-view.scss`).
//!
//! It follows by the reader's intent, not by distance alone: while a busy
//! log redraws every few frames, a scroll that starts small (a finger's
//! drag, a smooth wheel's first frame) would be pulled back to the end
//! before it got past any slop. So the first scroll up lets go, however
//! small; only coming back to the end, or the jump button, takes it back
//! ([`follows`]).
//!
//! Away from its end it keeps what the reader looks at in place: rows
//! above it come and go (a live log dropping its oldest, a group folding)
//! and may be redrawn in place rather than moved, which the browser's own
//! scroll anchoring cannot follow. Rows marked with a key ([`LogRow`], or
//! any element with a [`LOG_ROW_KEY`] attribute) are anchored: before a
//! render the first one in view and its offset are taken, and after it
//! that row is put back at that offset. A log without keyed rows leaves it
//! to the browser.

use crate::testid::with_testid;
use std::cell::{Cell, RefCell};

use crate::l10n::Args;
use crate::l10n::Say;
use crate::l10n::id;
use crate::l10n::use_translator;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AddEventListenerOptions, Element, FocusOptions, HtmlElement, MutationObserver,
    MutationObserverInit, ResizeObserver, WheelEvent,
};
use yew::prelude::*;

use crate::l10n::label;
use crate::timer::Latest;
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon, class};

/// How near its end, in pixels, a log still counts as at it: a row's
/// rounding or a trackpad's last pixels do not stop it taking the end back
/// on a scroll down.
pub(crate) const LOG_END_SLOP: f64 = 24.0;

/// How near its end, in pixels, a scroll up still leaves a log following:
/// a fractional scroll rounding to whole pixels, or the end clamped up by
/// rows going away below.
const AT_END: f64 = 2.0;

/// Whether a scroll at `top` of `height`, shown `client` tall, is at its
/// end.
pub(crate) fn at_end(top: f64, height: f64, client: f64) -> bool {
    height - top - client <= LOG_END_SLOP
}

/// Whether a log keeps (or takes back) its end after a scroll from
/// `last_top` to `top` of `height`, shown `client` tall, `following` before
/// it: at its very end it does; a scroll up lets go, however small; a
/// scroll down keeps it while it followed, and takes it back once
/// [`at_end`].
pub(crate) fn follows(following: bool, last_top: f64, top: f64, height: f64, client: f64) -> bool {
    if height - top - client <= AT_END {
        true
    } else if top < last_top {
        false
    } else {
        following || at_end(top, height, client)
    }
}

/// A log view's classes: `log-view`, `following` while it keeps to the
/// end.
pub fn log_view(following: bool) -> Classes {
    classes!(class::LOG_VIEW, following.then_some(class::FOLLOWING))
}

/// The attribute naming a row of a log across renders, which the view
/// keeps in place while away from its end. [`LogRow`] writes it; any
/// element among the rows may carry it instead.
pub const LOG_ROW_KEY: &str = "data-log-row";

#[derive(Properties, Default, PartialEq)]
pub struct LogViewProps {
    /// How many rows it holds (or any count that grows as rows come), so
    /// the rows that come while it is away from its end are counted.
    pub count: usize,
    /// Told when it starts or stops following its end (a scroll away, a
    /// jump back).
    #[prop_or_default]
    pub on_follow: Callback<bool>,
    /// Its accessible name.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// The jump button's words, else the catalog's.
    #[prop_or_default]
    pub jump_label: Option<AttrValue>,
    /// Announces each new row (`aria-live="polite"`); off by default, as a
    /// busy log would talk over everything.
    #[prop_or_default]
    pub live: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The rows, oldest first.
    #[prop_or_default]
    pub children: Html,
}

#[derive(Properties, Default, PartialEq)]
pub struct LogRowProps {
    /// What the row shows, the same across renders (a message's id): the
    /// view keeps it in place by this while away from its end.
    pub row: AttrValue,
    #[prop_or_default]
    pub children: Html,
}

/// One row of a [`LogView`] under a key ([`LOG_ROW_KEY`]), so the reader's
/// place is kept while rows above it change. It takes no box of its own
/// (`display: contents`), so its children lay out as if it were not there.
#[function_component]
pub fn LogRow(props: &LogRowProps) -> Html {
    html! {
        <div class={class::LOG_VIEW_ROW} data-log-row={props.row.clone()}>{ props.children.clone() }</div>
    }
}

/// Which of the rows, by their bottoms in order, is the first in view of a
/// scroll whose top is at `top`: one not wholly above it.
fn first_in_view(bottoms: impl IntoIterator<Item = f64>, top: f64) -> Option<usize> {
    bottoms.into_iter().position(|bottom| bottom > top)
}

/// A row's top and bottom: its own box's, or what it holds when it has
/// none (`display: contents`).
fn row_span(row: &Element) -> Option<(f64, f64)> {
    if row.get_client_rects().length() > 0 {
        let rect = row.get_bounding_client_rect();
        return Some((rect.top(), rect.bottom()));
    }
    let first = row.first_element_child()?.get_bounding_client_rect();
    let last = row.last_element_child()?.get_bounding_client_rect();
    Some((first.top(), last.bottom()))
}

fn rows(scroll: &Element) -> Vec<Element> {
    let Ok(rows) = scroll.query_selector_all(&format!("[{LOG_ROW_KEY}]")) else {
        return Vec::new();
    };
    (0..rows.length())
        .filter_map(|at| rows.item(at)?.dyn_into::<Element>().ok())
        .collect()
}

/// The first keyed row in view of `scroll` and how far below its top it
/// is.
fn anchor(scroll: &NodeRef) -> Option<(String, f64)> {
    let scroll = scroll.cast::<Element>()?;
    let top = scroll.get_bounding_client_rect().top();
    let rows = rows(&scroll);
    let spans: Vec<_> = rows.iter().map(row_span).collect();
    let at = first_in_view(
        spans
            .iter()
            .map(|span| span.map_or(f64::MIN, |(_, bottom)| bottom)),
        top,
    )?;
    let (row_top, _) = (*spans.get(at)?)?;
    Some((rows.get(at)?.get_attribute(LOG_ROW_KEY)?, row_top - top))
}

/// Scroll `scroll` so the row under `key` is `offset` below its top again.
fn restore(scroll: &NodeRef, (key, offset): (String, f64), last_top: &Cell<f64>) {
    let Some(scroll) = scroll.cast::<Element>() else {
        return;
    };
    let Some((row_top, _)) = rows(&scroll)
        .iter()
        .find(|row| row.get_attribute(LOG_ROW_KEY).as_deref() == Some(key.as_str()))
        .and_then(row_span)
    else {
        return;
    };
    let moved = (row_top - scroll.get_bounding_client_rect().top() - offset).round() as i32;
    if moved != 0 {
        scroll.set_scroll_top(scroll.scroll_top().saturating_add(moved));
        last_top.set(f64::from(scroll.scroll_top()));
    }
}

/// Scroll `scroll` to its end, remembering where that left it so the next
/// scroll event is measured from there.
fn to_end(scroll: &NodeRef, last_top: &Cell<f64>) {
    if let Some(scroll) = scroll.cast::<Element>() {
        scroll.set_scroll_top(scroll.scroll_height());
        last_top.set(f64::from(scroll.scroll_top()));
    }
}

/// A scroll of rows (`role="log"`) that keeps to its end as rows come and
/// as they grow (an image loading, a group opening), until the reader
/// scrolls up, however little; then it holds still, keeping the first
/// keyed row in view where it was ([`LogRow`]), and a "Jump to latest"
/// button, counting the rows since, floats over its foot without moving
/// them. Scrolling back to the end, or the button, follows again. It fills
/// its container's height.
#[function_component]
pub fn LogView(props: &LogViewProps) -> Html {
    let phrases = use_translator();
    let scroll = use_node_ref();
    let content = use_node_ref();
    let following = use_state(|| true);
    // What the scroll, wheel, resize and mutation handlers read without a
    // render.
    let stuck = use_memo((), |()| Cell::new(true));
    let last_top = use_memo((), |()| Cell::new(0.0));
    let seen = use_mut_ref(|| props.count);
    let unseen = use_state(|| 0usize);
    let held = use_mut_ref(|| None::<(String, f64)>);

    // The DOM is still as the reader last saw it here: where they are in
    // it. Renders batched before the effects run keep the first's, as the
    // DOM the later ones see has already moved under the reader.
    if !stuck.get() && held.borrow().is_none() {
        *held.borrow_mut() = anchor(&scroll);
    }

    // After every render: keep to the end while following, else put the
    // reader's row back.
    {
        let (scroll, stuck, last_top) = (scroll.clone(), stuck.clone(), last_top.clone());
        let held = held.clone();
        use_effect(move || {
            let held = RefCell::take(&held);
            if stuck.get() {
                to_end(&scroll, &last_top);
            } else if let Some(held) = held {
                restore(&scroll, held, &last_top);
            }
        });
    }
    // Rows growing without a render (an image loading) and the scroll
    // shrinking (an on-screen keyboard) keep it at the end.
    {
        let (scroll, content) = (scroll.clone(), content.clone());
        let (stuck, last_top) = (stuck.clone(), last_top.clone());
        use_effect_with((), move |()| {
            let observer = content.cast::<Element>().and_then(|inner| {
                let outer = scroll.cast::<Element>()?;
                let callback = Closure::<dyn FnMut()>::new(move || {
                    if stuck.get() {
                        to_end(&scroll, &last_top);
                    }
                });
                let observer = ResizeObserver::new(callback.as_ref().unchecked_ref()).ok()?;
                observer.observe(&inner);
                observer.observe(&outer);
                Some((observer, callback))
            });
            move || {
                if let Some((observer, _)) = observer {
                    observer.disconnect();
                }
            }
        });
    }
    // Rows redrawn are put back where the reader had them as soon as they
    // are, before they are painted: the effect after a render can come a
    // frame late.
    {
        let (scroll, content, last_top) = (scroll.clone(), content.clone(), last_top.clone());
        let held = held.clone();
        use_effect_with((), move |()| {
            let observer = content.cast::<Element>().and_then(|inner| {
                let callback = Closure::<dyn FnMut()>::new(move || {
                    if let Some(held) = RefCell::take(&held) {
                        restore(&scroll, held, &last_top);
                    }
                });
                let observer = MutationObserver::new(callback.as_ref().unchecked_ref()).ok()?;
                let init = MutationObserverInit::new();
                init.set_child_list(true);
                init.set_subtree(true);
                init.set_character_data(true);
                observer.observe_with_options(&inner, &init).ok()?;
                Some((observer, callback))
            });
            move || {
                if let Some((observer, _)) = observer {
                    observer.disconnect();
                }
            }
        });
    }
    // Rows that come while away are counted.
    {
        let (seen, unseen, stuck) = (seen.clone(), unseen.clone(), stuck.clone());
        use_effect_with(props.count, move |&count| {
            let before = std::mem::replace(&mut *seen.borrow_mut(), count);
            if !stuck.get() && count > before {
                unseen.set(unseen.saturating_add(count.saturating_sub(before)));
            }
        });
    }

    let follow = {
        let (following, stuck, unseen) = (following.clone(), stuck.clone(), unseen.clone());
        // The listeners below outlive the render that made them.
        let on_follow = use_memo((), |()| Latest::new(Callback::<bool>::noop()));
        on_follow.set(props.on_follow.clone());
        move |on: bool| {
            if stuck.replace(on) != on {
                following.set(on);
                on_follow.get().emit(on);
            }
            if on {
                unseen.set(0);
            }
        }
    };
    // The reader's scrolls and wheel, heard on the scroll itself: a log
    // drawn outside the app's root never gets a delegated `onscroll`.
    {
        let (scroll, stuck, last_top) = (scroll.clone(), stuck.clone(), last_top.clone());
        let (on_scroll, on_wheel) = (follow.clone(), follow.clone());
        use_effect_with((), move |()| {
            let listeners = scroll.cast::<Element>().map(|element| {
                let onscroll = {
                    let element = element.clone();
                    Closure::<dyn FnMut()>::new(move || {
                        let top = f64::from(element.scroll_top());
                        on_scroll(follows(
                            stuck.get(),
                            last_top.replace(top),
                            top,
                            f64::from(element.scroll_height()),
                            f64::from(element.client_height()),
                        ));
                    })
                };
                // A wheel turned up lets go before the scroll it starts is
                // drawn, so an update in between does not cancel it.
                let onwheel = {
                    let element = element.clone();
                    Closure::<dyn FnMut(WheelEvent)>::new(move |event: WheelEvent| {
                        if event.delta_y() < 0.0 && !event.ctrl_key() && element.scroll_top() > 0 {
                            on_wheel(false);
                        }
                    })
                };
                let passive = AddEventListenerOptions::new();
                passive.set_passive(true);
                for (name, listener) in [("scroll", onscroll.as_ref()), ("wheel", onwheel.as_ref())]
                {
                    let _ = element
                        .add_event_listener_with_callback_and_add_event_listener_options(
                            name,
                            listener.unchecked_ref(),
                            &passive,
                        );
                }
                (element, onscroll, onwheel)
            });
            move || {
                if let Some((element, onscroll, onwheel)) = listeners {
                    for (name, listener) in
                        [("scroll", onscroll.as_ref()), ("wheel", onwheel.as_ref())]
                    {
                        let _ = element
                            .remove_event_listener_with_callback(name, listener.unchecked_ref());
                    }
                }
            }
        });
    }
    let jump = {
        let scroll = scroll.clone();
        Callback::from(move |_: MouseEvent| {
            follow(true);
            to_end(&scroll, &last_top);
            // The button goes, and would take the focus with it.
            if let Some(scroll) = scroll.cast::<HtmlElement>() {
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                _ = scroll.focus_with_options(&options);
            }
        })
    };

    let words = if *unseen > 0 {
        let mut args = Args::new();
        args.set("count", *unseen);
        AttrValue::from(phrases.say_with(id!("sockel-log-view-new"), &args))
    } else {
        label(
            &phrases,
            &props.jump_label,
            id!("sockel-log-view-to-latest"),
        )
    };

    with_testid(
        html! {
            <div class={classes!(log_view(*following), props.class.clone())}>
                <div ref={scroll} class={class::LOG_VIEW_SCROLL} role="log"
                    aria-label={props.label.clone()}
                    aria-live={if props.live { "polite" } else { "off" }} tabindex="0">
                    <div ref={content} class={class::LOG_VIEW_ROWS}>{ props.children.clone() }</div>
                </div>
                <div class={class::LOG_VIEW_JUMP} hidden={*following}>
                    <Button size={ButtonSize::Small} variant={ButtonVariant::Primary}
                        icon={html! { <Icon glyph={Glyph::ChevronDown} /> }} onclick={jump}>
                        { words }
                    </Button>
                </div>
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct LogGroupProps {
    /// Its row while folded and its head while open.
    pub summary: Html,
    /// How many rows it holds, shown after the summary.
    #[prop_or_default]
    pub count: Option<usize>,
    /// Open or folded, set by the owner; its own state while `None`.
    #[prop_or_default]
    pub open: Option<bool>,
    /// Open at first, while the owner does not set `open`.
    #[prop_or_default]
    pub default_open: bool,
    /// Told the new state on a toggle.
    #[prop_or_default]
    pub on_toggle: Callback<bool>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// Its rows, rendered only while open.
    #[prop_or_default]
    pub children: Html,
}

/// A log group's classes: `log-group`, `open` while open.
pub fn log_group(open: bool) -> Classes {
    classes!(class::LOG_GROUP, open.then_some(class::OPEN))
}

/// A run of rows folded to one: a head (a button, `aria-expanded`) with its
/// mark, summary and count, and its rows under it while open.
#[function_component]
pub fn LogGroup(props: &LogGroupProps) -> Html {
    let own = use_state(|| props.default_open);
    let open = props.open.unwrap_or(*own);
    let onclick = {
        let (own, on_toggle) = (own.clone(), props.on_toggle.clone());
        Callback::from(move |_: MouseEvent| {
            own.set(!open);
            on_toggle.emit(!open);
        })
    };
    with_testid(
        html! {
            <div class={classes!(log_group(open), props.class.clone())}>
                <button type="button" class={class::LOG_GROUP_HEAD} aria-expanded={open.to_string()} {onclick}>
                    <span class={class::LOG_GROUP_MARK} aria-hidden="true"><Icon glyph={Glyph::ChevronRight} /></span>
                    <span class={class::LOG_GROUP_SUMMARY}>{ props.summary.clone() }</span>
                    if let Some(count) = props.count {
                        <span class={class::LOG_GROUP_COUNT}>{ count }</span>
                    }
                </button>
                if open {
                    <div class={class::LOG_GROUP_ROWS}>{ props.children.clone() }</div>
                }
            </div>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_the_end_counts_as_at_it() {
        assert!(at_end(976.0, 1000.0, 0.0));
        assert!(at_end(500.0, 1000.0, 500.0));
        assert!(!at_end(400.0, 1000.0, 500.0));
    }

    #[test]
    fn the_end_follows() {
        assert!(follows(false, 400.0, 500.0, 1000.0, 500.0));
        assert!(follows(false, 400.0, 499.0, 1000.0, 499.0));
        // Clamped up by rows going away below: still at the end.
        assert!(follows(true, 600.0, 500.0, 1000.0, 500.0));
    }

    #[test]
    fn any_scroll_up_lets_go() {
        assert!(!follows(true, 500.0, 497.0, 1000.0, 500.0));
        assert!(!follows(true, 900.0, 899.0, 2000.0, 500.0));
        // Within the slop, but going up: it lets go all the same.
        assert!(!follows(true, 490.0, 480.0, 1000.0, 500.0));
    }

    #[test]
    fn scrolling_down() {
        // Following, rows above growing: it keeps following.
        assert!(follows(true, 500.0, 600.0, 1500.0, 500.0));
        // Away, a scroll down short of the end does not take it back...
        assert!(!follows(false, 300.0, 400.0, 1000.0, 500.0));
        // ...until it comes within the slop of it.
        assert!(follows(false, 400.0, 490.0, 1000.0, 500.0));
    }

    #[test]
    fn the_first_row_not_above_the_top_is_in_view() {
        assert_eq!(first_in_view([90.0, 100.0, 140.0], 100.0), Some(2));
        assert_eq!(first_in_view([90.0, 101.0, 140.0], 100.0), Some(1));
        assert_eq!(first_in_view([f64::MIN, 150.0], 100.0), Some(1));
        assert_eq!(first_in_view([10.0, 20.0], 100.0), None);
    }

    #[test]
    fn a_row_carries_its_key() {
        let html = futures::executor::block_on(
            yew::LocalServerRenderer::<LogRow>::with_props(LogRowProps {
                row: "m-7".into(),
                children: html! { <p>{ "hello" }</p> },
            })
            .render(),
        );
        assert!(html.contains("data-log-row=\"m-7\""), "{html}");
        assert!(html.contains(class::LOG_VIEW_ROW), "{html}");
    }

    #[test]
    fn a_folded_group_renders_its_head_alone() {
        #[derive(Properties, PartialEq)]
        struct Shown {
            open: bool,
        }
        #[function_component]
        fn Show(props: &Shown) -> Html {
            html! {
                <LogView count={3} label="Transcript">
                    <LogGroup summary={html! { "3 tool calls" }} count={Some(3)} open={Some(props.open)}>
                        <p>{ "hidden row" }</p>
                    </LogGroup>
                </LogView>
            }
        }
        let render = |open| {
            futures::executor::block_on(
                yew::LocalServerRenderer::<Show>::with_props(Shown { open }).render(),
            )
        };
        let folded = render(false);
        assert!(folded.contains("aria-expanded=\"false\""), "{folded}");
        assert!(!folded.contains("hidden row"));
        assert!(folded.contains("role=\"log\""));
        assert!(folded.contains(class::FOLLOWING), "it follows at first");
        let open = render(true);
        assert!(open.contains("hidden row"));
        assert!(open.contains(&format!("{} {}", class::LOG_GROUP, class::OPEN)));
    }
}
