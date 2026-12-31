//! PropertyList, PropertyRow and InlineEdit: an entity's fields as label and
//! value rows, each value edited where it stands (`style/_property-list.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::{Event, KeyboardEvent};
use leptos::prelude::*;
use web_sys::{HtmlElement, HtmlInputElement, HtmlTextAreaElement};

use crate::edit_keys::{EditKey, edit_key};
use crate::l10n::{Phrases, args, id, use_phrases};
use crate::local::after_render;
use crate::props::{get, is, own, text};
use crate::testid::ATTR;
use crate::{Button, ButtonSize, ButtonVariant, ElementRef, class};

/// A property list's classes: `property-list`, `boxed` when its fields show
/// their boxes at rest.
pub fn property_list(boxed: bool) -> String {
    classes!(class::PROPERTY_LIST, boxed.then_some(class::BOXED))
}

/// Label and value rows (`<dl>`): the labels in a column
/// `--property-label-width` wide (`--property-label-phone-width` on a
/// phone), each value beside its label at least a control's height, so a
/// row keeps its height whether its value is read or edited.
#[component]
pub fn PropertyList(
    /// What the list describes, for assistive technology.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Fields in the values show their boxes at rest; by default a box
    /// shows only under the pointer or with focus, so the rows read as
    /// text.
    #[prop(into, optional)]
    boxed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// Its [`PropertyRow`]s.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <dl class=move || classes!(property_list(get(boxed)), own(class)) aria-label=text(label)
            {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
        </dl>
    }
}

/// A property row's classes: `property-row`, `stacked` with the label
/// above the value.
pub fn property_row(stacked: bool) -> String {
    classes!(class::PROPERTY_ROW, stacked.then_some(class::STACKED))
}

/// One label and its value in a [`PropertyList`].
#[component]
pub fn PropertyRow(
    /// The property's name.
    #[prop(into)]
    label: Signal<String>,
    /// A line under the value (what it means, why it cannot change).
    #[prop(into, optional)]
    hint: MaybeProp<String>,
    /// The label above the value, across the row (a description).
    #[prop(into, optional)]
    stacked: Signal<bool>,
    /// The label's id, for a control that names itself by it
    /// (`aria-labelledby`).
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The value: text, a mark, an [`InlineEdit`], or a `Picker` or `Select`
    /// with `fill`, which commit on a pick.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let hint =
        move || own(hint).map(|hint| view! { <span class=class::PROPERTY_HINT>{hint}</span> });
    view! {
        <div class=move || classes!(property_row(get(stacked)), own(class)) {..custom_attribute(ATTR, text(testid))}>
            <dt class=class::PROPERTY_LABEL id=text(id)>{move || get(label)}</dt>
            <dd class=class::PROPERTY_VALUE>{children.map(|children| children())}{hint}</dd>
        </div>
    }
}

class_options! {
    /// An [`InlineEdit`]'s face's classes, for markup that is not one: the
    /// input's box (so reading and editing are one box), `inline-edit`, `empty`
    /// with no value, `multiline` for long text, and `busy`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct InlineEditField {
        pub empty: bool,
        pub multiline: bool,
        pub busy: bool,
    }
}

impl InlineEditField {
    pub fn classes(&self) -> String {
        classes!(
            class::INPUT,
            class::INLINE_EDIT,
            self.empty.then_some(class::EMPTY),
            self.multiline.then_some(class::MULTILINE),
            self.busy.then_some(class::BUSY)
        )
    }
}

/// The text of the field an event is from.
fn typed(e: &Event) -> Option<String> {
    use wasm_bindgen::JsCast;

    let target = e.target()?;
    if let Some(input) = target.dyn_ref::<HtmlInputElement>() {
        return Some(input.value());
    }
    target
        .dyn_ref::<HtmlTextAreaElement>()
        .map(HtmlTextAreaElement::value)
}

