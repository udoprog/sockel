//! TextInput, Textarea, SearchField and InputGroup (`style/_inputs.scss`).

use crate::l10n::id;
use crate::l10n::label;
use crate::l10n::use_translator;
use crate::testid::with_testid;
use crate::{Glyph, Icon, class, use_field};
use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;

/// An input's height: `--control-height`, `--control-height-small` or
/// `--touch-height`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum InputSize {
    #[default]
    Regular,
    Small,
    Touch,
}

/// The `type` of a [`TextInput`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum InputKind {
    #[default]
    Text,
    Email,
    Url,
    Tel,
    /// A number (`type="number"`); for digits without a spinner, `Text`
    /// with `inputmode="numeric"`.
    Number,
    /// A local date and time (`type="datetime-local"`).
    DateTime,
}

impl InputKind {
    fn attr(self) -> &'static str {
        match self {
            InputKind::Text => "text",
            InputKind::Email => "email",
            InputKind::Url => "url",
            InputKind::Tel => "tel",
            InputKind::Number => "number",
            InputKind::DateTime => "datetime-local",
        }
    }
}

pub(crate) fn size_class(size: InputSize) -> Option<&'static str> {
    match size {
        InputSize::Regular => None,
        InputSize::Small => Some(class::SMALL),
        InputSize::Touch => Some(class::TOUCH),
    }
}

fn input_classes(size: InputSize, invalid: bool, busy: bool) -> Classes {
    classes!(
        class::INPUT,
        size_class(size),
        invalid.then_some(class::INVALID),
        busy.then_some(class::BUSY)
    )
}

/// Whether a field shows neither text nor placeholder.
pub(crate) fn shows_nothing(value: &str, placeholder: Option<&str>) -> bool {
    value.is_empty() && placeholder.is_none_or(str::is_empty)
}

/// A quiet field's classes, one that shows nothing marked.
pub(crate) fn quiet_classes(quiet: bool, empty: bool) -> Classes {
    classes!(
        quiet.then_some(class::QUIET),
        (quiet && empty).then_some(class::EMPTY)
    )
}

class_options! {
    /// The box around an input and its marks (`input-box`), for markup of
    /// one's own: `InputBox::default().invalid(true).classes()`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct InputBox {
        pub size: InputSize,
        pub invalid: bool,
        pub disabled: bool,
        pub busy: bool,
    }
}

impl InputBox {
    pub fn classes(&self) -> Classes {
        classes!(
            class::INPUT_BOX,
            size_class(self.size),
            self.invalid.then_some(class::INVALID),
            self.disabled.then_some(class::DISABLED),
            self.busy.then_some(class::BUSY)
        )
    }
}

class_options! {
    /// A native `<select>` styled as an input; `fill` takes its container's
    /// width (otherwise as wide as its widest option).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct NativeSelect {
        pub size: InputSize,
        pub invalid: bool,
        pub fill: bool,
    }
}

impl NativeSelect {
    pub fn classes(&self) -> Classes {
        classes!(
            input_classes(self.size, self.invalid, false),
            class::NATIVE_SELECT,
            self.fill.then_some(class::FILL)
        )
    }
}

/// The classes of each member of an [`InputGroup`], in order, for the
/// member's `class`. `detached[i]` starts a new run of joined members after
/// a gap (the flag of the first member means nothing). In a run the first
/// member squares its end corners, the last its start corners, and those
/// between all of them; a member alone in its run is a whole control.
pub fn group_classes(detached: &[bool]) -> Vec<Classes> {
    let len = detached.len();
    let detached_at = |i: usize| detached.get(i).copied().unwrap_or(true);
    (0..len)
        .map(|i| {
            let first = i == 0 || detached_at(i);
            let last = detached_at(i.saturating_add(1));
            let position = match (first, last) {
                (true, true) => None,
                (true, false) => Some(class::GROUP_FIRST),
                (false, true) => Some(class::GROUP_LAST),
                (false, false) => Some(class::GROUP_MIDDLE),
            };
            classes!(
                position,
                (i > 0 && detached_at(i)).then_some(class::GROUP_DETACHED)
            )
        })
        .collect()
}

#[derive(Properties, Default, PartialEq)]
pub struct InputGroupProps {
    #[prop_or_default]
    pub class: Classes,
    /// The members, each with the classes [`group_classes`] gives it.
    #[prop_or_default]
    pub children: Html,
}

/// Controls joined in a row: one border between neighbours, the corners
/// that join squared, and the same height while they share a size.
#[function_component]
pub fn InputGroup(props: &InputGroupProps) -> Html {
    html! { <div class={classes!(class::INPUT_GROUP, props.class.clone())} role="group">{ props.children.clone() }</div> }
}

