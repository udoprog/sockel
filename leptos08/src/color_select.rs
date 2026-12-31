//! ColorSelect: a swatch face opening a grid of the app's colours, with an
//! optional custom colour (`style/_color-select.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use web_sys::HtmlElement;

use crate::listbox::{ListKey, Listbox, face_label, option_id, use_released, use_scroll};
use crate::local::after_render;
use crate::menu::use_held_width;
use crate::popover::use_popup;
use crate::popup::Stance;
use crate::props::{get, is, own, text};
use crate::roving::printable;
use crate::testid::ATTR;
use crate::{
    Dismiss, ElementRef, Glyph, Icon, InputBox, InputSize, PopoverAlign, Side, class, use_field,
    use_overlays,
};

pub use crate::color_keys::{color_input_value, color_key};

/// One colour of a palette.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ColorOption {
    /// Any CSS colour; empty is no colour, drawn struck through.
    pub value: String,
    pub label: String,
}

impl ColorOption {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// How wide a [`ColorSelect`]'s face is, whatever is chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorSelectWidth {
    /// `--color-select-width`, the label cut past it.
    #[default]
    Fixed,
    /// Its container's (`.sockel-fill`).
    Fill,
    /// The swatch alone, a square (`.sockel-swatch-only`).
    Swatch,
}

/// A swatch's classes: `color-swatch`, and `none` for no colour.
pub fn color_swatch(none: bool) -> String {
    classes!(class::COLOR_SWATCH, none.then_some(class::NONE))
}

/// The open popup's classes: `color-list`, and `placed` once placed.
pub fn color_list(placed: bool) -> String {
    classes!(class::COLOR_LIST, placed.then_some(class::PLACED))
}

/// A colour's cell: `color-option`, `active` under the keyboard or pointer.
pub fn color_option(active: bool) -> String {
    classes!(class::COLOR_OPTION, active.then_some(class::ACTIVE))
}

/// The index of the option holding `value`.
pub fn color_index(options: &[ColorOption], value: Option<&str>) -> Option<usize> {
    let value = value?;
    options.iter().position(|o| o.value == value)
}

/// What `value` is called on the face: its option's label, else the value
/// itself (a custom colour).
pub fn color_name<'a>(options: &'a [ColorOption], value: &'a str) -> &'a str {
    color_index(options, Some(value))
        .and_then(|i| options.get(i))
        .map_or(value, |o| o.label.as_str())
}

class_options! {
    /// A [`ColorSelect`]'s face's classes, for markup that is not one: the
    /// input box's, `color-select`, and `fill` or `swatch-only`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ColorSelectField {
        pub size: InputSize,
        pub width: ColorSelectWidth,
        pub invalid: bool,
        pub disabled: bool,
        pub busy: bool,
    }
}

impl ColorSelectField {
    pub fn classes(&self) -> String {
        classes!(
            InputBox::default()
                .size(self.size)
                .invalid(self.invalid)
                .disabled(self.disabled)
                .busy(self.busy)
                .classes(),
            class::COLOR_SELECT,
            match self.width {
                ColorSelectWidth::Fixed => None,
                ColorSelectWidth::Fill => Some(class::FILL),
                ColorSelectWidth::Swatch => Some(class::SWATCH_ONLY),
            }
        )
    }
}

fn swatch(value: String) -> impl IntoView {
    let none = value.is_empty();
    let style = (!none).then(|| format!("--swatch: {value};"));
    view! { <span class=color_swatch(none) aria-hidden="true" style=style /> }
}