/// A value read as text that becomes its field where it stands: activate
/// it (a click, Enter or Space) and its text is selected in a field of the
/// same box; Enter or a blur commits, Escape cancels, and focus returns to
/// it. Long text (`multiline`) opens a textarea with Save and Cancel.
#[component]
pub fn InlineEdit(
    #[prop(into)] value: Signal<String>,
    /// Drawn in place of `value` while not editing (the value rendered as
    /// markdown, say); editing still edits the raw `value`. Inline content
    /// only: the face is a button. Not drawn with no value, where the
    /// placeholder is.
    #[prop(into, optional)]
    display: MaybeProp<ViewFn>,
    /// Told the new text when an edit commits with a change; not told of an
    /// edit that changed nothing or was cancelled.
    #[prop(into)]
    on_commit: Callback<String>,
    /// The property's name: the field's accessible name, and the face's
    /// with its value.
    #[prop(into)]
    label: Signal<String>,
    /// Shown, muted, with no value; the catalog's when unset.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// Long text: a textarea where Enter is a newline, with Save
    /// (Ctrl or Cmd+Enter) and Cancel (Escape); a blur leaves it open.
    #[prop(optional)]
    multiline: bool,
    /// Told when editing starts and ends (an app pushing a shortcut layer).
    #[prop(into, optional)]
    on_editing: Option<Callback<bool>>,
    /// Told the field's text as it is typed while editing (an app keeping
    /// unsaved text); not told when editing starts or ends.
    #[prop(into, optional)]
    on_input: Option<Callback<String>>,
    /// The text an edit starts from in place of `value` (an unsaved edit
    /// kept from before); `value` is still what is shown while not editing.
    /// Setting it does not start an edit, and committing it unchanged
    /// commits it when it differs from `value`.
    #[prop(into, optional)]
    draft: MaybeProp<String>,
    #[prop(into, optional)] maxlength: MaybeProp<u32>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// While a commit is saved: the face shows the new value as `busy`.
    #[prop(into, optional)]
    busy: Signal<bool>,
    #[prop(into, optional)] save_label: MaybeProp<String>,
    #[prop(into, optional)] cancel_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let save_label = phrases.label(save_label, id!("sockel-inline-edit-save"));
    let cancel_label = phrases.label(cancel_label, id!("sockel-inline-edit-cancel"));
    let placeholder = phrases.label(placeholder, id!("sockel-inline-edit-none"));
    let editing = RwSignal::new(false);
    let edited = StoredValue::new(String::new());
    // Whether the open edit is still to end: Enter then the field's blur
    // end it once.
    let open = StoredValue::new(false);
    let refocus = StoredValue::new(false);
    let field = ElementRef::new();
    let face = ElementRef::new();
    let take = |flag: StoredValue<bool>| flag.try_update_value(std::mem::take) == Some(true);
    let tell = move |on: bool| {
        if let Some(on_editing) = on_editing {
            on_editing.try_run(on);
        }
    };
    // Removed while editing, the edit ends all the same.
    on_cleanup(move || {
        if take(open) {
            tell(false);
        }
    });

    Effect::new(move |_| {
        let on = editing.get();
        after_render(move || {
            if on {
                if let Some(input) = untrack(|| field.cast::<HtmlInputElement>()) {
                    _ = input.focus();
                    input.select();
                } else if let Some(area) = untrack(|| field.cast::<HtmlTextAreaElement>()) {
                    _ = area.focus();
                    area.select();
                }
            } else if take(refocus)
                && let Some(face) = untrack(|| face.cast::<HtmlElement>())
            {
                _ = face.focus();
            }
        });
    });

    let end = move |commit: bool, back: bool| {
        if !take(open) {
            return;
        }
        let text = edited.try_get_value().unwrap_or_default();
        refocus.try_set_value(back);
        editing.try_set(false);
        tell(false);
        if commit && value.try_get_untracked().is_some_and(|value| value != text) {
            on_commit.try_run(text);
        }
    };
    let start = move |_| {
        let off = untrack(|| get(disabled) || get(busy));
        if off || open.try_get_value() != Some(false) {
            return;
        }
        edited.try_set_value(untrack(|| own(draft).unwrap_or_else(|| get(value))));
        open.try_set_value(true);
        editing.try_set(true);
        tell(true);
    };
    let keydown = move |e: KeyboardEvent| {
        let held = e.ctrl_key() || e.meta_key();
        match edit_key(&e.key(), multiline, held, e.is_composing()) {
            EditKey::Commit => {
                e.prevent_default();
                end(true, true);
            }
            EditKey::Cancel => {
                // Escape closes the edit, not the dialog around it.
                e.prevent_default();
                e.stop_propagation();
                end(false, true);
            }
            EditKey::Type => {}
        }
    };
    let input = move |e: Event| {
        if let Some(text) = typed(&e) {
            edited.try_set_value(text.clone());
            if let Some(on_input) = on_input {
                on_input.try_run(text);
            }
        }
    };
    let longest = move || own(maxlength).map(|n| n.to_string());

    let area = move || {
        let written = edited.try_get_value().unwrap_or_default();
        let rows = written.lines().count().saturating_add(1).clamp(3, 12);
        view! {
            <div class=move || classes!(class::INLINE_EDIT_EDITOR, own(class))
                {..custom_attribute(ATTR, text(testid))}>
                <textarea node_ref=field class=class::TEXTAREA aria-label=move || get(label)
                    prop:value=written rows=rows.to_string() maxlength={longest}
                    on:keydown={keydown} on:input={input}></textarea>
                <div class=class::INLINE_EDIT_ACTIONS>
                    <Button size=ButtonSize::Small on_click=move |_| end(false, true)>
                        {move || get(cancel_label)}
                    </Button>
                    <Button size=ButtonSize::Small variant=ButtonVariant::Primary
                        on_click=move |_| end(true, true)>
                        {move || get(save_label)}
                    </Button>
                </div>
            </div>
        }
    };
    let line = move || {
        let written = edited.try_get_value().unwrap_or_default();
        view! {
            <input node_ref=field type="text"
                class=move || classes!(class::INPUT, class::INLINE_EDIT_FIELD, own(class))
                aria-label=move || get(label) value=written.clone() prop:value=written
                maxlength={longest} on:keydown={keydown} on:input={input}
                on:blur=move |_| end(true, false)
                {..custom_attribute(ATTR, text(testid))} />
        }
    };

    let empty = Memo::new(move |_| get(value).is_empty());
    let shown = Memo::new(move |_| {
        let value = get(value);
        if value.is_empty() {
            get(placeholder)
        } else {
            value
        }
    });
    let name = move || edit_name(phrases, label, shown);
    let title = move || {
        let label = get(label);
        phrases.say_with(
            id!("sockel-inline-edit-edit"),
            &args([("label", label.as_str())]),
        )
    };
    let content = move || match own(display).filter(|_| !empty.get()) {
        Some(display) => display.run(),
        None => shown.get().into_any(),
    };
    let classes = move || {
        let (busy, class) = (get(busy), own(class));
        let options = InlineEditField::default()
            .empty(empty.get())
            .multiline(multiline)
            .busy(busy);
        classes!(options.classes(), class)
    };
    let read = move || {
        view! {
            <button node_ref=face type="button" class={classes} aria-label={name} title={title}
                disabled=is(disabled) aria-busy=move || get(busy).then_some("true")
                on:click={start} {..custom_attribute(ATTR, text(testid))}>
                <span class=class::INLINE_EDIT_TEXT>{content}</span>
            </button>
        }
    };
    move || match (editing.get(), multiline) {
        (false, _) => read().into_any(),
        (true, true) => area().into_any(),
        (true, false) => line().into_any(),
    }
}

/// The accessible name of a value that can be edited: both what it is and
/// what it says, read in this order as `shown` may follow the same change.
fn edit_name(phrases: Phrases, label: Signal<String>, shown: Memo<String>) -> String {
    let (label, shown) = (get(label), shown.get());
    let pairs = [("label", label.as_str()), ("value", shown.as_str())];
    phrases.say_with(id!("sockel-inline-edit-name"), &args(pairs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watched::Watched;

    #[test]
    fn the_name_follows_a_label_from_the_values_record() {
        let owner = Owner::new();
        owner.set();
        let record = RwSignal::new(("Host", "left"));
        let record = (record, Memo::new(move |_| record.get()));
        let label = Signal::derive(move || record.1.get().0.to_owned());
        let shown = Memo::new(move |_| record.1.get().1.to_owned());
        let phrases = use_phrases();
        let mut name = Watched::new(|| edit_name(phrases, label, shown));
        assert!(name.shown().contains("Host"));
        record.0.set(("Port", "left"));
        assert!(name.shown().contains("Port"));
    }
}
