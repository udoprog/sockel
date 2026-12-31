//! The pages' components in Leptos, each an [`Island`](crate::framework::Island)
//! in its page that follows what the page's controls set.

pub mod cast_player;
pub mod code;
pub mod color_select;
pub mod confirms;
pub mod diffs;
pub mod files;
pub mod lanes;
pub mod library;
pub mod log_view;
pub mod manual;
pub mod menus;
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
    ButtonSize { Regular, Small, Touch }
    ButtonVariant { Secondary, Primary, Ghost, Quiet, Danger }
    ChangeKind { Modified, Added, Removed, Renamed, TypeChanged, Metadata }
    ColorSelectWidth { Fixed, Fill, Swatch }
    DialogDismiss { Any, NoOutside, Actions }
    DialogSize { Default, Wide, Tall, WideTall }
    Fit { Scroll, Slide }
    Glyph {
        Check, Close, Desktop, Document, Download, Drive, Ellipsis, Film, Grip, Home, Pencil,
        Picture, Plus, Replay, Search,
    }
    GridSize { Normal, Wide, Narrow }
    InputSize { Regular, Small, Touch }
    LoadState { Loading, Ready, Empty, Error }
    MenuWidth { Regular, Wide, Wider, Panel }
    PickerVariant { Field, Small }
    PopoverAlign { Start, Center, End }
    SeamAxis { Columns, Rows }
    SelectWidth { Widest, Fill }
    Severity { Error, Info, Warning }
    Side { Below, Above, Start, End }
    SortDirection { Ascending, Descending }
    TimeStyle { Ago, Since, Until, Left, At }
    Tone { Neutral, Accent, Success, Warning, Danger, Busy, Unset }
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