/// A colour picker on the select-only combobox pattern: a face (a button,
/// `role="combobox"`) showing the chosen colour's swatch and name, opening
/// a grid of swatches in the overlay layer while focus stays on it. The
/// arrows move over the grid (Left and Right by one, Up and Down by a row),
/// Home, End, PageUp, PageDown and typing move too, Enter, Space and
/// Alt+ArrowUp pick, Escape closes. With `custom`, Tab moves into the
/// native colour input below the grid.
#[component]
pub fn ColorSelect(
    /// The palette, in the order it is laid out.
    #[prop(into)]
    options: Signal<Vec<ColorOption>>,
    /// What is chosen; the placeholder while unset.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Told a colour picked that is not the one chosen.
    #[prop(into, optional)]
    on_change: Option<Callback<String>>,
    /// Shown, muted, while nothing is chosen.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// The custom colour row's label; without it there is no such row.
    #[prop(into, optional)]
    custom: MaybeProp<String>,
    /// How many colours a row of the grid holds.
    #[prop(into, default = 6.into())]
    columns: Signal<usize>,
    /// The accessible name without a `Field` (`aria-label`).
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// The face's id, a `Field`'s `id`.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] describedby: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<InputSize>,
    #[prop(into, optional)] width: Signal<ColorSelectWidth>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Its palette is loading: it opens on what it has (`aria-busy`).
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// The face's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The face's test id; the grid's is it suffixed `-options`.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView {
    let field = use_field()
        .unwrap_or_default()
        .control(id, describedby, invalid);
    let invalid = field.invalid;
    let overlays = use_overlays();
    let base = Signal::stored(crate::ids::next_id("color-select"));
    let (face, list, input) = (ElementRef::new(), ElementRef::new(), ElementRef::new());
    let open = RwSignal::new(false);
    let state = RwSignal::new(Listbox::default());
    // Enter or Space opened or picked: the click that follows would toggle it.
    let swallow = StoredValue::new(false);
    let opened = move || open.try_get_untracked().unwrap_or_default();
    let focus = |node: ElementRef| {
        let node = untrack(|| node.cast::<HtmlElement>());
        // One that is gone stays in its reference.
        node.is_some_and(|node| node.is_connected() && node.focus().is_ok())
    };

    let stance = || Stance {
        side: Side::Below,
        align: PopoverAlign::Start,
        ..Stance::default()
    };
    let on_dismiss = Callback::new(move |_: Dismiss| {
        open.try_set(false);
    });
    let placing = use_popup(open.into(), face, list, stance, on_dismiss);
    let placed = placing.placed;
    let is_placed = Memo::new(move |_| get(placed).is_some());
    let held = use_held_width(list, is_placed);
    use_scroll(state, base, open.into());
    Effect::new(move |_| {
        if get(disabled) {
            open.set(false);
        }
    });

    let columns = Memo::new(move |_| get(columns).max(1));
    let current = Memo::new(move |_| {
        let value = own(value);
        options
            .try_with(|options| color_index(options, value.as_deref()))
            .flatten()
    });
    let pickable = Memo::new(move |_| {
        let count = options.try_with(Vec::len).unwrap_or_default();
        (0..count).collect::<Vec<_>>()
    });
    let show = move |last: bool| {
        if untrack(|| get(disabled)) {
            return;
        }
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        let current = current.try_get_untracked().flatten();
        state.try_update(|state| match current {
            Some(i) => state.set(Some(i)),
            None => state.go_to_end(&pickable, last),
        });
        open.try_set(true);
    };
    let choose = move |picked: String| {
        open.try_set(false);
        if untrack(|| own(value)).as_ref() != Some(&picked)
            && let Some(on_change) = on_change
        {
            on_change.try_run(picked);
        }
    };
    let pick = move |i: usize| {
        let value = |options: &Vec<ColorOption>| options.get(i).map(|o| o.value.clone());
        if let Some(value) = options.try_with_untracked(value).flatten() {
            choose(value);
        }
    };
    let find = move |c: char, now: f64| {
        let options = options.try_get_untracked().unwrap_or_default();
        let labels: Vec<&str> = options.iter().map(|o| o.label.as_str()).collect();
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        state.try_update(|state| state.typeahead(&pickable, &labels, c, now));
    };

    let click = move |_: MouseEvent| {
        if swallow.try_get_value().unwrap_or_default() {
            swallow.try_set_value(false);
        } else if opened() {
            open.try_set(false);
        } else {
            show(false);
        }
    };
    let face_key = move |e: &KeyboardEvent| {
        let key = e.key();
        swallow.try_set_value(matches!(key.as_str(), "Enter" | " "));
        if !opened() {
            if matches!(
                key.as_str(),
                "ArrowDown"
                    | "ArrowUp"
                    | "ArrowLeft"
                    | "ArrowRight"
                    | "Enter"
                    | " "
                    | "Home"
                    | "End"
            ) {
                e.prevent_default();
                show(matches!(key.as_str(), "ArrowUp" | "ArrowLeft" | "End"));
            } else if let Some(c) = printable(e) {
                e.prevent_default();
                show(false);
                find(c, e.time_stamp());
            }
            return;
        }
        if key == "Tab" {
            if !e.shift_key() && focus(input) {
                e.prevent_default();
            } else {
                open.try_set(false);
            }
            return;
        }
        let pickable = pickable.try_get_untracked().unwrap_or_default();
        let columns = columns.try_get_untracked().unwrap_or(1);
        let taken = state.try_update(|state| {
            color_key(state, &key, e.alt_key(), columns, &pickable, e.time_stamp())
        });
        match taken.unwrap_or(ListKey::Ignored) {
            ListKey::Moved => {}
            ListKey::Pick(i) => pick(i),
            ListKey::Ignored => match printable(e) {
                Some(c) => find(c, e.time_stamp()),
                None => return,
            },
        }
        e.prevent_default();
    };
    let list_key = move |e: &KeyboardEvent| {
        if e.key() == "Tab" {
            e.prevent_default();
            open.try_set(false);
            focus(face);
        }
    };

    let list_id = move || format!("{}-list", get(base));
    let active = Memo::new(move |_| state.with(Listbox::active));
    let cell = move |(i, o): (usize, ColorOption)| {
        let selected = Memo::new(move |_| current.get() == Some(i));
        let is_active = Memo::new(move |_| active.get() == Some(i));
        let hover = move |_: MouseEvent| {
            if !is_active.try_get_untracked().unwrap_or(true) {
                state.try_update(|state| state.hover(i));
            }
        };
        let mark = move || {
            classes!(
                class::COLOR_OPTION_MARK,
                (!selected.get()).then_some(class::OFF)
            )
        };
        view! {
            <div id=option_id(&get(base), i) role="option"
                class=move || color_option(is_active.get())
                aria-selected=move || selected.get().to_string() aria-label=o.label.clone()
                title=o.label on:click=move |_| pick(i) on:mousemove={hover}>
                {swatch(o.value)}
                <span class={mark} aria-hidden="true"><Icon glyph=Glyph::Check /></span>
            </div>
        }
    };
    let cells = move || {
        get(options)
            .into_iter()
            .enumerate()
            .map(cell)
            .collect_view()
    };
    let part = move |part: &'static str| {
        custom_attribute(ATTR, move || {
            own(testid).map(|testid| format!("{testid}-{part}"))
        })
    };
    let has_custom = Memo::new(move |_| own(custom).is_some());
    let custom_row = move || {
        has_custom.get().then(|| {
            view! {
                <label class=class::COLOR_CUSTOM>
                    <span class=class::COLOR_CUSTOM_LABEL>{text(custom)}</span>
                    <input node_ref=input type="color" class=class::COLOR_CUSTOM_INPUT
                        prop:value=move || color_input_value(&own(value).unwrap_or_default())
                        on:change=move |e| {
                            choose(event_target_value(&e));
                            focus(face);
                        }
                        {..part("custom")} />
                </label>
            }
        })
    };
    let face_width = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        if open.get() {
            after_render(move || {
                let face = untrack(|| face.cast::<HtmlElement>());
                face_width.try_set(face.map(|face| face.offset_width()));
            });
        }
    });
    let style = move || {
        let mut style = get(placed)?.style();
        if let Some(w) = face_width.get() {
            style.push_str(&format!(" --listbox-anchor-width: {w}px;"));
        }
        if let Some(w) = get(held) {
            style.push_str(&format!(" --listbox-open-width: {w}px;"));
        }
        Some(style)
    };
    let popup = move || {
        view! {
            <div node_ref=list class=move || color_list(is_placed.get()) style={style}
                on:keydown=move |e| {
                    list_key(&e);
                    placing.escape(&e);
                }>
                // Focus stays on the face while the grid is pressed.
                <div id=list_id role="listbox" class=class::COLOR_GRID aria-label=text(label)
                    style=move || format!("--color-select-columns: {};", columns.get())
                    on:mousedown=|e: MouseEvent| e.prevent_default() {..part("options")}>
                    {cells}
                </div>
                {custom_row}
            </div>
        }
    };
    let popup = move || open.get().then(|| overlays.portal(popup));

    let name = Memo::new(move |_| {
        let value = own(value)?;
        let option = options.try_with(|options| {
            let option = options.get(color_index(options, Some(&value))?);
            option.map(|o| o.label.clone())
        });
        option.flatten().or((!value.is_empty()).then_some(value))
    });
    let shown = move || {
        let (placeholder, name) = (own(placeholder), name.get());
        let muted = name.is_none() && placeholder.is_some();
        let shown = name.or(placeholder);
        let muted = muted.then_some(class::COLOR_SELECT_PLACEHOLDER);
        view! { <span class=classes!(class::COLOR_SELECT_LABEL, muted)>{shown}</span> }
    };
    let words = move || {
        (get(width) != ColorSelectWidth::Swatch).then(|| {
            view! {
                {shown}
                <span class=class::COLOR_SELECT_CHEVRON aria-hidden="true">
                    <Icon glyph=Glyph::ChevronDown />
                </span>
            }
        })
    };
    let classes = move || {
        let field = ColorSelectField::default()
            .size(get(size))
            .width(get(width))
            .invalid(get(invalid))
            .disabled(get(disabled))
            .busy(get(busy));
        classes!(field.classes(), own(class))
    };
    let active_id = move || {
        let active = active.get().filter(|_| open.get());
        active.map(|i| option_id(&get(base), i))
    };
    let released = use_released(swallow);
    view! {
        <button node_ref=face type="button" id=text(field.id) class={classes} role="combobox"
            aria-haspopup="listbox" aria-expanded=move || open.get().to_string()
            aria-controls=move || open.get().then(list_id) aria-activedescendant={active_id}
            aria-label=move || face_label(own(label).as_deref(), name.get().as_deref())
            aria-describedby=text(field.describedby)
            aria-invalid=move || get(invalid).then_some("true")
            aria-busy=move || get(busy).then_some("true")
            disabled=is(disabled) on:click={click} on:keyup={released}
            on:mousedown=move |_| { swallow.try_set_value(false); }
            on:keydown=move |e| {
                face_key(&e);
                placing.escape(&e);
            }
            {..custom_attribute(ATTR, text(testid))}>
            {move || swatch(own(value).unwrap_or_default())}
            {words}
        </button>
        {popup}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_and_states_are_modifiers() {
        let face = ColorSelectField::default()
            .size(InputSize::Small)
            .width(ColorSelectWidth::Fill)
            .busy(true);
        assert_eq!(
            face.classes(),
            [
                class::INPUT_BOX,
                class::SMALL,
                class::BUSY,
                class::COLOR_SELECT,
                class::FILL
            ]
            .join(" ")
        );
        assert_eq!(
            color_swatch(true),
            [class::COLOR_SWATCH, class::NONE].join(" ")
        );
        assert_eq!(color_list(false), class::COLOR_LIST);
        assert_eq!(
            color_option(true),
            [class::COLOR_OPTION, class::ACTIVE].join(" ")
        );
    }

    #[test]
    fn a_custom_colour_is_named_by_itself() {
        let options = [ColorOption::new("", "None"), ColorOption::new("red", "Red")];
        assert_eq!(color_name(&options, ""), "None");
        assert_eq!(color_name(&options, "red"), "Red");
        assert_eq!(color_name(&options, "#abcdef"), "#abcdef");
        assert_eq!(color_index(&options, None), None);
    }
}
