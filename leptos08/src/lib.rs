//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/sockel-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/sockel)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/sockel-leptos08.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/sockel-leptos08)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-sockel--leptos08-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/sockel-leptos08)
//!
//! sockel's components for [Leptos] 0.8: components that hold still, each
//! shipped with its Sass. They are those of [sockel-yew023], with the same
//! names, features and markup.
//!
//! **[See every component live on the documentation site](https://udoprog.github.io/sockel/)**:
//! its Framework control shows each one, and the code that renders it, in
//! Leptos.
//!
//! <br>
//!
//! ## Getting started
//!
//! An app is set up as the docs of [sockel-yew023] say for that crate, and loads
//! the styles with `@forward "pkg:sockel-leptos08";`. Two of its files differ.
//! In `Cargo.toml`, the app picks how Leptos renders with its own `leptos`
//! dependency's `csr`, `hydrate` or `ssr` feature:
//!
//! <!-- check: Cargo.toml -->
//! ```toml
//! [dependencies]
//! leptos = { version = "0.8", features = ["csr"] }
//! sockel-leptos08 = { version = "0.27", default-features = false, features = ["button", "layout", "overlay"] }
//! ```
//!
//! And `src/main.rs` renders with Leptos:
//!
//! <!-- check: src/main.rs -->
//! ```rust,ignore
//! use leptos::prelude::*;
//! use sockel_leptos08::{Button, OverlayHost, Stack};
//!
//! #[path = "style.rs"]
//! mod class;
//!
//! #[component]
//! fn App() -> impl IntoView {
//!     view! {
//!         <OverlayHost>
//!             <Stack class=format!("{} {}", sockel_leptos08::class::CARD, class::SIDEBAR)>
//!                 <Button>"Save"</Button>
//!             </Stack>
//!         </OverlayHost>
//!     }
//! }
//!
//! fn main() {
//!     leptos::mount::mount_to_body(App);
//! }
//! ```
//!
//! Each framework has a crate of its own because `view!` names leptos as
//! `::leptos`, so a crate can only render with one version of it.
//!
//! [sockel-yew023]: https://docs.rs/sockel-yew023
//! [Leptos]: https://leptos.dev

// Some of the shared helpers serve sockel-yew023 alone, and a subset of
// features leaves more of them unused.
#![allow(dead_code)]
// No panics in runtime code; `clippy.toml` exempts tests where clippy can.
#![deny(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::unwrap_used
)]
#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects, clippy::string_slice))]

pub mod class;

#[macro_use]
mod options;
#[macro_use]
mod props;

/// This crate's name, in the examples of what the frameworks' crates share.
#[allow(unused_macros)]
macro_rules! this_crate {
    () => {
        "sockel_leptos08"
    };
}

pub mod l10n;

mod breakpoint;
mod element_ref;
mod field_context;
mod frame;
mod ids;
mod local;
mod media;
mod navigate;
mod roving;
mod size;
mod test_attr;
mod testid;
mod timer;
mod tone;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "reorder")]
mod tree_drag;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "reorder")]
mod tree_slide;
#[cfg(test)]
mod watched;

pub use breakpoint::use_breakpoint;
pub use element_ref::ElementRef;
pub use field_context::{FieldContext, use_field};
pub use media::{BREAKPOINTS, above_query, breakpoint};
pub use navigate::{Navigate, NavigateRequest, plain_click, use_navigate};
pub use roving::{menu_step, printable, typeahead};
pub use size::use_width;
pub use tone::Tone;

