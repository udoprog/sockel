mod actions;
mod badges;
mod buttons;
mod code_editor;
mod code_snippet;
mod color_select;
mod confirms;
mod conversation;
mod dialog;
mod disclosures;
mod drops;
mod features;
mod fields;
mod file_browser;
mod foundations;
mod heads;
mod icons;
mod inputs;
mod intro;
mod lanes;
mod layout;
mod library;
mod loading;
mod manual;
mod media;
mod menus;
mod mixins;
mod notices;
mod overlays;
mod pagers;
mod picker;
mod pickers;
mod popover;
mod property_list;
mod quantities;
mod reference;
mod reorder;
mod reorder_tree;
mod rows;
mod select;
mod shell;
mod shortcuts;
mod steppers;
mod structures;
mod styles;
mod tables;
mod tabs;
mod time;
mod toasts;
mod toggles;
mod tooltips;
mod translations;

use yew::prelude::*;

use sockel::Head;

use crate::class;
use crate::probe::{Across, Hold, Size};

/// The kinds the navigation groups pages by, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Start,
    Foundations,
    Actions,
    Feedback,
    Inputs,
    Layout,
    Lists,
    Media,
    Navigation,
    Overlays,
    Pickers,
}

impl Group {
    pub const ALL: [Group; 11] = [
        Group::Start,
        Group::Foundations,
        Group::Actions,
        Group::Feedback,
        Group::Inputs,
        Group::Layout,
        Group::Lists,
        Group::Media,
        Group::Navigation,
        Group::Overlays,
        Group::Pickers,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Group::Start => "Start",
            Group::Foundations => "Foundations",
            Group::Actions => "Actions",
            Group::Feedback => "Feedback & status",
            Group::Inputs => "Inputs & forms",
            Group::Layout => "Layout",
            Group::Lists => "Lists & tables",
            Group::Media => "Media",
            Group::Navigation => "Navigation",
            Group::Overlays => "Overlays & menus",
            Group::Pickers => "Pickers & selects",
        }
    }
}

/// The page shown for an unknown address.
pub const FALLBACK: &str = "intro";

/// The indexes into `PAGES` of a group's pages, alphabetical by title.
pub fn in_group(group: Group) -> Vec<usize> {
    let mut found: Vec<usize> = (0..PAGES.len())
        .filter(|&index| PAGES[index].group == group)
        .collect();
    found.sort_by_key(|&index| PAGES[index].title.to_lowercase());
    found
}

pub struct Page {
    /// The page's address, after the `#`.
    pub id: &'static str,
    pub title: &'static str,
    pub group: Group,
    /// What the page is about, under its title.
    pub about: &'static str,
    /// The names exported from sockel that the page shows (its component,
    /// props and enums).
    pub covers: &'static [&'static str],
    pub render: fn() -> Html,
    /// The boxes the stability probe checks hold across the page's states.
    pub holds: &'static [Hold],
}

/// The states of a ConfirmInline that keep its box: not its label, size or icon.
const ASKING: Across = Across::Only(&[
    "danger", "disabled", "busy", "asking", "variant", "focus", "click",
]);

const fn hold(part: &'static str, size: Size, across: Across) -> Hold {
    Hold { part, size, across }
}

/// A page with no states for the probe to cycle.
#[cfg(test)]
const UNPROBED: &[&str] = &[
    "intro",
    "reference",
    "features",
    "mixins",
    "styles",
    "translations",
];