#[derive(Properties, Default, PartialEq)]
pub struct TextInputProps {
    pub value: AttrValue,
    /// Each edit, with the new text.
    pub on_input: Callback<String>,
    /// The text when the edit is committed (blur or enter).
    #[prop_or_default]
    pub on_change: Callback<String>,
    #[prop_or_default]
    pub onblur: Callback<FocusEvent>,
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    /// The `id` a [`Field`](crate::Field)'s label names.
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    /// The most characters it takes.
    #[prop_or_default]
    pub maxlength: Option<u32>,
    /// The id of a `<datalist>` of suggestions.
    #[prop_or_default]
    pub list: Option<AttrValue>,
    /// The keyboard a touch screen shows (`decimal`, `numeric`, ...).
    #[prop_or_default]
    pub inputmode: Option<AttrValue>,
    /// The label of a touch keyboard's enter key (`go`, `search`, ...).
    #[prop_or_default]
    pub enterkeyhint: Option<AttrValue>,
    /// The browser's autofill (`off`, `username`, ...), only when set.
    #[prop_or_default]
    pub autocomplete: Option<AttrValue>,
    /// Spell checking on or off, only when set.
    #[prop_or_default]
    pub spellcheck: Option<bool>,
    #[prop_or_default]
    pub kind: InputKind,
    #[prop_or_default]
    pub size: InputSize,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    /// The accessible name, when there is no label for `id`.
    #[prop_or_default]
    pub label: Option<AttrValue>,
    /// `field_describedby`, the ids of the field's hint and error.
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    /// A unit after the text, inside the field (`aria-hidden`; name it in
    /// the label).
    #[prop_or_default]
    pub unit: Option<Html>,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub readonly: bool,
    #[prop_or_default]
    pub required: bool,
    /// Waiting on something (`aria-busy`).
    #[prop_or_default]
    pub busy: bool,
    /// Takes the focus on mount; inside a dialog or popover
    /// (`[role=dialog]`) it is instead the one they focus as they open
    /// (`data-autofocus`).
    #[prop_or_default]
    pub autofocus: bool,
    /// Reads as the text around it until hovered or focused (`.sockel-quiet`),
    /// its frame outside the text: `--quiet-out`, `--quiet-pad` and
    /// `--quiet-height` set the room, and `size` does nothing. With neither
    /// text nor `placeholder` it is a faint line.
    #[prop_or_default]
    pub quiet: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}

class_options! {
    /// A [`TextInput`]'s classes, for markup that is not one: the input's,
    /// or with a `unit` the box's. `empty` marks a `quiet` one that shows
    /// neither text nor placeholder.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct TextInputField {
        pub size: InputSize,
        pub invalid: bool,
        pub disabled: bool,
        pub busy: bool,
        pub unit: bool,
        pub quiet: bool,
        pub empty: bool,
    }
}

impl TextInputField {
    pub fn classes(&self) -> Classes {
        let own = if self.unit {
            InputBox::default()
                .size(self.size)
                .invalid(self.invalid)
                .disabled(self.disabled)
                .busy(self.busy)
                .classes()
        } else {
            input_classes(self.size, self.invalid, self.busy)
        };
        classes!(own, quiet_classes(self.quiet, self.empty))
    }
}

/// Focuses `node` unless a dialog or popover holds it, which focuses its
/// `data-autofocus` element itself once it is open and placed.
fn focus_unless_in_dialog(node: &NodeRef) {
    let Some(input) = node.cast::<web_sys::HtmlElement>() else {
        return;
    };
    if input.closest("[role=dialog]").ok().flatten().is_none() {
        _ = input.focus();
    }
}

fn value_of(e: &InputEvent) -> String {
    e.target_unchecked_into::<HtmlInputElement>().value()
}

/// A single line of text at the height of a control. With a `unit` it is a
/// box around the text and the unit, the box taking the border and the
/// focus ring; the unit never moves the text's start.
#[function_component]
pub fn TextInput(props: &TextInputProps) -> Html {
    let oninput = props.on_input.reform(|e: InputEvent| value_of(&e));
    let onchange = props
        .on_change
        .reform(|e: Event| e.target_unchecked_into::<HtmlInputElement>().value());
    let (id, describedby, invalid) =
        use_field()
            .unwrap_or_default()
            .control(&props.id, &props.describedby, props.invalid);
    let aria_invalid = invalid.then_some("true");
    let aria_busy = props.busy.then_some("true");
    {
        let node = props.node_ref.clone();
        let autofocus = props.autofocus;
        use_effect_with((), move |_| {
            if autofocus {
                focus_unless_in_dialog(&node);
            }
        });
    }

    macro_rules! field {
        ($class:expr) => {
            with_testid(html! {
                <input class={$class} id={id.clone()} name={props.name.clone()}
                    type={props.kind.attr()} value={props.value.clone()}
                    maxlength={props.maxlength.map(|n| n.to_string())} list={props.list.clone()}
                    inputmode={props.inputmode.clone()} enterkeyhint={props.enterkeyhint.clone()}
                    autocomplete={props.autocomplete.clone()}
                    spellcheck={props.spellcheck.map(|on| if on { "true" } else { "false" })}
                    placeholder={props.placeholder.clone()} aria-label={props.label.clone()}
                    aria-describedby={describedby.clone()}
                    aria-invalid={aria_invalid} aria-busy={aria_busy}
                    disabled={props.disabled} readonly={props.readonly} required={props.required}
                    data-autofocus={props.autofocus.then_some("")} ref={props.node_ref.clone()}
                    {oninput} {onchange} onblur={props.onblur.clone()}
                    onkeydown={props.onkeydown.clone()} />
            }, props.testid.clone())
        };
    }

    let field = TextInputField::default()
        .size(props.size)
        .invalid(invalid)
        .disabled(props.disabled)
        .busy(props.busy)
        .unit(props.unit.is_some())
        .quiet(props.quiet)
        .empty(shows_nothing(&props.value, props.placeholder.as_deref()));
    let own = classes!(field.classes(), props.class.clone());
    match &props.unit {
        None => field!(own),
        Some(unit) => html! {
            <span class={own}>
                { field!(classes!(class::INPUT_CONTROL)) }
                <span class={classes!(class::INPUT_MARK, class::INPUT_UNIT)} aria-hidden="true">
                    { unit.clone() }
                </span>
            </span>
        },
    }
}

