//! Stack, Cluster, Toolbar and Card (`style/_layout.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, own, tagged, text};
use crate::testid::ATTR;

/// The space between a stack's or a cluster's items: one scale for both, a
/// step of the spacing tokens each, so `.tight` is the same gap in a row
/// and a column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Gap {
    /// The primitive's own: a stack's `--space-3`, a cluster's `--space-2`.
    #[default]
    Normal,
    /// No gap.
    None,
    /// `--space-0` (2px): the buttons of a tight group, a board toolbar's.
    Hair,
    /// `--space-1`: an icon and its text, chips in a row.
    Snug,
    /// `--space-2`: a list of small things.
    Tight,
    /// `--space-3`.
    Medium,
    /// `--space-4`: a page's or a section's blocks, groups of controls.
    Loose,
    /// `--space-6`: sections apart.
    Wide,
}

impl Gap {
    fn class(self) -> Option<&'static str> {
        match self {
            Gap::Normal => None,
            Gap::None => Some(class::NONE),
            Gap::Hair => Some(class::HAIR),
            Gap::Snug => Some(class::SNUG),
            Gap::Tight => Some(class::TIGHT),
            Gap::Medium => Some(class::MEDIUM),
            Gap::Loose => Some(class::LOOSE),
            Gap::Wide => Some(class::WIDE),
        }
    }
}

/// Where a cluster's items sit along its row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Justify {
    #[default]
    Start,
    /// Centred in the row.
    Center,
    /// The first and last at the ends, the rest spread between.
    Between,
    /// At the row's end: a row of actions.
    End,
}

impl Justify {
    fn class(self) -> Option<&'static str> {
        match self {
            Justify::Start => None,
            Justify::Center => Some(class::CENTER),
            Justify::Between => Some(class::BETWEEN),
            Justify::End => Some(class::END),
        }
    }
}

/// How a cluster's items line up across its row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Align {
    #[default]
    Center,
    /// Their tops level: items of different heights that wrap text.
    Top,
    /// Their text's baselines level: a label beside larger text.
    Baseline,
    /// Their bottoms level: fields of different heights beside each other.
    Bottom,
    /// Each as tall as the row: a button beside a text field.
    Stretch,
}

impl Align {
    fn class(self) -> Option<&'static str> {
        match self {
            Align::Center => None,
            Align::Top => Some(class::TOP),
            Align::Baseline => Some(class::BASELINE),
            Align::Bottom => Some(class::BOTTOM),
            Align::Stretch => Some(class::STRETCH),
        }
    }
}

/// A stack's classes; [`StackBox`] takes the other options.
pub fn stack(gap: Gap) -> String {
    classes!(class::STACK, gap.class())
}

/// How much room a card leaves inside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Inset {
    #[default]
    Normal,
    /// Less, for a dense card in a grid or list.
    Compact,
    /// None: what it holds runs to its edges (a list, a table, an image).
    Flush,
}

class_options! {
    /// A [`Stack`]'s classes, for markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct StackBox {
        pub gap: Gap,
        pub flush: bool,
    }
}

impl StackBox {
    pub fn classes(&self) -> String {
        classes!(stack(self.gap), self.flush.then_some(class::FLUSH))
    }
}

/// A list tag drops the browser's bullets, margin and padding.
fn list_reset(tag: &str) -> Option<&'static str> {
    matches!(tag, "ul" | "ol").then_some(class::PLAIN_LIST)
}

class_options! {
    /// A [`Cluster`]'s classes, for markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ClusterBox {
        pub gap: Gap,
        pub justify: Justify,
        pub align: Align,
        pub nowrap: bool,
        pub inline: bool,
        pub lines: bool,
        pub flush: bool,
    }
}

impl ClusterBox {
    pub fn classes(&self) -> String {
        classes!(
            class::CLUSTER,
            self.gap.class(),
            self.justify.class(),
            self.align.class(),
            self.nowrap.then_some(class::NOWRAP),
            self.inline.then_some(class::INLINE),
            self.lines.then_some(class::LINES),
            self.flush.then_some(class::FLUSH)
        )
    }
}

class_options! {
    /// A [`Toolbar`]'s classes, for markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ToolbarBox {
        pub boxed: bool,
        pub band: bool,
        pub chrome: bool,
        pub search: bool,
        pub gap: Gap,
    }
}

impl ToolbarBox {
    pub fn classes(&self) -> String {
        classes!(
            class::TOOLBAR,
            self.boxed.then_some(class::BOXED),
            self.band.then_some(class::BAND),
            self.chrome.then_some(class::CHROME),
            self.search.then_some(class::SEARCH),
            self.gap.class()
        )
    }
}

class_options! {
    /// A [`ToolbarPart`]'s classes, for markup that is not one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ToolbarPartBox {
        pub ruled: bool,
    }
}