#[cfg(feature = "action-group")]
mod action_group;
#[cfg(feature = "confirm")]
mod answer;
#[cfg(feature = "badge")]
mod badge;
#[cfg(feature = "shell")]
mod bar_room;
#[cfg(feature = "shortcuts")]
mod bindings;
#[cfg(feature = "brand-logo")]
mod brand_logo;
#[cfg(feature = "button")]
mod button;
#[cfg(feature = "card-grid")]
mod card_grid;
#[cfg(feature = "cast-player")]
mod cast;
#[cfg(feature = "cast-player")]
mod cast_playback;
#[cfg(feature = "cast-player")]
mod cast_player;
#[cfg(feature = "cast-player")]
mod cast_screen;
#[cfg(feature = "cast-player")]
mod cast_state;
#[cfg(feature = "diff")]
mod changes;
#[cfg(feature = "checkbox")]
mod checkbox;
#[cfg(feature = "chip")]
mod chip;
#[cfg(feature = "chip-select")]
mod chip_select;
#[cfg(feature = "choice")]
mod choice;
#[cfg(feature = "shortcuts")]
mod chord;
#[cfg(feature = "time")]
mod clock;
#[cfg(feature = "code-snippet")]
mod code;
#[cfg(feature = "code-editor")]
mod code_edit;
#[cfg(feature = "code-editor")]
mod code_editor;
#[cfg(feature = "code-snippet")]
mod code_snippet;
#[cfg(feature = "color-select")]
mod color_keys;
#[cfg(feature = "color-select")]
mod color_select;
#[cfg(feature = "composer")]
mod compose;
#[cfg(feature = "composer")]
mod composer;
#[cfg(feature = "confirm")]
mod confirm;
#[cfg(feature = "overlay")]
mod dialog;
#[cfg(feature = "diff")]
mod diff_view;
#[cfg(feature = "disclosure")]
mod disclosure;
#[cfg(feature = "seam")]
mod divider;
#[cfg(feature = "drop-zone")]
mod drop_files;
#[cfg(feature = "drop-zone")]
mod drop_zone;
#[cfg(feature = "property-list")]
mod edit_keys;
#[cfg(feature = "notice")]
mod empty_state;
#[cfg(feature = "notice")]
mod error_box;
#[cfg(feature = "field")]
mod field;
#[cfg(feature = "file-browser")]
mod file_browser;
#[cfg(feature = "picker")]
mod filter_picker;
#[cfg(feature = "overlay")]
mod follow;
#[cfg(feature = "head")]
mod head;
#[cfg(feature = "terminal")]
mod held;
#[cfg(feature = "button")]
mod icon_button;
#[cfg(feature = "icons")]
mod icons;
#[cfg(all(test, any(feature = "cast-player", feature = "manual")))]
mod idle;
#[cfg(feature = "media")]
mod image;
#[cfg(feature = "input")]
mod input;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "lanes")]
mod lane_cells;
#[cfg(feature = "lanes")]
mod lanes;
#[cfg(feature = "overlay")]
mod layer;
#[cfg(feature = "layout")]
mod layout;
#[cfg(feature = "overlay")]
mod leaving;
#[cfg(feature = "library-toolbar")]
mod library_toolbar;
#[cfg(feature = "lightbox")]
mod lightbox;
#[cfg(feature = "diff")]
mod line_diff;
#[cfg(feature = "select")]
mod listbox;
#[cfg(feature = "select")]
mod listbox_keys;
#[cfg(any(feature = "log-view", feature = "overlay"))]
mod listener;
#[cfg(feature = "file-browser")]
mod listing;
#[cfg(feature = "loadable")]
mod loadable;
#[cfg(feature = "log-view")]
mod log_scroll;
#[cfg(feature = "log-view")]
mod log_view;
#[cfg(feature = "manual")]
mod manual;
#[cfg(feature = "mask-icon")]
mod mask_icon;
#[cfg(feature = "menu")]
mod menu;
#[cfg(feature = "menu")]
mod menu_keys;
#[cfg(feature = "overlay")]
mod modal;
#[cfg(feature = "tabs")]
mod nav_list;
#[cfg(feature = "notice")]
mod notice;
#[cfg(feature = "stepper")]
mod numbers;
#[cfg(feature = "checkbox")]
mod option_card;
#[cfg(any(feature = "shell", feature = "tabs"))]
mod overflow;
#[cfg(feature = "overlay")]
mod overlay;
#[cfg(feature = "pager")]
mod pager;
#[cfg(feature = "pager")]
mod pager_slots;
#[cfg(feature = "panel")]
mod panel;
#[cfg(feature = "picker")]
mod picker;
#[cfg(feature = "picker")]
mod picker_fit;
#[cfg(feature = "picker")]
mod picker_keys;
#[cfg(feature = "overlay")]
mod placement;
#[cfg(feature = "overlay")]
mod popover;
#[cfg(feature = "overlay")]
mod popup;
#[cfg(feature = "property-list")]
mod property_list;
#[cfg(feature = "quantity")]
mod quantity;
#[cfg(feature = "reorder")]
mod reorder;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "reorder")]
mod reorder_drag;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "reorder")]
mod reorder_text;
#[cfg(feature = "reorder")]
mod reorder_tree;
#[cfg(feature = "rows")]
mod rows;
#[cfg(feature = "save-bar")]
mod save_bar;
#[cfg(feature = "seam")]
mod seam;
#[cfg(feature = "search-select")]
mod search_keys;
#[cfg(feature = "search-select")]
mod search_select;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "input")]
mod secret_draft;
#[cfg(feature = "input")]
mod secret_input;
#[cfg(feature = "select")]
mod select;
#[cfg(feature = "rows")]
mod selection;
#[cfg(feature = "shell")]
mod shell;
#[cfg(feature = "shortcuts")]
mod shortcuts;
#[cfg(feature = "skeleton")]
mod skeleton;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "reorder")]
mod slide;
#[cfg(feature = "table")]
mod sort_header;
#[cfg(feature = "skeleton")]
mod spinner;
#[cfg(feature = "split-view")]
mod split_view;
#[cfg(feature = "badge")]
mod status;
#[cfg(feature = "stepper")]
mod stepper;
#[cfg(feature = "switch")]
mod switch;
#[cfg(feature = "tabs")]
mod tab_row;
#[cfg(feature = "table")]
mod table;
#[cfg(feature = "tabs")]
mod tabs;
#[cfg(feature = "terminal")]
mod terminal;
#[allow(clippy::useless_conversion)]
#[cfg(feature = "terminal")]
mod terminal_handle;
#[cfg(feature = "terminal")]
mod terminal_keys;
#[cfg(feature = "terminal")]
mod terminal_line;
#[cfg(feature = "terminal")]
mod terminal_rows;
#[cfg(feature = "terminal")]
mod terminal_screen;
#[cfg(feature = "terminal")]
mod terminal_window;
#[cfg(feature = "diff")]
mod text_diff;
#[cfg(feature = "time")]
mod time;
#[cfg(feature = "tooltip")]
mod tips;
#[cfg(feature = "toasts")]
mod toast;
#[cfg(feature = "tooltip")]
mod tooltip;
#[cfg(feature = "toasts")]
mod undo_key;
#[cfg(feature = "quantity")]
mod units;
#[cfg(feature = "save-bar")]
mod unsaved;
#[cfg(feature = "lightbox")]
mod viewer;
#[cfg(any(feature = "drop-zone", feature = "reorder"))]
mod window_listener;

