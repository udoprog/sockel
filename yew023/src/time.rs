//! Time: a moment said relative to now ("3m ago", "43m left") or as a date,
//! in a box of a fixed width that redraws only itself, and only when its
//! text changes (`style/_time.scss`).
//!
//! Every [`Time`] on the page shares one clock: each asks to be woken at the
//! instant its own text next changes, and a single `setTimeout` is kept
//! pointed at the earliest of them. A label reading "2h ago" is woken once an
//! hour, and a page full of them holds one timer.

use yew::prelude::*;

use crate::class;
use crate::clock::{TimeStyle, Wake, local, now_seconds, say, time_next, time_text};
use crate::l10n::{Say, use_translator};
use crate::testid::with_testid;

/// Redraws the calling component at `due` (seconds since the epoch), or
/// never for `None`, on the clock every [`Time`] shares. Woken, the
/// component reads the time again and asks for its next instant.
#[hook]
pub fn use_wake_at(due: Option<i64>) {
    let woken = use_state(|| 0u64);
    use_effect_with((due, *woken), move |&(due, count)| {
        let wake = due.map(|due| Wake::at(due, move || woken.set(count.wrapping_add(1))));
        move || drop(wake)
    });
}

/// A time's classes: `time`, `short` for a span with no words around it
/// ([`TimeStyle::Since`], [`TimeStyle::Until`]), `wide` for a date, `end`
/// when its text keeps to the box's end.
pub fn time(style: TimeStyle, end: bool) -> Classes {
    classes!(
        class::TIME,
        matches!(style, TimeStyle::Since | TimeStyle::Until).then_some(class::SHORT),
        (style == TimeStyle::At).then_some(class::WIDE),
        end.then_some(class::END)
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct TimeProps {
    /// The moment, in seconds since the epoch.
    pub at: i64,
    #[prop_or_default]
    pub style: TimeStyle,
    /// The time it is now, in seconds since the epoch; the browser's clock
    /// when `None`. Given, it is not woken: the owner redraws it.
    #[prop_or_default]
    pub now: Option<i64>,
    /// The text keeps to the box's end (a column of times, right-aligned).
    #[prop_or_default]
    pub end: bool,
    /// No fixed box: the text flows in the running text around it, so a
    /// short span leaves no gap mid-phrase (prose, not a column).
    #[prop_or_default]
    pub inline: bool,
    /// The native tooltip; the moment's local date and time when `None`
    /// (for every style but [`TimeStyle::At`]).
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// A `<time>` of a fixed width (`--time-width`, `--time-short-width`,
/// `--time-wide-width`) in figures of one width, so neither its ticking nor
/// its unit changing moves what is beside it. It redraws itself, and nothing
/// else, at the instant its text next changes.
#[function_component]
pub fn Time(props: &TimeProps) -> Html {
    let phrases = use_translator();
    let now = props.now.unwrap_or_else(now_seconds);
    let next = match props.now {
        Some(_) => None,
        None => time_next(props.style, props.at, now),
    };
    use_wake_at(next);

    let (date, iso) = local(props.at);
    let text = match time_text(props.style, props.at, now) {
        Some(text) => say(|id, args| phrases.say_with(id, args), &text),
        None => date.clone(),
    };
    let title = props.title.clone().or_else(|| {
        (props.style != TimeStyle::At && !date.is_empty()).then(|| AttrValue::from(date))
    });

    with_testid(
        html! {
            <time class={classes!(time(props.style, props.end), props.inline.then_some(class::INLINE), props.class.clone())}
                datetime={(!iso.is_empty()).then_some(iso)} {title}>
                { text }
            </time>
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

    /// Fluent isolates placeables; the words without the marks.
    fn plain(text: String) -> String {
        text.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn a_time_names_its_style_and_end() {
        assert_eq!(names(time(TimeStyle::Ago, false)), [class::TIME]);
        assert_eq!(
            names(time(TimeStyle::Until, true)),
            [class::TIME, class::SHORT, class::END]
        );
        assert_eq!(
            names(time(TimeStyle::At, false)),
            [class::TIME, class::WIDE]
        );
    }

    #[test]
    fn a_given_now_renders_without_the_clock() {
        #[function_component]
        fn Shown() -> Html {
            html! { <Time at={0} now={Some(90)} class={class::SMALL} /> }
        }
        let html = futures::executor::block_on(yew::LocalServerRenderer::<Shown>::new().render());
        assert!(
            html.contains(&format!("class=\"{} {}\"", class::TIME, class::SMALL)),
            "{html}"
        );
        assert!(plain(html).contains(">1m ago<"));
    }

    #[test]
    fn an_inline_time_drops_its_box() {
        #[function_component]
        fn Shown() -> Html {
            html! {
                <>
                    <Time at={0} now={Some(90)} style={TimeStyle::Since} inline=true />
                    <Time at={0} now={Some(90)} style={TimeStyle::Since} />
                </>
            }
        }
        let html = futures::executor::block_on(yew::LocalServerRenderer::<Shown>::new().render());
        let inline = format!(
            "class=\"{} {} {}\"",
            class::TIME,
            class::SHORT,
            class::INLINE
        );
        let boxed = format!("class=\"{} {}\"", class::TIME, class::SHORT);
        assert_eq!(html.matches(&inline).count(), 1, "{html}");
        assert_eq!(html.matches(&boxed).count(), 1, "{html}");
    }
}
