//! Skeleton (`style/_skeleton.scss`).

use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{Ratio, class};
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

/// The box a [`Skeleton`] stands in for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SkeletonShape {
    /// One line of the text around it (`1lh`).
    Line,
    /// One control high (`--control-height`), or `--skeleton-height`.
    #[default]
    Block,
    /// One `RowListItem` high.
    Row,
    /// A picture of the ratio an [`Image`](crate::Image) has.
    Image(Ratio),
}

/// A skeleton's classes: `skeleton`, its shape, and `short` for a line that
/// ends a paragraph.
pub fn skeleton(shape: SkeletonShape, short: bool) -> String {
    let shape = match shape {
        SkeletonShape::Line => Some(class::LINE),
        SkeletonShape::Block => None,
        SkeletonShape::Row => Some(class::ROW),
        SkeletonShape::Image(ratio) => Some(ratio.class()),
    };
    classes!(class::SKELETON, shape, short.then_some(class::SHORT))
}

/// A placeholder of the box its content will have, so nothing moves when the
/// content arrives. Several (`count`) stand in a column; a group of rows
/// reserves the border a `RowList` does. It is hidden from a screen reader:
/// say what is loading with a status (`Loadable`).
#[component]
pub fn Skeleton(
    #[prop(into, optional)] shape: Signal<SkeletonShape>,
    /// How many, in a column; the last of several lines is shorter.
    #[prop(into, default = 1.into())]
    count: Signal<usize>,
    /// Its width (a CSS length, such as the text it stands for).
    #[prop(into, optional)]
    width: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let style = move || {
        let ratio = match get(shape) {
            SkeletonShape::Image(Ratio::Explicit(width, height)) => {
                Some(format!("--ratio: {width} / {height}"))
            }
            _ => None,
        };
        let width = own(width).map(|width| format!("width: {width}"));
        match (ratio, width) {
            (Some(ratio), Some(width)) => Some(format!("{ratio}; {width}")),
            (ratio, width) => ratio.or(width),
        }
    };
    move || match get(count) {
        1 => view! {
            <span class=move || classes!(skeleton(get(shape), false), own(class))
                style=style aria-hidden="true" {..custom_attribute(ATTR, text(testid))}></span>
        }
        .into_any(),
        count => {
            let last = count.saturating_sub(1);
            let one = move |n| {
                let short = move || get(shape) == SkeletonShape::Line && n == last;
                view! {
                    <span class=move || skeleton(get(shape), short()) style=style
                        aria-hidden="true"></span>
                }
            };
            view! {
                <span class=move || classes!(class::SKELETON_GROUP, own(class)) aria-hidden="true"
                    {..custom_attribute(ATTR, text(testid))}>
                    {(0..count).map(one).collect_view()}
                </span>
            }
            .into_any()
        }
    }
}
