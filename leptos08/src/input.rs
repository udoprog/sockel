//! TextInput, Textarea, SearchField and InputGroup (`style/_inputs.scss`).

use crate::l10n::{id, use_phrases};
use crate::props::{get, is, own, state, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon, class, use_field};
use leptos::attr::{self, custom::custom_attribute};
use leptos::ev::{FocusEvent, KeyboardEvent};
use leptos::html::{Input, Textarea as Area};
use leptos::prelude::*;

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

fn input_classes(size: InputSize, invalid: bool, busy: bool) -> String {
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
pub(crate) fn quiet_classes(quiet: bool, empty: bool) -> String {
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
    pub fn classes(&self) -> String {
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
    pub fn classes(&self) -> String {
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
pub fn group_classes(detached: &[bool]) -> Vec<String> {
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
    pub fn classes(&self) -> String {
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
    pub fn classes(&self) -> String {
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

/// Controls joined in a row: one border between neighbours, the corners
/// that join squared, and the same height while they share a size.
#[component]
pub fn InputGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The members, each with the classes [`group_classes`] gives it.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=move || classes!(class::INPUT_GROUP, own(class)) role="group">
            {children.map(|children| children())}
        </div>
    }
}

/// Focuses `input` unless a dialog or popover holds it, which focuses its
/// `data-autofocus` element itself once it is open and placed.
fn focus_unless_in_dialog(input: &web_sys::HtmlElement) {
    if input.closest("[role=dialog]").ok().flatten().is_none() {
        _ = input.focus();
    }
}

/// A single line of text at the height of a control. With a `unit` it is a
/// box around the text and the unit, the box taking the border and the
/// focus ring; the unit never moves the text's start.
#[component]
pub fn TextInput(
    #[prop(into)] value: Signal<String>,
    /// Each edit, with the new text.
    #[prop(into)]
    on_input: Callback<String>,
    /// The text when the edit is committed (blur or enter).
    #[prop(into, optional)]
    on_change: Option<Callback<String>>,
    #[prop(into, optional)] on_blur: Option<Callback<FocusEvent>>,
    #[prop(into, optional)] on_keydown: Option<Callback<KeyboardEvent>>,
    /// The `id` a `Field`'s label names.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] name: MaybeProp<String>,
    /// The most characters it takes.
    #[prop(into, optional)]
    maxlength: MaybeProp<u32>,
    /// The id of a `<datalist>` of suggestions.
    #[prop(into, optional)]
    list: MaybeProp<String>,
    /// The keyboard a touch screen shows (`decimal`, `numeric`, ...).
    #[prop(into, optional)]
    inputmode: MaybeProp<String>,
    /// The label of a touch keyboard's enter key (`go`, `search`, ...).
    #[prop(into, optional)]
    enterkeyhint: MaybeProp<String>,
    /// The browser's autofill (`off`, `username`, ...), only when set.
    #[prop(into, optional)]
    autocomplete: MaybeProp<String>,
    /// Spell checking on or off, only when set.
    #[prop(into, optional)]
    spellcheck: MaybeProp<bool>,
    #[prop(into, optional)] kind: Signal<InputKind>,
    #[prop(into, optional)] size: Signal<InputSize>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    /// The accessible name, when there is no label for `id`.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// `field_describedby`, the ids of the field's hint and error.
    #[prop(into, optional)]
    describedby: MaybeProp<String>,
    /// A unit after the text, inside the field (`aria-hidden`; name it in
    /// the label).
    #[prop(into, optional)]
    unit: Option<ViewFn>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] readonly: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    /// Waiting on something (`aria-busy`).
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// Takes the focus on mount; inside a dialog or popover
    /// (`[role=dialog]`) it is instead the one they focus as they open
    /// (`data-autofocus`).
    #[prop(optional)]
    autofocus: bool,
    /// Reads as the text around it until hovered or focused
    /// (`.sockel-quiet`), its frame outside the text. With neither text nor
    /// `placeholder` it is a faint line.
    #[prop(into, optional)]
    quiet: Signal<bool>,
    #[prop(optional)] node_ref: NodeRef<Input>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let field = use_field()
        .unwrap_or_default()
        .control(id, describedby, invalid);
    let (id, describedby, invalid) = (field.id, field.describedby, field.invalid);
    let has_unit = unit.is_some();
    if autofocus {
        Effect::new(move |done: Option<bool>| {
            let input = node_ref.try_get().flatten();
            if let (Some(input), Some(false) | None) = (&input, done) {
                focus_unless_in_dialog(input);
            }
            done.unwrap_or_default() || input.is_some()
        });
    }
    let outer = move || {
        let empty = shows_nothing(&get(value), own(placeholder).as_deref());
        let field = TextInputField::default()
            .size(get(size))
            .invalid(get(invalid))
            .disabled(get(disabled))
            .busy(get(busy))
            .unit(has_unit)
            .quiet(get(quiet))
            .empty(empty);
        classes!(field.classes(), own(class))
    };
    let inner = move || {
        if has_unit {
            class::INPUT_CONTROL.to_owned()
        } else {
            outer()
        }
    };
    // An element takes 26 attributes, a caller's own among them; a tuple is one.
    let input = view! {
            <input class=inner id=text(id) name=text(name)
                type=move || get(kind).attr()
                value=move || get(value) prop:value=move || get(value)



                placeholder=text(placeholder) aria-label=text(label)
                aria-describedby=text(describedby)
                aria-invalid=move || get(invalid).then_some("true")
                aria-busy=move || get(busy).then_some("true")
                disabled=is(disabled) readonly=is(readonly) required=is(required)
                data-autofocus=autofocus.then_some("")
                node_ref=node_ref
                on:input=move |e| { on_input.try_run(event_target_value(&e)); }
                on:change=move |e| {
                    if let Some(on_change) = on_change {
                        on_change.try_run(event_target_value(&e));
                    }
                }
                on:blur=move |e| {
                    if let Some(on_blur) = on_blur {
                        on_blur.try_run(e);
                    }
                }
                on:keydown=move |e| {
                    if let Some(on_keydown) = on_keydown {
                        on_keydown.try_run(e);
                    }
                }
                {..(
                    attr::maxlength(move || own(maxlength).map(|n| n.to_string())),
                    attr::list(text(list)),
                    attr::inputmode(text(inputmode)),
                    attr::enterkeyhint(text(enterkeyhint)),
                    attr::autocomplete(text(autocomplete)),
                    attr::spellcheck(state(spellcheck)),
                    custom_attribute(ATTR, text(testid)),
                    )} />
                };
                match unit {
                    None => input.into_any(),
                    Some(unit) => view! {
                        <span class=outer>
                        {input}
                        <span class=classes!(class::INPUT_MARK, class::INPUT_UNIT) aria-hidden="true">
                        {unit.run()}
                        </span>
                        </span>
                    }
                    .into_any(),
                }
            }
            
            /// Lines of text: as high as its `rows`, resized only vertically by the
            /// user, or with `grow` as high as its text, and the same border and focus
            /// ring as a [`TextInput`]. Other events, such as `on:paste`, reach it as
            /// `on:`.
            #[component]
            pub fn Textarea(
            #[prop(into)] value: Signal<String>,
            #[prop(into)] on_input: Callback<String>,
            #[prop(into, optional)] on_change: Option<Callback<String>>,
            #[prop(into, optional)] id: MaybeProp<String>,
            #[prop(into, optional)] name: MaybeProp<String>,
            #[prop(into, optional)] size: Signal<InputSize>,
            /// The lines it is high, at least `--input-height`.
            #[prop(into, default = 3.into())]
            rows: Signal<u32>,
            /// Grows with `value` from its `rows`, one of them as high as a
            /// [`TextInput`]: no resize handle and no inner scroll. `class` is then
            /// on the box around the textarea.
            #[prop(optional)]
            grow: bool,
            /// Enter gives the text to `on_change` rather than starting a new line,
            /// for a short value that may wrap. Not while composing, nor where
            /// `on_keydown` prevents the default.
            #[prop(into, optional)]
            enter_commits: Signal<bool>,
            /// Reads as the text around it until hovered or focused
            /// (`.sockel-quiet`), its frame outside the text. With neither text nor
            /// `placeholder` it is a faint line.
            #[prop(into, optional)]
            quiet: Signal<bool>,
            /// The most characters it takes.
            #[prop(into, optional)]
            maxlength: MaybeProp<u32>,
            #[prop(into, optional)] placeholder: MaybeProp<String>,
            #[prop(into, optional)] label: MaybeProp<String>,
            #[prop(into, optional)] describedby: MaybeProp<String>,
            #[prop(into, optional)] invalid: Signal<bool>,
            #[prop(into, optional)] disabled: Signal<bool>,
            #[prop(into, optional)] readonly: Signal<bool>,
            #[prop(into, optional)] required: Signal<bool>,
            #[prop(into, optional)] busy: Signal<bool>,
            /// The textarea, for a caller that focuses, measures or sizes it.
            #[prop(optional)]
            node_ref: NodeRef<Area>,
            #[prop(into, optional)] on_keydown: Option<Callback<KeyboardEvent>>,
            #[prop(into, optional)] class: MaybeProp<String>,
            #[prop(into, optional)] testid: MaybeProp<String>,
            ) -> impl IntoView {
                let field = use_field()
                .unwrap_or_default()
                .control(id, describedby, invalid);
                let (id, describedby, invalid) = (field.id, field.describedby, field.invalid);
                let committed = StoredValue::new(Committed::default());
                let give = move |text: String| {
                    if let Some(on_change) = on_change {
                        on_change.try_run(text);
                    }
                };
                let keydown = move |e: KeyboardEvent| {
                    if let Some(on_keydown) = on_keydown {
                        on_keydown.try_run(e.clone());
                    }
                    if !enter_commits.try_get_untracked().unwrap_or_default()
                    || !commits(&e.key(), e.is_composing(), e.default_prevented())
                    {
                        return;
                    }
                    e.prevent_default();
                    let text = event_target_value(&e);
                    if committed.try_update_value(|c| c.enter(&text)) == Some(true) {
                        give(text);
                    }
                };
                let outer = move || {
                    let empty = shows_nothing(&get(value), own(placeholder).as_deref());
                    let field = TextareaField::default()
                    .size(get(size))
                    .invalid(get(invalid))
                    .disabled(get(disabled))
                    .busy(get(busy))
                    .grow(grow)
                    .quiet(get(quiet))
                    .empty(empty);
                    classes!(field.classes(), own(class))
                };
                let inner = move || {
                    if grow {
                        class::INPUT_CONTROL.to_owned()
                    } else {
                        outer()
                    }
                };
                let area = view! {
                    <textarea class=inner id=text(id) name=text(name)
                    rows=move || get(rows).to_string()
                    maxlength=move || own(maxlength).map(|n| n.to_string())
                    enterkeyhint=move || get(enter_commits).then_some("done")
                    prop:value=move || get(value) placeholder=text(placeholder)
                    aria-label=text(label) aria-describedby=text(describedby)
                    aria-invalid=move || get(invalid).then_some("true")
                    aria-busy=move || get(busy).then_some("true")
                    disabled=is(disabled) readonly=is(readonly) required=is(required)
                    node_ref=node_ref
                    on:input=move |e| {
                        committed.try_update_value(Committed::edited);
                        on_input.try_run(event_target_value(&e));
                    }
                    on:change=move |e| {
                        let text = event_target_value(&e);
                        if committed.try_update_value(|c| c.change(&text)) == Some(true) {
                            give(text);
                        }
                    }
                    on:keydown={keydown}
                    {..custom_attribute(ATTR, text(testid))}>{value.try_get_untracked().unwrap_or_default()}</textarea>
                };
                if !grow {
                    return area.into_any();
                }
                let shown = move || {
                    let value = get(value);
                    if value.is_empty() {
                        own(placeholder).unwrap_or_default()
                    } else {
                        value
                    }
                };
                view! { <span class=outer data-text=shown>{area}</span> }.into_any()
            }
            
            /// A search icon, the text and a button that clears it. The icon's and the
            /// button's room are always there (the button only hidden while the field
            /// is empty), so typing never widens, shifts or resizes the field. Clearing
            /// (the button, or escape) empties the value and returns the focus to the
            /// text.
            #[component]
            pub fn SearchField(
            #[prop(into)] value: Signal<String>,
            /// Each edit, and `""` when the field is cleared.
            #[prop(into)]
            on_input: Callback<String>,
            /// The placeholder and the accessible name.
            #[prop(into)]
            label: Signal<String>,
            /// The clear button's accessible name.
            #[prop(into, optional)]
            clear_label: MaybeProp<String>,
            #[prop(into, optional)] id: MaybeProp<String>,
            #[prop(into, optional)] size: Signal<InputSize>,
            #[prop(into, optional)] invalid: Signal<bool>,
            #[prop(into, optional)] disabled: Signal<bool>,
            /// Searching: a spinner takes the search icon's place (`aria-busy`).
            #[prop(into, optional)]
            busy: Signal<bool>,
            #[prop(optional)] autofocus: bool,
            /// The text input, for a caller that focuses or reads it.
            #[prop(optional)]
            input_ref: NodeRef<Input>,
            /// Keys in the text, before the field's own: escape clears unless this
            /// prevents the default.
            #[prop(into, optional)]
            on_keydown: Option<Callback<KeyboardEvent>>,
            /// Escape clears the text (the default). `false` leaves escape to
            /// `on_keydown`, its default already prevented, for a combobox that
            /// closes its list with it.
            #[prop(default = true)]
            escape_clears: bool,
            /// The id of the listbox it filters, making it that list's combobox
            /// (`role="combobox"`, `aria-controls`).
            #[prop(into, optional)]
            controls: MaybeProp<String>,
            /// With `controls`, the active option's id (`aria-activedescendant`).
            #[prop(into, optional)]
            activedescendant: MaybeProp<String>,
            /// With `controls`, whether the list shows (`aria-expanded`); unset is
            /// shown.
            #[prop(into, optional)]
            expanded: MaybeProp<bool>,
            /// A placeholder other than the `label`.
            #[prop(into, optional)]
            placeholder: MaybeProp<String>,
            /// The text's tooltip (`title`).
            #[prop(into, optional)]
            title: MaybeProp<String>,
            /// The keys that focus it from elsewhere (`aria-keyshortcuts`).
            #[prop(into, optional)]
            keyshortcuts: MaybeProp<String>,
            #[prop(into, optional)] on_focus: Option<Callback<FocusEvent>>,
            #[prop(into, optional)] on_blur: Option<Callback<FocusEvent>>,
            #[prop(into, optional)] class: MaybeProp<String>,
            #[prop(into, optional)] testid: MaybeProp<String>,
            ) -> impl IntoView {
                let field = use_field()
                .unwrap_or_default()
                .control(id, MaybeProp::default(), invalid);
                let (id, describedby, invalid) = (field.id, field.describedby, field.invalid);
                let clear_label = use_phrases().label(clear_label, id!("sockel-search-field-clear"));
                let empty = Memo::new(move |_| get(value).is_empty());
                let combobox = move || own(controls).is_some();
                
                let clear = move || {
                    on_input.try_run(String::new());
                    if let Some(input) = input_ref.try_get_untracked().flatten() {
                        _ = input.focus();
                    }
                };
                let keydown = move |e: KeyboardEvent| {
                    // Prevented before `on_keydown` sees it.
                    if e.key() == "Escape" && !escape_clears {
                        e.prevent_default();
                    }
                    if let Some(on_keydown) = on_keydown {
                        on_keydown.try_run(e.clone());
                    }
                    if e.key() == "Escape"
                    && escape_clears
                    && !empty.try_get_untracked().unwrap_or(true)
                    && !e.is_composing()
                    && !e.default_prevented()
                    {
                        e.prevent_default();
                        clear();
                    }
                };
                let glyph = Signal::derive(move || {
                    Some(if get(busy) {
                        Glyph::Spinner
                    } else {
                        Glyph::Search
                    })
                });
                let classes = move || {
                    let options = InputBox::default()
                    .size(get(size))
                    .invalid(get(invalid))
                    .disabled(get(disabled))
                    .busy(get(busy));
                    classes!(options.classes(), own(class))
                };
                
                view! {
                    <span class=classes aria-busy=move || get(busy).then_some("true")>
                    <span class=class::INPUT_MARK><Icon glyph /></span>
                    <input class=class::INPUT_CONTROL type="search" id=text(id)
                    value=move || get(value) prop:value=move || get(value)
                    placeholder=move || own(placeholder).unwrap_or_else(|| get(label))
                    title=text(title)
                    aria-label=move || get(label) aria-describedby=text(describedby)
                    aria-invalid=move || get(invalid).then_some("true")
                    disabled=is(disabled) enterkeyhint="search"
                    data-autofocus=autofocus.then_some("")
                    role=move || combobox().then_some("combobox")
                    
                    
                    
                    
                    autocomplete=move || combobox().then_some("off")
                    spellcheck=move || combobox().then_some("false")
                    node_ref=input_ref
                    on:focus=move |e| {
                        if let Some(on_focus) = on_focus {
                            on_focus.try_run(e);
                        }
                    }
                    on:blur=move |e| {
                        if let Some(on_blur) = on_blur {
                            on_blur.try_run(e);
                        }
                    }
                    on:input=move |e| { on_input.try_run(event_target_value(&e)); }
                    on:keydown={keydown}
                    {..(
                        attr::aria_keyshortcuts(text(keyshortcuts)),
                        attr::aria_autocomplete(move || combobox().then_some("list")),
                        attr::aria_expanded(move || {
                            combobox().then(|| if own(expanded).unwrap_or(true) { "true" } else { "false" })
                        }),
                        attr::aria_controls(text(controls)),
                        attr::aria_activedescendant(text(activedescendant)),
                        custom_attribute(ATTR, text(testid)),
                        )} />
                        <button type="button"
                        class=move || classes!(class::INPUT_CLEAR, empty.get().then_some(class::EMPTY))
                        aria-label=move || get(clear_label)
                        disabled=move || get(disabled) || empty.get()
                        aria-hidden=move || empty.get().then_some("true")
                        tabindex=move || empty.get().then_some("-1")
                        on:click=move |_| clear()>
                        <Icon glyph=Glyph::Close />
                        </button>
                        </span>
                    }
                }
                