/// Every page, in the navigation's order. A name sockel exports must be in
/// some page's `covers`, which the test below checks.
pub const PAGES: &[Page] = &[
    Page {
        id: "intro",
        title: "Introduction",
        group: Group::Start,
        about: "An overview of Sockel with interactive demos of layout stability and theming, plus a quick setup guide. Pick any component in the sidebar to inspect its props and copy its Yew markup.",
        covers: &[],
        render: || html! { <intro::IntroPage /> },
        holds: &[],
    },
    Page {
        id: "stack",
        title: "Stack",
        group: Group::Layout,
        about: "A vertical layout container that stacks child elements with consistent spacing from Sockel's gap scale. Use it for forms, page sections, and lists instead of adding manual margins between items.",
        covers: &["Stack", "StackProps", "Gap"],
        render: || html! { <layout::StackPage /> },
        holds: &[
            hold(sockel::class::STACK, Size::Width, Across::All),
            hold(sockel::class::STACK, Size::Box, Across::Only(&["tag"])),
            hold(class::SAMPLE, Size::Box, Across::Only(&["tag"])),
        ],
    },
    Page {
        id: "cluster",
        title: "Cluster",
        group: Group::Layout,
        about: "A horizontal flex row that wraps onto new lines when space runs out and aligns its items consistently. Use it for tag groups, metadata rows, and inline controls.",
        covers: &["Cluster", "ClusterProps", "Justify", "Align"],
        render: || html! { <layout::ClusterPage /> },
        holds: &[
            hold(
                sockel::class::CLUSTER,
                Size::Width,
                Across::Except(&["inline"]),
            ),
            hold(sockel::class::CLUSTER, Size::Box, Across::Only(&["tag"])),
            hold(class::SAMPLE, Size::Box, Across::Only(&["tag"])),
        ],
    },
    Page {
        id: "action-group",
        title: "ActionGroup",
        group: Group::Actions,
        about: "A horizontal group for the action buttons at the foot of a form, panel, or section, placing the primary action first.",
        covers: &["ActionGroup", "ActionGroupProps", "action_group"],
        render: || html! { <actions::ActionGroupPage /> },
        holds: &[hold(
            sockel::class::ICONED,
            Size::Height,
            Across::Except(&["Buttons"]),
        )],
    },
    Page {
        id: "button",
        title: "Button",
        group: Group::Actions,
        about: "A button—or a link styled like one—for triggering actions, toggling state, or navigating. It holds its width when showing a loading spinner or changing state, so neighbouring controls do not shift.",
        covers: &[
            "Button",
            "ButtonProps",
            "ButtonVariant",
            "ButtonSize",
            "button",
        ],
        render: || html! { <buttons::ButtonPage /> },
        holds: &[
            hold(
                sockel::class::BUTTON,
                Size::Box,
                Across::Only(&[
                    "pressed",
                    "busy",
                    "disabled",
                    "href (a link)",
                    "focus",
                    "click",
                ]),
            ),
            hold(
                sockel::class::BUTTON,
                Size::Height,
                Across::Except(&["size"]),
            ),
        ],
    },
    Page {
        id: "checkbox",
        title: "Checkbox",
        group: Group::Inputs,
        about: "A native checkbox with optional indeterminate state for multi-select lists and settings. It keeps a fixed size across checked, mixed, hovered, and focused states so neighbouring controls never shift.",
        covers: &["Checkbox", "CheckboxProps", "checkbox"],
        render: || html! { <toggles::CheckboxPage /> },
        holds: &[hold(sockel::class::CHECKBOX_MARK, Size::Both, Across::All)],
    },
    Page {
        id: "switch",
        title: "Switch",
        group: Group::Inputs,
        about: "An immediate on/off toggle switch with a built-in busy spinner for asynchronous saves. Its track and thumb stay the same size in every state so nearby labels never move.",
        covers: &["Switch", "SwitchProps", "switch"],
        render: || html! { <toggles::SwitchPage /> },
        holds: &[
            hold(sockel::class::SWITCH_TRACK, Size::Both, Across::All),
            hold(sockel::class::SWITCH_THUMB, Size::Both, Across::All),
        ],
    },
    Page {
        id: "choice",
        title: "Choice",
        group: Group::Inputs,
        about: "A segmented control for choosing one option (or several with multiple enabled) from a short list. Selection changes only the background colour, so every option keeps its width.",
        covers: &[
            "Choice",
            "ChoiceProps",
            "ChoiceOption",
            "ChoiceFit",
            "ChoiceStack",
            "choice",
        ],
        render: || html! { <toggles::ChoicePage /> },
        holds: &[
            hold(
                sockel::class::CHOICE,
                Size::Height,
                Across::Except(&["small"]),
            ),
            hold(
                sockel::class::CHOICE_OPTION,
                Size::Box,
                Across::Only(&["Selected", "invalid", "disabled", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "option-card",
        title: "OptionCard",
        group: Group::Inputs,
        about: "A radio button or checkbox presented as a clickable card with a label and optional description. Selection updates only its border and fill colours so the card never resizes.",
        covers: &[
            "OptionCard",
            "OptionCardProps",
            "OptionCardKind",
            "option_card",
        ],
        render: || html! { <toggles::OptionCardPage /> },
        holds: &[
            hold(sockel::class::CHECKBOX_MARK, Size::Both, Across::All),
            hold(
                sockel::class::OPTION_CARD,
                Size::Both,
                Across::Except(&["Description"]),
            ),
        ],
    },
    Page {
        id: "chip",
        title: "ChipToggle",
        group: Group::Inputs,
        about: "Toggleable filter chips with optional item counts, arranged in a ChipList. The list keeps at least one row of height even when empty so content below never jumps.",
        covers: &[
            "ChipToggle",
            "ChipToggleProps",
            "ChipList",
            "ChipListProps",
            "chip_count",
        ],
        render: || html! { <toggles::ChipPage /> },
        holds: &[
            hold(
                sockel::class::CHIP_LIST,
                Size::Height,
                Across::Only(&["Chips=1", "Chips=0 (empty)"]),
            ),
            hold(
                sockel::class::CHIP,
                Size::Both,
                Across::Only(&[
                    "Count=7", "Count=0", "Count=42", "disabled", "focus", "click",
                ]),
            ),
        ],
    },
    Page {
        id: "chip-item",
        title: "Chip",
        group: Group::Inputs,
        about: "A compact chip for displaying a tag, person, link, button, or removable item with an optional leading avatar or icon. Every variant shares the same height so rows stay aligned.",
        covers: &["Chip", "ChipProps", "chip"],
        render: || html! { <toggles::ChipItemPage /> },
        holds: &[hold(sockel::class::CHIP, Size::Height, Across::All)],
    },
    Page {
        id: "field",
        title: "Field",
        group: Group::Inputs,
        about: "A vertical form field wrapper combining a label, control, hint, and validation error. Enabling reserve_error holds space for the error line so showing an error never pushes lower fields down, and Sockel controls inside inherit its id and error state automatically.",
        covers: &[
            "Field",
            "FieldProps",
            "FieldContext",
            "use_field",
            "field",
            "field_error",
            "field_describedby",
            "FieldInputs",
            "field_inputs",
        ],
        render: || html! { <fields::FieldPage /> },
        holds: &[
            hold(sockel::class::FIELD, Size::Width, Across::All),
            hold(
                sockel::class::FIELD,
                Size::Height,
                Across::Only(&["error", "required", "disabled", "busy", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "form-rows",
        title: "FormRows",
        group: Group::Inputs,
        about: "A responsive form grid whose rows share an aligned label column on wide screens and stack labels above controls on phones, alongside Fieldset and FieldCheck for grouping and checkboxes.",
        covers: &[
            "FormRows",
            "FormRowsProps",
            "FormRow",
            "form_row",
            "form_rows",
            "Fieldset",
            "FieldsetProps",
            "FieldCheck",
            "FieldCheckProps",
        ],
        render: || html! { <fields::FormRowsPage /> },
        holds: &[
            hold(sockel::class::FORM_ROWS, Size::Width, Across::All),
            hold(
                sockel::class::FORM_CONTROL,
                Size::Width,
                Across::Except(&["wide_labels", "label"]),
            ),
            hold(
                sockel::class::FORM_ROW,
                Size::Height,
                Across::Only(&["error", "required", "disabled", "busy", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "pill",
        title: "Pill",
        group: Group::Feedback,
        about: "A tinted status or category tag with a leading tone dot or icon, or an interactive button when on_click is set. It keeps the same height and box across tones and hover states.",
        covers: &["Pill", "PillProps", "Tone", "pill"],
        render: || html! { <badges::PillPage /> },
        holds: &[
            hold(sockel::class::PILL, Size::Height, Across::All),
            hold(
                sockel::class::PILL,
                Size::Both,
                Across::Only(&["Tone", "on_click (a button)", "disabled", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "text-input",
        title: "TextInput",
        group: Group::Inputs,
        about: "Single-line text inputs (optionally with an inline unit suffix), multi-line Textarea controls, and styling for native selects that all share Sockel's control heights and borders.",
        covers: &[
            "TextInput",
            "TextInputProps",
            "Textarea",
            "TextareaProps",
            "InputKind",
            "InputSize",
            "input",
            "input_box",
            "native_select",
            "textarea",
        ],
        render: || html! { <inputs::TextInputPage /> },
        holds: &[
            hold(
                sockel::class::INPUT,
                Size::Both,
                Across::Except(&["Size", "Text"]),
            ),
            hold(
                sockel::class::INPUT_BOX,
                Size::Both,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel::class::INPUT_CONTROL,
                Size::Box,
                Across::Except(&["Size", "Unit"]),
            ),
            hold(
                sockel::class::TEXTAREA,
                Size::Both,
                Across::Except(&["Size"]),
            ),
        ],
    },
    Page {
        id: "badge",
        title: "Badge",
        group: Group::Feedback,
        about: "A compact bordered badge for short counts or labels (with solid and corner-anchored styles), paired with Dot for minimal filled or hollow status indicators.",
        covers: &["Badge", "BadgeProps", "badge", "Dot", "DotProps", "dot"],
        render: || html! { <badges::BadgePage /> },
        holds: &[
            hold(
                sockel::class::BADGE,
                Size::Height,
                Across::Except(&["corner"]),
            ),
            hold(
                sockel::class::BADGE,
                Size::Both,
                Across::Only(&["Tone", "solid", "focus", "click"]),
            ),
            hold(sockel::class::DOT, Size::Both, Across::All),
        ],
    },
    Page {
        id: "count",
        title: "Count",
        group: Group::Feedback,
        about: "A numeric counter that reserves width for its maximum digit count and a plus sign. It can hide at zero while keeping its space so neighbouring text never shifts.",
        covers: &["Count", "CountProps", "count", "count_text"],
        render: || html! { <badges::CountPage /> },
        holds: &[hold(
            sockel::class::COUNT,
            Size::Box,
            Across::Except(&["Max"]),
        )],
    },
    Page {
        id: "status-label",
        title: "StatusLabel",
        group: Group::Feedback,
        about: "A live status readout that stays as wide as its longest state message and reserves space for an optional spinner. Switching from \"Loading...\" to \"Saved\" never moves adjacent controls.",
        covers: &["StatusLabel", "StatusLabelProps", "status_label"],
        render: || html! { <badges::StatusLabelPage /> },
        holds: &[
            hold(
                sockel::class::STATUS_LABEL,
                Size::Box,
                Across::Only(&["State", "focus", "click"]),
            ),
            hold(
                sockel::class::STATUS_SPINNER,
                Size::Box,
                Across::Only(&["State", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "search-field",
        title: "SearchField",
        group: Group::Inputs,
        about: "A search input with a leading search icon (or loading spinner) and a trailing clear button whose space is always reserved, so typing and clearing never shift the layout.",
        covers: &["SearchField", "SearchFieldProps"],
        render: || html! { <inputs::SearchFieldPage /> },
        holds: &[
            hold(
                sockel::class::INPUT_BOX,
                Size::Box,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel::class::INPUT_CONTROL,
                Size::Box,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel::class::INPUT_CLEAR,
                Size::Box,
                Across::Except(&["Size"]),
            ),
        ],
    },
    Page {
        id: "stepper",
        title: "Stepper",
        group: Group::Inputs,
        about: "A bounded numeric input flanked by minus and plus buttons, with decimal, snapping, and keyboard arrow support. Its input width is sized to the widest bound so stepping never shifts nearby controls.",
        covers: &[
            "Stepper",
            "StepperProps",
            "stepper",
            "step_from",
            "step_by",
            "step_within",
            "key_value",
            "key_step",
            "parse_number",
            "parse_decimal",
            "format_number",
        ],
        render: || html! { <steppers::StepperPage /> },
        holds: &[
            hold(
                sockel::class::STEPPER,
                Size::Both,
                Across::Except(&["Size", "Max", "Decimals", "fill", "text"]),
            ),
            hold(
                sockel::class::STEPPER_CONTROL,
                Size::Box,
                Across::Except(&["Size", "Max", "Decimals", "fill", "text"]),
            ),
            hold(
                sockel::class::STEPPER_BUTTON,
                Size::Box,
                Across::Except(&["Size", "Max", "Decimals", "fill", "text"]),
            ),
        ],
    },
    Page {
        id: "quantity-field",
        title: "QuantityField",
        group: Group::Inputs,
        about: "A numeric stepper paired with a unit selector that stores values in base units such as seconds or bytes, with an optional Off state. Both the number field and unit selector keep a fixed width across units.",
        covers: &[
            "QuantityField",
            "QuantityFieldProps",
            "Unit",
            "quantity",
            "durations",
            "byte_sizes",
            "readable_unit",
            "unit_bounds",
            "convert",
        ],
        render: || html! { <quantities::QuantityPage /> },
        holds: &[
            hold(
                sockel::class::QUANTITY,
                Size::Both,
                Across::Except(&["Size", "Units"]),
            ),
            hold(
                sockel::class::STEPPER,
                Size::Both,
                Across::Except(&["Size", "Units"]),
            ),
        ],
    },
    Page {
        id: "secret-input",
        title: "SecretInput",
        group: Group::Inputs,
        about: "A password or API key input with reveal, copy, and clear buttons that automatically re-masks revealed values after a short delay. All action slots hold their space even when empty so nothing shifts as you type or reveal.",
        covers: &["SecretInput", "SecretInputProps", "Reveal", "REVEAL_MS"],
        render: || html! { <steppers::SecretInputPage /> },
        holds: &[
            hold(
                sockel::class::INPUT_BOX,
                Size::Both,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel::class::INPUT_CONTROL,
                Size::Box,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel::class::INPUT_ACTION,
                Size::Box,
                Across::Except(&["Size"]),
            ),
        ],
    },
    Page {
        id: "input-group",
        title: "InputGroup",
        group: Group::Inputs,
        about: "A horizontal container that joins inputs, selects, and buttons with shared borders and matched heights, while allowing individual members to stand detached.",
        covers: &["InputGroup", "InputGroupProps", "group_classes"],
        render: || html! { <inputs::InputGroupPage /> },
        holds: &[
            hold(
                sockel::class::INPUT_GROUP,
                Size::Both,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel::class::INPUT,
                Size::Height,
                Across::Except(&["Size"]),
            ),
        ],
    },
    Page {
        id: "color-select",
        title: "ColorSelect",
        group: Group::Pickers,
        about: "A colour picker on the select pattern: a face of one width showing the chosen swatch and name, opening a grid of the app's palette (passed as data) and an optional custom colour. A pick, or a palette still loading, never changes the face's box.",
        covers: &[
            "ColorSelect",
            "ColorSelectProps",
            "ColorSelectWidth",
            "ColorOption",
            "color_select",
            "color_swatch",
            "color_list",
            "color_option",
            "color_index",
            "color_name",
            "color_input_value",
            "color_key",
        ],
        render: || html! { <color_select::ColorSelectPage /> },
        holds: &[
            hold(
                sockel::class::COLOR_SELECT,
                Size::Box,
                Across::Only(&[
                    "value",
                    "Label text",
                    "placeholder",
                    "custom",
                    "palette",
                    "columns",
                    "invalid",
                    "disabled",
                    "busy",
                    "focus",
                    "click",
                ]),
            ),
            hold(
                sockel::class::COLOR_SELECT,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(
                sockel::class::COLOR_SWATCH,
                Size::Box,
                Across::Only(&[
                    "value",
                    "Label text",
                    "palette",
                    "invalid",
                    "disabled",
                    "busy",
                ]),
            ),
        ],
    },
    Page {
        id: "select",
        title: "Select",
        group: Group::Pickers,
        about: "A field's box showing what is chosen, opening a listbox in the overlay layer while focus stays on it: a placeholder, disabled options, joined inside an InputGroup. Its face is as wide as its widest option or the placeholder (or its container's, Fill), so a pick never changes its width. Listbox is the list's keyboard state: the active option, PageUp and PageDown, type-ahead.",
        covers: &[
            "Select",
            "SelectProps",
            "SelectOption",
            "SelectWidth",
            "select",
            "chosen",
            "filter_matches",
            "picked",
            "Listbox",
            "ListKey",
            "printable",
            "LISTBOX_PAGE",
            "listbox",
            "listbox_option",
            "option_id",
        ],
        render: || html! { <select::SelectPage /> },
        holds: &[
            hold(
                sockel::class::SELECT,
                Size::Box,
                Across::Only(&[
                    "value",
                    "invalid",
                    "disabled",
                    "busy",
                    "an option disabled",
                    "descriptions",
                    "groups",
                    "filter",
                    "sheet",
                    "focus",
                    "click",
                ]),
            ),
            hold(
                sockel::class::SELECT,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(
                sockel::class::INPUT_GROUP,
                Size::Height,
                Across::Except(&["size"]),
            ),
        ],
    },
    Page {
        id: "search-select",
        title: "SearchSelect",
        group: Group::Pickers,
        about: "A text field filtering a listbox of options under it, in groups, with details: filtered here, or loaded elsewhere with results for an older query ignored (a loading row stands in). The list is one width and --picker-rows rows high, loading, loaded or empty. Off by default: a more-results row for paged results, a new-value row and free text.",
        covers: &[
            "SearchSelect",
            "SearchSelectProps",
            "SearchOption",
            "Listed",
            "listed",
            "search_matches",
            "search_select",
            "offers_new",
            "search_select_row",
        ],
        render: || html! { <pickers::SearchSelectPage /> },
        holds: &[
            hold(
                sockel::class::SEARCH_SELECT,
                Size::Box,
                Across::Only(&[
                    "options",
                    "Option text",
                    "invalid",
                    "disabled",
                    "focus",
                    "click",
                ]),
            ),
            hold(
                sockel::class::SEARCH_SELECT,
                Size::Height,
                Across::Except(&["size"]),
            ),
        ],
    },
    Page {
        id: "chip-select",
        title: "ChipSelect",
        group: Group::Pickers,
        about: "Removable chips of what is picked over a SearchSelect of what is not. The chip row keeps its height and the search its place as picks come and go; at the minimum no chip can be removed, and Backspace in the empty search removes the last chip.",
        covers: &["ChipSelect", "ChipSelectProps", "chip_select"],
        render: || html! { <pickers::ChipSelectPage /> },
        holds: &[
            hold(sockel::class::CHIP_LIST, Size::Height, Across::All),
            hold(sockel::class::SEARCH_SELECT, Size::Box, Across::All),
        ],
    },
    Page {
        id: "filter-picker",
        title: "FilterPicker",
        group: Group::Pickers,
        about: "A list's filter button, --filter-width wide: all, or the first choice and a count of the rest in a slot kept with none. It opens a multi-select listbox, an option for all first; a pick leaves it open.",
        covers: &[
            "FilterPicker",
            "FilterPickerProps",
            "FilterChoice",
            "filter_picker",
            "filter_summary",
            "toggled",
        ],
        render: || html! { <pickers::FilterPickerPage /> },
        holds: &[
            hold(sockel::class::FILTER_PICKER, Size::Box, Across::All),
            hold(sockel::class::FILTER_PICKER_COUNT, Size::Box, Across::All),
        ],
    },
    Page {
        id: "picker",
        title: "Picker",
        group: Group::Pickers,
        about: "A field of one width showing the current option, its icon and label, opening a ChoiceList below it: options with icon, mark, detail and badge slots, a search field over them past eight (ranked: labels starting with the text first), --picker-rows rows high however many match.",
        covers: &[
            "Picker",
            "PickerProps",
            "PickerOption",
            "PickerVariant",
            "SEARCH_FROM",
            "picker",
            "picker_matches",
        ],
        render: || html! { <picker::PickerPage /> },
        holds: &[
            hold(
                sockel::class::PICKER,
                Size::Box,
                Across::Only(&[
                    "options",
                    "Option text",
                    "icons",
                    "always_search",
                    "invalid",
                    "disabled",
                    "focus",
                    "click",
                ]),
            ),
            hold(
                sockel::class::PICKER,
                Size::Height,
                Across::Except(&["variant"]),
            ),
            hold(
                sockel::class::CHOICE_LIST_OPTIONS,
                Size::Flush(sockel::class::PICKER_POPUP),
                Across::Only(&["click"]),
            ),
        ],
    },
    Page {
        id: "picker-menu",
        title: "PickerMenu",
        group: Group::Pickers,
        about: "A button for an action that takes an option, such as adding one, opening the same searchable ChoiceList as a Picker; a pick closes it.",
        covers: &["PickerMenu", "PickerMenuProps"],
        render: || html! { <picker::PickerMenuPage /> },
        holds: &[
            hold(
                sockel::class::BUTTON,
                Size::Box,
                Across::Except(&["Option text", "chevron (PickerMenu, with an icon)", "field"]),
            ),
            hold(
                sockel::class::CHOICE_LIST_SEARCH,
                Size::Flush(sockel::class::PICKER_POPUP),
                Across::Only(&["click"]),
            ),
            hold(
                sockel::class::CHOICE_LIST_OPTIONS,
                Size::Flush(sockel::class::PICKER_POPUP),
                Across::Only(&["click"]),
            ),
        ],
    },
    Page {
        id: "choice-popup",
        title: "ChoicePopup",
        group: Group::Pickers,
        about: "A ChoiceList's popup below an opener the app renders itself (here a toggle showing how many are chosen), with a note and a Done button beside the list; Escape, Tab or a press outside closes it.",
        covers: &["ChoicePopup", "ChoicePopupProps"],
        render: || html! { <picker::ChoicePopupPage /> },
        holds: &[hold(sockel::class::BUTTON, Size::Height, Across::All)],
    },
    Page {
        id: "picker-dialog",
        title: "PickerDialog",
        group: Group::Pickers,
        about: "The searchable picker shell for a large set (languages, countries): a dialog holding a ChoiceList, single or multi-select, its search field focused. Shown inline too: filtering, no matches and multi never change its box.",
        covers: &[
            "PickerDialog",
            "PickerDialogProps",
            "ChoiceList",
            "ChoiceListProps",
        ],
        render: || html! { <picker::PickerDialogPage /> },
        holds: &[
            hold(
                sockel::class::CHOICE_LIST_OPTIONS,
                Size::Box,
                Across::Except(&["always_search"]),
            ),
            hold(sockel::class::CHOICE_LIST, Size::Width, Across::All),
        ],
    },
    Page {
        id: "file-browser",
        title: "FileBrowser",
        group: Group::Pickers,
        about: "A dialog choosing a path on a machine the browser cannot see, to open, to save to or a folder: a rail of places (a row on a phone; none when the app sends none), an editable location (Enter goes there), the directory's entries with hidden ones on request, and, saving, a name that warns when it replaces a file. Saving adds the first extension to a name with none. Double-click or Enter on a file chooses it; saving over an existing file asks first. An app adds places of its own with their label and mark. Choosing a folder lists only directories and chooses the one on screen. The app answers each ListRequest; here a made-up machine does. Open it, browse, pick a .gz with the filter on.",
        covers: &[
            "FileBrowser",
            "FileBrowserProps",
            "FileBrowserMode",
            "ListRequest",
            "Listing",
            "ListingEntry",
            "EntryKind",
            "Place",
            "PlaceKind",
            "file_browser_note",
            "file_browser_body",
        ],
        render: || html! { <file_browser::FileBrowserPage /> },
        holds: &[hold(sockel::class::BUTTON, Size::Box, Across::All)],
    },
    Page {
        id: "icon-button",
        title: "IconButton",
        group: Group::Actions,
        about: "A lightweight button wrapper that aligns an app-supplied icon alongside a label—or renders an icon on its own—using your own button classes.",
        covers: &["IconButton", "IconButtonProps", "icon_button"],
        render: || html! { <actions::IconButtonPage /> },
        holds: &[
            hold(
                sockel::class::ICONED,
                Size::Box,
                Across::Only(&["disabled", "dialog", "label (aria-label)", "focus", "click"]),
            ),
            hold(
                sockel::class::ICONED,
                Size::Height,
                Across::Except(&["Small"]),
            ),
        ],
    },
    Page {
        id: "icon",
        title: "Icon",
        group: Group::Media,
        about: "Renders Sockel's built-in glyphs or your app's own named icons inside a fixed 1em box. Swapping the active IconSet or rendering a missing icon never changes surrounding layout.",
        covers: &[
            "Icon",
            "IconProps",
            "IconSet",
            "Glyph",
            "icon",
            "use_icon",
            "use_icon_named",
            "use_icons",
        ],
        render: || html! { <icons::IconPage /> },
        holds: &[
            hold(
                sockel::class::GLYPH,
                Size::Both,
                Across::Only(&["Icon set", "icon", "disabled", "focus", "click"]),
            ),
            hold(
                sockel::class::ICONED,
                Size::Height,
                Across::Only(&["Icon set", "icon", "disabled", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "image",
        title: "Image",
        group: Group::Media,
        about: "An image frame with a required aspect ratio that reserves its exact dimensions before loading. Loading, failed, and empty states render placeholders inside the same box so the page never jumps.",
        covers: &["Image", "ImageProps", "Ratio", "Status", "image"],
        render: || html! { <media::ImagePage /> },
        holds: &[
            hold(
                sockel::class::IMAGE,
                Size::Width,
                Across::Except(&["Width"]),
            ),
            hold(
                sockel::class::IMAGE,
                Size::Box,
                Across::Only(&["Source", "alt", "lazy", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "avatar",
        title: "Avatar",
        group: Group::Media,
        about: "A circular fixed-size portrait that falls back to the person's initials while loading, when empty, or if the image fails. All states share the same dimensions so rows and headers never shift.",
        covers: &["Avatar", "AvatarProps", "AvatarSize", "avatar", "initials"],
        render: || html! { <media::AvatarPage /> },
        holds: &[
            hold(sockel::class::AVATAR, Size::Both, Across::Except(&["Size"])),
            hold(
                sockel::class::AVATAR,
                Size::Box,
                Across::Only(&["Source", "Name", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "notice",
        title: "Notice",
        group: Group::Feedback,
        about: "An inline message banner in a semantic tone with an optional icon, action button, and close button. Dismissing a notice collapses its space by design.",
        covers: &["Notice", "NoticeProps", "notice"],
        render: || html! { <notices::NoticePage /> },
        holds: &[
            hold(
                sockel::class::NOTICE,
                Size::Width,
                Across::Except(&["Shown", "click"]),
            ),
            hold(
                sockel::class::NOTICE,
                Size::Height,
                Across::Only(&["tone", "focus"]),
            ),
        ],
    },
    Page {
        id: "error-box",
        title: "ErrorBox",
        group: Group::Feedback,
        about: "An alert box for failed requests or operations, displaying a message, technical causes, and an optional retry button whose width stays fixed while retrying.",
        covers: &["ErrorBox", "ErrorBoxProps", "error_box"],
        render: || html! { <notices::ErrorBoxPage /> },
        holds: &[
            hold(sockel::class::ERROR_BOX, Size::Width, Across::All),
            hold(
                sockel::class::BUTTON,
                Size::Box,
                Across::Only(&["retrying", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "empty-state",
        title: "EmptyState",
        group: Group::Feedback,
        about: "A placeholder message for an empty list, table, or view, with an optional icon, hint, and call-to-action buttons. Its compact mode matches the height of a single list row.",
        covers: &["EmptyState", "EmptyStateProps", "empty_state"],
        render: || html! { <notices::EmptyStatePage /> },
        holds: &[
            hold(sockel::class::EMPTY_STATE, Size::Width, Across::All),
            hold(
                sockel::class::EMPTY_STATE,
                Size::Height,
                Across::Except(&["compact"]),
            ),
        ],
    },
    Page {
        id: "spinner",
        title: "Spinner",
        group: Group::Feedback,
        about: "An inline animated loading indicator that inherits the surrounding text colour and keeps a consistent icon box size. Use it in custom controls or alongside status text.",
        covers: &["Spinner", "SpinnerProps"],
        render: || html! { <loading::SpinnerPage /> },
        holds: &[hold(sockel::class::SPINNER, Size::Both, Across::All)],
    },
    Page {
        id: "skeleton",
        title: "Skeleton",
        group: Group::Feedback,
        about: "Loading placeholders shaped to match text lines, blocks, list rows, or fixed-ratio images so the page layout stays steady when content arrives.",
        covers: &["Skeleton", "SkeletonProps", "SkeletonShape", "skeleton"],
        render: || html! { <loading::SkeletonPage /> },
        holds: &[hold(
            sockel::class::SKELETON,
            Size::Box,
            Across::Only(&["RowList beside", "focus", "click"]),
        )],
    },
    Page {
        id: "loadable",
        title: "Loadable",
        group: Group::Feedback,
        about: "A wrapper that handles loading, ready, empty, and error states in one container. It holds its previous height during reloads so content below never jumps, and delays the empty state briefly to prevent flashing.",
        covers: &["Loadable", "LoadableProps", "LoadState"],
        render: || html! { <loading::LoadablePage /> },
        holds: &[
            hold(sockel::class::LOADABLE, Size::Width, Across::All),
            hold(
                sockel::class::LOADABLE,
                Size::Height,
                Across::Only(&["state=Loading", "state=Ready", "placeholder", "retrying"]),
            ),
        ],
    },
    Page {
        id: "lightbox",
        title: "Lightbox",
        group: Group::Media,
        about: "A full-screen image viewer with keyboard and swipe navigation, multi-step zoom with scroll-to-pan, and captions. Header and caption bands keep fixed heights and the underlying page stays locked in place.",
        covers: &[
            "Lightbox",
            "LightboxProps",
            "LightboxItem",
            "LightboxKey",
            "LIGHTBOX_ZOOMS",
            "lightbox",
            "lightbox_key",
            "swipe_step",
        ],
        render: || html! { <conversation::LightboxPage /> },
        holds: &[hold(sockel::class::IMAGE, Size::Box, Across::All)],
    },
    Page {
        id: "manual",
        title: "Manual",
        group: Group::Navigation,
        about: "A manual rendered by trug-manual: the contents and a group per heading of its contents page, the pages a page links to nested under it, the current one marked; beside them the page, with a link to its source, or a not-found page. The window title helper names the page and the site. Behind the opt-in `manual` feature; routing and scrolling to a heading stay the app's. The pages here are routed by the address.",
        covers: &[
            "Manual",
            "ManualProps",
            "ManualRef",
            "manual",
            "manual_title",
        ],
        render: || html! { <manual::ManualPage /> },
        holds: &[hold(sockel::class::MANUAL_NAV, Size::Width, Across::All)],
    },
    Page {
        id: "log-view",
        title: "LogView and LogGroup",
        group: Group::Lists,
        about: "An auto-following scroll container for streaming logs or transcripts, paired with collapsible LogGroup sections. When you scroll up to read older lines, it pauses following and floats a Jump to latest button with an unread count without shifting content.",
        covers: &[
            "LogView",
            "LogViewProps",
            "LogGroup",
            "LogGroupProps",
            "LOG_END_SLOP",
            "at_end",
            "log_view",
            "log_group",
        ],
        render: || html! { <conversation::LogViewPage /> },
        holds: &[hold(sockel::class::LOG_VIEW, Size::Box, Across::All)],
    },
    Page {
        id: "code-editor",
        title: "CodeEditor",
        group: Group::Inputs,
        about: "A language-agnostic code editor built on a native textarea with app-supplied syntax highlighting, line numbers, diagnostic underlines, indentation helpers, and cursor-anchored completions. Pass a size prop to use it as a compact single-line expression input beside regular form fields.",
        covers: &[
            "CodeEditor",
            "CodeEditorProps",
            "CodeSpan",
            "CodeToken",
            "Completion",
            "CompletionQuery",
            "Completions",
            "Diagnostic",
            "Severity",
            "char_to_byte",
            "code_editor",
            "code_editor_compact",
            "code_editor_insert",
        ],
        render: || html! { <code_editor::CodeEditorPage /> },
        holds: &[hold(sockel::class::CODE_EDITOR, Size::Width, Across::All)],
    },
    Page {
        id: "code-snippet",
        title: "CodeSnippet",
        group: Group::Feedback,
        about: "Read-only code rendered verbatim with syntax highlighting and severity-coloured diagnostic underlines that reveal messages on hover. Use it as a horizontally scrolling block (including inside an ErrorBox) or inline within text.",
        covers: &["CodeSnippet", "CodeSnippetProps", "code_snippet"],
        render: || html! { <code_snippet::CodeSnippetPage /> },
        holds: &[hold(
            sockel::class::CODE_SNIPPET,
            Size::Width,
            Across::Except(&["inline", "in ErrorBox"]),
        )],
    },
    Page {
        id: "composer",
        title: "Composer",
        group: Group::Inputs,
        about: "An auto-growing message box for chats and comment threads with keyboard send shortcuts, drag-and-drop or pasted file attachments, and automatic per-key draft persistence.",
        covers: &[
            "Composer",
            "ComposerProps",
            "ComposerMessage",
            "ComposeKey",
            "compose_key",
            "composed",
            "composer",
            "composer_draft",
            "set_composer_draft",
        ],
        render: || html! { <conversation::ComposerPage /> },
        holds: &[hold(sockel::class::COMPOSER, Size::Width, Across::All)],
    },
    Page {
        id: "property-list",
        title: "PropertyList and InlineEdit",
        group: Group::Inputs,
        about: "Aligned label-and-value rows for inspecting and editing an entity's properties in place, using InlineEdit for text or Picker and Select for choices. Rows read as plain text until hovered or focused and keep their height while editing.",
        covers: &[
            "PropertyList",
            "PropertyListProps",
            "PropertyRow",
            "PropertyRowProps",
            "InlineEdit",
            "InlineEditProps",
            "EditKey",
            "edit_key",
            "inline_edit",
            "property_list",
            "property_row",
        ],
        render: || html! { <property_list::PropertyListPage /> },
        holds: &[
            hold(sockel::class::PROPERTY_LIST, Size::Width, Across::All),
            hold(
                sockel::class::PROPERTY_LABEL,
                Size::Width,
                Across::Except(&["Labels"]),
            ),
        ],
    },
    Page {
        id: "time",
        title: "Time",
        group: Group::Feedback,
        about: "A relative timestamp or formatted local date rendered with tabular numerals in a fixed width so ticking updates never shift neighbouring columns. Every Time component shares a single timer that wakes only when a label's text changes.",
        covers: &[
            "Time",
            "TimeProps",
            "TimeStyle",
            "TimeText",
            "JUST_NOW",
            "now_seconds",
            "time",
            "time_next",
            "time_text",
            "use_wake_at",
        ],
        render: || html! { <time::TimePage /> },
        holds: &[hold(
            sockel::class::TIME,
            Size::Width,
            Across::Except(&["style"]),
        )],
    },
    Page {
        id: "shortcuts",
        title: "Shortcuts and Kbd",
        group: Group::Actions,
        about: "Keyboard shortcut registration, scoped shortcut layers, an auto-generated help dialog, and platform-aware keycap badges.",
        covers: &[
            "Chord",
            "Kbd",
            "KbdProps",
            "Shortcut",
            "ShortcutHelp",
            "ShortcutHelpProps",
            "is_apple",
            "kbd",
            "shortcut_applies",
            "use_shortcut",
            "use_shortcut_layer",
            "use_shortcut_list",
        ],
        render: || html! { <shortcuts::ShortcutsPage /> },
        holds: &[hold(
            sockel::class::KBD_KEY,
            Size::Height,
            Across::Except(&["keys"]),
        )],
    },
    Page {
        id: "toast",
        title: "Toast",
        group: Group::Feedback,
        about: "A transient notification anchored at the bottom of the viewport with an optional undo action and keyboard shortcut. Because ToastHost sits in the overlay layer, toasts never shift page content and pause their timer on hover or focus.",
        covers: &[
            "Toast",
            "ToastProps",
            "ToastHost",
            "ToastHostProps",
            "TOAST_MS",
            "toast",
            "toast_host",
        ],
        render: || html! { <toasts::ToastPage /> },
        holds: &[
            hold(
                sockel::class::TOAST,
                Size::Width,
                Across::Only(&["Live toast", "raised", "focus", "click"]),
            ),
            hold(
                sockel::class::TOAST,
                Size::Height,
                Across::Only(&[
                    "tone",
                    "icon",
                    "action",
                    "shortcut",
                    "duration",
                    "raised",
                    "Live toast",
                ]),
            ),
            hold(
                class::SAMPLE,
                Size::Box,
                Across::Only(&[
                    "raised",
                    "duration",
                    "shortcut",
                    "Live toast",
                    "focus",
                    "click",
                ]),
            ),
        ],
    },
    Page {
        id: "save-bar",
        title: "SaveBar",
        group: Group::Feedback,
        about: "A form footer for unsaved changes with Save and Discard actions and an automatic browser unload warning while dirty. It always keeps its height in the layout even when hidden so the first edit never shifts content below.",
        covers: &[
            "SaveBar",
            "SaveBarProps",
            "UnloadGuard",
            "save_bar",
            "unsaved",
            "use_unload_guard",
        ],
        render: || html! { <toasts::SaveBarPage /> },
        holds: &[
            hold(
                sockel::class::SAVE_BAR,
                Size::Box,
                Across::Except(&["status", "label"]),
            ),
            hold(sockel::class::SAVE_BAR, Size::Width, Across::All),
            hold(
                class::SAMPLE,
                Size::Box,
                Across::Except(&["status", "label"]),
            ),
        ],
    },
    Page {
        id: "row-list",
        title: "RowList",
        group: Group::Lists,
        about: "A structured vertical list of rows, each with a primary name, optional detail line, and trailing controls. Divider borders are always reserved so toggling dividers or hovering never shifts row height.",
        covers: &[
            "RowList",
            "RowListProps",
            "RowListItem",
            "RowListItemProps",
            "row_list",
            "row_list_item",
        ],
        render: || html! { <rows::RowListPage /> },
        holds: &[
            hold(sockel::class::ROW_LIST, Size::Width, Across::All),
            hold(
                sockel::class::ROW_LIST_ITEM,
                Size::Box,
                Across::Only(&["divided", "boxed", "Actions", "overlay", "focus", "click"]),
            ),
            hold(
                sockel::class::ROW_LIST_ITEM,
                Size::Height,
                Across::Except(&["Detail", "Name", "top", "Rows", "State"]),
            ),
        ],
    },
    Page {
        id: "pick-row",
        title: "PickRow",
        group: Group::Lists,
        about: "A full-width clickable list row for selecting one item from a list, such as in a master-detail view or chooser. Hover, focus, and selection highlight the background without changing the row's size.",
        covers: &["PickRow", "PickRowProps", "pick_row"],
        render: || html! { <rows::PickRowPage /> },
        holds: &[
            hold(sockel::class::PICK_ROW, Size::Width, Across::All),
            hold(
                sockel::class::PICK_ROW,
                Size::Height,
                Across::Except(&["Detail", "Name"]),
            ),
            hold(
                sockel::class::PICK_ROW,
                Size::Box,
                Across::Only(&["disabled", "mark", "Trailing", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "selection-bar",
        title: "SelectionBar",
        group: Group::Lists,
        about: "A bulk-action bar placed below a list to show how many items are selected and offer batch actions. It reserves its height in the flow even when nothing is selected, so checking the first row never shifts the page.",
        covers: &["SelectionBar", "SelectionBarProps", "selection_bar"],
        render: || html! { <rows::SelectionBarPage /> },
        holds: &[
            hold(sockel::class::SELECTION_BAR, Size::Height, Across::All),
            hold(
                sockel::class::SELECTION_BAR,
                Size::Box,
                Across::Only(&["picked", "Label", "busy", "disabled", "focus", "click"]),
            ),
            hold(
                sockel::class::ROW_LIST,
                Size::Box,
                Across::Only(&["picked", "busy", "sticky", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "action-row",
        title: "ActionRow",
        group: Group::Lists,
        about: "A compact group of action buttons for a row or item, optionally overlaying the end of its row on hover or focus so long titles keep their full width.",
        covers: &["ActionRow", "ActionRowProps", "action_row"],
        render: || html! { <rows::ActionRowPage /> },
        holds: &[
            hold(
                sockel::class::ROW_LIST_ITEM,
                Size::Box,
                Across::Only(&["Buttons", "Labels", "focus", "click"]),
            ),
            hold(sockel::class::ROW_LIST, Size::Width, Across::All),
        ],
    },
    Page {
        id: "card-grid",
        title: "CardGrid",
        group: Group::Layout,
        about: "A responsive CSS grid that arranges cards into as many equal-width columns as fit, stretching cards in each row to match heights.",
        covers: &["CardGrid", "CardGridProps", "GridSize", "card_grid"],
        render: || html! { <rows::CardGridPage /> },
        holds: &[
            hold(sockel::class::CARD_GRID, Size::Width, Across::All),
            hold(
                sockel::class::CARD_GRID,
                Size::Box,
                Across::Only(&["focus", "click"]),
            ),
        ],
    },
    Page {
        id: "reorder-tree",
        title: "ReorderTree",
        group: Group::Lists,
        about: "Drag-and-drop and keyboard reordering across nested lists, letting users move items within a group or between groups. Nothing reflows during a drag until the item is dropped.",
        covers: &[
            "ReorderTree",
            "ReorderTreeProps",
            "ReorderList",
            "ReorderListProps",
            "ReorderTreeHandle",
            "ReorderTreeHandleProps",
            "ReorderTreeMove",
            "ReorderSpot",
            "TreeList",
            "tree_slots",
        ],
        render: || html! { <reorder_tree::ReorderTreePage /> },
        holds: &[hold(
            sockel::class::REORDER,
            Size::Box,
            Across::Only(&["disabled", "titles", "focus", "click"]),
        )],
    },
    Page {
        id: "lanes",
        title: "Lanes",
        group: Group::Lists,
        about: "Side-by-side kanban-style columns built on ReorderTree where cards can be dragged or moved by keyboard within and between columns. Column headers stay pinned while scrolling, and narrow viewports snap one column at a time.",
        covers: &["Lanes", "LanesProps", "Lane", "LaneProps", "lanes"],
        render: || html! { <lanes::LanesPage /> },
        holds: &[
            hold(sockel::class::LANES, Size::Box, Across::All),
            hold(
                sockel::class::LANE_HEAD,
                Size::Height,
                Across::Except(&["Text"]),
            ),
        ],
    },
    Page {
        id: "reorder",
        title: "Reorder",
        group: Group::Lists,
        about: "A reorderable list or grid supporting both pointer drag-and-drop and full keyboard reordering with screen-reader announcements. Rows keep their positions without reflowing until dropped.",
        covers: &[
            "Reorder",
            "ReorderProps",
            "ReorderRow",
            "ReorderText",
            "ReorderItem",
            "ReorderItemProps",
            "ReorderHandle",
            "ReorderHandleProps",
            "DragHandle",
            "DragHandleProps",
            "drag_handle",
            "drag_target",
            "edge_step",
            "grid_target",
            "reorder_row",
            "reorder_text",
            "use_reorder_text",
            "landing",
            "slot_at",
            "move_item",
            "move_items",
            "key_target",
        ],
        render: || html! { <reorder::ReorderPage /> },
        holds: &[
            hold(
                sockel::class::REORDER,
                Size::Width,
                Across::Except(&["Rows", "auto_scroll"]),
            ),
            hold(
                sockel::class::REORDER,
                Size::Box,
                Across::Only(&[
                    "Keys",
                    "divided",
                    "end",
                    "disabled",
                    "quick_keys",
                    "titles",
                    "focus",
                    "click",
                ]),
            ),
            hold(
                sockel::class::REORDER_ROW,
                Size::Box,
                Across::Only(&[
                    "Keys",
                    "divided",
                    "end",
                    "disabled",
                    "quick_keys",
                    "titles",
                    "focus",
                    "click",
                ]),
            ),
            hold(
                sockel::class::DRAG_HANDLE,
                Size::Box,
                Across::Only(&[
                    "Keys",
                    "divided",
                    "end",
                    "disabled",
                    "quick_keys",
                    "titles",
                    "focus",
                    "click",
                ]),
            ),
        ],
    },
    Page {
        id: "table",
        title: "Table",
        group: Group::Lists,
        about: "A scrollable data table with optional sticky headers, fixed column widths, reserved bulk-action space, and responsive mobile cards. Borders and row heights are reserved so hover, sorting, and bulk selection never shift layout.",
        covers: &[
            "Table",
            "TableProps",
            "TableRow",
            "TableRowProps",
            "TableCell",
            "TableCellProps",
            "table",
            "table_frame",
            "table_wrap",
            "table_bulk",
            "table_cell",
            "table_cell_part",
            "table_mode",
        ],
        render: || html! { <tables::TablePage /> },
        holds: &[
            hold(sockel::class::TABLE_FRAME, Size::Width, Across::All),
            hold(
                sockel::class::SORT_HEADER,
                Size::Box,
                Across::Only(&["Sort", "Picked", "disabled", "focus", "click"]),
            ),
            hold(
                sockel::class::TABLE_BULK,
                Size::Box,
                Across::Only(&["Picked", "Sort", "focus", "click"]),
            ),
            hold(
                sockel::class::TABLE_ROW,
                Size::Height,
                Across::Only(&["Sort", "Picked", "fixed", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "sort-header",
        title: "SortHeader",
        group: Group::Lists,
        about: "A sortable table column header that cycles through unsorted, a preferred first direction, and the reverse direction with aria-sort support. The sort chevron always reserves its space so sorting never changes column width.",
        covers: &[
            "SortHeader",
            "SortHeaderProps",
            "SortDirection",
            "next_sort",
            "sort_header",
            "sort_mark",
        ],
        render: || html! { <tables::SortHeaderPage /> },
        holds: &[
            hold(
                sockel::class::SORT_HEADER,
                Size::Box,
                Across::Only(&["Sort", "disabled", "Descending first", "focus", "click"]),
            ),
            hold(sockel::class::TABLE_FRAME, Size::Width, Across::All),
        ],
    },
    Page {
        id: "pager",
        title: "Pager",
        group: Group::Navigation,
        about: "Page buttons in a fixed number of slots: first, previous, numbers with gaps, next and last. The slot count and each button's width never change with the page, and the current page is marked without bold. A summary pager says which items the page shows and where it stands, then previous and next.",
        covers: &[
            "Pager",
            "PagerProps",
            "PagerSummary",
            "PagerCounts",
            "Slot",
            "MIN_SLOTS",
            "page_count",
            "pager",
            "pager_button",
            "pager_slots",
        ],
        render: || html! { <pagers::PagerPage /> },
        holds: &[
            hold(
                sockel::class::PAGER,
                Size::Width,
                Across::Only(&["disabled", "busy", "focus", "click"]),
            ),
            hold(sockel::class::PAGER, Size::Height, Across::All),
        ],
    },
    Page {
        id: "disclosure",
        title: "Disclosure",
        group: Group::Navigation,
        about: "A summary row that toggles its body (aria-expanded). The row is one height shut or open: the mark turns inside its box and the summary is cut to one line.",
        covers: &[
            "Disclosure",
            "DisclosureProps",
            "disclosure",
            "disclosure_summary",
        ],
        render: || html! { <disclosures::DisclosurePage /> },
        holds: &[
            hold(sockel::class::DISCLOSURE, Size::Width, Across::All),
            hold(
                sockel::class::DISCLOSURE_HEAD,
                Size::Box,
                Across::Only(&[
                    "Title", "Summary", "open", "actions", "disabled", "focus", "click",
                ]),
            ),
            hold(
                sockel::class::DISCLOSURE_MARK,
                Size::Box,
                Across::Only(&[
                    "Title", "Summary", "open", "actions", "disabled", "focus", "click",
                ]),
            ),
        ],
    },
    Page {
        id: "drop-zone",
        title: "DropZone",
        group: Group::Inputs,
        about: "A target for dropping, pasting, or picking files with type and size validation. Drag-over, refusal, busy, and error states appear as an internal overlay so the zone never changes size.",
        covers: &[
            "DropState",
            "DropZone",
            "DropZoneProps",
            "Refusal",
            "accepts",
            "drop_zone",
            "refusal",
        ],
        render: || html! { <drops::DropZonePage /> },
        holds: &[
            hold(
                sockel::class::DROP_ZONE,
                Size::Box,
                Across::Except(&["Text", "pick"]),
            ),
            hold(sockel::class::DROP_ZONE, Size::Width, Across::All),
        ],
    },
    Page {
        id: "toolbar",
        title: "Toolbar",
        group: Group::Layout,
        about: "A single-row bar for grouping related controls with an accessible toolbar role, optionally pushing secondary controls to the far end with a spacer.",
        covers: &[
            "Toolbar",
            "ToolbarProps",
            "ToolbarSpacer",
            "ToolbarSpacerProps",
        ],
        render: || html! { <layout::ToolbarPage /> },
        holds: &[
            hold(sockel::class::TOOLBAR, Size::Width, Across::All),
            hold(
                sockel::class::TOOLBAR,
                Size::Height,
                Across::Only(&["Labels", "ToolbarSpacer", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "tool-band",
        title: "ToolBand",
        group: Group::Layout,
        about: "A wrapping toolbar built from Toolbar and ToolbarPart for dense views whose controls need to reflow cleanly onto extra lines instead of scrolling. Disabled buttons keep their width so the band never rewraps unexpectedly.",
        covers: &[
            "ToolbarPart",
            "ToolbarPartProps",
            "toolbar_part",
            "tool_band",
        ],
        render: || html! { <structures::ToolBandPage /> },
        holds: &[
            hold(sockel::class::TOOLBAR, Size::Width, Across::All),
            hold(
                sockel::class::TOOLBAR,
                Size::Height,
                Across::Only(&["disabled", "focus", "click"]),
            ),
            hold(
                sockel::class::TOOLBAR_PART,
                Size::Box,
                Across::Only(&["disabled", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "panel",
        title: "Panel",
        group: Group::Layout,
        about: "A compact bordered container placed above a list or view to hold filters or a short inline form. Its border is always reserved so switching backgrounds never shifts its size.",
        covers: &["Panel", "PanelProps", "PanelGround", "panel"],
        render: || html! { <structures::PanelPage /> },
        holds: &[hold(
            sockel::class::PANEL_BOX,
            Size::Box,
            Across::Only(&["ground", "disabled", "focus", "click"]),
        )],
    },
    Page {
        id: "seam",
        title: "Seam",
        group: Group::Layout,
        about: "A two-pane split container with a draggable divider that resizes columns or rows without collapsing either pane. Drag it, use the arrow keys, Home, or End, or double-click to reset.",
        covers: &["Seam", "SeamProps", "SeamAxis", "seam"],
        render: || html! { <structures::SeamPage /> },
        holds: &[
            hold(sockel::class::SEAM, Size::Box, Across::Except(&["axis"])),
            hold(
                sockel::class::SEAM_GRIP,
                Size::Both,
                Across::Except(&["axis"]),
            ),
            hold(
                sockel::class::SEAM_PANE,
                Size::Width,
                Across::Only(&["Text", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "split-view",
        title: "SplitView",
        group: Group::Layout,
        about: "A responsive list-and-detail layout that shows both panes side by side on a resizable Seam in wide containers, and switches to one pane at a time when narrow while keeping the list's scroll position.",
        covers: &["SplitView", "SplitViewProps", "split_view"],
        render: || html! { <shell::SplitViewPage /> },
        holds: &[
            hold(sockel::class::SPLIT_VIEW, Size::Box, Across::All),
            hold(
                sockel::class::SEAM_GRIP,
                Size::Both,
                Across::Except(&["at"]),
            ),
        ],
    },
    Page {
        id: "app-shell",
        title: "AppShell and BottomNav",
        group: Group::Navigation,
        about: "An app's frame: a top bar of start, nav and end over a page that scrolls on its own. Below the phone breakpoint of the shell's own width (a container query) the navigation leaves the bar for a bar at the bottom, the sections sharing it evenly, icon over label, the count on the icon's corner. The current section is marked by colour, never weight; a count of none keeps its box.",
        covers: &[
            "AppShell",
            "AppShellProps",
            "BottomNav",
            "BottomNavItem",
            "BottomNavProps",
            "app_shell",
            "bottom_nav",
        ],
        render: || html! { <shell::AppShellPage /> },
        holds: &[
            hold(sockel::class::APP_SHELL, Size::Box, Across::All),
            hold(sockel::class::APP_SHELL_NAV, Size::Height, Across::All),
            hold(
                sockel::class::BOTTOM_NAV_ITEM,
                Size::Both,
                Across::Only(&["current", "inbox count", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "use-width",
        title: "use_width",
        group: Group::Layout,
        about: "A Yew hook backed by ResizeObserver that tracks an element's border-box width in CSS pixels, updating at most once per animation frame when the width changes.",
        covers: &["use_width"],
        render: || html! { <structures::WidthPage /> },
        holds: &[hold(class::READOUT, Size::Height, Across::All)],
    },
    Page {
        id: "card",
        title: "Card",
        group: Group::Layout,
        about: "A raised, bordered surface for grouping related content off the page background. Use it for summary blocks, settings panels, or grid items.",
        covers: &["Card", "CardProps", "Inset"],
        render: || html! { <layout::CardPage /> },
        holds: &[
            hold(sockel::class::CARD, Size::Width, Across::All),
            hold(sockel::class::CARD, Size::Box, Across::Only(&["tag"])),
        ],
    },
    Page {
        id: "page-head",
        title: "PageHead",
        group: Group::Layout,
        about: "A top-of-page header that arranges a heading, optional breadcrumb trail or back link, icon, help button, suffix, metadata, subtitle, and trailing action buttons.",
        covers: &["PageHead", "HeadProps", "Head", "HeadLevel"],
        render: || html! { <heads::HeadPage kind={Head::Page} /> },
        holds: &[
            hold(sockel::class::PAGE_HEAD, Size::Width, Across::All),
            hold(
                sockel::class::PAGE_HEAD,
                Size::Height,
                Across::Only(&[
                    "Actions=0",
                    "title_class",
                    "help",
                    "Test ids",
                    "focus",
                    "click",
                ]),
            ),
        ],
    },
    Page {
        id: "section-head",
        title: "SectionHead",
        group: Group::Layout,
        about: "A header for an individual section within a page, sharing the same slots and layout props as PageHead with an h2 heading by default.",
        covers: &["SectionHead", "HeadProps", "Head", "HeadLevel"],
        render: || html! { <heads::HeadPage kind={Head::Section} /> },
        holds: &[
            hold(sockel::class::SECTION_HEAD, Size::Width, Across::All),
            hold(
                sockel::class::SECTION_HEAD,
                Size::Height,
                Across::Only(&[
                    "Actions=0",
                    "title_class",
                    "help",
                    "Test ids",
                    "focus",
                    "click",
                ]),
            ),
        ],
    },
    Page {
        id: "library-toolbar",
        title: "LibraryToolbar",
        group: Group::Lists,
        about: "A list header combining a growing SearchField with a Filters toggle that reveals a dedicated row of fixed-width filters and counts how many are active. Changing a filter value never shifts neighbouring controls.",
        covers: &[
            "LibraryToolbar",
            "LibraryToolbarProps",
            "FilterField",
            "FilterFieldProps",
        ],
        render: || html! { <library::LibraryToolbarPage /> },
        holds: &[
            hold(sockel::class::LIBRARY_TOOLBAR, Size::Width, Across::All),
            hold(
                sockel::class::LIBRARY_SEARCH,
                Size::Box,
                Across::Only(&["icon", "autofocus", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "popover",
        title: "Popover",
        group: Group::Overlays,
        about: "A surface beside its anchor in the overlay layer: placed before it shows, flipped and kept inside the window, following its anchor as the page scrolls; a press outside or Escape closes it, and focus goes back to the anchor. A sheet from the bottom on a phone.",
        covers: &[
            "Popover",
            "PopoverProps",
            "Side",
            "PopoverAlign",
            "Dismiss",
            "Placed",
            "Rect",
            "Fit",
            "place",
            "place_fit",
            "use_popover",
            "use_popover_within",
            "placement_bounds",
            "overlay",
            "popover",
            "OVERLAY_ID",
            "OverlayHost",
            "OverlayHostProps",
            "Overlays",
            "overlay_host",
            "use_overlays",
        ],
        render: || html! { <popover::PopoverPage /> },
        holds: &[
            // Widened by match_anchor, to show the popover matching it.
            hold(
                sockel::class::BUTTON,
                Size::Box,
                Across::Except(&["match_anchor"]),
            ),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "dialog",
        title: "Dialog",
        group: Group::Overlays,
        about: "A modal box over a scrim: its head, a body that scrolls (or a flush one that lays itself out) and actions pinned below it, in four sizes, a sheet from the bottom on a phone. The page behind does not move or lose its scrollbar's room; Tab stays inside; Escape closes the innermost overlay first (open the popover or the second dialog from it), and focus goes back where it was.",
        covers: &[
            "Dialog",
            "DialogProps",
            "DialogSize",
            "DialogDismiss",
            "dialog",
        ],
        render: || html! { <dialog::DialogPage /> },
        holds: &[
            hold(sockel::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "overlays",
        title: "Overlays",
        group: Group::Overlays,
        about: "Overlays nested in one another, with and without an OverlayHost. Open a dialog, then a menu or a toast from it (the toast's Undo still works), a panel of the app's own (use_overlay) with a menu in it, or a popover with a tooltip on its button: Escape and a press outside close the innermost first and focus goes back. Turn the host off to see the fallback at the end of <body>; set the frame's colours to see a host inside it take them and the fallback not.",
        covers: &["OverlayHost", "use_overlays", "use_overlay"],
        render: || html! { <overlays::OverlaysPage /> },
        holds: &[
            hold(sockel::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "confirm",
        title: "Confirm",
        group: Group::Overlays,
        about: "A dialog asking before an action: the explanation, then Cancel and the accepting button pinned below, the focus on Cancel when accepting destroys. Escape and the scrim cancel. ConfirmHost and ask put the same question from any code and resolve with the answer: press ask(..).await.",
        covers: &[
            "Confirm",
            "ConfirmProps",
            "ConfirmHost",
            "ConfirmRequest",
            "Answer",
            "ask",
        ],
        render: || html! { <confirms::ConfirmPage /> },
        holds: &[
            hold(sockel::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "confirm-popover",
        title: "ConfirmPopover",
        group: Group::Overlays,
        about: "A confirm beside the button that asked, in a popover of a fixed width: the focus on Cancel when accepting destroys, Escape and a press outside cancel and focus returns to the button. Compact asks on one line with two named icons, as wide as it says. ConfirmButton is a Button that opens it. A sheet on a phone.",
        covers: &[
            "ConfirmPopover",
            "ConfirmPopoverProps",
            "confirm_popover",
            "ConfirmButton",
            "ConfirmButtonProps",
        ],
        render: || html! { <confirms::ConfirmPopoverPage /> },
        holds: &[
            hold(sockel::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "confirm-inline",
        title: "ConfirmInline",
        group: Group::Actions,
        about: "A button that asks for confirmation in place instead of opening a dialog or popover. Use it in compact rows or toolbars where a modal would feel too heavy.",
        covers: &["ConfirmInline", "ConfirmInlineProps", "confirm_inline"],
        render: || html! { <confirms::ConfirmInlinePage /> },
        holds: &[
            hold(sockel::class::CONFIRM_INLINE, Size::Box, ASKING),
            hold(sockel::class::CONFIRM_IDLE, Size::Box, ASKING),
            hold(class::SAMPLE, Size::Box, ASKING),
        ],
    },
    Page {
        id: "tooltip",
        title: "Tooltip",
        group: Group::Overlays,
        about: "A short tip in the overlay layer, shown after the pointer rests on its anchor or at once on keyboard focus, and from a data-tip attribute with DataTips. It never moves the page. Hover it; tab to it; press Escape.",
        covers: &[
            "Tooltip",
            "TooltipProps",
            "DataTips",
            "TOOLTIP_DELAY",
            "tooltip",
        ],
        render: || html! { <tooltips::TooltipPage /> },
        holds: &[
            hold(sockel::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "hover-card",
        title: "HoverCard",
        group: Group::Overlays,
        about: "A richer card beside its anchor, opened by hover or keyboard focus and kept open while the pointer is over it, so a link in it can be reached.",
        covers: &[
            "HoverCard",
            "HoverCardProps",
            "HOVER_CARD_DELAY",
            "hover_card",
        ],
        render: || html! { <tooltips::HoverCardPage /> },
        holds: &[
            hold(sockel::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "reason-button",
        title: "ReasonButton",
        group: Group::Actions,
        about: "A button that explains in a tooltip why an action is currently unavailable or what it is working on. Unlike a disabled button, it stays focusable so keyboard and screen-reader users can still read the explanation.",
        covers: &["ReasonButton", "ReasonButtonProps", "reason_text"],
        render: || html! { <tooltips::ReasonButtonPage /> },
        holds: &[
            hold(
                sockel::class::BUTTON,
                Size::Box,
                Across::Only(&["state", "reason", "focus", "click"]),
            ),
            hold(
                sockel::class::BUTTON,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(
                class::SAMPLE,
                Size::Box,
                Across::Only(&["state", "reason", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "menu",
        title: "Menu",
        group: Group::Overlays,
        about: "A button opening a list of actions in the overlay layer: items with an icon, a detail and a hint, checks and radios, headings, separators and notes. Arrows, Home, End and type-ahead move between items; a pick, Tab, Escape or a press outside closes it, and Escape returns focus to the opener. Its width is set once on open.",
        covers: &[
            "Menu",
            "MenuProps",
            "MenuWidth",
            "MenuItem",
            "MenuItemProps",
            "MenuCheck",
            "MenuCheckProps",
            "MenuRadio",
            "MenuRadioProps",
            "MenuSeparator",
            "MenuHeading",
            "MenuNote",
            "MenuPartProps",
            "menu",
            "menu_item",
            "menu_step",
            "typeahead",
        ],
        render: || html! { <menus::MenuPage /> },
        holds: &[
            hold(
                sockel::class::BUTTON,
                Size::Box,
                Across::Except(&["variant", "size", "icon only"]),
            ),
            hold(
                sockel::class::BUTTON,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(class::SAMPLE, Size::Box, Across::Except(&["size"])),
        ],
    },
    Page {
        id: "row-actions",
        title: "RowActions",
        group: Group::Overlays,
        about: "A row's actions: small icon buttons of one size, always shown, the danger ones last and muted until pointed at, then the overflow menu behind its ellipsis.",
        covers: &["RowActions", "RowActionsProps", "RowAction"],
        render: || html! { <menus::RowActionsPage /> },
        holds: &[
            hold(sockel::class::ROW_ACTIONS, Size::Height, Across::All),
            hold(
                sockel::class::ROW_ACTIONS,
                Size::Width,
                Across::Except(&["more (a menu)"]),
            ),
        ],
    },
    Page {
        id: "split-button",
        title: "SplitButton",
        group: Group::Actions,
        about: "A primary action button paired with an attached dropdown menu for closely related secondary actions, such as Save alongside Save as copy.",
        covers: &["SplitButton", "SplitButtonProps"],
        render: || html! { <menus::SplitButtonPage /> },
        holds: &[
            hold(
                sockel::class::SPLIT_BUTTON,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(
                sockel::class::SPLIT_BUTTON,
                Size::Box,
                Across::Only(&["busy", "disabled", "variant", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "context-menu",
        title: "ContextMenu",
        group: Group::Overlays,
        about: "A menu opened at the pointer by a right-click, or a long press on a touch screen. What it wraps is laid out as if it were not there.",
        covers: &["ContextMenu", "ContextMenuProps"],
        render: || html! { <menus::ContextMenuPage /> },
        holds: &[hold(class::SAMPLE, Size::Box, Across::All)],
    },
    Page {
        id: "menu-popup",
        title: "MenuPopup",
        group: Group::Overlays,
        about: "A menu's list for an opener the app renders itself: open while the owner says, beside its anchor or at a point, with the same items, headings, separators and notes as a Menu.",
        covers: &["MenuPopup", "MenuPopupProps"],
        render: || html! { <menus::MenuPopupPage /> },
        holds: &[hold(sockel::class::BUTTON, Size::Box, Across::All)],
    },
    Page {
        id: "classes",
        title: "Class functions",
        group: Group::Foundations,
        about: "Helper functions that return Sockel's layout and card CSS classes when you want to style your own HTML elements directly instead of using wrapper components.",
        covers: &[
            "stack",
            "stack_with",
            "cluster",
            "cluster_with",
            "toolbar",
            "card",
        ],
        render: || html! { <layout::ClassesPage /> },
        holds: &[hold(sockel::class::STACK, Size::Width, Across::All)],
    },
    Page {
        id: "foundations",
        title: "Foundations",
        group: Group::Foundations,
        about: "Reusable CSS utility classes, Sass mixins, and derived colour tokens that prevent layout jitter across your app.",
        covers: &[],
        render: || html! { <foundations::FoundationsPage /> },
        holds: &[
            hold(
                class::TAB,
                Size::Both,
                Across::Only(&["focus", "click", "current by"]),
            ),
            hold(
                class::READOUT,
                Size::Both,
                Across::Only(&["Figure=8888", "Figure=1010"]),
            ),
            hold(
                class::SCROLL_BOX,
                Size::Width,
                Across::Only(&["Scrolled items", "scroll-area"]),
            ),
        ],
    },
    Page {
        id: "tabs",
        title: "Tabs",
        group: Group::Navigation,
        about: "A tab list: the selected tab is marked by its colour and an underline inside its box, and tabs past the width scroll sideways. Tab to it, then use the arrow keys.",
        covers: &[
            "Tabs",
            "SubTabs",
            "LinkTabs",
            "LinkTabsProps",
            "TabsProps",
            "TabItem",
            "tabs",
        ],
        render: || html! { <tabs::TabsPage /> },
        holds: &[
            hold(
                sockel::class::TABS,
                Size::Height,
                Across::Except(&["small", "segmented"]),
            ),
            hold(
                sockel::class::TAB,
                Size::Box,
                Across::Only(&["Selected", "disabled", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "nav-list",
        title: "NavList",
        group: Group::Navigation,
        about: "A side or settings navigation: the current entry is marked by aria-current, its colour and a tint, never its weight.",
        covers: &["NavList", "NavListProps", "NavItem", "nav_list"],
        render: || html! { <tabs::NavListPage /> },
        holds: &[hold(
            sockel::class::NAV_ITEM,
            Size::Box,
            Across::Only(&["Current", "disabled", "links", "icons", "focus", "click"]),
        )],
    },
    Page {
        id: "reference",
        title: "Configuration",
        group: Group::Foundations,
        about: "Reference for every Sass configuration variable Sockel exposes, including its default value, corresponding CSS custom property, and breakpoints.",
        covers: &[],
        render: || html! { <reference::ReferencePage /> },
        holds: &[],
    },
    Page {
        id: "features",
        title: "Features",
        group: Group::Foundations,
        about: "Reference for all Cargo feature flags in Sockel so you can include only the components and styles your app uses.",
        covers: &[],
        render: || html! { <features::FeaturesPage /> },
        holds: &[],
    },
    Page {
        id: "mixins",
        title: "Mixins",
        group: Group::Foundations,
        about: "Reference for every public Sass mixin in Sockel, covering layout-stability helpers and component style recipes.",
        covers: &[],
        render: || html! { <mixins::MixinsPage /> },
        holds: &[],
    },
    Page {
        id: "styles",
        title: "Styles",
        group: Group::Foundations,
        about: "How to inject Sockel's compiled CSS into your app using the Styles component and the STYLESHEET constant.",
        covers: &["STYLESHEET", "STYLE_ID", "Styles", "StylesProps"],
        render: || html! { <styles::StylesPage /> },
        holds: &[],
    },
    Page {
        id: "translations",
        title: "Translations",
        group: Group::Foundations,
        about: "How Sockel localises built-in component text using phrasebook, and how to override strings or add new languages.",
        covers: &[],
        render: || html! { <translations::TranslationsPage /> },
        holds: &[],
    },
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{FALLBACK, Group, PAGES, UNPROBED, in_group};

    #[test]
    fn each_group_is_alphabetical_and_each_page_is_in_one() {
        let mut seen = Vec::new();
        for group in Group::ALL {
            let titles: Vec<String> = in_group(group)
                .iter()
                .map(|&i| PAGES[i].title.to_lowercase())
                .collect();
            assert!(titles.windows(2).all(|w| w[0] <= w[1]), "{group:?}");
            seen.extend(in_group(group));
        }
        seen.sort();
        assert_eq!(seen, (0..PAGES.len()).collect::<Vec<_>>());
    }

    #[test]
    fn the_fallback_is_a_page() {
        assert!(PAGES.iter().any(|p| p.id == FALLBACK));
    }

    /// The names in `src/lib.rs`'s `pub use` items.
    fn exported() -> BTreeSet<&'static str> {
        let lib = include_str!("../../../src/lib.rs");
        let mut names = BTreeSet::new();

        for item in lib.split("pub use ").skip(1) {
            let item = &item[..item.find(';').expect("a `pub use` ends with `;`")];
            let list = match (item.find('{'), item.rfind('}')) {
                (Some(open), Some(close)) => &item[open + 1..close],
                _ => item.rsplit("::").next().unwrap_or(item),
            };

            for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                // `Name as Alias` exports the alias.
                names.insert(name.rsplit(' ').next().unwrap_or(name));
            }
        }

        names
    }

    #[test]
    fn every_export_has_a_showcase_page() {
        let exported = exported();
        let covered: BTreeSet<&str> = PAGES
            .iter()
            .flat_map(|p| p.covers.iter().copied())
            .collect();

        assert!(exported.contains("Stack"), "the parser found {exported:?}");
        let missing: Vec<_> = exported.difference(&covered).collect();
        assert!(
            missing.is_empty(),
            "exported from sockel without a showcase page: {missing:?}"
        );
        let stale: Vec<_> = covered.difference(&exported).collect();
        assert!(
            stale.is_empty(),
            "showcase pages cover names sockel does not export: {stale:?}"
        );
    }

    #[test]
    fn every_page_declares_the_boxes_it_holds() {
        let bare: Vec<_> = PAGES
            .iter()
            .filter(|p| p.holds.is_empty() != UNPROBED.contains(&p.id))
            .map(|p| p.id)
            .collect();
        assert!(
            bare.is_empty(),
            "pages without holds for the probe (or listed in UNPROBED with some): {bare:?}"
        );
    }

    #[derive(yew::Properties, PartialEq)]
    struct OneProps {
        index: usize,
    }

    #[yew::function_component]
    fn One(props: &OneProps) -> yew::Html {
        (PAGES[props.index].render)()
    }

    #[test]
    fn every_page_shows_its_code() {
        let card = format!(
            "class=\"{} {}\"",
            crate::class::CODE,
            sockel::class::SCROLL_AREA
        );
        let bare: Vec<_> = (0..PAGES.len())
            .filter(|&index| {
                let page = yew::LocalServerRenderer::<One>::with_props(OneProps { index });
                !futures::executor::block_on(page.render()).contains(&card)
            })
            .map(|index| PAGES[index].id)
            .collect();
        assert!(bare.is_empty(), "pages without their code: {bare:?}");
    }

    #[test]
    fn page_ids_are_unique() {
        let ids: BTreeSet<_> = PAGES.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), PAGES.len());
    }
}