#[derive(Properties, PartialEq)]
pub struct TextareaProps {
    pub value: AttrValue,
    pub on_input: Callback<String>,
    #[prop_or_default]
    pub on_change: Callback<String>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub size: InputSize,
    /// The lines it is high, at least `--input-height`.
    #[prop_or(3)]
    pub rows: u32,
    /// Grows with `value` from its `rows`, one of them as high as a
    /// [`TextInput`]: no resize handle and no inner scroll. `class` is then
    /// on the box around the textarea.
    #[prop_or_default]
    pub grow: bool,
    /// Enter gives the text to `on_change` rather than starting a new line,
    /// for a short value that may wrap. Not while composing, nor where
    /// `onkeydown` prevents the default.
    #[prop_or_default]
    pub enter_commits: bool,
    /// Reads as the text around it until hovered or focused (`.sockel-quiet`),
    /// its frame outside the text: `--quiet-out`, `--quiet-pad` and
    /// `--quiet-height` set the room, and `size` does nothing. With neither
    /// text nor `placeholder` it is a faint line.
    #[prop_or_default]
    pub quiet: bool,
    /// The most characters it takes.
    #[prop_or_default]
    pub maxlength: Option<u32>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub readonly: bool,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The textarea, for a caller that focuses, measures or sizes it.
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    #[prop_or_default]
    pub onpaste: Callback<Event>,
    /// Called as something is dragged over it. A drop of files lands only
    /// where this cancels the default (`prevent_default`), as an `ondrop`
    /// taking them needs.
    #[prop_or_default]
    pub ondragover: Callback<DragEvent>,
    #[prop_or_default]
    pub ondrop: Callback<DragEvent>,
}

impl Default for TextareaProps {
    fn default() -> Self {
        Self {
            value: Default::default(),
            on_input: Default::default(),
            on_change: Default::default(),
            id: Default::default(),
            name: Default::default(),
            size: Default::default(),
            rows: ::yew::html::IntoPropValue::into_prop_value(3),
            grow: Default::default(),
            enter_commits: Default::default(),
            quiet: Default::default(),
            maxlength: Default::default(),
            placeholder: Default::default(),
            label: Default::default(),
            describedby: Default::default(),
            invalid: Default::default(),
            disabled: Default::default(),
            readonly: Default::default(),
            required: Default::default(),
            busy: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            node_ref: Default::default(),
            onkeydown: Default::default(),
            onpaste: Default::default(),
            ondragover: Default::default(),
            ondrop: Default::default(),
        }
    }
}

class_options! {
    /// A [`Textarea`]'s classes, for markup that is not one: the textarea's,
    /// or with `grow` the box's. `empty` marks a `quiet` one that shows
    /// neither text nor placeholder.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct TextareaField {
        pub size: InputSize,
        pub invalid: bool,
        pub disabled: bool,
        pub busy: bool,
        pub grow: bool,
        pub quiet: bool,
        pub empty: bool,
    }
}

impl TextareaField {
    pub fn classes(&self) -> Classes {
        let own = if self.grow {
            let input_box = InputBox::default()
                .size(self.size)
                .invalid(self.invalid)
                .disabled(self.disabled)
                .busy(self.busy);
            classes!(input_box.classes(), class::TEXTAREA_GROW)
        } else {
            classes!(
                class::TEXTAREA,
                size_class(self.size),
                self.invalid.then_some(class::INVALID),
                self.busy.then_some(class::BUSY)
            )
        };
        classes!(own, quiet_classes(self.quiet, self.empty))
    }
}

