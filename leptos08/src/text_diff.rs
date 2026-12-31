//! TextDiff: one file's unified diff, computed from its old and new text
//! (`style/_text-diff.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::l10n::{Phrases, args, id, use_phrases};
use crate::line_diff::{Diff, Hunk, Kind, Limits, Line, diff, shown};
use crate::props::{get, own, text};
use crate::testid::ATTR;

/// The classes of a text diff's box.
pub fn text_diff() -> String {
    class::TEXT_DIFF.to_owned()
}

/// A diff and the texts it is of.
#[derive(PartialEq)]
struct Compared {
    old: Option<String>,
    new: Option<String>,
    diff: Diff,
}

/// One file's diff as unified hunks, computed from its `old` and `new` text:
/// line numbers on both sides, added and removed lines marked `+` and `-`,
/// and the unchanged lines between hunks counted rather than shown.
///
/// Binary text (holding a NUL), or text over `max_bytes` or `max_lines`, says
/// so in one line instead. The box scrolls within its height, at most
/// `--text-diff-max-height` (24rem); set `--text-diff-height` for a box that
/// keeps one height whatever the diff, or `full` for one as tall as the
/// diff.
#[component]
pub fn TextDiff(
    /// The text before the change; `None` where the file did not exist.
    #[prop(into, optional)]
    old: MaybeProp<String>,
    /// The text after the change; `None` where the file is gone.
    #[prop(into, optional)]
    new: MaybeProp<String>,
    /// Unchanged lines shown around each change.
    #[prop(into, default = 3.into())]
    context: Signal<usize>,
    /// The largest text, in bytes, that is diffed; a larger one says the diff
    /// is too large to show.
    #[prop(into, default = (1 << 20).into())]
    max_bytes: Signal<usize>,
    /// The most lines a text may have to be diffed.
    #[prop(into, default = 10_000.into())]
    max_lines: Signal<usize>,
    /// As tall as the diff, with no height of its own: for a diff inside a
    /// scroll of its own, such as a [`DiffView`](crate::DiffView)'s.
    #[prop(into, optional)]
    full: Signal<bool>,
    /// The diff's accessible name, such as the file's path.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let label = phrases.label(label, id!("sockel-text-diff-label"));
    let compared = Memo::new(move |_| {
        let (old, new) = (own(old), own(new));
        let limits = Limits {
            context: get(context),
            max_bytes: get(max_bytes),
            max_lines: get(max_lines),
        };
        let diff = diff(old.as_deref(), new.as_deref(), limits);
        Compared { old, new, diff }
    });
    let body = move || {
        let message =
            |id| view! { <p class=class::TEXT_DIFF_MESSAGE>{phrases.say(id)}</p> }.into_any();
        compared.with(|compared| match &compared.diff {
            Diff::Same => message(id!("sockel-text-diff-same")),
            Diff::Empty => message(id!("sockel-text-diff-empty")),
            Diff::Binary => message(id!("sockel-text-diff-binary")),
            Diff::TooLarge => message(id!("sockel-text-diff-too-large")),
            Diff::Changes {
                hunks,
                hidden_after,
            } => {
                let table = Rows {
                    phrases,
                    old: compared.old.as_deref().unwrap_or_default(),
                    new: compared.new.as_deref().unwrap_or_default(),
                    added: phrases.say(id!("sockel-text-diff-added")),
                    removed: phrases.say(id!("sockel-text-diff-removed")),
                    no_newline: phrases.say(id!("sockel-text-diff-no-newline")),
                };
                let rows = hunks.iter().map(|hunk| table.hunk(hunk)).collect_view();
                let after = table.gap(*hidden_after);
                view! {
                    <table class=class::TEXT_DIFF_TABLE>
                        <tbody>{rows}{after}</tbody>
                    </table>
                }
                .into_any()
            }
        })
    };
    let classes = move || classes!(text_diff(), get(full).then_some(class::FULL), own(class));
    view! {
        <div class={classes} role="region" aria-label=move || get(label) tabindex="0"
            {..custom_attribute(ATTR, text(testid))}>
            {body}
        </div>
    }
}

/// What a diff's rows are made of.
struct Rows<'a> {
    phrases: Phrases,
    old: &'a str,
    new: &'a str,
    added: String,
    removed: String,
    no_newline: String,
}

impl Rows<'_> {
    /// How many unchanged lines are left out, if any are.
    fn gap(&self, count: usize) -> impl IntoView + use<> {
        (count > 0).then(|| {
            let args = args([("count", count)]);
            let hidden = self.phrases.say_with(id!("sockel-text-diff-hidden"), &args);
            view! { <tr><td class=class::TEXT_DIFF_GAP colspan="4">{hidden}</td></tr> }
        })
    }

    fn hunk(&self, hunk: &Hunk) -> impl IntoView + use<> {
        let lines = hunk.lines.iter().map(|line| self.line(line)).collect_view();
        view! {
            {self.gap(hunk.hidden)}
            <tr><td class=class::TEXT_DIFF_HUNK colspan="4">{hunk.header()}</td></tr>
            {lines}
        }
    }

    fn line(&self, line: &Line) -> impl IntoView + use<> {
        let source = match line.kind {
            Kind::Added => self.new,
            Kind::Context | Kind::Removed => self.old,
        };
        let text = shown(source.get(line.range.clone()).unwrap_or_default());
        // Leptos writes an empty text as a space on a server.
        let text = (!text.is_empty()).then(|| text.to_owned());
        let (modifier, mark, said) = match line.kind {
            Kind::Context => (None, " ", None),
            Kind::Added => (Some(class::ADDED), "+", Some(self.added.clone())),
            Kind::Removed => (Some(class::REMOVED), "-", Some(self.removed.clone())),
        };
        let said = said.map(|said| view! { <span class=class::VISUALLY_HIDDEN>{said}</span> });
        let note = (!line.newline).then(|| {
            view! {
                <tr class=class::TEXT_DIFF_NOTE>
                    <td class=class::TEXT_DIFF_NUM colspan="3"></td>
                    <td class=class::TEXT_DIFF_TEXT>{format!("\\ {}", self.no_newline)}</td>
                </tr>
            }
        });
        view! {
            <tr class=classes!(class::TEXT_DIFF_LINE, modifier)>
                <td class=class::TEXT_DIFF_NUM>{line.old.map(|n| n.to_string())}</td>
                <td class=class::TEXT_DIFF_NUM>{line.new.map(|n| n.to_string())}</td>
                <td class=class::TEXT_DIFF_MARK>
                    <span aria-hidden="true">{mark}</span>
                    {said}
                </td>
                <td class=class::TEXT_DIFF_TEXT>{text}</td>
            </tr>
            {note}
        }
    }
}
