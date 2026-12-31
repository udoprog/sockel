//! Time: a moment said relative to now ("3m ago", "43m left") or as a date,
//! in a box of a fixed width that redraws only itself, and only when its
//! text changes (`style/_time.scss`).
//!
//! Every [`Time`] on the page shares one clock: each asks to be woken at the
//! instant its own text next changes, and a single `setTimeout` is kept
//! pointed at the earliest of them. A label reading "2h ago" is woken once an
//! hour, and a page full of them holds one timer.

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::clock::{TimeStyle, Wake, local, now_seconds, say, time_next, time_text};
use crate::l10n::use_phrases;
use crate::local::hold;
use crate::props::{get, own, text};
use crate::testid::ATTR;

/// The time now, in seconds since the epoch, renewed at the instant `next`
/// gives for it (never, for `None`) on the clock every [`Time`] shares.
/// Renewed, it asks `next` for the instant after that.
pub fn use_wake_at(next: impl Fn(i64) -> Option<i64> + Send + Sync + 'static) -> Signal<i64> {
    let woken = Trigger::new();
    Effect::new(move |_| {
        woken.track();
        let wake = next(now_seconds()).map(|due| Wake::at(due, move || woken.notify()));
        hold(wake);
    });
    Signal::derive(move || {
        woken.track();
        now_seconds()
    })
}

/// A time's classes: `time`, `short` for a span with no words around it
/// ([`TimeStyle::Since`], [`TimeStyle::Until`]), `wide` for a date, `end`
/// when its text keeps to the box's end.
pub fn time(style: TimeStyle, end: bool) -> String {
    classes!(
        class::TIME,
        matches!(style, TimeStyle::Since | TimeStyle::Until).then_some(class::SHORT),
        (style == TimeStyle::At).then_some(class::WIDE),
        end.then_some(class::END)
    )
}

/// A `<time>` of a fixed width (`--time-width`, `--time-short-width`,
/// `--time-wide-width`) in figures of one width, so neither its ticking nor
/// its unit changing moves what is beside it. It redraws itself, and nothing
/// else, at the instant its text next changes.
#[component]
pub fn Time(
    /// The moment, in seconds since the epoch.
    #[prop(into)]
    at: Signal<i64>,
    #[prop(into, optional)] style: Signal<TimeStyle>,
    /// The time it is now, in seconds since the epoch; the browser's clock
    /// when unset. Given, it is not woken: the owner moves it on.
    #[prop(into, optional)]
    now: MaybeProp<i64>,
    /// The text keeps to the box's end (a column of times, right-aligned).
    #[prop(into, optional)]
    end: Signal<bool>,
    /// No fixed box: the text flows in the running text around it, so a
    /// short span leaves no gap mid-phrase (prose, not a column).
    #[prop(into, optional)]
    inline: Signal<bool>,
    /// The native tooltip; the moment's local date and time when unset
    /// (for every style but [`TimeStyle::At`]).
    #[prop(into, optional)]
    title: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let clock = use_wake_at(move |clock| match own(now) {
        Some(_) => None,
        None => time_next(get(style), get(at), clock),
    });
    // A server has neither the reader's clock nor their time zone. What it
    // rendered is what hydration must find, so both wait for an effect.
    let here = RwSignal::new(false);
    Effect::new(move |_| _ = here.try_set(true));
    let moment = Memo::new(move |_| {
        let at = get(at);
        if here.get() {
            local(at)
        } else {
            Default::default()
        }
    });
    let said = Memo::new(move |_| {
        let now = own(now).unwrap_or_else(|| if here.get() { get(clock) } else { 0 });
        match time_text(get(style), get(at), now) {
            Some(text) => say(|id, args| phrases.say_with(id, args), &text),
            None => moment.get().0,
        }
    });
    let title = move || {
        own(title).or_else(|| {
            let dated = get(style) != TimeStyle::At;
            let (date, _) = moment.get();
            (dated && !date.is_empty()).then_some(date)
        })
    };
    let instant = move || Some(moment.get().1).filter(|iso| !iso.is_empty());
    let classes = move || {
        let inline = get(inline).then_some(class::INLINE);
        classes!(time(get(style), get(end)), inline, own(class))
    };
    view! {
        <time class={classes} datetime={instant} title={title} {..custom_attribute(ATTR, text(testid))}>
            {move || Some(said.get()).filter(|said| !said.is_empty())}
        </time>
    }
}
