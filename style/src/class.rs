//! A constant per class sockel's Sass styles, and per hook class its markup
//! sets: without the `sockel-` prefix, upper case, `-` as `_`
//! (`.sockel-page-head-title` is [`PAGE_HEAD_TITLE`]), so a misspelt class
//! does not compile.
//!
//! Every constant exists whatever the features; `trug check` reports an app
//! writing one whose rules its build leaves out.
//!
//! ```
//! assert_eq!(sockel_style::class::PAGE_HEAD_TITLE, "sockel-page-head-title");
//! ```
//!
//! ```compile_fail
//! let _ = sockel_style::class::STAK;
//! ```

/// `.sockel-accent`
pub const ACCENT: &str = "sockel-accent";
/// `.sockel-actions`
pub const ACTIONS: &str = "sockel-actions";
/// `.sockel-action-group`
pub const ACTION_GROUP: &str = "sockel-action-group";
/// `.sockel-action-row`
pub const ACTION_ROW: &str = "sockel-action-row";
/// `.sockel-active`
pub const ACTIVE: &str = "sockel-active";
/// `.sockel-added`
pub const ADDED: &str = "sockel-added";
/// `.sockel-alone`
pub const ALONE: &str = "sockel-alone";
/// `.sockel-app-shell`
pub const APP_SHELL: &str = "sockel-app-shell";
/// `.sockel-app-shell-bar`
pub const APP_SHELL_BAR: &str = "sockel-app-shell-bar";
/// `.sockel-app-shell-end`
pub const APP_SHELL_END: &str = "sockel-app-shell-end";
/// `.sockel-app-shell-frame`
pub const APP_SHELL_FRAME: &str = "sockel-app-shell-frame";
/// `.sockel-app-shell-main`
pub const APP_SHELL_MAIN: &str = "sockel-app-shell-main";
/// `.sockel-app-shell-nav`
pub const APP_SHELL_NAV: &str = "sockel-app-shell-nav";
/// `.sockel-app-shell-start`
pub const APP_SHELL_START: &str = "sockel-app-shell-start";
/// `.sockel-avatar`
pub const AVATAR: &str = "sockel-avatar";
/// `.sockel-avatar-huge`
pub const AVATAR_HUGE: &str = "sockel-avatar-huge";
/// `.sockel-avatar-initials`
pub const AVATAR_INITIALS: &str = "sockel-avatar-initials";
/// `.sockel-avatar-large`
pub const AVATAR_LARGE: &str = "sockel-avatar-large";
/// `.sockel-avatar-small`
pub const AVATAR_SMALL: &str = "sockel-avatar-small";
/// `.sockel-away`
pub const AWAY: &str = "sockel-away";
/// `.sockel-badge`
pub const BADGE: &str = "sockel-badge";
/// `.sockel-band`
pub const BAND: &str = "sockel-band";
/// `.sockel-banner`
pub const BANNER: &str = "sockel-banner";
/// `.sockel-bare`
pub const BARE: &str = "sockel-bare";
/// `.sockel-baseline`
pub const BASELINE: &str = "sockel-baseline";
/// `.sockel-basis-lg`
pub const BASIS_LG: &str = "sockel-basis-lg";
/// `.sockel-basis-md`
pub const BASIS_MD: &str = "sockel-basis-md";
/// `.sockel-basis-sm`
pub const BASIS_SM: &str = "sockel-basis-sm";
/// `.sockel-between`
pub const BETWEEN: &str = "sockel-between";
/// `.sockel-bold`
pub const BOLD: &str = "sockel-bold";
/// `.sockel-bottom`
pub const BOTTOM: &str = "sockel-bottom";
/// `.sockel-bottom-nav`
pub const BOTTOM_NAV: &str = "sockel-bottom-nav";
/// `.sockel-bottom-nav-count`
pub const BOTTOM_NAV_COUNT: &str = "sockel-bottom-nav-count";
/// `.sockel-bottom-nav-entry`
pub const BOTTOM_NAV_ENTRY: &str = "sockel-bottom-nav-entry";
/// `.sockel-bottom-nav-icon`
pub const BOTTOM_NAV_ICON: &str = "sockel-bottom-nav-icon";
/// `.sockel-bottom-nav-item`
pub const BOTTOM_NAV_ITEM: &str = "sockel-bottom-nav-item";
/// `.sockel-bottom-nav-items`
pub const BOTTOM_NAV_ITEMS: &str = "sockel-bottom-nav-items";
/// `.sockel-bottom-nav-label`
pub const BOTTOM_NAV_LABEL: &str = "sockel-bottom-nav-label";
/// `.sockel-boxed`
pub const BOXED: &str = "sockel-boxed";
/// `.sockel-busy`
pub const BUSY: &str = "sockel-busy";
/// `.sockel-brand-logo`
pub const BRAND_LOGO: &str = "sockel-brand-logo";
/// `.sockel-brand-logo-dark`
pub const BRAND_LOGO_DARK: &str = "sockel-brand-logo-dark";
/// `.sockel-brand-logo-img`
pub const BRAND_LOGO_IMG: &str = "sockel-brand-logo-img";
/// `.sockel-brand-logo-light`
pub const BRAND_LOGO_LIGHT: &str = "sockel-brand-logo-light";
/// `.sockel-button`
pub const BUTTON: &str = "sockel-button";
/// `.sockel-button-after`
pub const BUTTON_AFTER: &str = "sockel-button-after";
/// `.sockel-button-chevron`
pub const BUTTON_CHEVRON: &str = "sockel-button-chevron";
/// `.sockel-button-content`
pub const BUTTON_CONTENT: &str = "sockel-button-content";
/// `.sockel-button-icon`
pub const BUTTON_ICON: &str = "sockel-button-icon";
/// `.sockel-button-label`
pub const BUTTON_LABEL: &str = "sockel-button-label";
/// `.sockel-button-spinner`
pub const BUTTON_SPINNER: &str = "sockel-button-spinner";
/// `.sockel-card`
pub const CARD: &str = "sockel-card";
/// `.sockel-cards`
pub const CARDS: &str = "sockel-cards";
/// `.sockel-card-grid`
pub const CARD_GRID: &str = "sockel-card-grid";
/// `.sockel-carried`
pub const CARRIED: &str = "sockel-carried";
/// `.sockel-cast-player`
pub const CAST_PLAYER: &str = "sockel-cast-player";
/// `.sockel-cast-player-controls`
pub const CAST_PLAYER_CONTROLS: &str = "sockel-cast-player-controls";
/// `.sockel-cast-player-elapsed`
pub const CAST_PLAYER_ELAPSED: &str = "sockel-cast-player-elapsed";
/// `.sockel-cast-player-seek`
pub const CAST_PLAYER_SEEK: &str = "sockel-cast-player-seek";
/// `.sockel-cast-player-time`
pub const CAST_PLAYER_TIME: &str = "sockel-cast-player-time";
/// `.sockel-cell`
pub const CELL: &str = "sockel-cell";
/// `.sockel-center`
pub const CENTER: &str = "sockel-center";
/// `.sockel-checkbox`
pub const CHECKBOX: &str = "sockel-checkbox";
/// `.sockel-checkbox-glyph`
pub const CHECKBOX_GLYPH: &str = "sockel-checkbox-glyph";
/// `.sockel-checkbox-input`
pub const CHECKBOX_INPUT: &str = "sockel-checkbox-input";
/// `.sockel-checkbox-label`
pub const CHECKBOX_LABEL: &str = "sockel-checkbox-label";
/// `.sockel-checkbox-mark`
pub const CHECKBOX_MARK: &str = "sockel-checkbox-mark";
/// `.sockel-checkbox-own`
pub const CHECKBOX_OWN: &str = "sockel-checkbox-own";
/// `.sockel-chip`
pub const CHIP: &str = "sockel-chip";
/// `.sockel-chip-count`
pub const CHIP_COUNT: &str = "sockel-chip-count";
/// `.sockel-chip-icon`
pub const CHIP_ICON: &str = "sockel-chip-icon";
/// `.sockel-chip-label`
pub const CHIP_LABEL: &str = "sockel-chip-label";
/// `.sockel-chip-list`
pub const CHIP_LIST: &str = "sockel-chip-list";
/// `.sockel-chip-media`
pub const CHIP_MEDIA: &str = "sockel-chip-media";
/// `.sockel-chip-remove`
pub const CHIP_REMOVE: &str = "sockel-chip-remove";
/// `.sockel-chip-text`
pub const CHIP_TEXT: &str = "sockel-chip-text";
/// `.sockel-choice`
pub const CHOICE: &str = "sockel-choice";
/// `.sockel-choice-icon`
pub const CHOICE_ICON: &str = "sockel-choice-icon";
/// `.sockel-choice-label`
pub const CHOICE_LABEL: &str = "sockel-choice-label";
/// `.sockel-choice-list`
pub const CHOICE_LIST: &str = "sockel-choice-list";
/// `.sockel-choice-list-badge`
pub const CHOICE_LIST_BADGE: &str = "sockel-choice-list-badge";
/// `.sockel-choice-list-detail`
pub const CHOICE_LIST_DETAIL: &str = "sockel-choice-list-detail";
/// `.sockel-choice-list-filter`
pub const CHOICE_LIST_FILTER: &str = "sockel-choice-list-filter";
/// `.sockel-choice-list-note`
pub const CHOICE_LIST_NOTE: &str = "sockel-choice-list-note";
/// `.sockel-choice-list-options`
pub const CHOICE_LIST_OPTIONS: &str = "sockel-choice-list-options";
/// `.sockel-choice-list-pager`
pub const CHOICE_LIST_PAGER: &str = "sockel-choice-list-pager";
/// `.sockel-choice-list-search`
pub const CHOICE_LIST_SEARCH: &str = "sockel-choice-list-search";
/// `.sockel-choice-list-trailing`
pub const CHOICE_LIST_TRAILING: &str = "sockel-choice-list-trailing";
/// `.sockel-choice-option`
pub const CHOICE_OPTION: &str = "sockel-choice-option";
/// `.sockel-chrome`
pub const CHROME: &str = "sockel-chrome";
/// `.sockel-clamp-2`
pub const CLAMP_2: &str = "sockel-clamp-2";
/// `.sockel-clamp-3`
pub const CLAMP_3: &str = "sockel-clamp-3";
/// `.sockel-clamp-4`
pub const CLAMP_4: &str = "sockel-clamp-4";
/// `.sockel-cluster`
pub const CLUSTER: &str = "sockel-cluster";
/// `.sockel-code-editor`
pub const CODE_EDITOR: &str = "sockel-code-editor";
/// `.sockel-code-editor-caret`
pub const CODE_EDITOR_CARET: &str = "sockel-code-editor-caret";
/// `.sockel-code-editor-code`
pub const CODE_EDITOR_CODE: &str = "sockel-code-editor-code";
/// `.sockel-code-editor-empty-mark`
pub const CODE_EDITOR_EMPTY_MARK: &str = "sockel-code-editor-empty-mark";
/// `.sockel-code-editor-gutter`
pub const CODE_EDITOR_GUTTER: &str = "sockel-code-editor-gutter";
/// `.sockel-code-editor-input`
pub const CODE_EDITOR_INPUT: &str = "sockel-code-editor-input";
/// `.sockel-code-editor-line`
pub const CODE_EDITOR_LINE: &str = "sockel-code-editor-line";
/// `.sockel-code-editor-mark`
pub const CODE_EDITOR_MARK: &str = "sockel-code-editor-mark";
/// `.sockel-code-editor-marker`
pub const CODE_EDITOR_MARKER: &str = "sockel-code-editor-marker";
/// `.sockel-code-editor-option`
pub const CODE_EDITOR_OPTION: &str = "sockel-code-editor-option";
/// `.sockel-code-snippet`
pub const CODE_SNIPPET: &str = "sockel-code-snippet";
/// `.sockel-code-snippet-empty-mark`
pub const CODE_SNIPPET_EMPTY_MARK: &str = "sockel-code-snippet-empty-mark";
/// `.sockel-code-snippet-mark`
pub const CODE_SNIPPET_MARK: &str = "sockel-code-snippet-mark";
/// `.sockel-code-token-comment`
pub const CODE_TOKEN_COMMENT: &str = "sockel-code-token-comment";
/// `.sockel-code-token-error`
pub const CODE_TOKEN_ERROR: &str = "sockel-code-token-error";
/// `.sockel-code-token-function`
pub const CODE_TOKEN_FUNCTION: &str = "sockel-code-token-function";
/// `.sockel-code-token-keyword`
pub const CODE_TOKEN_KEYWORD: &str = "sockel-code-token-keyword";
/// `.sockel-code-token-member`
pub const CODE_TOKEN_MEMBER: &str = "sockel-code-token-member";
/// `.sockel-code-token-name`
pub const CODE_TOKEN_NAME: &str = "sockel-code-token-name";
/// `.sockel-code-token-number`
pub const CODE_TOKEN_NUMBER: &str = "sockel-code-token-number";
/// `.sockel-code-token-operator`
pub const CODE_TOKEN_OPERATOR: &str = "sockel-code-token-operator";
/// `.sockel-code-token-punctuation`
pub const CODE_TOKEN_PUNCTUATION: &str = "sockel-code-token-punctuation";
/// `.sockel-code-token-string`
pub const CODE_TOKEN_STRING: &str = "sockel-code-token-string";
/// `.sockel-code-token-type`
pub const CODE_TOKEN_TYPE: &str = "sockel-code-token-type";
/// `.sockel-color-custom`
pub const COLOR_CUSTOM: &str = "sockel-color-custom";
/// `.sockel-color-custom-input`
pub const COLOR_CUSTOM_INPUT: &str = "sockel-color-custom-input";
/// `.sockel-color-custom-label`
pub const COLOR_CUSTOM_LABEL: &str = "sockel-color-custom-label";
/// `.sockel-color-grid`
pub const COLOR_GRID: &str = "sockel-color-grid";
/// `.sockel-color-list`
pub const COLOR_LIST: &str = "sockel-color-list";
/// `.sockel-color-option`
pub const COLOR_OPTION: &str = "sockel-color-option";
/// `.sockel-color-option-mark`
pub const COLOR_OPTION_MARK: &str = "sockel-color-option-mark";
/// `.sockel-color-select`
pub const COLOR_SELECT: &str = "sockel-color-select";
/// `.sockel-color-select-chevron`
pub const COLOR_SELECT_CHEVRON: &str = "sockel-color-select-chevron";
/// `.sockel-color-select-label`
pub const COLOR_SELECT_LABEL: &str = "sockel-color-select-label";
/// `.sockel-color-select-placeholder`
pub const COLOR_SELECT_PLACEHOLDER: &str = "sockel-color-select-placeholder";
/// `.sockel-color-swatch`
pub const COLOR_SWATCH: &str = "sockel-color-swatch";
/// `.sockel-compact`
pub const COMPACT: &str = "sockel-compact";
/// `.sockel-composer`
pub const COMPOSER: &str = "sockel-composer";
/// `.sockel-composer-actions`
pub const COMPOSER_ACTIONS: &str = "sockel-composer-actions";
/// `.sockel-composer-bar`
pub const COMPOSER_BAR: &str = "sockel-composer-bar";
/// `.sockel-composer-field`
pub const COMPOSER_FIELD: &str = "sockel-composer-field";
/// `.sockel-composer-file`
pub const COMPOSER_FILE: &str = "sockel-composer-file";
/// `.sockel-composer-files`
pub const COMPOSER_FILES: &str = "sockel-composer-files";
/// `.sockel-composer-file-name`
pub const COMPOSER_FILE_NAME: &str = "sockel-composer-file-name";
/// `.sockel-composer-hint`
pub const COMPOSER_HINT: &str = "sockel-composer-hint";
/// `.sockel-composer-joined`
pub const COMPOSER_JOINED: &str = "sockel-composer-joined";
/// `.sockel-composer-send`
pub const COMPOSER_SEND: &str = "sockel-composer-send";
/// `.sockel-confirm`
pub const CONFIRM: &str = "sockel-confirm";
/// `.sockel-confirm-ask`
pub const CONFIRM_ASK: &str = "sockel-confirm-ask";
/// `.sockel-confirm-idle`
pub const CONFIRM_IDLE: &str = "sockel-confirm-idle";
/// `.sockel-confirm-inline`
pub const CONFIRM_INLINE: &str = "sockel-confirm-inline";
/// `.sockel-confirm-line`
pub const CONFIRM_LINE: &str = "sockel-confirm-line";
/// `.sockel-confirm-no`
pub const CONFIRM_NO: &str = "sockel-confirm-no";
/// `.sockel-confirm-pair`
pub const CONFIRM_PAIR: &str = "sockel-confirm-pair";
/// `.sockel-confirm-popover`
pub const CONFIRM_POPOVER: &str = "sockel-confirm-popover";
/// `.sockel-confirm-text`
pub const CONFIRM_TEXT: &str = "sockel-confirm-text";
/// `.sockel-confirm-yes`
pub const CONFIRM_YES: &str = "sockel-confirm-yes";
/// `.sockel-contents`
pub const CONTENTS: &str = "sockel-contents";
/// `.sockel-context-target`
pub const CONTEXT_TARGET: &str = "sockel-context-target";
/// `.sockel-corner`
pub const CORNER: &str = "sockel-corner";
/// `.sockel-count`
pub const COUNT: &str = "sockel-count";
/// `.sockel-crumb`
pub const CRUMB: &str = "sockel-crumb";
/// `.sockel-danger`
pub const DANGER: &str = "sockel-danger";
/// `.sockel-dense`
pub const DENSE: &str = "sockel-dense";
/// `.sockel-desktop-only`
pub const DESKTOP_ONLY: &str = "sockel-desktop-only";
/// `.sockel-dialog`
pub const DIALOG: &str = "sockel-dialog";
/// `.sockel-dialog-body`
pub const DIALOG_BODY: &str = "sockel-dialog-body";
/// `.sockel-dialog-foot`
pub const DIALOG_FOOT: &str = "sockel-dialog-foot";
/// `.sockel-dialog-head`
pub const DIALOG_HEAD: &str = "sockel-dialog-head";
/// `.sockel-dialog-layer`
pub const DIALOG_LAYER: &str = "sockel-dialog-layer";
/// `.sockel-diff-view`
pub const DIFF_VIEW: &str = "sockel-diff-view";
/// `.sockel-diff-view-detail`
pub const DIFF_VIEW_DETAIL: &str = "sockel-diff-view-detail";
/// `.sockel-diff-view-empty`
pub const DIFF_VIEW_EMPTY: &str = "sockel-diff-view-empty";
/// `.sockel-diff-view-entry`
pub const DIFF_VIEW_ENTRY: &str = "sockel-diff-view-entry";
/// `.sockel-diff-view-path`
pub const DIFF_VIEW_PATH: &str = "sockel-diff-view-path";
/// `.sockel-disabled`
pub const DISABLED: &str = "sockel-disabled";
/// `.sockel-disclosure`
pub const DISCLOSURE: &str = "sockel-disclosure";
/// `.sockel-disclosure-actions`
pub const DISCLOSURE_ACTIONS: &str = "sockel-disclosure-actions";
/// `.sockel-disclosure-body`
pub const DISCLOSURE_BODY: &str = "sockel-disclosure-body";
/// `.sockel-disclosure-detail`
pub const DISCLOSURE_DETAIL: &str = "sockel-disclosure-detail";
/// `.sockel-disclosure-head`
pub const DISCLOSURE_HEAD: &str = "sockel-disclosure-head";
/// `.sockel-disclosure-heading`
pub const DISCLOSURE_HEADING: &str = "sockel-disclosure-heading";
/// `.sockel-disclosure-mark`
pub const DISCLOSURE_MARK: &str = "sockel-disclosure-mark";
/// `.sockel-disclosure-summary`
pub const DISCLOSURE_SUMMARY: &str = "sockel-disclosure-summary";
/// `.sockel-disclosure-title`
pub const DISCLOSURE_TITLE: &str = "sockel-disclosure-title";
/// `.sockel-divided`
pub const DIVIDED: &str = "sockel-divided";
/// `.sockel-dot`
pub const DOT: &str = "sockel-dot";
/// `.sockel-dragging`
pub const DRAGGING: &str = "sockel-dragging";
/// `.sockel-drag-handle`
pub const DRAG_HANDLE: &str = "sockel-drag-handle";
/// `.sockel-drop-after`
pub const DROP_AFTER: &str = "sockel-drop-after";
/// `.sockel-drop-before`
pub const DROP_BEFORE: &str = "sockel-drop-before";
/// `.sockel-drop-inside`
pub const DROP_INSIDE: &str = "sockel-drop-inside";
/// `.sockel-drop-zone`
pub const DROP_ZONE: &str = "sockel-drop-zone";
/// `.sockel-drop-zone-label`
pub const DROP_ZONE_LABEL: &str = "sockel-drop-zone-label";
/// `.sockel-drop-zone-overlay`
pub const DROP_ZONE_OVERLAY: &str = "sockel-drop-zone-overlay";
/// `.sockel-drop-zone-pick`
pub const DROP_ZONE_PICK: &str = "sockel-drop-zone-pick";
/// `.sockel-empty`
pub const EMPTY: &str = "sockel-empty";
/// `.sockel-empty-state`
pub const EMPTY_STATE: &str = "sockel-empty-state";
/// `.sockel-empty-state-actions`
pub const EMPTY_STATE_ACTIONS: &str = "sockel-empty-state-actions";
/// `.sockel-empty-state-hint`
pub const EMPTY_STATE_HINT: &str = "sockel-empty-state-hint";
/// `.sockel-empty-state-icon`
pub const EMPTY_STATE_ICON: &str = "sockel-empty-state-icon";
/// `.sockel-empty-state-title`
pub const EMPTY_STATE_TITLE: &str = "sockel-empty-state-title";
/// `.sockel-end`
pub const END: &str = "sockel-end";
/// `.sockel-error`
pub const ERROR: &str = "sockel-error";
/// `.sockel-error-box`
pub const ERROR_BOX: &str = "sockel-error-box";
/// `.sockel-error-box-actions`
pub const ERROR_BOX_ACTIONS: &str = "sockel-error-box-actions";
/// `.sockel-error-box-body`
pub const ERROR_BOX_BODY: &str = "sockel-error-box-body";
/// `.sockel-error-box-cause`
pub const ERROR_BOX_CAUSE: &str = "sockel-error-box-cause";
/// `.sockel-error-box-causes`
pub const ERROR_BOX_CAUSES: &str = "sockel-error-box-causes";
/// `.sockel-error-box-close`
pub const ERROR_BOX_CLOSE: &str = "sockel-error-box-close";
/// `.sockel-error-box-icon`
pub const ERROR_BOX_ICON: &str = "sockel-error-box-icon";
/// `.sockel-error-box-message`
pub const ERROR_BOX_MESSAGE: &str = "sockel-error-box-message";
/// `.sockel-error-box-title`
pub const ERROR_BOX_TITLE: &str = "sockel-error-box-title";
/// `.sockel-faint`
pub const FAINT: &str = "sockel-faint";
/// `.sockel-field`
pub const FIELD: &str = "sockel-field";
/// `.sockel-fieldset`
pub const FIELDSET: &str = "sockel-fieldset";
/// `.sockel-field-check`
pub const FIELD_CHECK: &str = "sockel-field-check";
/// `.sockel-field-error`
pub const FIELD_ERROR: &str = "sockel-field-error";
/// `.sockel-field-head`
pub const FIELD_HEAD: &str = "sockel-field-head";
/// `.sockel-field-help`
pub const FIELD_HELP: &str = "sockel-field-help";
/// `.sockel-field-hint`
pub const FIELD_HINT: &str = "sockel-field-hint";
/// `.sockel-field-inputs`
pub const FIELD_INPUTS: &str = "sockel-field-inputs";
/// `.sockel-field-label`
pub const FIELD_LABEL: &str = "sockel-field-label";
/// `.sockel-field-required`
pub const FIELD_REQUIRED: &str = "sockel-field-required";
/// `.sockel-file-browser-body`
pub const FILE_BROWSER_BODY: &str = "sockel-file-browser-body";
/// `.sockel-file-browser-note`
pub const FILE_BROWSER_NOTE: &str = "sockel-file-browser-note";
/// `.sockel-file-browser-path`
pub const FILE_BROWSER_PATH: &str = "sockel-file-browser-path";
/// `.sockel-file-browser-path-space`
pub const FILE_BROWSER_PATH_SPACE: &str = "sockel-file-browser-path-space";
/// `.sockel-file-browser-places`
pub const FILE_BROWSER_PLACES: &str = "sockel-file-browser-places";
/// `.sockel-file-browser-places-label`
pub const FILE_BROWSER_PLACES_LABEL: &str = "sockel-file-browser-places-label";
/// `.sockel-file-browser-segment`
pub const FILE_BROWSER_SEGMENT: &str = "sockel-file-browser-segment";
/// `.sockel-file-browser-segments`
pub const FILE_BROWSER_SEGMENTS: &str = "sockel-file-browser-segments";
/// `.sockel-file-browser-segment-list`
pub const FILE_BROWSER_SEGMENT_LIST: &str = "sockel-file-browser-segment-list";
/// `.sockel-fill`
pub const FILL: &str = "sockel-fill";
/// `.sockel-filter-field`
pub const FILTER_FIELD: &str = "sockel-filter-field";
/// `.sockel-filter-field-control`
pub const FILTER_FIELD_CONTROL: &str = "sockel-filter-field-control";
/// `.sockel-filter-field-label`
pub const FILTER_FIELD_LABEL: &str = "sockel-filter-field-label";
/// `.sockel-filter-picker`
pub const FILTER_PICKER: &str = "sockel-filter-picker";
/// `.sockel-filter-picker-chevron`
pub const FILTER_PICKER_CHEVRON: &str = "sockel-filter-picker-chevron";
/// `.sockel-filter-picker-count`
pub const FILTER_PICKER_COUNT: &str = "sockel-filter-picker-count";
/// `.sockel-filter-picker-list`
pub const FILTER_PICKER_LIST: &str = "sockel-filter-picker-list";
/// `.sockel-filter-picker-text`
pub const FILTER_PICKER_TEXT: &str = "sockel-filter-picker-text";
/// `.sockel-fit`
pub const FIT: &str = "sockel-fit";
/// `.sockel-fixed`
pub const FIXED: &str = "sockel-fixed";
/// `.sockel-flagged`
pub const FLAGGED: &str = "sockel-flagged";
/// `.sockel-flanked`
pub const FLANKED: &str = "sockel-flanked";
/// `.sockel-flush`
pub const FLUSH: &str = "sockel-flush";
/// `.sockel-focus-ring`
pub const FOCUS_RING: &str = "sockel-focus-ring";
/// `.sockel-fold`
pub const FOLD: &str = "sockel-fold";
/// `.sockel-fold-wide`
pub const FOLD_WIDE: &str = "sockel-fold-wide";
/// `.sockel-following`
pub const FOLLOWING: &str = "sockel-following";
/// `.sockel-foot`
pub const FOOT: &str = "sockel-foot";
/// `.sockel-form-control`
pub const FORM_CONTROL: &str = "sockel-form-control";
/// `.sockel-form-label`
pub const FORM_LABEL: &str = "sockel-form-label";
/// `.sockel-form-row`
pub const FORM_ROW: &str = "sockel-form-row";
/// `.sockel-form-rows`
pub const FORM_ROWS: &str = "sockel-form-rows";
/// `.sockel-framed`
pub const FRAMED: &str = "sockel-framed";
/// `.sockel-full`
pub const FULL: &str = "sockel-full";
/// `.sockel-ghost`
pub const GHOST: &str = "sockel-ghost";
/// `.sockel-glyph`
pub const GLYPH: &str = "sockel-glyph";
/// `.sockel-glyph-only`
pub const GLYPH_ONLY: &str = "sockel-glyph-only";
/// `.sockel-grid`
pub const GRID: &str = "sockel-grid";
/// `.sockel-grouped`
pub const GROUPED: &str = "sockel-grouped";
/// `.sockel-group-detached`
pub const GROUP_DETACHED: &str = "sockel-group-detached";
/// `.sockel-group-first`
pub const GROUP_FIRST: &str = "sockel-group-first";
/// `.sockel-group-last`
pub const GROUP_LAST: &str = "sockel-group-last";
/// `.sockel-group-middle`
pub const GROUP_MIDDLE: &str = "sockel-group-middle";
/// `.sockel-grow`
pub const GROW: &str = "sockel-grow";
/// `.sockel-gutter-kept`
pub const GUTTER_KEPT: &str = "sockel-gutter-kept";
/// `.sockel-hair`
pub const HAIR: &str = "sockel-hair";
/// `.sockel-heading`
pub const HEADING: &str = "sockel-heading";
/// `.sockel-head-end`
pub const HEAD_END: &str = "sockel-head-end";
/// `.sockel-head-heading`
pub const HEAD_HEADING: &str = "sockel-head-heading";
/// `.sockel-head-icon`
pub const HEAD_ICON: &str = "sockel-head-icon";
/// `.sockel-head-lead`
pub const HEAD_LEAD: &str = "sockel-head-lead";
/// `.sockel-head-subtitle`
pub const HEAD_SUBTITLE: &str = "sockel-head-subtitle";
/// `.sockel-head-trail`
pub const HEAD_TRAIL: &str = "sockel-head-trail";
/// `.sockel-head-trail-item`
pub const HEAD_TRAIL_ITEM: &str = "sockel-head-trail-item";
/// `.sockel-head-trail-list`
pub const HEAD_TRAIL_LIST: &str = "sockel-head-trail-list";
/// `.sockel-hidden`
pub const HIDDEN: &str = "sockel-hidden";
/// `.sockel-hover-card`
pub const HOVER_CARD: &str = "sockel-hover-card";
/// `.sockel-icon`
pub const ICON: &str = "sockel-icon";
/// `.sockel-iconed`
pub const ICONED: &str = "sockel-iconed";
/// `.sockel-idle`
pub const IDLE: &str = "sockel-idle";
/// `.sockel-image`
pub const IMAGE: &str = "sockel-image";
/// `.sockel-info`
pub const INFO: &str = "sockel-info";
/// `.sockel-inherit`
pub const INHERIT: &str = "sockel-inherit";
/// `.sockel-inline`
pub const INLINE: &str = "sockel-inline";
/// `.sockel-inline-edit`
pub const INLINE_EDIT: &str = "sockel-inline-edit";
/// `.sockel-inline-edit-actions`
pub const INLINE_EDIT_ACTIONS: &str = "sockel-inline-edit-actions";
/// `.sockel-inline-edit-editor`
pub const INLINE_EDIT_EDITOR: &str = "sockel-inline-edit-editor";
/// `.sockel-inline-edit-field`
pub const INLINE_EDIT_FIELD: &str = "sockel-inline-edit-field";
/// `.sockel-inline-edit-text`
pub const INLINE_EDIT_TEXT: &str = "sockel-inline-edit-text";
/// `.sockel-input`
pub const INPUT: &str = "sockel-input";
/// `.sockel-input-action`
pub const INPUT_ACTION: &str = "sockel-input-action";
/// `.sockel-input-box`
pub const INPUT_BOX: &str = "sockel-input-box";
/// `.sockel-input-clear`
pub const INPUT_CLEAR: &str = "sockel-input-clear";
/// `.sockel-input-control`
pub const INPUT_CONTROL: &str = "sockel-input-control";
/// `.sockel-input-group`
pub const INPUT_GROUP: &str = "sockel-input-group";
/// `.sockel-input-mark`
pub const INPUT_MARK: &str = "sockel-input-mark";
/// `.sockel-input-unit`
pub const INPUT_UNIT: &str = "sockel-input-unit";
/// `.sockel-inset`
pub const INSET: &str = "sockel-inset";
/// `.sockel-invalid`
pub const INVALID: &str = "sockel-invalid";
/// `.sockel-in-row`
pub const IN_ROW: &str = "sockel-in-row";
/// `.sockel-italic`
pub const ITALIC: &str = "sockel-italic";
/// `.sockel-justify`
pub const JUSTIFY: &str = "sockel-justify";
/// `.sockel-kbd`
pub const KBD: &str = "sockel-kbd";
/// `.sockel-kbd-key`
pub const KBD_KEY: &str = "sockel-kbd-key";
/// `.sockel-label`
pub const LABEL: &str = "sockel-label";
/// `.sockel-landing`
pub const LANDING: &str = "sockel-landing";
/// `.sockel-lane`
pub const LANE: &str = "sockel-lane";
/// `.sockel-lanes`
pub const LANES: &str = "sockel-lanes";
/// `.sockel-lanes-band`
pub const LANES_BAND: &str = "sockel-lanes-band";
/// `.sockel-lanes-track`
pub const LANES_TRACK: &str = "sockel-lanes-track";
/// `.sockel-lane-body`
pub const LANE_BODY: &str = "sockel-lane-body";
/// `.sockel-lane-cell`
pub const LANE_CELL: &str = "sockel-lane-cell";
/// `.sockel-lane-count`
pub const LANE_COUNT: &str = "sockel-lane-count";
/// `.sockel-lane-empty`
pub const LANE_EMPTY: &str = "sockel-lane-empty";
/// `.sockel-lane-end`
pub const LANE_END: &str = "sockel-lane-end";
/// `.sockel-lane-foot`
pub const LANE_FOOT: &str = "sockel-lane-foot";
/// `.sockel-lane-group`
pub const LANE_GROUP: &str = "sockel-lane-group";
/// `.sockel-lane-group-head`
pub const LANE_GROUP_HEAD: &str = "sockel-lane-group-head";
/// `.sockel-lane-group-top`
pub const LANE_GROUP_TOP: &str = "sockel-lane-group-top";
/// `.sockel-lane-head`
pub const LANE_HEAD: &str = "sockel-lane-head";
/// `.sockel-lane-rows`
pub const LANE_ROWS: &str = "sockel-lane-rows";
/// `.sockel-lane-title`
pub const LANE_TITLE: &str = "sockel-lane-title";
/// `.sockel-lead-icon`
pub const LEAD_ICON: &str = "sockel-lead-icon";
/// `.sockel-lead-media`
pub const LEAD_MEDIA: &str = "sockel-lead-media";
/// `.sockel-least`
pub const LEAST: &str = "sockel-least";
/// `.sockel-leaving`
pub const LEAVING: &str = "sockel-leaving";
/// `.sockel-legend`
pub const LEGEND: &str = "sockel-legend";
/// `.sockel-library-filters`
pub const LIBRARY_FILTERS: &str = "sockel-library-filters";
/// `.sockel-library-filters-toggle`
pub const LIBRARY_FILTERS_TOGGLE: &str = "sockel-library-filters-toggle";
/// `.sockel-library-page`
pub const LIBRARY_PAGE: &str = "sockel-library-page";
/// `.sockel-library-search`
pub const LIBRARY_SEARCH: &str = "sockel-library-search";
/// `.sockel-library-toolbar`
pub const LIBRARY_TOOLBAR: &str = "sockel-library-toolbar";
/// `.sockel-library-toolbar-head`
pub const LIBRARY_TOOLBAR_HEAD: &str = "sockel-library-toolbar-head";
/// `.sockel-lifted`
pub const LIFTED: &str = "sockel-lifted";
/// `.sockel-lifting`
pub const LIFTING: &str = "sockel-lifting";
/// `.sockel-lightbox`
pub const LIGHTBOX: &str = "sockel-lightbox";
/// `.sockel-lightbox-back`
pub const LIGHTBOX_BACK: &str = "sockel-lightbox-back";
/// `.sockel-lightbox-caption`
pub const LIGHTBOX_CAPTION: &str = "sockel-lightbox-caption";
/// `.sockel-lightbox-foot`
pub const LIGHTBOX_FOOT: &str = "sockel-lightbox-foot";
/// `.sockel-lightbox-head`
pub const LIGHTBOX_HEAD: &str = "sockel-lightbox-head";
/// `.sockel-lightbox-image`
pub const LIGHTBOX_IMAGE: &str = "sockel-lightbox-image";
/// `.sockel-lightbox-position`
pub const LIGHTBOX_POSITION: &str = "sockel-lightbox-position";
/// `.sockel-lightbox-stage`
pub const LIGHTBOX_STAGE: &str = "sockel-lightbox-stage";
/// `.sockel-lightbox-tools`
pub const LIGHTBOX_TOOLS: &str = "sockel-lightbox-tools";
/// `.sockel-line`
pub const LINE: &str = "sockel-line";
/// `.sockel-lines`
pub const LINES: &str = "sockel-lines";
/// `.sockel-link`
pub const LINK: &str = "sockel-link";
/// `.sockel-list`
pub const LIST: &str = "sockel-list";
/// `.sockel-listbox`
pub const LISTBOX: &str = "sockel-listbox";
/// `.sockel-listbox-group`
pub const LISTBOX_GROUP: &str = "sockel-listbox-group";
/// `.sockel-listbox-group-name`
pub const LISTBOX_GROUP_NAME: &str = "sockel-listbox-group-name";
/// `.sockel-listbox-option`
pub const LISTBOX_OPTION: &str = "sockel-listbox-option";
/// `.sockel-listbox-option-description`
pub const LISTBOX_OPTION_DESCRIPTION: &str = "sockel-listbox-option-description";
/// `.sockel-listbox-option-icon`
pub const LISTBOX_OPTION_ICON: &str = "sockel-listbox-option-icon";
/// `.sockel-listbox-option-label`
pub const LISTBOX_OPTION_LABEL: &str = "sockel-listbox-option-label";
/// `.sockel-listbox-option-mark`
pub const LISTBOX_OPTION_MARK: &str = "sockel-listbox-option-mark";
/// `.sockel-listbox-option-text`
pub const LISTBOX_OPTION_TEXT: &str = "sockel-listbox-option-text";
/// `.sockel-loadable`
pub const LOADABLE: &str = "sockel-loadable";
/// `.sockel-loaded`
pub const LOADED: &str = "sockel-loaded";
/// `.sockel-loading`
pub const LOADING: &str = "sockel-loading";
/// `.sockel-log-group`
pub const LOG_GROUP: &str = "sockel-log-group";
/// `.sockel-log-group-count`
pub const LOG_GROUP_COUNT: &str = "sockel-log-group-count";
/// `.sockel-log-group-head`
pub const LOG_GROUP_HEAD: &str = "sockel-log-group-head";
/// `.sockel-log-group-mark`
pub const LOG_GROUP_MARK: &str = "sockel-log-group-mark";
/// `.sockel-log-group-rows`
pub const LOG_GROUP_ROWS: &str = "sockel-log-group-rows";
/// `.sockel-log-group-summary`
pub const LOG_GROUP_SUMMARY: &str = "sockel-log-group-summary";
/// `.sockel-log-view`
pub const LOG_VIEW: &str = "sockel-log-view";
/// `.sockel-log-view-jump`
pub const LOG_VIEW_JUMP: &str = "sockel-log-view-jump";
/// `.sockel-log-view-row`
pub const LOG_VIEW_ROW: &str = "sockel-log-view-row";
/// `.sockel-log-view-rows`
pub const LOG_VIEW_ROWS: &str = "sockel-log-view-rows";
/// `.sockel-log-view-scroll`
pub const LOG_VIEW_SCROLL: &str = "sockel-log-view-scroll";
/// `.sockel-loose`
pub const LOOSE: &str = "sockel-loose";
/// `.sockel-manual`
pub const MANUAL: &str = "sockel-manual";
/// `.sockel-manual-branch`
pub const MANUAL_BRANCH: &str = "sockel-manual-branch";
/// `.sockel-manual-columns`
pub const MANUAL_COLUMNS: &str = "sockel-manual-columns";
/// `.sockel-manual-nav`
pub const MANUAL_NAV: &str = "sockel-manual-nav";
/// `.sockel-manual-page`
pub const MANUAL_PAGE: &str = "sockel-manual-page";
/// `.sockel-manual-source`
pub const MANUAL_SOURCE: &str = "sockel-manual-source";
/// `.sockel-markdown`
pub const MARKDOWN: &str = "sockel-markdown";
/// `.sockel-mask-icon`
pub const MASK_ICON: &str = "sockel-mask-icon";
/// `.sockel-match-anchor`
pub const MATCH_ANCHOR: &str = "sockel-match-anchor";
/// `.sockel-medium`
pub const MEDIUM: &str = "sockel-medium";
/// `.sockel-menu`
pub const MENU: &str = "sockel-menu";
/// `.sockel-menu-heading`
pub const MENU_HEADING: &str = "sockel-menu-heading";
/// `.sockel-menu-item`
pub const MENU_ITEM: &str = "sockel-menu-item";
/// `.sockel-menu-item-detail`
pub const MENU_ITEM_DETAIL: &str = "sockel-menu-item-detail";
/// `.sockel-menu-item-end`
pub const MENU_ITEM_END: &str = "sockel-menu-item-end";
/// `.sockel-menu-item-hint`
pub const MENU_ITEM_HINT: &str = "sockel-menu-item-hint";
/// `.sockel-menu-item-icon`
pub const MENU_ITEM_ICON: &str = "sockel-menu-item-icon";
/// `.sockel-menu-item-label`
pub const MENU_ITEM_LABEL: &str = "sockel-menu-item-label";
/// `.sockel-menu-item-lead`
pub const MENU_ITEM_LEAD: &str = "sockel-menu-item-lead";
/// `.sockel-menu-item-mark`
pub const MENU_ITEM_MARK: &str = "sockel-menu-item-mark";
/// `.sockel-menu-item-text`
pub const MENU_ITEM_TEXT: &str = "sockel-menu-item-text";
/// `.sockel-menu-note`
pub const MENU_NOTE: &str = "sockel-menu-note";
/// `.sockel-menu-point`
pub const MENU_POINT: &str = "sockel-menu-point";
/// `.sockel-menu-row`
pub const MENU_ROW: &str = "sockel-menu-row";
/// `.sockel-menu-scrim`
pub const MENU_SCRIM: &str = "sockel-menu-scrim";
/// `.sockel-menu-separator`
pub const MENU_SEPARATOR: &str = "sockel-menu-separator";
/// `.sockel-meta-below`
pub const META_BELOW: &str = "sockel-meta-below";
/// `.sockel-mono`
pub const MONO: &str = "sockel-mono";
/// `.sockel-multiline`
pub const MULTILINE: &str = "sockel-multiline";
/// `.sockel-narrow`
pub const NARROW: &str = "sockel-narrow";
/// `.sockel-native-select`
pub const NATIVE_SELECT: &str = "sockel-native-select";
/// `.sockel-nav-icon`
pub const NAV_ICON: &str = "sockel-nav-icon";
/// `.sockel-nav-item`
pub const NAV_ITEM: &str = "sockel-nav-item";
/// `.sockel-nav-label`
pub const NAV_LABEL: &str = "sockel-nav-label";
/// `.sockel-nav-list`
pub const NAV_LIST: &str = "sockel-nav-list";
/// `.sockel-nav-list-items`
pub const NAV_LIST_ITEMS: &str = "sockel-nav-list-items";
/// `.sockel-nested`
pub const NESTED: &str = "sockel-nested";
/// `.sockel-none`
pub const NONE: &str = "sockel-none";
/// `.sockel-notice`
pub const NOTICE: &str = "sockel-notice";
/// `.sockel-notice-action`
pub const NOTICE_ACTION: &str = "sockel-notice-action";
/// `.sockel-notice-body`
pub const NOTICE_BODY: &str = "sockel-notice-body";
/// `.sockel-notice-close`
pub const NOTICE_CLOSE: &str = "sockel-notice-close";
/// `.sockel-notice-icon`
pub const NOTICE_ICON: &str = "sockel-notice-icon";
/// `.sockel-nowrap`
pub const NOWRAP: &str = "sockel-nowrap";
/// `.sockel-numeric`
pub const NUMERIC: &str = "sockel-numeric";
/// `.sockel-off`
pub const OFF: &str = "sockel-off";
/// `.sockel-on`
pub const ON: &str = "sockel-on";
/// `.sockel-one-row`
pub const ONE_ROW: &str = "sockel-one-row";
/// `.sockel-open`
pub const OPEN: &str = "sockel-open";
/// `.sockel-option-card`
pub const OPTION_CARD: &str = "sockel-option-card";
/// `.sockel-option-card-description`
pub const OPTION_CARD_DESCRIPTION: &str = "sockel-option-card-description";
/// `.sockel-option-card-label`
pub const OPTION_CARD_LABEL: &str = "sockel-option-card-label";
/// `.sockel-option-card-text`
pub const OPTION_CARD_TEXT: &str = "sockel-option-card-text";
/// `.sockel-over`
pub const OVER: &str = "sockel-over";
/// `.sockel-overflow`
pub const OVERFLOW: &str = "sockel-overflow";
/// `.sockel-overflowed`
pub const OVERFLOWED: &str = "sockel-overflowed";
/// `.sockel-overlay`
pub const OVERLAY: &str = "sockel-overlay";
/// `.sockel-overlay-host`
pub const OVERLAY_HOST: &str = "sockel-overlay-host";
/// `.sockel-pager`
pub const PAGER: &str = "sockel-pager";
/// `.sockel-pager-at`
pub const PAGER_AT: &str = "sockel-pager-at";
/// `.sockel-pager-button`
pub const PAGER_BUTTON: &str = "sockel-pager-button";
/// `.sockel-pager-echo`
pub const PAGER_ECHO: &str = "sockel-pager-echo";
/// `.sockel-pager-edge`
pub const PAGER_EDGE: &str = "sockel-pager-edge";
/// `.sockel-pager-flip`
pub const PAGER_FLIP: &str = "sockel-pager-flip";
/// `.sockel-pager-gap`
pub const PAGER_GAP: &str = "sockel-pager-gap";
/// `.sockel-pager-group`
pub const PAGER_GROUP: &str = "sockel-pager-group";
/// `.sockel-pager-mark`
pub const PAGER_MARK: &str = "sockel-pager-mark";
/// `.sockel-pager-position`
pub const PAGER_POSITION: &str = "sockel-pager-position";
/// `.sockel-pager-range`
pub const PAGER_RANGE: &str = "sockel-pager-range";
/// `.sockel-pager-shown`
pub const PAGER_SHOWN: &str = "sockel-pager-shown";
/// `.sockel-pager-status`
pub const PAGER_STATUS: &str = "sockel-pager-status";
/// `.sockel-pager-steps`
pub const PAGER_STEPS: &str = "sockel-pager-steps";
/// `.sockel-page-head`
pub const PAGE_HEAD: &str = "sockel-page-head";
/// `.sockel-page-head-actions`
pub const PAGE_HEAD_ACTIONS: &str = "sockel-page-head-actions";
/// `.sockel-page-head-back`
pub const PAGE_HEAD_BACK: &str = "sockel-page-head-back";
/// `.sockel-page-head-back-label`
pub const PAGE_HEAD_BACK_LABEL: &str = "sockel-page-head-back-label";
/// `.sockel-page-head-crumbs`
pub const PAGE_HEAD_CRUMBS: &str = "sockel-page-head-crumbs";
/// `.sockel-page-head-meta`
pub const PAGE_HEAD_META: &str = "sockel-page-head-meta";
/// `.sockel-page-head-sep`
pub const PAGE_HEAD_SEP: &str = "sockel-page-head-sep";
/// `.sockel-page-head-title`
pub const PAGE_HEAD_TITLE: &str = "sockel-page-head-title";
/// `.sockel-panel`
pub const PANEL: &str = "sockel-panel";
/// `.sockel-panel-box`
pub const PANEL_BOX: &str = "sockel-panel-box";
/// `.sockel-phone-only`
pub const PHONE_ONLY: &str = "sockel-phone-only";
/// `.sockel-picker`
pub const PICKER: &str = "sockel-picker";
/// `.sockel-picker-chevron`
pub const PICKER_CHEVRON: &str = "sockel-picker-chevron";
/// `.sockel-picker-icon`
pub const PICKER_ICON: &str = "sockel-picker-icon";
/// `.sockel-picker-placeholder`
pub const PICKER_PLACEHOLDER: &str = "sockel-picker-placeholder";
/// `.sockel-picker-popup`
pub const PICKER_POPUP: &str = "sockel-picker-popup";
/// `.sockel-picker-popup-head`
pub const PICKER_POPUP_HEAD: &str = "sockel-picker-popup-head";
/// `.sockel-picker-popup-title`
pub const PICKER_POPUP_TITLE: &str = "sockel-picker-popup-title";
/// `.sockel-picker-scrim`
pub const PICKER_SCRIM: &str = "sockel-picker-scrim";
/// `.sockel-picker-text`
pub const PICKER_TEXT: &str = "sockel-picker-text";
/// `.sockel-pick-row`
pub const PICK_ROW: &str = "sockel-pick-row";
/// `.sockel-pick-row-detail`
pub const PICK_ROW_DETAIL: &str = "sockel-pick-row-detail";
/// `.sockel-pick-row-mark`
pub const PICK_ROW_MARK: &str = "sockel-pick-row-mark";
/// `.sockel-pick-row-name`
pub const PICK_ROW_NAME: &str = "sockel-pick-row-name";
/// `.sockel-picture`
pub const PICTURE: &str = "sockel-picture";
/// `.sockel-pill`
pub const PILL: &str = "sockel-pill";
/// `.sockel-pill-button`
pub const PILL_BUTTON: &str = "sockel-pill-button";
/// `.sockel-pill-icon`
pub const PILL_ICON: &str = "sockel-pill-icon";
/// `.sockel-pill-label`
pub const PILL_LABEL: &str = "sockel-pill-label";
/// `.sockel-placed`
pub const PLACED: &str = "sockel-placed";
/// `.sockel-placeholder`
pub const PLACEHOLDER: &str = "sockel-placeholder";
/// `.sockel-plain`
pub const PLAIN: &str = "sockel-plain";
/// `.sockel-plain-list`
pub const PLAIN_LIST: &str = "sockel-plain-list";
/// `.sockel-popover`
pub const POPOVER: &str = "sockel-popover";
/// `.sockel-popover-body`
pub const POPOVER_BODY: &str = "sockel-popover-body";
/// `.sockel-popover-head`
pub const POPOVER_HEAD: &str = "sockel-popover-head";
/// `.sockel-popover-scrim`
pub const POPOVER_SCRIM: &str = "sockel-popover-scrim";
/// `.sockel-popover-title`
pub const POPOVER_TITLE: &str = "sockel-popover-title";
/// `.sockel-poster`
pub const POSTER: &str = "sockel-poster";
/// `.sockel-primary`
pub const PRIMARY: &str = "sockel-primary";
/// `.sockel-property-hint`
pub const PROPERTY_HINT: &str = "sockel-property-hint";
/// `.sockel-property-label`
pub const PROPERTY_LABEL: &str = "sockel-property-label";
/// `.sockel-property-list`
pub const PROPERTY_LIST: &str = "sockel-property-list";
/// `.sockel-property-row`
pub const PROPERTY_ROW: &str = "sockel-property-row";
/// `.sockel-property-value`
pub const PROPERTY_VALUE: &str = "sockel-property-value";
/// `.sockel-push-end`
pub const PUSH_END: &str = "sockel-push-end";
/// `.sockel-quantity`
pub const QUANTITY: &str = "sockel-quantity";
/// `.sockel-quiet`
pub const QUIET: &str = "sockel-quiet";
/// `.sockel-radio`
pub const RADIO: &str = "sockel-radio";
/// `.sockel-raised`
pub const RAISED: &str = "sockel-raised";
/// `.sockel-ranged`
pub const RANGED: &str = "sockel-ranged";
/// `.sockel-ratio`
pub const RATIO: &str = "sockel-ratio";
/// `.sockel-reading`
pub const READING: &str = "sockel-reading";
/// `.sockel-refused`
pub const REFUSED: &str = "sockel-refused";
/// `.sockel-removed`
pub const REMOVED: &str = "sockel-removed";
/// `.sockel-reorder`
pub const REORDER: &str = "sockel-reorder";
/// `.sockel-reorder-grab`
pub const REORDER_GRAB: &str = "sockel-reorder-grab";
/// `.sockel-reorder-row`
pub const REORDER_ROW: &str = "sockel-reorder-row";
/// `.sockel-reorder-tiled`
pub const REORDER_TILED: &str = "sockel-reorder-tiled";
/// `.sockel-reserve`
pub const RESERVE: &str = "sockel-reserve";
/// `.sockel-reserve-ch`
pub const RESERVE_CH: &str = "sockel-reserve-ch";
/// `.sockel-reveal`
pub const REVEAL: &str = "sockel-reveal";
/// `.sockel-reveal-host`
pub const REVEAL_HOST: &str = "sockel-reveal-host";
/// `.sockel-row`
pub const ROW: &str = "sockel-row";
/// `.sockel-rows`
pub const ROWS: &str = "sockel-rows";
/// `.sockel-row-actions`
pub const ROW_ACTIONS: &str = "sockel-row-actions";
/// `.sockel-row-action-danger`
pub const ROW_ACTION_DANGER: &str = "sockel-row-action-danger";
/// `.sockel-row-list`
pub const ROW_LIST: &str = "sockel-row-list";
/// `.sockel-row-list-detail`
pub const ROW_LIST_DETAIL: &str = "sockel-row-list-detail";
/// `.sockel-row-list-item`
pub const ROW_LIST_ITEM: &str = "sockel-row-list-item";
/// `.sockel-row-list-main`
pub const ROW_LIST_MAIN: &str = "sockel-row-list-main";
/// `.sockel-row-list-name`
pub const ROW_LIST_NAME: &str = "sockel-row-list-name";
/// `.sockel-ruled`
pub const RULED: &str = "sockel-ruled";
/// `.sockel-save-bar`
pub const SAVE_BAR: &str = "sockel-save-bar";
/// `.sockel-save-bar-actions`
pub const SAVE_BAR_ACTIONS: &str = "sockel-save-bar-actions";
/// `.sockel-save-bar-note`
pub const SAVE_BAR_NOTE: &str = "sockel-save-bar-note";
/// `.sockel-save-bar-status`
pub const SAVE_BAR_STATUS: &str = "sockel-save-bar-status";
/// `.sockel-screenshot`
pub const SCREENSHOT: &str = "sockel-screenshot";
/// `.sockel-scroll-area`
pub const SCROLL_AREA: &str = "sockel-scroll-area";
/// `.sockel-scroll-locked`
pub const SCROLL_LOCKED: &str = "sockel-scroll-locked";
/// `.sockel-seam`
pub const SEAM: &str = "sockel-seam";
/// `.sockel-seam-grip`
pub const SEAM_GRIP: &str = "sockel-seam-grip";
/// `.sockel-seam-pane`
pub const SEAM_PANE: &str = "sockel-seam-pane";
/// `.sockel-search`
pub const SEARCH: &str = "sockel-search";
/// `.sockel-search-select`
pub const SEARCH_SELECT: &str = "sockel-search-select";
/// `.sockel-search-select-create`
pub const SEARCH_SELECT_CREATE: &str = "sockel-search-select-create";
/// `.sockel-search-select-detail`
pub const SEARCH_SELECT_DETAIL: &str = "sockel-search-select-detail";
/// `.sockel-search-select-group`
pub const SEARCH_SELECT_GROUP: &str = "sockel-search-select-group";
/// `.sockel-search-select-heading`
pub const SEARCH_SELECT_HEADING: &str = "sockel-search-select-heading";
/// `.sockel-search-select-list`
pub const SEARCH_SELECT_LIST: &str = "sockel-search-select-list";
/// `.sockel-search-select-more`
pub const SEARCH_SELECT_MORE: &str = "sockel-search-select-more";
/// `.sockel-search-select-note`
pub const SEARCH_SELECT_NOTE: &str = "sockel-search-select-note";
/// `.sockel-search-select-sizer`
pub const SEARCH_SELECT_SIZER: &str = "sockel-search-select-sizer";
/// `.sockel-search-select-typed`
pub const SEARCH_SELECT_TYPED: &str = "sockel-search-select-typed";
/// `.sockel-section-head`
pub const SECTION_HEAD: &str = "sockel-section-head";
/// `.sockel-section-head-actions`
pub const SECTION_HEAD_ACTIONS: &str = "sockel-section-head-actions";
/// `.sockel-section-head-title`
pub const SECTION_HEAD_TITLE: &str = "sockel-section-head-title";
/// `.sockel-segmented`
pub const SEGMENTED: &str = "sockel-segmented";
/// `.sockel-select`
pub const SELECT: &str = "sockel-select";
/// `.sockel-selected`
pub const SELECTED: &str = "sockel-selected";
/// `.sockel-selection-bar`
pub const SELECTION_BAR: &str = "sockel-selection-bar";
/// `.sockel-selection-bar-count`
pub const SELECTION_BAR_COUNT: &str = "sockel-selection-bar-count";
/// `.sockel-select-body`
pub const SELECT_BODY: &str = "sockel-select-body";
/// `.sockel-select-chevron`
pub const SELECT_CHEVRON: &str = "sockel-select-chevron";
/// `.sockel-select-empty`
pub const SELECT_EMPTY: &str = "sockel-select-empty";
/// `.sockel-select-filter`
pub const SELECT_FILTER: &str = "sockel-select-filter";
/// `.sockel-select-head`
pub const SELECT_HEAD: &str = "sockel-select-head";
/// `.sockel-select-options`
pub const SELECT_OPTIONS: &str = "sockel-select-options";
/// `.sockel-select-placeholder`
pub const SELECT_PLACEHOLDER: &str = "sockel-select-placeholder";
/// `.sockel-select-popup`
pub const SELECT_POPUP: &str = "sockel-select-popup";
/// `.sockel-select-scrim`
pub const SELECT_SCRIM: &str = "sockel-select-scrim";
/// `.sockel-select-sheet`
pub const SELECT_SHEET: &str = "sockel-select-sheet";
/// `.sockel-select-text`
pub const SELECT_TEXT: &str = "sockel-select-text";
/// `.sockel-select-title`
pub const SELECT_TITLE: &str = "sockel-select-title";
/// `.sockel-select-value`
pub const SELECT_VALUE: &str = "sockel-select-value";
/// `.sockel-self-start`
pub const SELF_START: &str = "sockel-self-start";
/// `.sockel-sheet`
pub const SHEET: &str = "sockel-sheet";
/// `.sockel-short`
pub const SHORT: &str = "sockel-short";
/// `.sockel-shortcut-help`
pub const SHORTCUT_HELP: &str = "sockel-shortcut-help";
/// `.sockel-shortcut-help-body`
pub const SHORTCUT_HELP_BODY: &str = "sockel-shortcut-help-body";
/// `.sockel-shortcut-help-empty`
pub const SHORTCUT_HELP_EMPTY: &str = "sockel-shortcut-help-empty";
/// `.sockel-shortcut-help-group`
pub const SHORTCUT_HELP_GROUP: &str = "sockel-shortcut-help-group";
/// `.sockel-shortcut-help-heading`
pub const SHORTCUT_HELP_HEADING: &str = "sockel-shortcut-help-heading";
/// `.sockel-shortcut-help-keys`
pub const SHORTCUT_HELP_KEYS: &str = "sockel-shortcut-help-keys";
/// `.sockel-shortcut-help-label`
pub const SHORTCUT_HELP_LABEL: &str = "sockel-shortcut-help-label";
/// `.sockel-shortcut-help-list`
pub const SHORTCUT_HELP_LIST: &str = "sockel-shortcut-help-list";
/// `.sockel-shortcut-help-row`
pub const SHORTCUT_HELP_ROW: &str = "sockel-shortcut-help-row";
/// `.sockel-shrink`
pub const SHRINK: &str = "sockel-shrink";
/// `.sockel-skeleton`
pub const SKELETON: &str = "sockel-skeleton";
/// `.sockel-skeleton-group`
pub const SKELETON_GROUP: &str = "sockel-skeleton-group";
/// `.sockel-small`
pub const SMALL: &str = "sockel-small";
/// `.sockel-snug`
pub const SNUG: &str = "sockel-snug";
/// `.sockel-solid`
pub const SOLID: &str = "sockel-solid";
/// `.sockel-sort-header`
pub const SORT_HEADER: &str = "sockel-sort-header";
/// `.sockel-sort-header-button`
pub const SORT_HEADER_BUTTON: &str = "sockel-sort-header-button";
/// `.sockel-sort-header-label`
pub const SORT_HEADER_LABEL: &str = "sockel-sort-header-label";
/// `.sockel-sort-header-mark`
pub const SORT_HEADER_MARK: &str = "sockel-sort-header-mark";
/// `.sockel-spin`
pub const SPIN: &str = "sockel-spin";
/// `.sockel-spinner`
pub const SPINNER: &str = "sockel-spinner";
/// `.sockel-split-button`
pub const SPLIT_BUTTON: &str = "sockel-split-button";
/// `.sockel-split-button-main`
pub const SPLIT_BUTTON_MAIN: &str = "sockel-split-button-main";
/// `.sockel-split-button-toggle`
pub const SPLIT_BUTTON_TOGGLE: &str = "sockel-split-button-toggle";
/// `.sockel-split-view`
pub const SPLIT_VIEW: &str = "sockel-split-view";
/// `.sockel-split-view-back`
pub const SPLIT_VIEW_BACK: &str = "sockel-split-view-back";
/// `.sockel-split-view-seam`
pub const SPLIT_VIEW_SEAM: &str = "sockel-split-view-seam";
/// `.sockel-spread`
pub const SPREAD: &str = "sockel-spread";
/// `.sockel-square`
pub const SQUARE: &str = "sockel-square";
/// `.sockel-stack`
pub const STACK: &str = "sockel-stack";
/// `.sockel-stacked`
pub const STACKED: &str = "sockel-stacked";
/// `.sockel-stack-narrow`
pub const STACK_NARROW: &str = "sockel-stack-narrow";
/// `.sockel-start`
pub const START: &str = "sockel-start";
/// `.sockel-static`
pub const STATIC: &str = "sockel-static";
/// `.sockel-status-label`
pub const STATUS_LABEL: &str = "sockel-status-label";
/// `.sockel-status-labels`
pub const STATUS_LABELS: &str = "sockel-status-labels";
/// `.sockel-status-spinner`
pub const STATUS_SPINNER: &str = "sockel-status-spinner";
/// `.sockel-status-text`
pub const STATUS_TEXT: &str = "sockel-status-text";
/// `.sockel-stepper`
pub const STEPPER: &str = "sockel-stepper";
/// `.sockel-stepper-button`
pub const STEPPER_BUTTON: &str = "sockel-stepper-button";
/// `.sockel-stepper-control`
pub const STEPPER_CONTROL: &str = "sockel-stepper-control";
/// `.sockel-stepper-field`
pub const STEPPER_FIELD: &str = "sockel-stepper-field";
/// `.sockel-stepper-unit`
pub const STEPPER_UNIT: &str = "sockel-stepper-unit";
/// `.sockel-sticky`
pub const STICKY: &str = "sockel-sticky";
/// `.sockel-stretch`
pub const STRETCH: &str = "sockel-stretch";
/// `.sockel-strikethrough`
pub const STRIKETHROUGH: &str = "sockel-strikethrough";
/// `.sockel-success`
pub const SUCCESS: &str = "sockel-success";
/// `.sockel-summary`
pub const SUMMARY: &str = "sockel-summary";
/// `.sockel-swatch-only`
pub const SWATCH_ONLY: &str = "sockel-swatch-only";
/// `.sockel-switch`
pub const SWITCH: &str = "sockel-switch";
/// `.sockel-switch-label`
pub const SWITCH_LABEL: &str = "sockel-switch-label";
/// `.sockel-switch-thumb`
pub const SWITCH_THUMB: &str = "sockel-switch-thumb";
/// `.sockel-switch-track`
pub const SWITCH_TRACK: &str = "sockel-switch-track";
/// `.sockel-tab`
pub const TAB: &str = "sockel-tab";
/// `.sockel-table`
pub const TABLE: &str = "sockel-table";
/// `.sockel-table-bulk`
pub const TABLE_BULK: &str = "sockel-table-bulk";
/// `.sockel-table-cell`
pub const TABLE_CELL: &str = "sockel-table-cell";
/// `.sockel-table-empty`
pub const TABLE_EMPTY: &str = "sockel-table-empty";
/// `.sockel-table-frame`
pub const TABLE_FRAME: &str = "sockel-table-frame";
/// `.sockel-table-head-cell`
pub const TABLE_HEAD_CELL: &str = "sockel-table-head-cell";
/// `.sockel-table-row`
pub const TABLE_ROW: &str = "sockel-table-row";
/// `.sockel-table-wrap`
pub const TABLE_WRAP: &str = "sockel-table-wrap";
/// `.sockel-tabs`
pub const TABS: &str = "sockel-tabs";
/// `.sockel-tab-after`
pub const TAB_AFTER: &str = "sockel-tab-after";
/// `.sockel-tab-icon`
pub const TAB_ICON: &str = "sockel-tab-icon";
/// `.sockel-tab-label`
pub const TAB_LABEL: &str = "sockel-tab-label";
/// `.sockel-tab-more`
pub const TAB_MORE: &str = "sockel-tab-more";
/// `.sockel-tall`
pub const TALL: &str = "sockel-tall";
/// `.sockel-terminal`
pub const TERMINAL: &str = "sockel-terminal";
/// `.sockel-terminal-bar`
pub const TERMINAL_BAR: &str = "sockel-terminal-bar";
/// `.sockel-terminal-input`
pub const TERMINAL_INPUT: &str = "sockel-terminal-input";
/// `.sockel-terminal-row`
pub const TERMINAL_ROW: &str = "sockel-terminal-row";
/// `.sockel-terminal-run`
pub const TERMINAL_RUN: &str = "sockel-terminal-run";
/// `.sockel-terminal-screen`
pub const TERMINAL_SCREEN: &str = "sockel-terminal-screen";
/// `.sockel-terminal-title`
pub const TERMINAL_TITLE: &str = "sockel-terminal-title";
/// `.sockel-terminal-window`
pub const TERMINAL_WINDOW: &str = "sockel-terminal-window";
/// `.sockel-textarea`
pub const TEXTAREA: &str = "sockel-textarea";
/// `.sockel-textarea-grow`
pub const TEXTAREA_GROW: &str = "sockel-textarea-grow";
/// `.sockel-text-diff`
pub const TEXT_DIFF: &str = "sockel-text-diff";
/// `.sockel-text-diff-gap`
pub const TEXT_DIFF_GAP: &str = "sockel-text-diff-gap";
/// `.sockel-text-diff-hunk`
pub const TEXT_DIFF_HUNK: &str = "sockel-text-diff-hunk";
/// `.sockel-text-diff-line`
pub const TEXT_DIFF_LINE: &str = "sockel-text-diff-line";
/// `.sockel-text-diff-mark`
pub const TEXT_DIFF_MARK: &str = "sockel-text-diff-mark";
/// `.sockel-text-diff-message`
pub const TEXT_DIFF_MESSAGE: &str = "sockel-text-diff-message";
/// `.sockel-text-diff-note`
pub const TEXT_DIFF_NOTE: &str = "sockel-text-diff-note";
/// `.sockel-text-diff-num`
pub const TEXT_DIFF_NUM: &str = "sockel-text-diff-num";
/// `.sockel-text-diff-table`
pub const TEXT_DIFF_TABLE: &str = "sockel-text-diff-table";
/// `.sockel-text-diff-text`
pub const TEXT_DIFF_TEXT: &str = "sockel-text-diff-text";
/// `.sockel-tight`
pub const TIGHT: &str = "sockel-tight";
/// `.sockel-time`
pub const TIME: &str = "sockel-time";
/// `.sockel-tint`
pub const TINT: &str = "sockel-tint";
/// `.sockel-tip-anchor`
pub const TIP_ANCHOR: &str = "sockel-tip-anchor";
/// `.sockel-title`
pub const TITLE: &str = "sockel-title";
/// `.sockel-toast`
pub const TOAST: &str = "sockel-toast";
/// `.sockel-toast-action`
pub const TOAST_ACTION: &str = "sockel-toast-action";
/// `.sockel-toast-body`
pub const TOAST_BODY: &str = "sockel-toast-body";
/// `.sockel-toast-close`
pub const TOAST_CLOSE: &str = "sockel-toast-close";
/// `.sockel-toast-host`
pub const TOAST_HOST: &str = "sockel-toast-host";
/// `.sockel-toast-icon`
pub const TOAST_ICON: &str = "sockel-toast-icon";
/// `.sockel-toolbar`
pub const TOOLBAR: &str = "sockel-toolbar";
/// `.sockel-toolbar-part`
pub const TOOLBAR_PART: &str = "sockel-toolbar-part";
/// `.sockel-toolbar-spacer`
pub const TOOLBAR_SPACER: &str = "sockel-toolbar-spacer";
/// `.sockel-tooltip`
pub const TOOLTIP: &str = "sockel-tooltip";
/// `.sockel-top`
pub const TOP: &str = "sockel-top";
/// `.sockel-touch`
pub const TOUCH: &str = "sockel-touch";
/// `.sockel-trailing`
pub const TRAILING: &str = "sockel-trailing";
/// `.sockel-trim`
pub const TRIM: &str = "sockel-trim";
/// `.sockel-truncate`
pub const TRUNCATE: &str = "sockel-truncate";
/// `.sockel-underline`
pub const UNDERLINE: &str = "sockel-underline";
/// `.sockel-unset`
pub const UNSET: &str = "sockel-unset";
/// `.sockel-visually-hidden`
pub const VISUALLY_HIDDEN: &str = "sockel-visually-hidden";
/// `.sockel-warning`
pub const WARNING: &str = "sockel-warning";
/// `.sockel-wide`
pub const WIDE: &str = "sockel-wide";
/// `.sockel-wider`
pub const WIDER: &str = "sockel-wider";
/// `.sockel-wide-labels`
pub const WIDE_LABELS: &str = "sockel-wide-labels";
/// `.sockel-workspace-page`
pub const WORKSPACE_PAGE: &str = "sockel-workspace-page";
/// `.sockel-wrap`
pub const WRAP: &str = "sockel-wrap";
/// `.sockel-zero`
pub const ZERO: &str = "sockel-zero";
/// `.sockel-zoomed`
pub const ZOOMED: &str = "sockel-zoomed";
