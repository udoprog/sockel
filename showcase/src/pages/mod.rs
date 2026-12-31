mod actions;
mod badges;
mod brand_logo;
mod buttons;
mod cast_player;
mod code_editor;
mod code_snippet;
mod color_select;
mod confirms;
mod conversation;
mod dialog;
mod diff_view;
mod disclosures;
mod drops;
mod elevation;
mod features;
mod fields;
mod file_browser;
mod focus_ring;
mod foundations;
mod heads;
mod icons;
mod inputs;
mod intro;
mod lanes;
mod layout;
mod leptos;
mod library;
mod loading;
mod manual;
mod mask_icon;
mod media;
mod menus;
mod migrating;
mod mixins;
mod motion;
mod navigate;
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
mod segmented;
mod select;
mod shell;
mod shortcuts;
mod steppers;
mod structures;
mod styles;
mod tables;
mod tabs;
mod terminal;
mod text_diff;
mod time;
mod toasts;
mod toggles;
mod tooltips;
mod translations;

use yew::prelude::*;

use sockel_yew023::Head;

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
    "migrating",
    "reference",
    "features",
    "focus-ring",
    "elevation",
    "segmented",
    "mixins",
    "motion",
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
        about: "An overview of Sockel with interactive demos of layout stability and theming, plus a quick setup guide. Pick any component in the sidebar to inspect its props and copy its markup.",
        covers: &[],
        render: || html! { <intro::IntroPage /> },
        holds: &[],
    },
    Page {
        id: "migrating",
        title: "Migrating",
        group: Group::Start,
        about: "What each breaking release changes, and what to write instead, for apps on the release before.",
        covers: &[],
        render: || html! { <migrating::MigratingPage /> },
        holds: &[],
    },
    Page {
        id: "stack",
        title: "Stack",
        group: Group::Layout,
        about: "A vertical layout container that stacks child elements with consistent spacing from Sockel's gap scale. Use it for forms, page sections, and lists instead of adding manual margins between items.",
        covers: &["Stack", "StackProps", "StackBox", "Gap"],
        render: || html! { <layout::StackPage /> },
        holds: &[
            hold(sockel_yew023::class::STACK, Size::Width, Across::All),
            hold(
                sockel_yew023::class::STACK,
                Size::Box,
                Across::Only(&["tag"]),
            ),
            hold(class::SAMPLE, Size::Box, Across::Only(&["tag"])),
        ],
    },
    Page {
        id: "cluster",
        title: "Cluster",
        group: Group::Layout,
        about: "A horizontal flex row that wraps onto new lines when space runs out and aligns its items consistently. Use it for tag groups, metadata rows, and inline controls.",
        covers: &["Cluster", "ClusterProps", "ClusterBox", "Justify", "Align"],
        render: || html! { <layout::ClusterPage /> },
        holds: &[
            hold(
                sockel_yew023::class::CLUSTER,
                Size::Width,
                Across::Except(&["inline"]),
            ),
            hold(
                sockel_yew023::class::CLUSTER,
                Size::Box,
                Across::Only(&["tag"]),
            ),
            hold(class::SAMPLE, Size::Box, Across::Only(&["tag"])),
        ],
    },
    Page {
        id: "action-group",
        title: "ActionGroup",
        group: Group::Actions,
        about: "A horizontal group for the action buttons at the foot of a form, panel, or section, placing the primary action first.",
        covers: &["ActionGroup", "ActionGroupProps", "ActionGroupBox"],
        render: || html! { <actions::ActionGroupPage /> },
        holds: &[hold(
            sockel_yew023::class::ICONED,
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
            "ButtonFace",
            "ButtonVariant",
            "ButtonSize",
        ],
        render: || html! { <buttons::ButtonPage /> },
        holds: &[
            hold(
                sockel_yew023::class::BUTTON,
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
                sockel_yew023::class::BUTTON,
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
        holds: &[hold(
            sockel_yew023::class::CHECKBOX_MARK,
            Size::Both,
            Across::All,
        )],
    },
    Page {
        id: "switch",
        title: "Switch",
        group: Group::Inputs,
        about: "An immediate on/off toggle switch with a built-in busy spinner for asynchronous saves. Its track and thumb stay the same size in every state so nearby labels never move.",
        covers: &["Switch", "SwitchProps", "SwitchFace"],
        render: || html! { <toggles::SwitchPage /> },
        holds: &[
            hold(sockel_yew023::class::SWITCH_TRACK, Size::Both, Across::All),
            hold(sockel_yew023::class::SWITCH_THUMB, Size::Both, Across::All),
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
            "ChoiceBox",
            "ChoiceOption",
            "ChoiceFit",
            "ChoiceStack",
        ],
        render: || html! { <toggles::ChoicePage /> },
        holds: &[
            hold(
                sockel_yew023::class::CHOICE,
                Size::Height,
                Across::Except(&["small"]),
            ),
            hold(
                sockel_yew023::class::CHOICE_OPTION,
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
            "OptionCardBox",
            "OptionCardKind",
        ],
        render: || html! { <toggles::OptionCardPage /> },
        holds: &[
            hold(sockel_yew023::class::CHECKBOX_MARK, Size::Both, Across::All),
            hold(
                sockel_yew023::class::OPTION_CARD,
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
                sockel_yew023::class::CHIP_LIST,
                Size::Height,
                Across::Only(&["Chips=1", "Chips=0 (empty)"]),
            ),
            hold(
                sockel_yew023::class::CHIP,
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
        covers: &["Chip", "ChipProps", "ChipFace"],
        render: || html! { <toggles::ChipItemPage /> },
        holds: &[hold(sockel_yew023::class::CHIP, Size::Height, Across::All)],
    },
    Page {
        id: "field",
        title: "Field",
        group: Group::Inputs,
        about: "A vertical form field wrapper combining a label, control, hint, and validation error. Enabling reserve_error holds space for the error line so showing an error never pushes lower fields down, and Sockel controls inside inherit its id and error state automatically.",
        covers: &[
            "Field",
            "FieldProps",
            "FieldBox",
            "FieldContext",
            "use_field",
            "field_error",
            "field_describedby",
            "FieldInputs",
            "field_inputs",
        ],
        render: || html! { <fields::FieldPage /> },
        holds: &[
            hold(sockel_yew023::class::FIELD, Size::Width, Across::All),
            hold(
                sockel_yew023::class::FIELD,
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
            "form_rows",
            "Fieldset",
            "FieldsetProps",
            "FieldCheck",
            "FieldCheckProps",
        ],
        render: || html! { <fields::FormRowsPage /> },
        holds: &[
            hold(sockel_yew023::class::FORM_ROWS, Size::Width, Across::All),
            hold(
                sockel_yew023::class::FORM_CONTROL,
                Size::Width,
                Across::Except(&["wide_labels", "label"]),
            ),
            hold(
                sockel_yew023::class::FORM_ROW,
                Size::Height,
                Across::Only(&["error", "required", "disabled", "busy", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "pill",
        title: "Pill",
        group: Group::Feedback,
        about: "A tinted status or category tag with a leading tone dot or icon, or an interactive button when onclick is set. It keeps the same height and box across tones and hover states.",
        covers: &["Pill", "PillProps", "PillFace", "Tone"],
        render: || html! { <badges::PillPage /> },
        holds: &[
            hold(sockel_yew023::class::PILL, Size::Height, Across::All),
            hold(
                sockel_yew023::class::PILL,
                Size::Both,
                Across::Only(&["Tone", "onclick (a button)", "disabled", "focus", "click"]),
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
            "TextInputField",
            "Textarea",
            "TextareaProps",
            "TextareaField",
            "InputKind",
            "InputSize",
            "InputBox",
            "NativeSelect",
        ],
        render: || html! { <inputs::TextInputPage /> },
        holds: &[
            hold(
                sockel_yew023::class::INPUT,
                Size::Both,
                Across::Except(&["Size", "Text"]),
            ),
            hold(
                sockel_yew023::class::INPUT_BOX,
                Size::Both,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel_yew023::class::INPUT_CONTROL,
                Size::Box,
                Across::Except(&["Size", "Unit"]),
            ),
            hold(
                sockel_yew023::class::TEXTAREA,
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
        covers: &["Badge", "BadgeProps", "BadgeFace", "Dot", "DotProps", "dot"],
        render: || html! { <badges::BadgePage /> },
        holds: &[
            hold(
                sockel_yew023::class::BADGE,
                Size::Height,
                Across::Except(&["corner"]),
            ),
            hold(
                sockel_yew023::class::BADGE,
                Size::Both,
                Across::Only(&["Tone", "solid", "focus", "click"]),
            ),
            hold(sockel_yew023::class::DOT, Size::Both, Across::All),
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
            sockel_yew023::class::COUNT,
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
                sockel_yew023::class::STATUS_LABEL,
                Size::Box,
                Across::Only(&["State", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::STATUS_SPINNER,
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
                sockel_yew023::class::INPUT_BOX,
                Size::Box,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel_yew023::class::INPUT_CONTROL,
                Size::Box,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel_yew023::class::INPUT_CLEAR,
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
            "StepperField",
            "step_by",
            "step_within",
            "key_step",
            "parse_number",
            "parse_decimal",
            "format_number",
        ],
        render: || html! { <steppers::StepperPage /> },
        holds: &[
            hold(
                sockel_yew023::class::STEPPER,
                Size::Both,
                Across::Except(&["Size", "Max", "Decimals", "fill", "text"]),
            ),
            hold(
                sockel_yew023::class::STEPPER_CONTROL,
                Size::Box,
                Across::Except(&["Size", "Max", "Decimals", "fill", "text"]),
            ),
            hold(
                sockel_yew023::class::STEPPER_BUTTON,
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
                sockel_yew023::class::QUANTITY,
                Size::Both,
                Across::Except(&["Size", "Units"]),
            ),
            hold(
                sockel_yew023::class::STEPPER,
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
        covers: &["SecretInput", "SecretInputProps", "Reveal"],
        render: || html! { <steppers::SecretInputPage /> },
        holds: &[
            hold(
                sockel_yew023::class::INPUT_BOX,
                Size::Both,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel_yew023::class::INPUT_CONTROL,
                Size::Box,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel_yew023::class::INPUT_ACTION,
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
                sockel_yew023::class::INPUT_GROUP,
                Size::Both,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel_yew023::class::INPUT,
                Size::Height,
                Across::Except(&["Size"]),
            ),
        ],
    },
    Page {
        id: "color-select",
        title: "ColorSelect",
        group: Group::Pickers,
        about: "A colour picker dropdown displaying the selected swatch and name, opening a grid of your app's palette alongside an optional custom colour input. Its trigger keeps a fixed width across selections and while the palette loads.",
        covers: &[
            "ColorSelect",
            "ColorSelectProps",
            "ColorSelectField",
            "ColorSelectWidth",
            "ColorOption",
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
                sockel_yew023::class::COLOR_SELECT,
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
                sockel_yew023::class::COLOR_SELECT,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(
                sockel_yew023::class::COLOR_SWATCH,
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
        about: "A dropdown control for picking one or more options from a list, with support for option groups, descriptions, filtering, and mobile sheets. Its trigger sizes itself to the widest option or fills its container, so changing the selection never shifts surrounding controls.",
        covers: &[
            "Select",
            "SelectProps",
            "SelectOption",
            "SelectWidth",
            "SelectFace",
            "chosen",
            "filter_matches",
            "picked",
            "Listbox",
            "ListKey",
            "printable",
            "listbox",
            "listbox_option",
            "option_id",
        ],
        render: || html! { <select::SelectPage /> },
        holds: &[
            hold(
                sockel_yew023::class::SELECT,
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
                sockel_yew023::class::SELECT,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(
                sockel_yew023::class::INPUT_GROUP,
                Size::Height,
                Across::Except(&["size"]),
            ),
        ],
    },
    Page {
        id: "search-select",
        title: "SearchSelect",
        group: Group::Pickers,
        about: "A searchable combobox that filters options locally or loads them asynchronously while ignoring stale responses. Its dropdown keeps its width while you type and is as tall as its matches, holding its height while a server answers, with optional paging, item creation, and free-text entry.",
        covers: &[
            "SearchSelect",
            "SearchSelectProps",
            "SearchOption",
            "Listed",
            "listed",
            "search_matches",
            "SearchSelectField",
            "offers_new",
            "SearchSelectRow",
        ],
        render: || html! { <pickers::SearchSelectPage /> },
        holds: &[
            hold(
                sockel_yew023::class::SEARCH_SELECT,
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
                sockel_yew023::class::SEARCH_SELECT,
                Size::Height,
                Across::Except(&["size"]),
            ),
        ],
    },
    Page {
        id: "chip-select",
        title: "ChipSelect",
        group: Group::Pickers,
        about: "A multi-value picker combining removable chips for selected items with a SearchSelect below to add more. The chip row keeps its height and the search input stays in place as items are added or removed.",
        covers: &["ChipSelect", "ChipSelectProps", "chip_select"],
        render: || html! { <pickers::ChipSelectPage /> },
        holds: &[
            hold(sockel_yew023::class::CHIP_LIST, Size::Height, Across::All),
            hold(sockel_yew023::class::SEARCH_SELECT, Size::Box, Across::All),
        ],
    },
    Page {
        id: "filter-picker",
        title: "FilterPicker",
        group: Group::Pickers,
        about: "A fixed-width filter button that opens a multi-select list with an All option at the top, ideal for toolbars and list headers. It reserves space for the active selection count so choosing filters never shifts adjacent controls.",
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
            hold(sockel_yew023::class::FILTER_PICKER, Size::Box, Across::All),
            hold(
                sockel_yew023::class::FILTER_PICKER_COUNT,
                Size::Box,
                Across::All,
            ),
        ],
    },
    Page {
        id: "picker",
        title: "Picker",
        group: Group::Pickers,
        about: "A field-styled selector for larger option sets that opens a searchable ChoiceList with icons, details, badges, and ranked search past eight items. Both the trigger width and the popup list height stay fixed regardless of what is selected or how many items match.",
        covers: &[
            "Picker",
            "PickerProps",
            "PickerOption",
            "PickerVariant",
            "SEARCH_FROM",
            "PickerField",
            "picker_matches",
        ],
        render: || html! { <picker::PickerPage /> },
        holds: &[
            hold(
                sockel_yew023::class::PICKER,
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
                sockel_yew023::class::PICKER,
                Size::Height,
                Across::Except(&["variant"]),
            ),
            hold(
                sockel_yew023::class::CHOICE_LIST_OPTIONS,
                Size::Flush(sockel_yew023::class::PICKER_POPUP),
                Across::Only(&["click"]),
            ),
        ],
    },
    Page {
        id: "picker-menu",
        title: "PickerMenu",
        group: Group::Pickers,
        about: "An action button that opens a searchable ChoiceList when choosing an option triggers an action, such as adding an item or toggling several values.",
        covers: &["PickerMenu", "PickerMenuProps"],
        render: || html! { <picker::PickerMenuPage /> },
        holds: &[
            hold(
                sockel_yew023::class::BUTTON,
                Size::Box,
                Across::Except(&["Option text", "chevron (PickerMenu, with an icon)", "field"]),
            ),
            hold(
                sockel_yew023::class::CHOICE_LIST_SEARCH,
                Size::Flush(sockel_yew023::class::PICKER_POPUP),
                Across::Only(&["click"]),
            ),
            hold(
                sockel_yew023::class::CHOICE_LIST_OPTIONS,
                Size::Flush(sockel_yew023::class::PICKER_POPUP),
                Across::Only(&["click"]),
            ),
        ],
    },
    Page {
        id: "choice-popup",
        title: "ChoicePopup",
        group: Group::Pickers,
        about: "A positioned popup container for hosting a ChoiceList and custom footer controls beneath your own trigger button.",
        covers: &["ChoicePopup", "ChoicePopupProps"],
        render: || html! { <picker::ChoicePopupPage /> },
        holds: &[hold(
            sockel_yew023::class::BUTTON,
            Size::Height,
            Across::All,
        )],
    },
    Page {
        id: "picker-dialog",
        title: "PickerDialog",
        group: Group::Pickers,
        about: "A modal dialog wrapping ChoiceList for choosing one or more items from a large set such as languages or countries, with search focused on open. The list keeps its size as you filter or find no matches.",
        covers: &[
            "PickerDialog",
            "PickerDialogProps",
            "ChoiceList",
            "ChoiceListProps",
        ],
        render: || html! { <picker::PickerDialogPage /> },
        holds: &[
            hold(
                sockel_yew023::class::CHOICE_LIST_OPTIONS,
                Size::Box,
                Across::Except(&["always_search"]),
            ),
            hold(sockel_yew023::class::CHOICE_LIST, Size::Width, Across::All),
        ],
    },
    Page {
        id: "file-browser",
        title: "FileBrowser",
        group: Group::Pickers,
        about: "A modal file and folder chooser for remote or server-side filesystems that your app populates via a listing callback. It supports Open, Save, and Folder modes with quick-access places, extension filtering, and overwrite warnings.",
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
        holds: &[hold(sockel_yew023::class::BUTTON, Size::Box, Across::All)],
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
                sockel_yew023::class::ICONED,
                Size::Box,
                Across::Only(&["disabled", "dialog", "label (aria-label)", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::ICONED,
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
                sockel_yew023::class::GLYPH,
                Size::Both,
                Across::Only(&["Icon set", "icon", "disabled", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::ICONED,
                Size::Height,
                Across::Only(&["Icon set", "icon", "disabled", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "mask-icon",
        title: "MaskIcon",
        group: Group::Media,
        about: "Draws an SVG from a URL, such as one of sockel's icon set bundled by trug-icons, as a mask in the text's colour inside the same fixed 1em box as Icon. The box never changes with the icon, its size or its label.",
        covers: &["MaskIcon", "MaskIconProps", "mask_icon_style"],
        render: || html! { <mask_icon::MaskIconPage /> },
        holds: &[hold(
            sockel_yew023::class::MASK_ICON,
            Size::Both,
            Across::Only(&["icon", "label", "focus", "click"]),
        )],
    },
    Page {
        id: "brand-logo",
        title: "BrandLogo",
        group: Group::Media,
        about: "Shows another brand's logo, such as GitHub's on a link to a repository, as its owner supplied it: the owner's file for a light or a dark theme, never recoloured. It is 1em tall and as wide as the file, so it sits in a Button's icon slot like an Icon.",
        covers: &["BrandLogo", "BrandLogoProps", "Theme"],
        render: || html! { <brand_logo::BrandLogoPage /> },
        holds: &[hold(
            sockel_yew023::class::BRAND_LOGO,
            Size::Height,
            Across::Only(&["theme", "one file", "focus", "click"]),
        )],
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
                sockel_yew023::class::IMAGE,
                Size::Width,
                Across::Except(&["Width"]),
            ),
            hold(
                sockel_yew023::class::IMAGE,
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
            hold(
                sockel_yew023::class::AVATAR,
                Size::Both,
                Across::Except(&["Size"]),
            ),
            hold(
                sockel_yew023::class::AVATAR,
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
                sockel_yew023::class::NOTICE,
                Size::Width,
                Across::Except(&["Shown", "click"]),
            ),
            hold(
                sockel_yew023::class::NOTICE,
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
            hold(sockel_yew023::class::ERROR_BOX, Size::Width, Across::All),
            hold(
                sockel_yew023::class::BUTTON,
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
            hold(sockel_yew023::class::EMPTY_STATE, Size::Width, Across::All),
            hold(
                sockel_yew023::class::EMPTY_STATE,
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
        holds: &[hold(sockel_yew023::class::SPINNER, Size::Both, Across::All)],
    },
    Page {
        id: "skeleton",
        title: "Skeleton",
        group: Group::Feedback,
        about: "Loading placeholders shaped to match text lines, blocks, list rows, or fixed-ratio images so the page layout stays steady when content arrives.",
        covers: &["Skeleton", "SkeletonProps", "SkeletonShape", "skeleton"],
        render: || html! { <loading::SkeletonPage /> },
        holds: &[hold(
            sockel_yew023::class::SKELETON,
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
            hold(sockel_yew023::class::LOADABLE, Size::Width, Across::All),
            hold(
                sockel_yew023::class::LOADABLE,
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
            "backdrop_close",
            "lightbox",
            "lightbox_key",
        ],
        render: || html! { <conversation::LightboxPage /> },
        holds: &[hold(sockel_yew023::class::IMAGE, Size::Box, Across::All)],
    },
    Page {
        id: "manual",
        title: "Manual",
        group: Group::Navigation,
        about: "A documentation reader for any ManualSource, such as a manual built with trug-manual, pairing a grouped sidebar navigation with the active page and an optional source link. Available behind the opt-in manual Cargo feature while leaving routing to your app.",
        covers: &[
            "Manual",
            "ManualGroup",
            "ManualItem",
            "ManualNavigation",
            "ManualPage",
            "ManualProps",
            "ManualRef",
            "ManualSource",
            "manual",
            "manual_title",
        ],
        render: || html! { <manual::ManualPage /> },
        holds: &[hold(
            sockel_yew023::class::MANUAL_NAV,
            Size::Width,
            Across::All,
        )],
    },
    Page {
        id: "cast-player",
        title: "CastPlayer",
        group: Group::Media,
        about: "A terminal session recorded by asciinema, played in a terminal's window of selectable text, with a play button, a seek bar, speed, looping and a limit on pauses, alone or together with others. Sized by the recording's largest screen, it never moves the page, and its type shrinks to fit a narrow container. Available behind the opt-in cast-player Cargo feature.",
        covers: &[
            "Cast",
            "CastError",
            "CastErrorKind",
            "CastPlayback",
            "CastPlayer",
            "CastPlayerHandle",
            "CastPlayerProps",
            "cast_player",
        ],
        render: || html! { <cast_player::CastPlayerPage /> },
        holds: &[
            hold(
                sockel_yew023::class::TERMINAL_WINDOW,
                Size::Box,
                Across::Except(&["narrow container", "controls"]),
            ),
            hold(
                sockel_yew023::class::TERMINAL_SCREEN,
                Size::Box,
                Across::Except(&["narrow container"]),
            ),
            hold(
                sockel_yew023::class::CAST_PLAYER_CONTROLS,
                Size::Box,
                Across::Except(&["narrow container", "controls"]),
            ),
            hold(
                sockel_yew023::class::CAST_PLAYER_SEEK,
                Size::Box,
                Across::Except(&["narrow container", "controls"]),
            ),
            hold(
                sockel_yew023::class::CAST_PLAYER_ELAPSED,
                Size::Width,
                Across::Except(&["controls"]),
            ),
        ],
    },
    Page {
        id: "terminal",
        title: "Terminal",
        group: Group::Media,
        about: "A terminal's screen the app writes to as it runs, colours and lines redrawn in place included, as selectable text, and given a prompt, a line the user types and submits, with history, Tab completion and multi-line paste. It has the size it was made with, so it never moves the page, and its type shrinks to fit a narrow container. However often the app writes, it draws once a frame. Available behind the opt-in terminal Cargo feature.",
        covers: &[
            "PromptLine",
            "Terminal",
            "TerminalHandle",
            "TerminalProps",
            "terminal",
        ],
        render: || html! { <terminal::TerminalPage /> },
        holds: &[
            hold(
                sockel_yew023::class::TERMINAL_WINDOW,
                Size::Box,
                Across::Except(&["narrow container"]),
            ),
            hold(
                sockel_yew023::class::TERMINAL_SCREEN,
                Size::Box,
                Across::Except(&["narrow container"]),
            ),
        ],
    },
    Page {
        id: "diff-view",
        title: "DiffView",
        group: Group::Media,
        about: "A set of changed paths, like git diff --staged: each with a badge of how it changed, a rename's old path, metadata changes as old → new, and its text diff. Every entry is shown; it scrolls within its box, so changes coming and going never move the page. Available behind the opt-in diff Cargo feature.",
        covers: &[
            "DiffView",
            "DiffViewProps",
            "diff_view",
            "Change",
            "ChangeKind",
        ],
        render: || html! { <diff_view::DiffViewPage /> },
        holds: &[hold(
            sockel_yew023::class::DIFF_VIEW,
            Size::Box,
            Across::Except(&["fixed height"]),
        )],
    },
    Page {
        id: "text-diff",
        title: "TextDiff",
        group: Group::Media,
        about: "One file's changes as a unified diff, computed from its old and new text: line numbers on both sides, added and removed lines marked and tinted, and long unchanged runs between hunks counted rather than shown. Binary or very large text says so in one line. It scrolls within its box, so a changing diff never moves the page. Available behind the opt-in diff Cargo feature.",
        covers: &["TextDiff", "TextDiffProps", "text_diff"],
        render: || html! { <text_diff::TextDiffPage /> },
        holds: &[hold(
            sockel_yew023::class::TEXT_DIFF,
            Size::Box,
            Across::Except(&["fixed height"]),
        )],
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
            "LogRow",
            "LogRowProps",
            "LOG_ROW_KEY",
            "log_view",
            "log_group",
        ],
        render: || html! { <conversation::LogViewPage /> },
        holds: &[hold(sockel_yew023::class::LOG_VIEW, Size::Box, Across::All)],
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
        holds: &[hold(
            sockel_yew023::class::CODE_EDITOR,
            Size::Width,
            Across::All,
        )],
    },
    Page {
        id: "code-snippet",
        title: "CodeSnippet",
        group: Group::Feedback,
        about: "Read-only code rendered verbatim with syntax highlighting and severity-coloured diagnostic underlines that reveal messages on hover. Use it as a horizontally scrolling block (including inside an ErrorBox) or inline within text.",
        covers: &["CodeSnippet", "CodeSnippetProps", "code_snippet"],
        render: || html! { <code_snippet::CodeSnippetPage /> },
        holds: &[hold(
            sockel_yew023::class::CODE_SNIPPET,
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
            "composed",
            "composer",
            "composer_draft",
            "set_composer_draft",
            "send_chord",
        ],
        render: || html! { <conversation::ComposerPage /> },
        holds: &[hold(
            sockel_yew023::class::COMPOSER,
            Size::Width,
            Across::All,
        )],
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
            "InlineEditField",
            "EditKey",
            "edit_key",
            "property_list",
            "property_row",
        ],
        render: || html! { <property_list::PropertyListPage /> },
        holds: &[
            hold(
                sockel_yew023::class::PROPERTY_LIST,
                Size::Width,
                Across::All,
            ),
            hold(
                sockel_yew023::class::PROPERTY_LABEL,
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
            "now_seconds",
            "time",
            "time_next",
            "time_text",
            "use_wake_at",
        ],
        render: || html! { <time::TimePage /> },
        holds: &[hold(
            sockel_yew023::class::TIME,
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
            sockel_yew023::class::KBD_KEY,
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
                sockel_yew023::class::TOAST,
                Size::Width,
                Across::Only(&["Live toast", "raised", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::TOAST,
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
            "SaveBarBox",
            "UnloadGuard",
            "unsaved",
            "use_unload_guard",
        ],
        render: || html! { <toasts::SaveBarPage /> },
        holds: &[
            hold(
                sockel_yew023::class::SAVE_BAR,
                Size::Box,
                Across::Except(&["status", "label"]),
            ),
            hold(sockel_yew023::class::SAVE_BAR, Size::Width, Across::All),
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
            "RowListBox",
            "RowListItem",
            "RowListItemProps",
            "row_list_item",
        ],
        render: || html! { <rows::RowListPage /> },
        holds: &[
            hold(sockel_yew023::class::ROW_LIST, Size::Width, Across::All),
            hold(
                sockel_yew023::class::ROW_LIST_ITEM,
                Size::Box,
                Across::Only(&["divided", "boxed", "Actions", "overlay", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::ROW_LIST_ITEM,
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
            hold(sockel_yew023::class::PICK_ROW, Size::Width, Across::All),
            hold(
                sockel_yew023::class::PICK_ROW,
                Size::Height,
                Across::Except(&["Detail", "Name"]),
            ),
            hold(
                sockel_yew023::class::PICK_ROW,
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
        covers: &["SelectionBar", "SelectionBarProps", "SelectionBarBox"],
        render: || html! { <rows::SelectionBarPage /> },
        holds: &[
            hold(
                sockel_yew023::class::SELECTION_BAR,
                Size::Height,
                Across::All,
            ),
            hold(
                sockel_yew023::class::SELECTION_BAR,
                Size::Box,
                Across::Only(&["picked", "Label", "busy", "disabled", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::ROW_LIST,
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
        covers: &["ActionRow", "ActionRowProps", "ActionRowBox"],
        render: || html! { <rows::ActionRowPage /> },
        holds: &[
            hold(
                sockel_yew023::class::ROW_LIST_ITEM,
                Size::Box,
                Across::Only(&["Buttons", "Labels", "focus", "click"]),
            ),
            hold(sockel_yew023::class::ROW_LIST, Size::Width, Across::All),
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
            hold(sockel_yew023::class::CARD_GRID, Size::Width, Across::All),
            hold(
                sockel_yew023::class::CARD_GRID,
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
        ],
        render: || html! { <reorder_tree::ReorderTreePage /> },
        holds: &[hold(
            sockel_yew023::class::REORDER,
            Size::Box,
            Across::Only(&["disabled", "titles", "focus", "click"]),
        )],
    },
    Page {
        id: "lanes",
        title: "Lanes",
        group: Group::Lists,
        about: "Side-by-side columns built on ReorderTree where cards can be dragged or moved by keyboard within and between columns. Column headers stay pinned while scrolling, and narrow viewports snap one column at a time. GroupedLanes adds groups as bands across the columns.",
        covers: &[
            "Lanes",
            "LanesProps",
            "Lane",
            "LaneProps",
            "lanes",
            "GroupedLanes",
            "GroupedLanesProps",
            "LaneHead",
            "LaneGroup",
            "LaneGroupProps",
            "LaneCell",
            "LaneCellProps",
        ],
        render: || html! { <lanes::LanesPage /> },
        holds: &[
            hold(sockel_yew023::class::LANES, Size::Box, Across::All),
            hold(
                sockel_yew023::class::LANE_HEAD,
                Size::Height,
                Across::Except(&["Text"]),
            ),
        ],
    },
    Page {
        id: "reorder",
        title: "Reorder",
        group: Group::Lists,
        about: "A reorderable list or grid supporting both pointer drag-and-drop and full keyboard reordering with screen-reader announcements. The other rows slide out of the lifted one's way, so the gap is where it lands.",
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
            "reorder_row",
            "reorder_text",
            "use_reorder_text",
            "move_item",
            "move_items",
        ],
        render: || html! { <reorder::ReorderPage /> },
        holds: &[
            hold(
                sockel_yew023::class::REORDER,
                Size::Width,
                Across::Except(&["Rows", "auto_scroll"]),
            ),
            hold(
                sockel_yew023::class::REORDER,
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
                sockel_yew023::class::REORDER_ROW,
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
                sockel_yew023::class::DRAG_HANDLE,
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
            "TableBox",
            "TableRow",
            "TableRowProps",
            "TableRowBox",
            "TableCell",
            "TableCellProps",
            "TableCellBox",
            "Col",
            "Columns",
            "table",
            "table_frame",
            "table_wrap",
            "table_bulk",
        ],
        render: || html! { <tables::TablePage /> },
        holds: &[
            hold(sockel_yew023::class::TABLE_FRAME, Size::Width, Across::All),
            hold(
                sockel_yew023::class::SORT_HEADER,
                Size::Box,
                Across::Only(&["Sort", "Picked", "disabled", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::TABLE_BULK,
                Size::Box,
                Across::Only(&["Picked", "Sort", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::TABLE_ROW,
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
                sockel_yew023::class::SORT_HEADER,
                Size::Box,
                Across::Only(&["Sort", "disabled", "Descending first", "focus", "click"]),
            ),
            hold(sockel_yew023::class::TABLE_FRAME, Size::Width, Across::All),
        ],
    },
    Page {
        id: "pager",
        title: "Pager",
        group: Group::Navigation,
        about: "Pagination controls with a fixed number of page-button slots and an optional item-range summary. Every button keeps a consistent width and the active page is highlighted without bold text, so stepping through pages never shifts the bar.",
        covers: &[
            "Pager",
            "PagerProps",
            "PagerBox",
            "PagerSummary",
            "PagerCounts",
            "page_count",
            "pager_button",
        ],
        render: || html! { <pagers::PagerPage /> },
        holds: &[
            hold(
                sockel_yew023::class::PAGER,
                Size::Width,
                Across::Only(&["disabled", "busy", "focus", "click"]),
            ),
            hold(sockel_yew023::class::PAGER, Size::Height, Across::All),
        ],
    },
    Page {
        id: "disclosure",
        title: "Disclosure",
        group: Group::Navigation,
        about: "An expandable section with a single-line header, rotating chevron, optional summary text, and trailing actions. The header keeps the same height whether open or closed.",
        covers: &[
            "Disclosure",
            "DisclosureProps",
            "disclosure",
            "disclosure_summary",
        ],
        render: || html! { <disclosures::DisclosurePage /> },
        holds: &[
            hold(sockel_yew023::class::DISCLOSURE, Size::Width, Across::All),
            hold(
                sockel_yew023::class::DISCLOSURE_HEAD,
                Size::Box,
                Across::Only(&[
                    "Title", "Summary", "open", "actions", "disabled", "focus", "click",
                ]),
            ),
            hold(
                sockel_yew023::class::DISCLOSURE_MARK,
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
                sockel_yew023::class::DROP_ZONE,
                Size::Box,
                Across::Except(&["Text", "pick"]),
            ),
            hold(sockel_yew023::class::DROP_ZONE, Size::Width, Across::All),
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
            "ToolbarBox",
            "ToolbarSpacer",
            "ToolbarSpacerProps",
        ],
        render: || html! { <layout::ToolbarPage /> },
        holds: &[
            hold(sockel_yew023::class::TOOLBAR, Size::Width, Across::All),
            hold(
                sockel_yew023::class::TOOLBAR,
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
        covers: &["ToolbarPart", "ToolbarPartProps", "ToolbarPartBox"],
        render: || html! { <structures::ToolBandPage /> },
        holds: &[
            hold(sockel_yew023::class::TOOLBAR, Size::Width, Across::All),
            hold(
                sockel_yew023::class::TOOLBAR,
                Size::Height,
                Across::Only(&["disabled", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::TOOLBAR_PART,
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
        covers: &["Panel", "PanelProps", "PanelBox", "PanelGround"],
        render: || html! { <structures::PanelPage /> },
        holds: &[hold(
            sockel_yew023::class::PANEL_BOX,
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
            hold(
                sockel_yew023::class::SEAM,
                Size::Box,
                Across::Except(&["axis"]),
            ),
            hold(
                sockel_yew023::class::SEAM_GRIP,
                Size::Both,
                Across::Except(&["axis"]),
            ),
            hold(
                sockel_yew023::class::SEAM_PANE,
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
            hold(sockel_yew023::class::SPLIT_VIEW, Size::Box, Across::All),
            hold(
                sockel_yew023::class::SEAM_GRIP,
                Size::Both,
                Across::Except(&["at"]),
            ),
        ],
    },
    Page {
        id: "app-shell",
        title: "AppShell and BottomNav",
        group: Group::Navigation,
        about: "A responsive application frame with a top bar and an independently scrolling content area, paired with BottomNav for primary section links. On narrow screens, navigation moves to a bottom bar automatically while badge counts and active states keep fixed sizes.",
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
            hold(sockel_yew023::class::APP_SHELL, Size::Box, Across::All),
            hold(
                sockel_yew023::class::APP_SHELL_NAV,
                Size::Height,
                Across::All,
            ),
            hold(
                sockel_yew023::class::BOTTOM_NAV_ITEM,
                Size::Both,
                Across::Only(&["current", "inbox count", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "bottom-nav-more",
        title: "BottomNav with More",
        group: Group::Navigation,
        about: "Eleven sections on a phone: four stay in BottomNav's bottom bar and the rest open from More as a menu, with their counts added up on it. On wide screens the top bar shows as many as fit with whole names, and More holds the rest.",
        covers: &[],
        render: || html! { <shell::BottomNavMorePage /> },
        holds: &[
            hold(
                sockel_yew023::class::APP_SHELL_NAV,
                Size::Height,
                Across::All,
            ),
            hold(
                sockel_yew023::class::BOTTOM_NAV_ITEM,
                Size::Both,
                Across::Only(&["current", "inbox count", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "use-width",
        title: "use_width",
        group: Group::Layout,
        about: "A hook backed by ResizeObserver that tracks an element's border-box width in CSS pixels, updating at most once per animation frame when the width changes.",
        covers: &["use_width"],
        render: || html! { <structures::WidthPage /> },
        holds: &[hold(class::READOUT, Size::Height, Across::All)],
    },
    Page {
        id: "card",
        title: "Card",
        group: Group::Layout,
        about: "A raised, bordered surface for grouping related content off the page background. Use it for summary blocks, settings panels, or grid items.",
        covers: &["Card", "CardProps", "CardBox", "Inset"],
        render: || html! { <layout::CardPage /> },
        holds: &[
            hold(sockel_yew023::class::CARD, Size::Width, Across::All),
            hold(
                sockel_yew023::class::CARD,
                Size::Box,
                Across::Only(&["tag"]),
            ),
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
            hold(sockel_yew023::class::PAGE_HEAD, Size::Width, Across::All),
            hold(
                sockel_yew023::class::PAGE_HEAD,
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
            hold(sockel_yew023::class::SECTION_HEAD, Size::Width, Across::All),
            hold(
                sockel_yew023::class::SECTION_HEAD,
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
            hold(
                sockel_yew023::class::LIBRARY_TOOLBAR,
                Size::Width,
                Across::All,
            ),
            hold(
                sockel_yew023::class::LIBRARY_SEARCH,
                Size::Box,
                Across::Only(&["icon", "autofocus", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "popover",
        title: "Popover",
        group: Group::Overlays,
        about: "A floating panel anchored to a trigger element in the overlay layer that flips automatically to stay in view, tracks scrolling, and turns into a bottom sheet on phones. Opening or closing it never shifts the page beneath.",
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
            "PopoverSurface",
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
                sockel_yew023::class::BUTTON,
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
        about: "A modal dialog with a header, scrollable body, and pinned footer actions in four sizes, adapting into a bottom sheet on phones. It traps keyboard focus, layers nested overlays cleanly, and locks background scrolling without shifting the page or its scrollbar.",
        covers: &[
            "Dialog",
            "DialogProps",
            "DialogSize",
            "DialogDismiss",
            "dialog",
        ],
        render: || html! { <dialog::DialogPage /> },
        holds: &[
            hold(sockel_yew023::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "overlays",
        title: "Overlays",
        group: Group::Overlays,
        about: "Demonstrates how nested dialogs, popovers, menus, tooltips, toasts, and custom panels coordinate stacking, Escape dismissal, and theme scoping through OverlayHost and use_overlay.",
        covers: &["OverlayHost", "use_overlays", "use_overlay"],
        render: || html! { <overlays::OverlaysPage /> },
        holds: &[
            hold(sockel_yew023::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "confirm",
        title: "Confirm",
        group: Group::Overlays,
        about: "A confirmation dialog for destructive or important actions, available both as a declarative Confirm component and as an async ask() helper via ConfirmHost.",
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
            hold(sockel_yew023::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "confirm-popover",
        title: "ConfirmPopover",
        group: Group::Overlays,
        about: "A lightweight confirmation popover anchored to the button that triggered it, alongside ConfirmButton as a ready-made trigger wrapper. It adapts to a bottom sheet on phones and never shifts surrounding controls.",
        covers: &[
            "ConfirmPopover",
            "ConfirmPopoverProps",
            "confirm_popover",
            "ConfirmButton",
            "ConfirmButtonProps",
        ],
        render: || html! { <confirms::ConfirmPopoverPage /> },
        holds: &[
            hold(sockel_yew023::class::BUTTON, Size::Box, Across::All),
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
            hold(sockel_yew023::class::CONFIRM_INLINE, Size::Box, ASKING),
            hold(sockel_yew023::class::CONFIRM_IDLE, Size::Box, ASKING),
            hold(class::SAMPLE, Size::Box, ASKING),
        ],
    },
    Page {
        id: "tooltip",
        title: "Tooltip",
        group: Group::Overlays,
        about: "A floating text label shown on hover or keyboard focus, available as a Tooltip component or globally for data-tip attributes through DataTips. Because it renders in the overlay layer, showing it never moves surrounding elements.",
        covers: &["Tooltip", "TooltipProps", "DataTips", "tooltip"],
        render: || html! { <tooltips::TooltipPage /> },
        holds: &[
            hold(sockel_yew023::class::BUTTON, Size::Box, Across::All),
            hold(class::SAMPLE, Size::Box, Across::All),
        ],
    },
    Page {
        id: "hover-card",
        title: "HoverCard",
        group: Group::Overlays,
        about: "A rich preview card anchored to a trigger that opens on hover or keyboard focus and stays open while your pointer moves inside it, so interactive content such as links remains reachable.",
        covers: &[
            "HoverCard",
            "HoverCardProps",
            "HOVER_CARD_DELAY",
            "hover_card",
        ],
        render: || html! { <tooltips::HoverCardPage /> },
        holds: &[
            hold(sockel_yew023::class::BUTTON, Size::Box, Across::All),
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
                sockel_yew023::class::BUTTON,
                Size::Box,
                Across::Only(&["state", "reason", "focus", "click"]),
            ),
            hold(
                sockel_yew023::class::BUTTON,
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
        about: "A dropdown menu button supporting action items, links, checkboxes, radio items, headings, separators, and notes with full keyboard navigation. Its width is locked on open so hovering or toggling items never shifts the menu.",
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
            "MenuSurface",
            "menu_item",
            "menu_step",
            "typeahead",
        ],
        render: || html! { <menus::MenuPage /> },
        holds: &[
            hold(
                sockel_yew023::class::BUTTON,
                Size::Box,
                Across::Except(&["variant", "size", "icon only"]),
            ),
            hold(
                sockel_yew023::class::BUTTON,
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
        about: "A compact row of small icon buttons paired with an optional overflow menu for list or table rows. Destructive actions are automatically placed last and muted until hovered, while every button keeps a fixed size.",
        covers: &["RowActions", "RowActionsProps", "RowAction"],
        render: || html! { <menus::RowActionsPage /> },
        holds: &[
            hold(sockel_yew023::class::ROW_ACTIONS, Size::Height, Across::All),
            hold(
                sockel_yew023::class::ROW_ACTIONS,
                Size::Width,
                Across::Except(&["more (a menu)", "spread"]),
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
                sockel_yew023::class::SPLIT_BUTTON,
                Size::Height,
                Across::Except(&["size"]),
            ),
            hold(
                sockel_yew023::class::SPLIT_BUTTON,
                Size::Box,
                Across::Only(&["busy", "disabled", "variant", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "context-menu",
        title: "ContextMenu",
        group: Group::Overlays,
        about: "A wrapper that opens a menu at the pointer position on right-click or touch long-press without affecting the layout of its children.",
        covers: &["ContextMenu", "ContextMenuProps"],
        render: || html! { <menus::ContextMenuPage /> },
        holds: &[hold(class::SAMPLE, Size::Box, Across::All)],
    },
    Page {
        id: "menu-popup",
        title: "MenuPopup",
        group: Group::Overlays,
        about: "A standalone menu panel for when your app renders its own trigger button or opens a menu at specific screen coordinates, using the same MenuItem children as Menu.",
        covers: &["MenuPopup", "MenuPopupProps"],
        render: || html! { <menus::MenuPopupPage /> },
        holds: &[hold(sockel_yew023::class::BUTTON, Size::Box, Across::All)],
    },
    Page {
        id: "classes",
        title: "Class functions",
        group: Group::Foundations,
        about: "Helper functions that return Sockel's layout and card CSS classes when you want to style your own HTML elements directly instead of using wrapper components.",
        covers: &["stack"],
        render: || html! { <layout::ClassesPage /> },
        holds: &[hold(sockel_yew023::class::STACK, Size::Width, Across::All)],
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
        about: "Horizontal navigation tabs for switching views or sections, with compact SubTabs and route-friendly LinkTabs variants. Active tabs are highlighted with colour and an inset underline rather than bold weight, so switching tabs never shifts their width.",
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
                sockel_yew023::class::TABS,
                Size::Height,
                Across::Except(&["small", "segmented"]),
            ),
            hold(
                sockel_yew023::class::TAB,
                Size::Box,
                Across::Only(&["Selected", "disabled", "focus", "click"]),
            ),
        ],
    },
    Page {
        id: "nav-list",
        title: "NavList",
        group: Group::Navigation,
        about: "A vertical navigation list for sidebars and settings pages, supporting buttons, links, icons, and disabled items. The current item is marked with colour and a tinted background rather than bold text, so navigating never shifts labels.",
        covers: &["NavList", "NavListProps", "NavItem", "nav_list"],
        render: || html! { <tabs::NavListPage /> },
        holds: &[hold(
            sockel_yew023::class::NAV_ITEM,
            Size::Box,
            Across::Only(&["Current", "disabled", "links", "icons", "focus", "click"]),
        )],
    },
    Page {
        id: "navigate",
        title: "Navigate",
        group: Group::Navigation,
        about: "Router-aware links: an app with client-side routing provides Navigate once at its root, and a plain click on any sockel link (Button, Chip, MenuItem, LinkTabs, NavList, BottomNav) is handed to its router instead of loading the page. Without it, links stay plain links.",
        covers: &["Navigate", "NavigateRequest", "plain_click", "use_navigate"],
        render: || html! { <navigate::NavigatePage /> },
        holds: &[hold(sockel_yew023::class::TAB, Size::Box, Across::All)],
    },
    Page {
        id: "reference",
        title: "Configuration",
        group: Group::Foundations,
        about: "Reference for every Sass configuration variable Sockel exposes, including its default value, corresponding CSS custom property, and breakpoints.",
        covers: &["BREAKPOINTS", "above_query", "breakpoint", "use_breakpoint"],
        render: || html! { <reference::ReferencePage /> },
        holds: &[],
    },
    Page {
        id: "elevation",
        title: "Elevation",
        group: Group::Foundations,
        about: "The three steps of shadow, from a card to a dialog, read from the app's optional `--shadow-2` and `--shadow-3`, with button shadows and a blurred scrim.",
        covers: &[],
        render: || html! { <elevation::ElevationPage /> },
        holds: &[],
    },
    Page {
        id: "segmented",
        title: "Segmented",
        group: Group::Foundations,
        about: "Tabs `segmented` and Choice share one look: a sunken track and a thumb that slides to the picked option, in light and dark, with `$segmented-thumb` for a solid accent pill.",
        covers: &[],
        render: || html! { <segmented::SegmentedPage /> },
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
        id: "focus-ring",
        title: "Focus ring",
        group: Group::Foundations,
        about: "How keyboard focus is drawn: the default outline at an offset, or a soft halo at the control's edge, chosen once with `$focus-ring-style`.",
        covers: &[],
        render: || html! { <focus_ring::FocusRingPage /> },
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
        id: "motion",
        title: "Motion",
        group: Group::Foundations,
        about: "How overlays enter and leave, and hovers ease: the motion tokens, the leaving copy that never delays focus, and reduced motion turning it all off.",
        covers: &[],
        render: || html! { <motion::MotionPage /> },
        holds: &[],
    },
    Page {
        id: "styles",
        title: "Styles",
        group: Group::Foundations,
        about: "How trug links Sockel's stylesheet with your app's own Sass, configured, in a cascade layer if you like.",
        covers: &[],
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
    use crate::framework::{Framework, LEPTOS_PAGES};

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

    /// The names in `yew023/src/lib.rs`'s `pub use` items.
    fn exported() -> BTreeSet<&'static str> {
        let lib = include_str!("../../../yew023/src/lib.rs");
        let mut names = BTreeSet::new();

        for item in lib.split("pub use ").skip(1) {
            let item = &item[..item.find(';').expect("a `pub use` ends with `;`")];
            let list = match (item.find('{'), item.rfind('}')) {
                (Some(open), Some(close)) => &item[open + 1..close],
                _ => item.rsplit("::").next().unwrap_or(item),
            };

            // `class` is the module of class constants, not a component.
            for name in list
                .split(',')
                .map(str::trim)
                .filter(|n| !n.is_empty() && *n != "class")
            {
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

    #[yew::function_component]
    fn OneInLeptos(props: &OneProps) -> yew::Html {
        yew::html! {
            <yew::ContextProvider<Framework> context={Framework::Leptos08}>
                <One index={props.index} />
            </yew::ContextProvider<Framework>>
        }
    }

    /// The text of the code a page shows, its colours left out.
    fn code_in(html: &str) -> String {
        let mut out = String::new();
        let open = format!("<pre class=\"{} ", crate::class::CODE);
        for card in html.split(&open).skip(1) {
            let card = card.split_once("<code>").map_or("", |(_, card)| card);
            let card = card.split("</code>").next().unwrap_or_default();
            for piece in card.split('<') {
                out.push_str(piece.split_once('>').map_or(piece, |(_, text)| text));
            }
            out.push('\n');
        }
        let out = out.replace("&lt;", "<").replace("&gt;", ">");
        out.replace("&quot;", "\"").replace("&amp;", "&")
    }

    #[test]
    fn the_leptos_pages_show_leptos_code() {
        let mut wrong = Vec::new();
        for (index, page) in PAGES.iter().enumerate() {
            if !LEPTOS_PAGES.contains(&page.id) {
                continue;
            }
            let html = yew::LocalServerRenderer::<OneInLeptos>::with_props(OneProps { index });
            let code = code_in(&futures::executor::block_on(html.render()));
            for yew in [
                "html!",
                "{ for ",
                "Callback::from",
                "use_state",
                "AttrValue",
                "sockel-yew023",
            ] {
                if code.contains(yew) {
                    wrong.push((page.id, yew));
                }
            }
        }
        assert!(wrong.is_empty(), "Yew in the code of {wrong:?}");
    }

    #[test]
    fn every_page_shows_its_code() {
        let card = format!(
            "class=\"{} {}\"",
            crate::class::CODE,
            sockel_yew023::class::SCROLL_AREA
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
    fn the_leptos_pages_are_pages() {
        for id in LEPTOS_PAGES {
            assert!(PAGES.iter().any(|p| p.id == *id), "{id}");
        }
    }

    #[test]
    fn page_ids_are_unique() {
        let ids: BTreeSet<_> = PAGES.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), PAGES.len());
    }
}
