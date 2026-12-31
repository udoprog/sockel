//! Pager (`style/_pager.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::l10n::{args, id, use_phrases};
use crate::pager_slots::{Slot, pager_slots};
use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{ElementRef, Glyph, Icon, class};

pub use crate::pager_slots::page_count;

/// What a summary pager says in place of its numbers: which items the page
/// shows ("1–50 of 312") over where it stands ("Page 1 of 7"), in the
/// app's words.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PagerSummary {
    pub shown: String,
    pub position: String,
}

impl PagerSummary {
    #[must_use]
    pub fn new(shown: impl Into<String>, position: impl Into<String>) -> Self {
        Self {
            shown: shown.into(),
            position: position.into(),
        }
    }
}

/// The numbers of a summary pager whose words come from the catalog:
/// `total` items, `size` to a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PagerCounts {
    pub total: usize,
    pub size: usize,
}

impl PagerCounts {
    #[must_use]
    pub fn new(total: usize, size: usize) -> Self {
        Self { total, size }
    }
}

class_options! {
    /// A [`Pager`]'s classes, for markup that is not one: `pager`, `disabled`
    /// and `busy`, then `summary` for one with a summary or counts, else
    /// `ranged` for one with a range.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct PagerBox {
        pub disabled: bool,
        pub busy: bool,
        pub summary: bool,
        pub range: bool,
    }
}

impl PagerBox {
    pub fn classes(&self) -> String {
        classes!(
            class::PAGER,
            self.disabled.then_some(class::DISABLED),
            self.busy.then_some(class::BUSY),
            self.summary.then_some(class::SUMMARY),
            (!self.summary && self.range).then_some(class::RANGED)
        )
    }
}

/// A pager button's classes: `pager-button`, and `pager-edge` for the first
/// and last page, which a phone hides.
pub fn pager_button(edge: bool) -> String {
    classes!(class::PAGER_BUTTON, edge.then_some(class::PAGER_EDGE))
}

