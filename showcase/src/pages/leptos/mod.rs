//! The pages' components in Leptos, each an [`Island`](crate::framework::Island)
//! in its page that follows what the page's controls set.

pub mod actions;
pub mod badges;
pub mod brand_logo;
pub mod buttons;
pub mod cast_player;
pub mod code;
pub mod color_select;
pub mod confirms;
pub mod diffs;
pub mod disclosures;
pub mod fields;
pub mod file_browser;
pub mod files;
pub mod heads;
pub mod icons;
pub mod inputs;
pub mod lanes;
pub mod layout;
pub mod library;
pub mod loading;
pub mod log_view;
pub mod manual;
pub mod mask_icon;
pub mod media;
pub mod menus;
pub mod notices;
pub mod numbers;
pub mod overlays;
pub mod pagers;
pub mod picker;
pub mod pickers;
pub mod property_list;
pub mod reorder;
pub mod reorder_tree;
pub mod rows;
pub mod select;
pub mod shell;
pub mod shortcuts;
pub mod structures;
pub mod switch;
pub mod tables;
pub mod tabs;
pub mod terminal;
pub mod time;
pub mod toasts;
pub mod toggles;

use leptos::prelude::*;
use sockel_leptos08 as l;
use sockel_yew023 as y;

/// A page's enum in the other crate.
pub trait Twin {
    type Leptos: Clone + PartialEq + Send + Sync + 'static;

    fn twin(self) -> Self::Leptos;
}

macro_rules! twins {
    ($($name:ident { $first:ident $(, $rest:ident)* $(,)? })*) => {
        $(impl Twin for y::$name {
            type Leptos = l::$name;

            fn twin(self) -> l::$name {
                match self {
                    $(y::$name::$rest => l::$name::$rest,)*
                    _ => l::$name::$first,
                }
            }
        })*
    };
}

twins! {
    Align { Center, Top, Baseline, Bottom, Stretch }
    AvatarSize { Medium, Small, Large, Huge }
    ButtonSize { Regular, Small, Touch }
    ButtonVariant { Secondary, Primary, Ghost, Quiet, Danger, Success }
    ChangeKind { Modified, Added, Removed, Renamed, TypeChanged, Metadata }
    ChoiceFit { Equal, Stretch, Fixed }
    ColorSelectWidth { Fixed, Fill, Swatch }
    DialogDismiss { Any, NoOutside, Actions }
    DialogSize { Default, Wide, Tall, WideTall }
    EntryKind { Other, Directory, File }
    FieldInputs { Bare, Row, Stack }
    FileBrowserMode { Open, Save, Folder }
    Fit { Scroll, Slide }
    Gap { Normal, None, Hair, Snug, Tight, Medium, Loose, Wide }
    Glyph {
        Check, ChevronDown, ChevronRight, ChevronUp, Close, Copy, Desktop, Document, Download,
        Drive, Ellipsis, Eye, EyeOff, Film, Grip, Home, Minus, Music, Pause, Pencil, Picture,
        Play, Plus, Replay, Search, Spinner,
    }
    GridSize { Normal, Wide, Narrow }
    HeadLevel { H1, H2, H3, H4 }
    InputKind { Text, Email, Url, Tel, Number, DateTime }
    InputSize { Regular, Small, Touch }
    Inset { Normal, Compact, Flush }
    Justify { Start, Center, Between, End }
    LoadState { Loading, Ready, Empty, Error }
    MenuWidth { Regular, Wide, Wider, Panel }
    OptionCardKind { Radio, Checkbox }
    PanelGround { Sunk, Tint, Bare }
    PickerVariant { Field, Small }
    PlaceKind {
        Other, Home, Desktop, Documents, Downloads, Music, Pictures, Videos, Root,
    }
    PopoverAlign { Start, Center, End }
    SeamAxis { Columns, Rows }
    SelectWidth { Widest, Fill }
    Severity { Error, Info, Warning }
    Side { Below, Above, Start, End }
    SortDirection { Ascending, Descending }
    Theme { Light, Dark }
    TimeStyle { Ago, Since, Until, Left, At }
    Tone { Neutral, Accent, Success, Warning, Danger, Busy, Unset }
}

impl Twin for y::Ratio {
    type Leptos = l::Ratio;

    fn twin(self) -> l::Ratio {
        match self {
            y::Ratio::Screenshot => l::Ratio::Screenshot,
            y::Ratio::Banner => l::Ratio::Banner,
            y::Ratio::Square => l::Ratio::Square,
            y::Ratio::Explicit(width, height) => l::Ratio::Explicit(width, height),
            _ => l::Ratio::Poster,
        }
    }
}

impl Twin for y::SkeletonShape {
    type Leptos = l::SkeletonShape;

    fn twin(self) -> l::SkeletonShape {
        match self {
            y::SkeletonShape::Line => l::SkeletonShape::Line,
            y::SkeletonShape::Row => l::SkeletonShape::Row,
            y::SkeletonShape::Image(ratio) => l::SkeletonShape::Image(ratio.twin()),
            _ => l::SkeletonShape::Block,
        }
    }
}

/// The classes of several, as Yew's `classes!` joins them.
pub fn joined(classes: &[&str]) -> String {
    let classes: Vec<&str> = classes.iter().copied().filter(|c| !c.is_empty()).collect();
    classes.join(" ")
}

fn spot(spot: l::ReorderSpot) -> y::ReorderSpot {
    let to = y::ReorderSpot::new(spot.list, spot.index);
    match spot.group {
        Some(group) => to.group(group),
        None => to,
    }
}

/// A move in a tree, as the page hears it.
pub fn moved(m: l::ReorderTreeMove) -> y::ReorderTreeMove {
    y::ReorderTreeMove::new(spot(m.from), spot(m.to))
}

/// What a page's controls set, a field at a time.
pub struct Fields<T: 'static> {
    state: RwSignal<T>,
}

impl<T> Clone for Fields<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Fields<T> {}

impl<T: Send + Sync + 'static> Fields<T> {
    pub fn new(state: ArcRwSignal<T>) -> Self {
        Self {
            state: state.into(),
        }
    }

    pub fn get<U>(self, field: impl Fn(&T) -> U + Send + Sync + 'static) -> Signal<U>
    where
        U: Clone + PartialEq + Send + Sync + 'static,
    {
        Memo::new(move |_| self.state.with(&field)).into()
    }

    pub fn twin<U: Twin + 'static>(
        self,
        field: impl Fn(&T) -> U + Send + Sync + 'static,
    ) -> Signal<U::Leptos> {
        self.get(move |state| field(state).twin())
    }
}