impl ToolbarPartBox {
    pub fn classes(&self) -> String {
        classes!(class::TOOLBAR_PART, self.ruled.then_some(class::RULED))
    }
}

class_options! {
    /// A [`Card`]'s classes, for markup that is not one: a card that is itself
    /// a `Link` takes them with `link` set.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct CardBox {
        pub inset: Inset,
        pub link: bool,
        pub gap: Option<Gap>,
    }
}

impl CardBox {
    pub fn classes(&self) -> String {
        let inset = match self.inset {
            Inset::Normal => None,
            Inset::Compact => Some(class::COMPACT),
            Inset::Flush => Some(class::FLUSH),
        };

        classes!(
            class::CARD,
            inset,
            self.link.then_some(class::LINK),
            self.gap.map(stack)
        )
    }
}

#[component]
pub fn Stack(
    #[prop(into, optional)] gap: Signal<Gap>,
    /// Zeroes the block margins of the direct children.
    #[prop(into, optional)]
    flush: Signal<bool>,
    #[prop(default = "div")] tag: &'static str,
    /// The screen's own class, for what only it needs.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = StackBox::default().gap(get(gap)).flush(get(flush));
        classes!(options.classes(), list_reset(tag), own(class))
    };
    tagged(tag, classes, testid, children)
}

#[component]
pub fn Cluster(
    #[prop(into, optional)] gap: Signal<Gap>,
    #[prop(into, optional)] justify: Signal<Justify>,
    #[prop(into, optional)] align: Signal<Align>,
    /// Keeps the row on one line.
    #[prop(into, optional)]
    nowrap: Signal<bool>,
    /// In the text's flow, as wide as what it holds.
    #[prop(into, optional)]
    inline: Signal<bool>,
    /// Wrapped lines sit closer (`--space-1`) than the column gap.
    #[prop(into, optional)]
    lines: Signal<bool>,
    /// Zeroes the block margins of the direct children.
    #[prop(into, optional)]
    flush: Signal<bool>,
    #[prop(default = "div")] tag: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = ClusterBox::default()
            .gap(get(gap))
            .justify(get(justify))
            .align(get(align))
            .nowrap(get(nowrap))
            .inline(get(inline))
            .lines(get(lines))
            .flush(get(flush));
        classes!(options.classes(), list_reset(tag), own(class))
    };
    tagged(tag, classes, testid, children)
}

/// One line of controls; a [`ToolbarSpacer`] among them pushes the rest to
/// its end.
#[component]
pub fn Toolbar(
    /// A bar of its own, bordered on the surface.
    #[prop(into, optional)]
    boxed: Signal<bool>,
    /// The space between its controls; the normal gap is `--space-1`.
    #[prop(into, optional)]
    gap: Signal<Gap>,
    /// A band: its controls wrap onto further lines instead of scrolling.
    #[prop(into, optional)]
    band: Signal<bool>,
    /// On the surface, with a rule under it: a window's or a section's bar.
    #[prop(into, optional)]
    chrome: Signal<bool>,
    /// In the smaller type of a list's filter.
    #[prop(into, optional)]
    search: Signal<bool>,
    /// What the toolbar is for, for assistive technology.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = ToolbarBox::default()
            .boxed(get(boxed))
            .band(get(band))
            .chrome(get(chrome))
            .search(get(search))
            .gap(get(gap));
        classes!(options.classes(), own(class))
    };
    view! {
        <div role="toolbar" aria-label=move || get(label) class={classes}
            {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
        </div>
    }
}

/// Among a toolbar's controls, pushes those after it to the toolbar's end.
#[component]
pub fn ToolbarSpacer(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    view! { <span class=move || classes!(class::TOOLBAR_SPACER, own(class)) aria-hidden="true"></span> }
}

/// A group of a toolbar's controls that a band wraps between, and inside
/// only when the part alone is wider than the band.
#[component]
pub fn ToolbarPart(
    /// Ruled off from the part before it, from the phone breakpoint up.
    #[prop(into, optional)]
    ruled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = ToolbarPartBox::default().ruled(get(ruled));
        classes!(options.classes(), own(class))
    };
    view! {
        <div role="group" class={classes} {..custom_attribute(ATTR, text(testid))}>
            {children.map(|children| children())}
        </div>
    }
}

/// A card holding content.
#[component]
pub fn Card(
    #[prop(into, optional)] inset: Signal<Inset>,
    /// Itself a link or a button: hover and focus show it can be pressed.
    #[prop(into, optional)]
    link: Signal<bool>,
    /// Lays the content out as a [`Stack`] with this gap, without a `stack`
    /// class of the app's.
    #[prop(into, optional)]
    gap: MaybeProp<Gap>,
    #[prop(default = "div")] tag: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let options = CardBox::default()
            .inset(get(inset))
            .link(get(link))
            .gap(own(gap));
        classes!(options.classes(), list_reset(tag), own(class))
    };
    tagged(tag, classes, testid, children)
}