/// The text Enter gave to `on_change`, so that the browser's own change
/// event on leaving does not give it again.
#[derive(Default)]
struct Committed(Option<String>);

impl Committed {
    /// Whether `text` is still to be given, on Enter.
    fn enter(&mut self, text: &str) -> bool {
        self.0.replace(text.to_owned()).as_deref() != Some(text)
    }

    /// Whether `text` is still to be given, on the browser's change event.
    fn change(&mut self, text: &str) -> bool {
        self.0.take().as_deref() != Some(text)
    }

    fn edited(&mut self) {
        self.0 = None;
    }
}

/// Whether a key commits a textarea with `enter_commits`.
fn commits(key: &str, composing: bool, prevented: bool) -> bool {
    key == "Enter" && !composing && !prevented
}

/// Lines of text: as high as its `rows`, resized only vertically by the
/// user, or with `grow` as high as its text, and the same border and focus
/// ring as a [`TextInput`].
#[function_component]
pub fn Textarea(props: &TextareaProps) -> Html {
    let committed = use_mut_ref(Committed::default);
    let oninput = {
        let (committed, on_input) = (committed.clone(), props.on_input.clone());
        Callback::from(move |e: InputEvent| {
            committed.borrow_mut().edited();
            on_input.emit(e.target_unchecked_into::<HtmlTextAreaElement>().value());
        })
    };
    let onchange = {
        let (committed, on_change) = (committed.clone(), props.on_change.clone());
        Callback::from(move |e: Event| {
            let text = e.target_unchecked_into::<HtmlTextAreaElement>().value();
            let give = committed.borrow_mut().change(&text);
            if give {
                on_change.emit(text);
            }
        })
    };
    let onkeydown = if props.enter_commits {
        let (onkeydown, on_change) = (props.onkeydown.clone(), props.on_change.clone());
        Callback::from(move |e: KeyboardEvent| {
            onkeydown.emit(e.clone());
            if !commits(&e.key(), e.is_composing(), e.default_prevented()) {
                return;
            }
            e.prevent_default();
            let text = e.target_unchecked_into::<HtmlTextAreaElement>().value();
            let give = committed.borrow_mut().enter(&text);
            if give {
                on_change.emit(text);
            }
        })
    } else {
        props.onkeydown.clone()
    };
    let (id, describedby, invalid) =
        use_field()
            .unwrap_or_default()
            .control(&props.id, &props.describedby, props.invalid);
    let field = TextareaField::default()
        .size(props.size)
        .invalid(invalid)
        .disabled(props.disabled)
        .busy(props.busy)
        .grow(props.grow)
        .quiet(props.quiet)
        .empty(shows_nothing(&props.value, props.placeholder.as_deref()));
    let own = classes!(field.classes(), props.class.clone());
    let (outer, class) = if props.grow {
        (Some(own), classes!(class::INPUT_CONTROL))
    } else {
        (None, own)
    };

    let area = with_testid(
        html! {
            <textarea {class}
                {id} name={props.name.clone()} rows={props.rows.to_string()}
                maxlength={props.maxlength.map(|n| n.to_string())}
                enterkeyhint={props.enter_commits.then_some("done")}
                value={props.value.clone()} placeholder={props.placeholder.clone()}
                aria-label={props.label.clone()} aria-describedby={describedby}
                aria-invalid={invalid.then_some("true")}
                aria-busy={props.busy.then_some("true")}
                disabled={props.disabled} readonly={props.readonly} required={props.required} ref={props.node_ref.clone()}
                {oninput} {onchange} {onkeydown}
                onpaste={props.onpaste.clone()} ondragover={props.ondragover.clone()}
                ondrop={props.ondrop.clone()} />
        },
        props.testid.clone(),
    );
    let Some(outer) = outer else {
        return area;
    };
    let text = if props.value.is_empty() {
        props.placeholder.clone().unwrap_or_default()
    } else {
        props.value.clone()
    };
    html! { <span class={outer} data-text={text}>{ area }</span> }
}

#[derive(Properties, PartialEq)]
pub struct SearchFieldProps {
    pub value: AttrValue,
    /// Each edit, and `""` when the field is cleared.
    pub on_input: Callback<String>,
    /// The placeholder and the accessible name.
    pub label: AttrValue,
    /// The clear button's accessible name.
    #[prop_or_default]
    pub clear_label: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub size: InputSize,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// Searching: a spinner takes the search icon's place (`aria-busy`).
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub autofocus: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The text input, for a caller that focuses or reads it.
    #[prop_or_default]
    pub input_ref: Option<NodeRef>,
    /// Keys in the text, before the field's own: escape clears unless this
    /// prevents the default.
    #[prop_or_default]
    pub onkeydown: Option<Callback<KeyboardEvent>>,
    /// Escape clears the text (the default). `false` leaves escape to
    /// `onkeydown`, its default already prevented, for a combobox that
    /// closes its list with it.
    #[prop_or(true)]
    pub escape_clears: bool,
    /// The id of the listbox it filters, making it that list's combobox
    /// (`role="combobox"`, `aria-controls`).
    #[prop_or_default]
    pub controls: Option<AttrValue>,
    /// With `controls`, the active option's id (`aria-activedescendant`).
    #[prop_or_default]
    pub activedescendant: Option<AttrValue>,
    /// With `controls`, whether the list shows (`aria-expanded`); unset is
    /// shown.
    #[prop_or_default]
    pub expanded: Option<bool>,
    /// A placeholder other than the `label`.
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    /// The text's tooltip (`title`).
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// The keys that focus it from elsewhere (`aria-keyshortcuts`).
    #[prop_or_default]
    pub keyshortcuts: Option<AttrValue>,
    #[prop_or_default]
    pub onfocus: Option<Callback<FocusEvent>>,
    #[prop_or_default]
    pub onblur: Option<Callback<FocusEvent>>,
}

