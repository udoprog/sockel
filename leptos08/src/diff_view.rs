//! DiffView: a list of changed paths, each with its kind and its text diff
//! (`style/_diff-view.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::badge::Badge;
use crate::changes::{Change, change_keys};
use crate::class;
use crate::l10n::{Phrases, id, use_phrases};
use crate::layout::{Cluster, Gap, Stack};
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::text_diff::TextDiff;

/// The classes of a diff view's box.
pub fn diff_view() -> String {
    class::DIFF_VIEW.to_owned()
}

/// Changed paths, one entry each: a badge of how it changed, its path (and
/// where it came from, for a rename), what changed besides its text, and its
/// [`TextDiff`] where it has text. Every entry is shown; none is folded away.
///
/// The box scrolls within its height, at most `--diff-view-max-height`
/// (32rem); set `--diff-view-height` for one that keeps its height however
/// many changes there are. Each diff inside grows to its full length, so
/// there is one scroll. Entries are keyed by path, so the browser keeps the
/// entry in view where it is when those above it change.
#[component]
pub fn DiffView(
    /// The changes, in the order shown.
    #[prop(into)]
    changes: Signal<Vec<Change>>,
    /// Unchanged lines shown around each change in a text diff.
    #[prop(into, default = 3.into())]
    context: Signal<usize>,
    /// What it says with no changes; "No staged changes" unless set.
    #[prop(into, optional)]
    empty: MaybeProp<String>,
    /// The list's accessible name.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let label = phrases.label(label, id!("sockel-diff-view-label"));
    let empty = phrases.label(empty, id!("sockel-diff-view-none"));
    let entries = Memo::new(move |_| {
        let keyed = changes.try_with(|changes| {
            let keys = change_keys(changes).into_iter();
            keys.zip(changes.iter().cloned()).collect::<Vec<_>>()
        });
        keyed.unwrap_or_default()
    });
    let none = Memo::new(move |_| entries.with(Vec::is_empty));
    let keys = move || {
        let keys = |entries: &Vec<(String, Change)>| {
            let keys = entries.iter().map(|(key, _)| key.clone());
            keys.collect::<Vec<_>>()
        };
        entries.with(keys)
    };
    let row = move |key: String| {
        // Its last one while the row of a change that is gone goes too.
        let change = Memo::new(move |before: Option<&Option<Change>>| {
            let found = entries.with(|entries| {
                let found = entries.iter().find(|(k, _)| *k == key);
                found.map(|(_, change)| change.clone())
            });
            found.or_else(|| before.cloned().flatten())
        });
        entry(change, context, phrases)
    };
    let body = move || {
        if none.get() {
            view! { <p class=class::DIFF_VIEW_EMPTY>{move || get(empty)}</p> }.into_any()
        } else {
            view! {
                <Stack tag="ul" gap=Gap::Loose>
                    <For each={keys} key=String::clone children={row} />
                </Stack>
            }
            .into_any()
        }
    };
    view! {
        <div class=move || classes!(diff_view(), own(class)) role="region"
            aria-label=move || get(label) tabindex="0" {..custom_attribute(ATTR, text(testid))}>
            {body}
        </div>
    }
}

fn entry(change: Memo<Option<Change>>, context: Signal<usize>, phrases: Phrases) -> impl IntoView {
    let kind = Memo::new(move |_| change.with(|change| change.as_ref().map(|c| c.kind)));
    let tone = Signal::derive(move || kind.get().map(|kind| kind.tone()).unwrap_or_default());
    let path = move || {
        change.with(|change| {
            let change = change.as_ref()?;
            Some(match &change.from {
                Some(from) => format!("{from} → {}", change.path),
                None => change.path.clone(),
            })
        })
    };
    let details = move || {
        let details = change.with(|change| change.as_ref().map(|c| c.details.clone()));
        let details = details.unwrap_or_default().into_iter();
        let details = details.map(|(old, new)| {
            view! { <p class=class::DIFF_VIEW_DETAIL>{format!("{old} → {new}")}</p> }
        });
        details.collect_view()
    };
    let part = move |read: fn(&Change) -> Option<String>| {
        MaybeProp::derive(move || change.with(|change| read(change.as_ref()?)))
    };
    let has_text =
        Memo::new(move |_| change.with(|change| change.as_ref().is_some_and(Change::has_text)));
    let diff = move || {
        has_text.get().then(|| {
            view! {
                <TextDiff old=part(|c| c.old.clone()) new=part(|c| c.new.clone()) context
                    label=part(|c| Some(c.path.clone())) full=true />
            }
        })
    };
    view! {
        <Stack tag="li" gap=Gap::Tight flush=true class=class::DIFF_VIEW_ENTRY>
            <Cluster gap=Gap::Tight lines=true>
                <Badge tone>{move || kind.get().map(|kind| phrases.say(kind.phrase()))}</Badge>
                <span class=class::DIFF_VIEW_PATH>{path}</span>
            </Cluster>
            {details}
            {diff}
        </Stack>
    }
}
