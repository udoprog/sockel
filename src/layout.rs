//! Stack, Cluster, Toolbar and Card (`style/_layout.scss`).

use crate::class;
use crate::testid::with_testid;
use yew::prelude::*;

/// The space between a stack's or a cluster's items: one scale for both, a
/// step of the spacing tokens each, so `.tight` is the same gap in a row
/// and a column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

/// A stack's classes; [`StackProps::classes`] takes the other options.
pub fn stack(gap: Gap) -> Classes {
    classes!(class::STACK, gap.class())
}

/// How much room a card leaves inside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Inset {
    #[default]
    Normal,
    /// Less, for a dense card in a grid or list.
    Compact,
    /// None: what it holds runs to its edges (a list, a table, an image).
    Flush,
}

#[derive(Properties, PartialEq)]
pub struct StackProps {
    #[prop_or_default]
    pub gap: Gap,
    /// Zeroes the block margins of the direct children.
    #[prop_or_default]
    pub flush: bool,
    #[prop_or("div")]
    pub tag: &'static str,
    /// The screen's own class, for what only it needs.
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

impl Default for StackProps {
    fn default() -> Self {
        Self {
            gap: Default::default(),
            flush: Default::default(),
            tag: ::yew::html::IntoPropValue::into_prop_value("div"),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
}

impl StackProps {
    /// Its classes, for markup that is not a [`Stack`].
    pub fn classes(&self) -> Classes {
        classes!(stack(self.gap), self.flush.then_some(class::FLUSH))
    }
}

/// A list tag drops the browser's bullets, margin and padding.
fn list_reset(tag: &str) -> Option<&'static str> {
    matches!(tag, "ul" | "ol").then_some(class::PLAIN_LIST)
}

#[function_component]
pub fn Stack(props: &StackProps) -> Html {
    with_testid(
        html! {
            <@{props.tag} class={classes!(props.classes(), list_reset(props.tag), props.class.clone())}>
                { props.children.clone() }
            </@>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, PartialEq)]
pub struct ClusterProps {
    #[prop_or_default]
    pub gap: Gap,
    #[prop_or_default]
    pub justify: Justify,
    #[prop_or_default]
    pub align: Align,
    /// Keeps the row on one line.
    #[prop_or_default]
    pub nowrap: bool,
    /// In the text's flow, as wide as what it holds.
    #[prop_or_default]
    pub inline: bool,
    /// Wrapped lines sit closer (`--space-1`) than the column gap.
    #[prop_or_default]
    pub lines: bool,
    /// Zeroes the block margins of the direct children.
    #[prop_or_default]
    pub flush: bool,
    #[prop_or("div")]
    pub tag: &'static str,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

impl Default for ClusterProps {
    fn default() -> Self {
        Self {
            gap: Default::default(),
            justify: Default::default(),
            align: Default::default(),
            nowrap: Default::default(),
            inline: Default::default(),
            lines: Default::default(),
            flush: Default::default(),
            tag: ::yew::html::IntoPropValue::into_prop_value("div"),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
}

impl ClusterProps {
    /// Its classes, for markup that is not a [`Cluster`].
    pub fn classes(&self) -> Classes {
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

#[function_component]
pub fn Cluster(props: &ClusterProps) -> Html {
    with_testid(
        html! {
            <@{props.tag} class={classes!(props.classes(), list_reset(props.tag), props.class.clone())}>
                { props.children.clone() }
            </@>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct ToolbarProps {
    /// A bar of its own, bordered on the surface.
    #[prop_or_default]
    pub boxed: bool,
    /// The space between its controls; the normal gap is `--space-1`.
    #[prop_or_default]
    pub gap: Gap,
    /// A band: its controls wrap onto further lines instead of scrolling.
    #[prop_or_default]
    pub band: bool,
    /// On the surface, with a rule under it: a window's or a section's bar.
    #[prop_or_default]
    pub chrome: bool,
    /// In the smaller type of a list's filter.
    #[prop_or_default]
    pub search: bool,
    /// What the toolbar is for, for assistive technology.
    pub label: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

impl ToolbarProps {
    /// Its classes, for markup that is not a [`Toolbar`].
    pub fn classes(&self) -> Classes {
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

/// One line of controls; a [`ToolbarSpacer`] among them pushes the rest to
/// its end.
#[function_component]
pub fn Toolbar(props: &ToolbarProps) -> Html {
    with_testid(
        html! {
            <div role="toolbar" aria-label={props.label.clone()}
                class={classes!(props.classes(), props.class.clone())}>
                { props.children.clone() }
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, Default, PartialEq)]
pub struct ToolbarSpacerProps {
    #[prop_or_default]
    pub class: Classes,
}

/// Among a toolbar's controls, pushes those after it to the toolbar's end.
#[function_component]
pub fn ToolbarSpacer(props: &ToolbarSpacerProps) -> Html {
    html! {
        <span class={classes!(class::TOOLBAR_SPACER, props.class.clone())} aria-hidden="true" />
    }
}

#[derive(Properties, Default, PartialEq)]
pub struct ToolbarPartProps {
    /// Ruled off from the part before it, from the phone breakpoint up.
    #[prop_or_default]
    pub ruled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

impl ToolbarPartProps {
    /// Its classes, for markup that is not a [`ToolbarPart`].
    pub fn classes(&self) -> Classes {
        classes!(class::TOOLBAR_PART, self.ruled.then_some(class::RULED))
    }
}

/// A group of a toolbar's controls that a band wraps between, and inside
/// only when the part alone is wider than the band.
#[function_component]
pub fn ToolbarPart(props: &ToolbarPartProps) -> Html {
    with_testid(
        html! {
            <div role="group" class={classes!(props.classes(), props.class.clone())}>
                { props.children.clone() }
            </div>
        },
        props.testid.clone(),
    )
}

#[derive(Properties, PartialEq)]
pub struct CardProps {
    #[prop_or_default]
    pub inset: Inset,
    /// Itself a link or a button: hover and focus show it can be pressed.
    #[prop_or_default]
    pub link: bool,
    /// Lays the content out as a [`Stack`] with this gap, without a `stack` class of the app's.
    #[prop_or_default]
    pub gap: Option<Gap>,
    #[prop_or("div")]
    pub tag: &'static str,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    #[prop_or_default]
    pub children: Html,
}

impl Default for CardProps {
    fn default() -> Self {
        Self {
            inset: Default::default(),
            link: Default::default(),
            gap: Default::default(),
            tag: ::yew::html::IntoPropValue::into_prop_value("div"),
            class: Default::default(),
            testid: Default::default(),
            children: Default::default(),
        }
    }
}

impl CardProps {
    /// Its classes, for markup that is not a [`Card`]: a card that is itself
    /// a `Link` takes them with `link` set.
    pub fn classes(&self) -> Classes {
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

/// A card holding content.
#[function_component]
pub fn Card(props: &CardProps) -> Html {
    with_testid(
        html! {
            <@{props.tag} class={classes!(props.classes(), list_reset(props.tag), props.class.clone())}>
                { props.children.clone() }
            </@>
        },
        props.testid.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn a_stack_is_its_class_and_its_gap() {
        assert_eq!(names(stack(Gap::Normal)), [class::STACK]);
        assert_eq!(names(stack(Gap::None)), [class::STACK, class::NONE]);
        assert_eq!(names(stack(Gap::Hair)), [class::STACK, class::HAIR]);
        assert_eq!(names(stack(Gap::Snug)), [class::STACK, class::SNUG]);
        assert_eq!(names(stack(Gap::Tight)), [class::STACK, class::TIGHT]);
        assert_eq!(names(stack(Gap::Medium)), [class::STACK, class::MEDIUM]);
        assert_eq!(names(stack(Gap::Loose)), [class::STACK, class::LOOSE]);
        assert_eq!(names(stack(Gap::Wide)), [class::STACK, class::WIDE]);
    }

    #[test]
    fn a_cluster_names_only_what_differs_from_its_defaults() {
        assert_eq!(names(ClusterProps::default().classes()), [class::CLUSTER]);
        assert_eq!(
            names(
                ClusterProps {
                    gap: Gap::Tight,
                    justify: Justify::Between,
                    align: Align::Top,
                    nowrap: true,
                    ..Default::default()
                }
                .classes()
            ),
            [
                class::CLUSTER,
                class::TIGHT,
                class::BETWEEN,
                class::TOP,
                class::NOWRAP
            ]
        );
        assert_eq!(
            names(
                ClusterProps {
                    gap: Gap::Snug,
                    justify: Justify::End,
                    align: Align::Baseline,
                    inline: true,
                    ..Default::default()
                }
                .classes()
            ),
            [
                class::CLUSTER,
                class::SNUG,
                class::END,
                class::BASELINE,
                class::INLINE
            ]
        );
        assert_eq!(
            names(
                ClusterProps {
                    gap: Gap::Hair,
                    align: Align::Stretch,
                    ..Default::default()
                }
                .classes()
            ),
            [class::CLUSTER, class::HAIR, class::STRETCH]
        );
    }

    #[test]
    fn a_stack_and_a_cluster_take_the_flush_and_lines_modifiers() {
        assert_eq!(
            names(
                StackProps {
                    gap: Gap::None,
                    flush: true,
                    ..Default::default()
                }
                .classes()
            ),
            [class::STACK, class::NONE, class::FLUSH]
        );
        assert_eq!(names(StackProps::default().classes()), [class::STACK]);
        assert_eq!(
            names(
                ClusterProps {
                    lines: true,
                    flush: true,
                    ..Default::default()
                }
                .classes()
            ),
            [class::CLUSTER, class::LINES, class::FLUSH]
        );
    }

    #[test]
    fn a_list_tag_takes_the_plain_list_class() {
        assert_eq!(list_reset("ul"), Some(class::PLAIN_LIST));
        assert_eq!(list_reset("ol"), Some(class::PLAIN_LIST));
        assert_eq!(list_reset("div"), None);
        assert_eq!(list_reset("section"), None);
    }

    #[test]
    fn a_band_and_its_parts_take_their_modifiers() {
        assert_eq!(names(ToolbarProps::default().classes()), [class::TOOLBAR]);
        assert_eq!(
            names(
                ToolbarProps {
                    band: true,
                    ..Default::default()
                }
                .classes()
            ),
            [class::TOOLBAR, class::BAND]
        );
        assert_eq!(
            names(
                ToolbarProps {
                    boxed: true,
                    band: true,
                    chrome: true,
                    search: true,
                    ..Default::default()
                }
                .classes()
            ),
            [
                class::TOOLBAR,
                class::BOXED,
                class::BAND,
                class::CHROME,
                class::SEARCH
            ]
        );
        assert_eq!(
            names(ToolbarPartProps::default().classes()),
            [class::TOOLBAR_PART]
        );
        assert_eq!(
            names(
                ToolbarPartProps {
                    ruled: true,
                    ..Default::default()
                }
                .classes()
            ),
            [class::TOOLBAR_PART, class::RULED]
        );
    }

    #[test]
    fn a_toolbar_and_a_card_take_their_modifiers() {
        assert_eq!(
            names(
                ToolbarProps {
                    boxed: true,
                    ..Default::default()
                }
                .classes()
            ),
            [class::TOOLBAR, class::BOXED]
        );
        assert_eq!(
            names(
                ToolbarProps {
                    gap: Gap::Tight,
                    ..Default::default()
                }
                .classes()
            ),
            [class::TOOLBAR, class::TIGHT]
        );
        assert_eq!(names(CardProps::default().classes()), [class::CARD]);
        assert_eq!(
            names(
                CardProps {
                    inset: Inset::Compact,
                    link: true,
                    ..Default::default()
                }
                .classes()
            ),
            [class::CARD, class::COMPACT, class::LINK]
        );
        assert_eq!(
            names(
                CardProps {
                    inset: Inset::Flush,
                    gap: Some(Gap::Tight),
                    ..Default::default()
                }
                .classes()
            ),
            [class::CARD, class::FLUSH, class::STACK, class::TIGHT]
        );
    }
}