#[cfg(feature = "action-group")]
pub use action_group::{ActionGroup, ActionGroupBox, ActionGroupProps};
#[cfg(feature = "confirm")]
pub use answer::Answer;
#[cfg(feature = "badge")]
pub use badge::{
    Badge, BadgeFace, BadgeProps, Count, CountProps, Dot, DotProps, Pill, PillFace, PillProps,
    count, count_text, dot,
};
#[cfg(feature = "shortcuts")]
pub use bindings::{Shortcut, shortcut_applies};
#[cfg(feature = "brand-logo")]
pub use brand_logo::{BrandLogo, BrandLogoProps, Theme};
#[cfg(feature = "button")]
pub use button::{Button, ButtonFace, ButtonProps, ButtonSize, ButtonVariant};
#[cfg(feature = "card-grid")]
pub use card_grid::{CardGrid, CardGridProps, GridSize, card_grid};
#[cfg(feature = "cast-player")]
pub use cast::{Cast, CastError, CastErrorKind};
#[cfg(feature = "cast-player")]
pub use cast_playback::CastPlayback;
#[cfg(feature = "cast-player")]
pub use cast_player::{CastPlayer, CastPlayerHandle, CastPlayerProps, cast_player};
#[cfg(feature = "diff")]
pub use changes::{Change, ChangeKind};
#[cfg(feature = "checkbox")]
pub use checkbox::{Checkbox, CheckboxProps, checkbox};
#[cfg(feature = "chip")]
pub use chip::{
    Chip, ChipFace, ChipList, ChipListProps, ChipProps, ChipToggle, ChipToggleProps, chip_count,
};
#[cfg(feature = "chip-select")]
pub use chip_select::{ChipSelect, ChipSelectProps, chip_select};
#[cfg(feature = "choice")]
pub use choice::{Choice, ChoiceBox, ChoiceFit, ChoiceOption, ChoiceProps, ChoiceStack};
#[cfg(feature = "shortcuts")]
pub use chord::{Chord, is_apple};
#[cfg(feature = "time")]
pub use clock::{TimeStyle, TimeText, now_seconds, time_next, time_text};
#[cfg(feature = "code-snippet")]
pub use code::{CodeSpan, CodeToken, Diagnostic, Severity, char_to_byte};
#[cfg(feature = "code-editor")]
pub use code_edit::{Completion, CompletionQuery, Completions};
#[cfg(feature = "code-editor")]
pub use code_editor::{
    CodeEditor, CodeEditorProps, code_editor, code_editor_compact, code_editor_insert,
};
#[cfg(feature = "code-snippet")]
pub use code_snippet::{CodeSnippet, CodeSnippetProps, code_snippet};
#[cfg(feature = "color-select")]
pub use color_select::{
    ColorOption, ColorSelect, ColorSelectField, ColorSelectProps, ColorSelectWidth, color_index,
    color_input_value, color_key, color_list, color_name, color_option, color_swatch,
};
#[cfg(feature = "composer")]
pub use compose::{ComposerMessage, composed, composer_draft, send_chord, set_composer_draft};
#[cfg(feature = "composer")]
pub use composer::{Composer, ComposerProps, composer};
#[cfg(feature = "confirm")]
pub use confirm::{
    Confirm, ConfirmButton, ConfirmButtonProps, ConfirmHost, ConfirmInline, ConfirmInlineProps,
    ConfirmPopover, ConfirmPopoverProps, ConfirmProps, ConfirmRequest, ask, confirm_inline,
    confirm_popover,
};
#[cfg(feature = "overlay")]
pub use dialog::{Dialog, DialogDismiss, DialogProps, DialogSize, dialog};
#[cfg(feature = "diff")]
pub use diff_view::{DiffView, DiffViewProps, diff_view};
#[cfg(feature = "disclosure")]
pub use disclosure::{Disclosure, DisclosureProps, disclosure, disclosure_summary};
#[cfg(feature = "seam")]
pub use divider::SeamAxis;
#[cfg(feature = "drop-zone")]
pub use drop_files::{DropState, Refusal, accepts, refusal};
#[cfg(feature = "drop-zone")]
pub use drop_zone::{DropZone, DropZoneProps, drop_zone};
#[cfg(feature = "property-list")]
pub use edit_keys::{EditKey, edit_key};
#[cfg(feature = "notice")]
pub use empty_state::{EmptyState, EmptyStateProps, empty_state};
#[cfg(feature = "notice")]
pub use error_box::{ErrorBox, ErrorBoxProps, error_box};
#[cfg(feature = "field")]
pub use field::{
    Field, FieldBox, FieldCheck, FieldCheckProps, FieldInputs, FieldProps, Fieldset, FieldsetProps,
    FormRow, FormRowProps, FormRows, FormRowsProps, field_describedby, field_error, field_inputs,
    form_rows,
};
#[cfg(feature = "file-browser")]
pub use file_browser::{
    FileBrowser, FileBrowserProps, ListReply, ListRequest, Place, file_browser_body,
    file_browser_note,
};
#[cfg(feature = "picker")]
pub use filter_picker::{
    FilterChoice, FilterPicker, FilterPickerProps, filter_picker, filter_summary, toggled,
};
#[cfg(feature = "head")]
pub use head::{Head, HeadLevel, PageHead, PageHeadProps, SectionHead, SectionHeadProps};
#[cfg(feature = "button")]
pub use icon_button::{IconButton, IconButtonProps, icon_button};
#[cfg(feature = "icons")]
pub use icons::{Glyph, Icon, IconProps, IconSet, icon, use_icon, use_icon_named, use_icons};
#[cfg(feature = "media")]
pub use image::{
    Avatar, AvatarProps, AvatarSize, Image, ImageProps, Ratio, Status, avatar, image, initials,
};
#[cfg(feature = "input")]
pub use input::{
    InputBox, InputGroup, InputGroupProps, InputKind, InputSize, NativeSelect, SearchField,
    SearchFieldProps, TextInput, TextInputField, TextInputProps, Textarea, TextareaField,
    TextareaProps, group_classes,
};
#[cfg(feature = "lanes")]
pub use lanes::{
    GroupedLanes, GroupedLanesProps, Lane, LaneCell, LaneGroup, LaneHead, LaneProps, Lanes,
    LanesProps, lanes,
};
#[cfg(feature = "layout")]
pub use layout::{
    Align, Card, CardBox, CardProps, Cluster, ClusterBox, ClusterProps, Gap, Inset, Justify, Stack,
    StackBox, StackProps, Toolbar, ToolbarBox, ToolbarPart, ToolbarPartBox, ToolbarPartProps,
    ToolbarProps, ToolbarSpacer, ToolbarSpacerProps, stack,
};
#[cfg(feature = "library-toolbar")]
pub use library_toolbar::{FilterField, FilterFieldProps, LibraryToolbar, LibraryToolbarProps};
#[cfg(feature = "lightbox")]
pub use lightbox::{Lightbox, LightboxItem, LightboxProps, lightbox};
#[cfg(feature = "select")]
pub use listbox::{ListKey, Listbox, listbox, listbox_option, option_id};
#[cfg(feature = "file-browser")]
pub use listing::{EntryKind, FileBrowserMode, Listing, ListingEntry, PlaceKind};
#[cfg(feature = "loadable")]
pub use loadable::{LoadState, Loadable, LoadableProps};
#[cfg(feature = "log-view")]
pub use log_scroll::LOG_ROW_KEY;
#[cfg(feature = "log-view")]
pub use log_view::{
    LogGroup, LogGroupProps, LogRow, LogRowProps, LogView, LogViewProps, log_group, log_view,
};
#[cfg(feature = "manual")]
pub use manual::{Manual, ManualProps, manual, manual_title};
#[cfg(feature = "mask-icon")]
pub use mask_icon::{MaskIcon, MaskIconProps, mask_icon_style};
#[cfg(feature = "menu")]
pub use menu::{
    ContextMenu, ContextMenuProps, Menu, MenuCheck, MenuCheckProps, MenuHeading, MenuHeadingProps,
    MenuItem, MenuItemProps, MenuNote, MenuNoteProps, MenuPopup, MenuPopupProps, MenuProps,
    MenuRadio, MenuRadioProps, MenuSeparator, MenuSeparatorProps, MenuSurface, MenuWidth,
    RowAction, RowActions, RowActionsProps, SplitButton, SplitButtonProps, menu_item,
};
#[cfg(feature = "tabs")]
pub use nav_list::{NavItem, NavList, NavListProps, nav_list};
#[cfg(feature = "notice")]
pub use notice::{Notice, NoticeProps, notice};
#[cfg(feature = "stepper")]
pub use numbers::{format_number, key_step, parse_decimal, parse_number, step_by, step_within};
#[cfg(feature = "checkbox")]
pub use option_card::{OptionCard, OptionCardBox, OptionCardKind, OptionCardProps};
#[cfg(feature = "overlay")]
pub use overlay::{
    OVERLAY_ID, OverlayHost, OverlayHostProps, Overlays, overlay_host, use_overlay, use_overlays,
};
#[cfg(feature = "pager")]
pub use pager::{Pager, PagerBox, PagerCounts, PagerProps, PagerSummary, page_count, pager_button};
#[cfg(feature = "panel")]
pub use panel::{Panel, PanelBox, PanelGround, PanelProps};
#[cfg(feature = "picker")]
pub use picker::{
    ChoiceList, ChoiceListProps, ChoicePopup, ChoicePopupProps, Picker, PickerDialog,
    PickerDialogProps, PickerField, PickerMenu, PickerMenuProps, PickerOption, PickerProps,
    PickerVariant, SEARCH_FROM, picker_matches,
};
#[cfg(feature = "overlay")]
pub use placement::{
    Dismiss, Fit, Placed, PopoverAlign, Rect, Side, place, place_fit, placement_bounds,
};
#[cfg(feature = "overlay")]
pub use popover::{Popover, PopoverProps, PopoverSurface, use_popover, use_popover_within};
#[cfg(feature = "property-list")]
pub use property_list::{
    InlineEdit, InlineEditField, InlineEditProps, PropertyList, PropertyListProps, PropertyRow,
    PropertyRowProps, property_list, property_row,
};
#[cfg(feature = "quantity")]
pub use quantity::{QuantityField, QuantityFieldProps, quantity};
#[cfg(feature = "reorder")]
pub use reorder::{
    DragHandle, DragHandleProps, Reorder, ReorderHandle, ReorderHandleProps, ReorderItem,
    ReorderProps, ReorderRow, drag_handle, reorder_row, use_reorder_text,
};
#[cfg(feature = "reorder")]
pub use reorder_drag::{drag_target, move_item, move_items};
#[cfg(feature = "reorder")]
pub use reorder_text::{ReorderText, reorder_text};
#[cfg(feature = "reorder")]
pub use reorder_tree::{
    ReorderList, ReorderListProps, ReorderTree, ReorderTreeHandle, ReorderTreeHandleProps,
    ReorderTreeProps,
};
#[cfg(feature = "rows")]
pub use rows::{
    PickRow, PickRowProps, RowList, RowListBox, RowListItem, RowListItemProps, RowListProps,
    pick_row, row_list_item,
};
#[cfg(feature = "save-bar")]
pub use save_bar::{SaveBar, SaveBarBox, SaveBarProps, use_unload_guard};
#[cfg(feature = "seam")]
pub use seam::{Seam, SeamProps, seam};
#[cfg(feature = "search-select")]
pub use search_select::{
    Listed, SearchOption, SearchSelect, SearchSelectField, SearchSelectProps, SearchSelectRow,
    listed, offers_new, search_matches,
};
#[cfg(feature = "input")]
pub use secret_input::{Reveal, SecretInput, SecretInputProps};
#[cfg(feature = "select")]
pub use select::{
    Select, SelectFace, SelectOption, SelectProps, SelectWidth, chosen, filter_matches, picked,
};
#[cfg(feature = "rows")]
pub use selection::{
    ActionRow, ActionRowBox, ActionRowProps, SelectionBar, SelectionBarBox, SelectionBarProps,
};
#[cfg(feature = "shell")]
pub use shell::{
    AppShell, AppShellProps, BottomNav, BottomNavItem, BottomNavProps, app_shell, bottom_nav,
};
#[cfg(feature = "shortcuts")]
pub use shortcuts::{
    Kbd, KbdProps, ShortcutHelp, ShortcutHelpProps, kbd, use_shortcut, use_shortcut_layer,
    use_shortcut_list,
};
#[cfg(feature = "skeleton")]
pub use skeleton::{Skeleton, SkeletonProps, SkeletonShape, skeleton};
pub use sockel_core::{
    ManualGroup, ManualItem, ManualNavigation, ManualPage, ManualRef, ManualSource,
};
#[cfg(feature = "table")]
pub use sort_header::{
    SortDirection, SortHeader, SortHeaderProps, next_sort, sort_header, sort_mark,
};
#[cfg(feature = "skeleton")]
pub use spinner::{Spinner, SpinnerProps};
#[cfg(feature = "split-view")]
pub use split_view::{SplitView, SplitViewProps, split_view};
#[cfg(feature = "badge")]
pub use status::{StatusLabel, StatusLabelProps, status_label};
#[cfg(feature = "stepper")]
pub use stepper::{Stepper, StepperField, StepperProps};
#[cfg(feature = "switch")]
pub use switch::{Switch, SwitchFace, SwitchProps};
#[cfg(feature = "table")]
pub use table::{
    Col, Columns, ColumnsProp, Table, TableBox, TableCell, TableCellBox, TableCellProps,
    TableProps, TableRow, TableRowBox, TableRowProps, table, table_bulk, table_frame, table_wrap,
};
#[cfg(feature = "tabs")]
pub use tabs::{LinkTabs, LinkTabsProps, SubTabs, TabItem, Tabs, TabsProps, tabs};
#[cfg(feature = "terminal")]
pub use terminal::{Terminal, TerminalProps, terminal};
#[cfg(feature = "terminal")]
pub use terminal_handle::{PromptLine, TerminalHandle};
#[cfg(feature = "diff")]
pub use text_diff::{TextDiff, TextDiffProps, text_diff};
#[cfg(feature = "time")]
pub use time::{Time, TimeProps, time, use_wake_at};
#[cfg(feature = "toasts")]
pub use toast::{TOAST_MS, Toast, ToastHost, ToastHostProps, ToastProps, toast, toast_host};
#[cfg(feature = "reorder")]
pub use tree_drag::{ReorderSpot, ReorderTreeMove};

/// The text in what the other frameworks' crates share.
#[cfg(any(
    feature = "code-snippet",
    feature = "composer",
    feature = "diff",
    feature = "file-browser",
    feature = "input",
    feature = "quantity",
    feature = "reorder",
    feature = "terminal"
))]
pub(crate) use std::string::String as Str;

#[cfg(feature = "tooltip")]
pub use tips::{HOVER_CARD_DELAY, reason_text};
#[cfg(feature = "tooltip")]
pub use tooltip::{
    DataTips, DataTipsProps, HoverCard, HoverCardProps, ReasonButton, ReasonButtonProps, Tooltip,
    TooltipProps, hover_card, tooltip,
};
#[cfg(feature = "quantity")]
pub use units::{Unit, byte_sizes, convert, durations, readable_unit, unit_bounds};
#[cfg(feature = "save-bar")]
pub use unsaved::{UnloadGuard, unsaved};
#[cfg(feature = "lightbox")]
pub use viewer::{LightboxKey, backdrop_close, lightbox_key};