/// Page buttons with a fixed number of slots: first, previous, numbers with
/// gaps, next and last. The numbered slots are always the same count and
/// each as wide as the widest page number, so the pager keeps its width from
/// the first page to the last. The current page is marked by `aria-current`,
/// its colour and background, never its weight.
#[component]
pub fn Pager(
    /// The current page, counted from 0.
    #[prop(into)]
    page: Signal<usize>,
    /// How many pages there are.
    #[prop(into)]
    pages: Signal<usize>,
    /// Called with the page asked for, counted from 0.
    #[prop(into)]
    on_page: Callback<usize>,
    /// How many numbered slots there are at most (5 or more).
    #[prop(into, default = 7.into())]
    slots: Signal<usize>,
    /// First and last page buttons, hidden on a phone.
    #[prop(into, default = true.into())]
    edges: Signal<bool>,
    /// The previous and next page buttons below the phone breakpoint;
    /// `false` hides them there (`DESKTOP_ONLY`, from `_utilities.scss`).
    #[prop(into, default = true.into())]
    phone_steps: Signal<bool>,
    /// Gives every button a `title`, its accessible name, as a tooltip.
    #[prop(into, optional)]
    titles: Signal<bool>,
    /// What the navigation is for (`aria-label` of the `nav`).
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] first_label: MaybeProp<String>,
    #[prop(into, optional)] previous_label: MaybeProp<String>,
    #[prop(into, optional)] next_label: MaybeProp<String>,
    #[prop(into, optional)] last_label: MaybeProp<String>,
    /// The accessible name of a numbered button, with the page's number
    /// appended ("Page 3"); else the catalog's.
    #[prop(into, optional)]
    page_label: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Loading the page: the buttons keep their room and ignore presses.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// Instead of the numbers and the first and last page: what the page
    /// shows and where it stands (a polite live region), then the previous
    /// and next page only (`SUMMARY`).
    #[prop(into, optional)]
    summary: MaybeProp<PagerSummary>,
    /// A summary pager in the catalog's words ("51–100 of 312", "Page 2 of
    /// 7"), from the counts and `page`; `summary` wins when both are given.
    #[prop(into, optional)]
    counts: MaybeProp<PagerCounts>,
    /// The `nav` element, for an app that scrolls to what it pages.
    #[prop(into, optional)]
    nav_ref: ElementRef,
    /// Which items the page shows ("1–25 of 80"), at the row's start, the
    /// buttons at its end (`RANGED`); the row wraps in a narrow container.
    #[prop(into, optional)]
    range: MaybeProp<String>,
    /// Instead of the numbers and the first and last page: "3 / 35" between
    /// previous and next, for a menu or drop-down too narrow for a row of
    /// numbers. The value is the accessible name of that text ("Page 3 of
    /// 35"), in the app's words.
    #[prop(into, optional)]
    compact: MaybeProp<String>,
    /// Makes the number of each page but the current a drop target: called
    /// with the page, counted from 0, it gives the value of the button's
    /// `data-sort-page` attribute, for the list being reordered by dragging
    /// to read where a row was let go.
    #[prop(into, optional)]
    drop_page: Option<Callback<usize, String>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let nav_label = phrases.label(label, id!("sockel-pager-pages"));
    let first_label = phrases.label(first_label, id!("sockel-pager-first"));
    let previous_label = phrases.label(previous_label, id!("sockel-pager-previous"));
    let next_label = phrases.label(next_label, id!("sockel-pager-next"));
    let last_label = phrases.label(last_label, id!("sockel-pager-last"));
    let page_label = move |n: usize| match own(page_label) {
        Some(given) => format!("{given} {n}"),
        None => phrases.say_with(id!("sockel-pager-page"), &args([("page", n)])),
    };

    let count = Memo::new(move |_| get(pages).max(1));
    let last = move || count.get().saturating_sub(1);
    let at = Memo::new(move |_| get(page).min(last()));
    let summarized = Memo::new(move |_| own(summary).is_some() || own(counts).is_some());
    let compacted = Memo::new(move |_| own(compact).is_some());
    let words = Memo::new(move |_| {
        if let Some(summary) = own(summary) {
            return Some(summary);
        }
        let PagerCounts { total, size } = own(counts)?;
        let size = size.max(1);
        let page = get(page).min(page_count(total, size).saturating_sub(1));
        let start = page.saturating_mul(size).saturating_add(1).min(total);
        let end = page.saturating_add(1).saturating_mul(size).min(total);
        let position = [("page", at.get().saturating_add(1)), ("pages", count.get())];
        Some(PagerSummary::new(
            phrases.say_with(
                id!("sockel-pager-counts-shown"),
                &args([("start", start), ("end", end), ("total", total)]),
            ),
            phrases.say_with(id!("sockel-pager-counts-position"), &args(position)),
        ))
    });

    let go = move |to: usize| {
        if !untrack(|| get(busy)) {
            on_page.try_run(to);
        }
    };
    let waits = move || get(busy).then_some("true");
    let step = move |label: Signal<String>, forward: bool, edge: bool| {
        let off = move || {
            let last = last();
            let at = at.get();
            if forward { at >= last } else { at == 0 }
        };
        let to = move || match (forward, edge) {
            (false, true) => 0,
            (true, true) => last(),
            (false, false) => at.get().saturating_sub(1),
            (true, false) => at.get().saturating_add(1).min(last()),
        };
        let hidden = move || (!edge && !get(phone_steps)).then_some(class::DESKTOP_ONLY);
        view! {
            <button type="button" class=move || classes!(pager_button(edge), hidden())
                aria-label=move || get(label) title=move || get(titles).then(|| get(label))
                disabled=move || get(disabled) || off() aria-disabled={waits}
                on:click=move |_| go(untrack(to))>
                <span class=classes!(class::PAGER_MARK, (!forward).then_some(class::PAGER_FLIP))
                    aria-hidden="true">
                    <Icon glyph=Glyph::ChevronRight />
                    {edge.then(|| view! {
                        <Icon glyph=Glyph::ChevronRight class=class::PAGER_ECHO />
                    })}
                </span>
            </button>
        }
    };
    let number = move |n: usize| {
        let current = move || at.get() == n;
        let name = move || page_label(n.saturating_add(1));
        let target = move || drop_page.filter(|_| !current())?.try_run(n);
        view! {
            <button type="button" class=class::PAGER_BUTTON title=move || get(titles).then(name)
                aria-label={name} aria-current=move || current().then_some("page")
                disabled=is(disabled) aria-disabled={waits}
                on:click=move |_| if !untrack(current) { go(n) }
                {..custom_attribute("data-sort-page", target)}>
                {n.saturating_add(1)}
            </button>
        }
    };
    let slots = Memo::new(move |_| pager_slots(count.get(), at.get(), get(slots)));
    let numbers = move || {
        let slots = slots.get().into_iter();
        let slots = slots.map(|slot| match slot {
            Slot::Gap => {
                view! { <span class=class::PAGER_GAP aria-hidden="true">"…"</span> }.into_any()
            }
            Slot::Page(n) => number(n).into_any(),
        });
        slots.collect_view()
    };
    let middle = move || {
        if !compacted.get() {
            return numbers.into_any();
        }
        view! {
            <span class=class::PAGER_AT aria-label=text(compact)>
                {move || {
                    let count = count.get();
                    format!("{} / {count}", at.get().saturating_add(1))
                }}
            </span>
        }
        .into_any()
    };
    let edged = Memo::new(move |_| get(edges) && !compacted.get());
    let buttons = move || {
        view! {
            {move || edged.get().then(|| step(first_label, false, true))}
            {step(previous_label, false, false)}
            {middle}
            {step(next_label, true, false)}
            {move || edged.get().then(|| step(last_label, true, true))}
        }
    };
    let ranged = Memo::new(move |_| own(range).is_some());
    let said = move |part: fn(PagerSummary) -> String| move || words.get().map(part);
    let content = move || {
        if summarized.get() {
            return view! {
                <span class=class::PAGER_STATUS aria-live="polite">
                    <span class=class::PAGER_SHOWN>{said(|words| words.shown)}</span>
                    <span class=class::PAGER_POSITION>{said(|words| words.position)}</span>
                </span>
                <span class=class::PAGER_STEPS>
                    {step(previous_label, false, false)}
                    {step(next_label, true, false)}
                </span>
            }
            .into_any();
        }
        if !ranged.get() {
            return buttons().into_any();
        }
        view! {
            <span class=class::PAGER_RANGE>{text(range)}</span>
            <span class=class::PAGER_GROUP>{buttons()}</span>
        }
        .into_any()
    };
    let classes = move || {
        let class = own(class);
        let pager = PagerBox::default()
            .disabled(get(disabled))
            .busy(get(busy))
            .summary(summarized.get())
            .range(ranged.get());
        classes!(pager.classes(), class)
    };
    // As wide as the widest page number; a summary's two as a page button.
    let chars = move || {
        let chars = if summarized.get() {
            1
        } else {
            count.get().to_string().len()
        };
        format!("--pager-chars: {chars}")
    };
    view! {
        <nav node_ref=nav_ref class={classes} aria-label=move || get(nav_label) aria-busy={waits}
            style={chars} {..custom_attribute(ATTR, text(testid))}>
            {content}
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_are_modifiers() {
        assert_eq!(PagerBox::default().classes(), class::PAGER);
        let ranged = PagerBox::default().disabled(true).busy(true).range(true);
        assert_eq!(
            ranged.classes(),
            [class::PAGER, class::DISABLED, class::BUSY, class::RANGED].join(" ")
        );
        assert_eq!(
            PagerBox::default().summary(true).range(true).classes(),
            [class::PAGER, class::SUMMARY].join(" ")
        );
        assert_eq!(
            pager_button(true),
            [class::PAGER_BUTTON, class::PAGER_EDGE].join(" ")
        );
    }
}