impl Default for SearchFieldProps {
    fn default() -> Self {
        Self {
            value: Default::default(),
            on_input: Default::default(),
            label: Default::default(),
            clear_label: Default::default(),
            id: Default::default(),
            size: Default::default(),
            invalid: Default::default(),
            disabled: Default::default(),
            busy: Default::default(),
            autofocus: Default::default(),
            class: Default::default(),
            testid: Default::default(),
            input_ref: Default::default(),
            onkeydown: Default::default(),
            escape_clears: ::yew::html::IntoPropValue::into_prop_value(true),
            controls: Default::default(),
            activedescendant: Default::default(),
            expanded: Default::default(),
            placeholder: Default::default(),
            title: Default::default(),
            keyshortcuts: Default::default(),
            onfocus: Default::default(),
            onblur: Default::default(),
        }
    }
}

/// A search icon, the text and a button that clears it. The icon's and the
/// button's room are always there (the button only hidden while the field
/// is empty), so typing never widens, shifts or resizes the field. Clearing
/// (the button, or escape) empties the value and returns the focus to the
/// text.
#[function_component]
pub fn SearchField(props: &SearchFieldProps) -> Html {
    let (field_id, describedby, invalid) =
        use_field()
            .unwrap_or_default()
            .control(&props.id, &None, props.invalid);
    let phrases = use_translator();
    let own = use_node_ref();
    let input = props.input_ref.clone().unwrap_or(own);
    let empty = props.value.is_empty();
    let combobox = props.controls.is_some();

    let oninput = props.on_input.reform(|e: InputEvent| value_of(&e));
    let clear = {
        let on_input = props.on_input.clone();
        let input = input.clone();
        Callback::from(move |()| {
            on_input.emit(String::new());
            if let Some(input) = input.cast::<HtmlInputElement>() {
                let _ = input.focus();
            }
        })
    };
    let onclick = clear.reform(|_: MouseEvent| ());
    let onkeydown = {
        let clear = clear.clone();
        let onkeydown = props.onkeydown.clone();
        let escape_clears = props.escape_clears;
        Callback::from(move |e: KeyboardEvent| {
            // Prevented before `onkeydown` sees it: a component's message
            // is handled only after this returns.
            if e.key() == "Escape" && !escape_clears {
                e.prevent_default();
            }
            if let Some(onkeydown) = &onkeydown {
                onkeydown.emit(e.clone());
            }
            if e.key() == "Escape"
                && escape_clears
                && !empty
                && !e.is_composing()
                && !e.default_prevented()
            {
                e.prevent_default();
                clear.emit(());
            }
        })
    };
    let glyph = if props.busy {
        Glyph::Spinner
    } else {
        Glyph::Search
    };

    html! {
        <span class={classes!(
            InputBox::default()
                .size(props.size)
                .invalid(invalid)
                .disabled(props.disabled)
                .busy(props.busy)
                .classes(),
            props.class.clone()
        )} aria-busy={props.busy.then_some("true")}>
            <span class={class::INPUT_MARK}><Icon {glyph} /></span>
            { with_testid(html! { <input class={class::INPUT_CONTROL} type="search" id={field_id}
                value={props.value.clone()}
                placeholder={props.placeholder.clone().unwrap_or_else(|| props.label.clone())}
                title={props.title.clone()} aria-keyshortcuts={props.keyshortcuts.clone()}
                aria-label={props.label.clone()} aria-describedby={describedby}
                aria-invalid={invalid.then_some("true")}
                disabled={props.disabled} enterkeyhint="search"
                data-autofocus={props.autofocus.then_some("")}
                role={combobox.then_some("combobox")}
                aria-autocomplete={combobox.then_some("list")}
                aria-expanded={combobox.then(|| if props.expanded.unwrap_or(true) { "true" } else { "false" })}
                aria-controls={props.controls.clone()}
                aria-activedescendant={props.activedescendant.clone()}
                autocomplete={combobox.then_some("off")} spellcheck={combobox.then_some("false")} ref={input}
                onfocus={props.onfocus.clone()} onblur={props.onblur.clone()}
                {oninput} {onkeydown} /> }, props.testid.clone()) }
            <button type="button" class={classes!(class::INPUT_CLEAR, empty.then_some(class::EMPTY))}
                aria-label={label(&phrases, &props.clear_label, id!("sockel-search-field-clear"))} disabled={props.disabled || empty}
                aria-hidden={empty.then_some("true")} tabindex={empty.then_some("-1")} {onclick}>
                <Icon glyph={Glyph::Close} />
            </button>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn input(size: InputSize, invalid: bool, busy: bool) -> Classes {
        TextInputField::default()
            .size(size)
            .invalid(invalid)
            .busy(busy)
            .classes()
    }

    fn textarea(size: InputSize, invalid: bool, busy: bool) -> Classes {
        TextareaField::default()
            .size(size)
            .invalid(invalid)
            .busy(busy)
            .classes()
    }

    fn input_box(size: InputSize, invalid: bool, disabled: bool, busy: bool) -> Classes {
        InputBox::default()
            .size(size)
            .invalid(invalid)
            .disabled(disabled)
            .busy(busy)
            .classes()
    }

    fn native_select(size: InputSize, invalid: bool, fill: bool) -> Classes {
        NativeSelect::default()
            .size(size)
            .invalid(invalid)
            .fill(fill)
            .classes()
    }

    fn render<C: BaseComponent>(props: C::Properties) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<C>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn search(value: &str) -> SearchFieldProps {
        SearchFieldProps {
            value: value.to_owned().into(),
            on_input: Callback::noop(),
            label: "Search".into(),
            clear_label: None,
            id: None,
            size: InputSize::Regular,
            invalid: false,
            disabled: false,
            busy: false,
            autofocus: false,
            class: Classes::new(),
            testid: None,
            input_ref: None,
            onkeydown: None,
            escape_clears: true,
            controls: None,
            activedescendant: None,
            expanded: None,
            placeholder: None,
            title: None,
            keyshortcuts: None,
            onfocus: None,
            onblur: None,
        }
    }

    #[test]
    fn a_text_input_passes_its_keyboard_and_limits() {
        let html = render::<TextInput>(yew::props!(TextInputProps {
            value: AttrValue::from("59.3"),
            on_input: Callback::noop(),
            maxlength: Some(12),
            list: Some(AttrValue::from("places")),
            inputmode: Some(AttrValue::from("decimal")),
            enterkeyhint: Some(AttrValue::from("go")),
        }));
        for attr in [
            "maxlength=\"12\"",
            "list=\"places\"",
            "inputmode=\"decimal\"",
            "enterkeyhint=\"go\"",
        ] {
            assert!(html.contains(attr), "{attr} in {html}");
        }
    }

    #[test]
    fn autocomplete_and_spellcheck_only_when_set() {
        let plain = render::<TextInput>(yew::props!(TextInputProps {
            value: AttrValue::from(""),
            on_input: Callback::noop(),
        }));
        assert!(!plain.contains("autocomplete") && !plain.contains("spellcheck"));
        let html = render::<TextInput>(yew::props!(TextInputProps {
            value: AttrValue::from(""),
            on_input: Callback::noop(),
            autocomplete: AttrValue::from("off"),
            spellcheck: false,
        }));
        assert!(html.contains("autocomplete=\"off\""), "{html}");
        assert!(html.contains("spellcheck=\"false\""), "{html}");
    }

    #[test]
    fn a_kind_is_its_type() {
        for (kind, attr) in [
            (InputKind::Number, "type=\"number\""),
            (InputKind::DateTime, "type=\"datetime-local\""),
        ] {
            let html = render::<TextInput>(yew::props!(TextInputProps {
                value: AttrValue::from(""),
                on_input: Callback::noop(),
                kind: kind,
            }));
            assert!(html.contains(attr), "{attr} in {html}");
        }
    }

    #[test]
    fn a_textarea_takes_its_ref_and_events() {
        let props = yew::props!(TextareaProps {
            value: AttrValue::from(""),
            on_input: Callback::noop(),
        });
        let html = render::<Textarea>(TextareaProps {
            onpaste: Callback::from(|_: Event| ()),
            ondragover: Callback::from(|_: DragEvent| ()),
            ondrop: Callback::from(|_: DragEvent| ()),
            ..props
        });
        assert!(html.contains(class::TEXTAREA), "{html}");
    }

    #[test]
    fn each_size_is_its_modifier() {
        let of = |s| names(input(s, false, false));
        assert_eq!(of(InputSize::Regular), [class::INPUT]);
        assert_eq!(of(InputSize::Small), [class::INPUT, class::SMALL]);
        assert_eq!(of(InputSize::Touch), [class::INPUT, class::TOUCH]);
        assert_eq!(
            names(textarea(InputSize::Small, false, false)),
            [class::TEXTAREA, class::SMALL]
        );
        assert_eq!(
            names(input_box(InputSize::Touch, false, false, false)),
            [class::INPUT_BOX, class::TOUCH]
        );
    }

    #[test]
    fn a_native_select_is_an_input() {
        assert_eq!(
            names(native_select(InputSize::Regular, false, false)),
            [class::INPUT, class::NATIVE_SELECT]
        );
        assert_eq!(
            names(native_select(InputSize::Small, true, true)),
            [
                class::INPUT,
                class::SMALL,
                class::INVALID,
                class::NATIVE_SELECT,
                class::FILL
            ]
        );
    }

    #[test]
    fn invalid_disabled_and_busy_are_modifiers() {
        assert_eq!(
            names(input(InputSize::Regular, true, true)),
            [class::INPUT, class::INVALID, class::BUSY]
        );
        assert_eq!(
            names(input_box(InputSize::Regular, true, true, true)),
            [
                class::INPUT_BOX,
                class::INVALID,
                class::DISABLED,
                class::BUSY
            ]
        );
        assert_eq!(
            names(textarea(InputSize::Regular, true, false)),
            [class::TEXTAREA, class::INVALID]
        );
    }

    #[test]
    fn a_quiet_field_is_marked_empty_without_text_or_placeholder() {
        let input = |value: &'static str, placeholder: Option<&'static str>| {
            names(
                TextInputField::default()
                    .quiet(true)
                    .empty(shows_nothing(value, placeholder))
                    .classes(),
            )
        };
        assert_eq!(input("Ada", None), [class::INPUT, class::QUIET]);
        assert_eq!(input("", Some("Name")), [class::INPUT, class::QUIET]);
        for placeholder in [None, Some("")] {
            assert_eq!(
                input("", placeholder),
                [class::INPUT, class::QUIET, class::EMPTY]
            );
        }
        let area = TextareaField::default()
            .quiet(true)
            .empty(shows_nothing("", None));
        assert_eq!(
            names(area.classes()),
            [class::TEXTAREA, class::QUIET, class::EMPTY]
        );
    }

    #[test]
    fn a_growing_textarea_is_a_box_with_a_copy_of_its_text() {
        let area = |value: &'static str| TextareaProps {
            value: value.into(),
            placeholder: Some("Notes".into()),
            rows: 1,
            grow: true,
            ..Default::default()
        };
        let html = render::<Textarea>(area(""));
        assert!(
            html.contains(&format!(
                "class=\"{} {}\"",
                class::INPUT_BOX,
                class::TEXTAREA_GROW
            )),
            "{html}"
        );
        let html = render::<Textarea>(area("one\ntwo"));
        assert!(html.contains("data-text=\"one\ntwo\""), "{html}");
        assert!(html.contains(class::INPUT_CONTROL), "{html}");
        let html = render::<Textarea>(area(""));
        assert!(html.contains("data-text=\"Notes\""), "{html}");
    }

    #[test]
    fn enter_commits_unless_composing_or_prevented() {
        assert!(commits("Enter", false, false));
        assert!(!commits("Enter", true, false));
        assert!(!commits("Enter", false, true));
        assert!(!commits("a", false, false));
    }

    #[test]
    fn a_text_committed_by_enter_is_not_given_again_on_leaving() {
        let mut committed = Committed::default();
        assert!(committed.enter("b"));
        assert!(!committed.enter("b"));
        assert!(!committed.change("b"));
        // Typed again later.
        assert!(committed.enter("b"));
        committed.edited();
        assert!(committed.change("b"));
        // Without Enter every change is given.
        assert!(committed.change("b"));
    }

    #[test]
    fn group_members_are_first_middle_and_last() {
        let of = |detached: &[bool]| -> Vec<Vec<String>> {
            group_classes(detached).into_iter().map(names).collect()
        };
        assert_eq!(of(&[false]), [Vec::<String>::new()]);
        assert_eq!(
            of(&[false, false]),
            [[class::GROUP_FIRST], [class::GROUP_LAST]]
        );
        assert_eq!(
            of(&[false, false, false]),
            [
                [class::GROUP_FIRST],
                [class::GROUP_MIDDLE],
                [class::GROUP_LAST]
            ]
        );
    }

    #[test]
    fn a_detached_member_starts_its_own_run_after_a_gap() {
        let of = |detached: &[bool]| -> Vec<Vec<String>> {
            group_classes(detached).into_iter().map(names).collect()
        };
        assert_eq!(
            of(&[false, false, true]),
            [
                vec![class::GROUP_FIRST.to_owned()],
                vec![class::GROUP_LAST.to_owned()],
                vec![class::GROUP_DETACHED.to_owned()],
            ]
        );
        assert_eq!(
            of(&[false, true, false]),
            [
                vec![],
                vec![
                    class::GROUP_FIRST.to_owned(),
                    class::GROUP_DETACHED.to_owned()
                ],
                vec![class::GROUP_LAST.to_owned()],
            ]
        );
        assert!(group_classes(&[]).is_empty());
    }

    #[test]
    fn the_clear_button_keeps_its_room_empty_or_filled() {
        let empty = render::<SearchField>(search(""));
        let filled = render::<SearchField>(search("abc"));
        for html in [&empty, &filled] {
            assert!(html.contains(class::INPUT_CLEAR), "{html}");
            assert!(html.contains("type=\"search\""), "{html}");
        }
        assert!(empty.contains(class::EMPTY), "{empty}");
        assert!(empty.contains("disabled"), "{empty}");
        assert!(empty.contains("tabindex=\"-1\""), "{empty}");
        assert!(!filled.contains(class::EMPTY), "{filled}");
        assert!(!filled.contains("tabindex"), "{filled}");
    }

    #[test]
    fn escape_clears_unless_turned_off() {
        let props = yew::props!(SearchFieldProps {
            value: AttrValue::from(""),
            on_input: Callback::noop(),
            label: AttrValue::from("Search"),
        });
        assert!(props.escape_clears);
    }

    #[test]
    fn a_field_controlling_a_list_is_its_combobox() {
        let plain = render::<SearchField>(search(""));
        assert!(!plain.contains("combobox"), "{plain}");
        let html = render::<SearchField>(SearchFieldProps {
            controls: Some("list".into()),
            activedescendant: Some("list-2".into()),
            ..search("ab")
        });
        assert!(html.contains("role=\"combobox\""), "{html}");
        assert!(html.contains("aria-controls=\"list\""), "{html}");
        assert!(html.contains("aria-activedescendant=\"list-2\""), "{html}");
        assert!(html.contains(class::INPUT_CLEAR), "{html}");
        assert!(html.contains("aria-expanded=\"true\""), "{html}");
        let shut = render::<SearchField>(SearchFieldProps {
            controls: Some("list".into()),
            expanded: Some(false),
            ..search("ab")
        });
        assert!(shut.contains("aria-expanded=\"false\""), "{shut}");
    }

    #[test]
    fn a_placeholder_title_and_shortcut_are_its_own() {
        let plain = render::<SearchField>(search(""));
        assert!(plain.contains("placeholder=\"Search\""), "{plain}");
        assert!(
            !plain.contains("title=") && !plain.contains("aria-keyshortcuts"),
            "{plain}"
        );
        let html = render::<SearchField>(SearchFieldProps {
            placeholder: Some("Find a rule".into()),
            title: Some("Search the rules".into()),
            keyshortcuts: Some("/".into()),
            ..search("")
        });
        assert!(html.contains("placeholder=\"Find a rule\""), "{html}");
        assert!(html.contains("aria-label=\"Search\""), "{html}");
        assert!(html.contains("title=\"Search the rules\""), "{html}");
        assert!(html.contains("aria-keyshortcuts=\"/\""), "{html}");
    }

    #[test]
    fn busy_swaps_the_icon_without_adding_one() {
        let idle = render::<SearchField>(search(""));
        let busy = render::<SearchField>(SearchFieldProps {
            busy: true,
            ..search("")
        });
        assert_eq!(idle.matches(class::GLYPH).count(), 2);
        assert_eq!(busy.matches(class::GLYPH).count(), 2);
        assert!(busy.contains(class::SPIN) && !idle.contains(class::SPIN));
        assert!(busy.contains("aria-busy=\"true\""), "{busy}");
    }

    #[test]
    fn a_unit_wraps_the_input_in_a_box() {
        let props = |unit| TextInputProps {
            value: "12".into(),
            on_input: Callback::noop(),
            on_change: Callback::noop(),
            onblur: Callback::noop(),
            onkeydown: Callback::noop(),
            id: Some("n".into()),
            name: None,
            maxlength: None,
            list: None,
            inputmode: None,
            enterkeyhint: None,
            autocomplete: None,
            spellcheck: None,
            kind: InputKind::Text,
            size: InputSize::Regular,
            placeholder: None,
            label: None,
            describedby: Some("n-hint".into()),
            unit,
            invalid: true,
            disabled: false,
            readonly: false,
            required: false,
            busy: false,
            autofocus: false,
            quiet: false,
            class: Classes::new(),
            testid: None,
            node_ref: NodeRef::default(),
        };
        let bare = render::<TextInput>(props(None));
        assert!(!bare.contains(class::INPUT_BOX), "{bare}");
        assert!(bare.contains("aria-invalid=\"true\""), "{bare}");
        assert!(bare.contains("aria-describedby=\"n-hint\""), "{bare}");
        let with = render::<TextInput>(props(Some(html! { "ms" })));
        assert!(with.contains(class::INPUT_BOX), "{with}");
        assert!(with.contains(class::INPUT_UNIT), "{with}");
        assert!(with.contains(">ms</span>"), "{with}");
    }
}
