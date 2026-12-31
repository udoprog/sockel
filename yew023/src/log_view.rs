//! LogView and LogGroup: an append-only scroll that follows its end, with a
//! jump back to the latest and groups folded to one row; the app renders
//! the rows (`style/_log-view.scss`). `log_scroll.rs` has when it follows and
//! how it keeps the reader's place.

use std::cell::RefCell;
use std::rc::Rc;

use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::l10n::{Args, Say, id, label, use_translator};
use crate::log_scroll::LogScroll;
use crate::testid::with_testid;
use crate::timer::Latest;
use crate::{Button, ButtonSize, ButtonVariant, Glyph, Icon, class};

/// A log view's classes: `log-view`, `following` while it keeps to the
/// end.
pub fn log_view(following: bool) -> Classes {
    classes!(class::LOG_VIEW, following.then_some(class::FOLLOWING))
}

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

/// One row of a [`LogView`] under a key ([`LOG_ROW_KEY`](crate::LOG_ROW_KEY)), so the reader's
/// place is kept while rows above it change. It takes no box of its own
/// (`display: contents`), so its children lay out as if it were not there.
#[function_component]
pub fn LogRow(props: &LogRowProps) -> Html {
    html! {
        <div class={class::LOG_VIEW_ROW} data-log-row={props.row.clone()}>{ props.children.clone() }</div>
    }
}

/// The log's scroll, once it is mounted.
type Mounted = RefCell<Option<Rc<LogScroll>>>;

fn mounted(log: &Mounted) -> Option<Rc<LogScroll>> {
    log.try_borrow().ok()?.clone()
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
    let log: Rc<Mounted> = use_mut_ref(|| None);
    let seen = use_mut_ref(|| props.count);
    let unseen = use_state(|| 0usize);

    // What is told of it outlives the render that mounted it.
    let on_follow = use_memo((), |()| Latest::new(Callback::<bool>::noop()));
    on_follow.set(props.on_follow.clone());
    {
        let (scroll, content, log) = (scroll.clone(), content.clone(), log.clone());
        let (following, unseen) = (following.clone(), unseen.clone());
        use_effect_with((), move |()| {
            let told = move |on: bool| {
                following.set(on);
                if on {
                    unseen.set(0);
                }
                on_follow.get().emit(on);
            };
            if let (Some(scroll), Some(content)) =
                (scroll.cast::<HtmlElement>(), content.cast::<Element>())
            {
                log.replace(Some(Rc::new(LogScroll::new(scroll, &content, told))));
            }
            move || drop(log.take())
        });
    }
    // Drawn elsewhere on the page, it is at its top with nothing in it changed.
    {
        let log = log.clone();
        use_effect(move || {
            if let Some(log) = mounted(&log) {
                log.settle();
            }
        });
    }
    // Rows that come while away are counted.
    {
        let (log, unseen) = (log.clone(), unseen.clone());
        use_effect_with(props.count, move |&count| {
            let before = std::mem::replace(&mut *seen.borrow_mut(), count);
            if count > before && mounted(&log).is_some_and(|log| !log.following()) {
                unseen.set(unseen.saturating_add(count.saturating_sub(before)));
            }
        });
    }
    let jump = Callback::from(move |_: MouseEvent| {
        if let Some(log) = mounted(&log) {
            log.jump();
        }
    });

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
