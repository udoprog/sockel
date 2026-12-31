//! Image and Avatar (`style/_media.scss`): pictures in a box that is fixed
//! before they load.

use crate::class;
use crate::props::{get, own, text};
use crate::testid::ATTR;
use crate::{Glyph, Icon};
use leptos::attr::custom::custom_attribute;
use leptos::ev::{ErrorEvent, Event};
use leptos::prelude::*;

/// The box an [`Image`] keeps, whatever it shows. There is no default: an
/// image without a box shifts the page as it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ratio {
    /// 2 / 3.
    Poster,
    /// 16 / 9.
    Screenshot,
    /// 21 / 4.
    Banner,
    /// 1 / 1.
    Square,
    /// The picture's own width and height, also set as its attributes.
    Explicit(u32, u32),
}

impl Ratio {
    pub(crate) fn class(self) -> &'static str {
        match self {
            Ratio::Poster => class::POSTER,
            Ratio::Screenshot => class::SCREENSHOT,
            Ratio::Banner => class::BANNER,
            Ratio::Square => class::SQUARE,
            Ratio::Explicit(..) => class::RATIO,
        }
    }
}

/// Where a picture is in loading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// No `src`.
    Empty,
    Loading,
    Loaded,
    Error,
}

impl Status {
    /// The status of `src`, given the last `(src, loaded)` the browser reported:
    /// a report about another `src` is stale, so a new `src` starts loading.
    fn of(src: Option<&str>, reported: Option<(&str, bool)>) -> Self {
        match (src, reported) {
            (None, _) => Status::Empty,
            (Some(src), Some((last, loaded))) if src == last => {
                if loaded {
                    Status::Loaded
                } else {
                    Status::Error
                }
            }
            (Some(_), _) => Status::Loading,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Status::Empty => class::EMPTY,
            Status::Loading => class::LOADING,
            Status::Loaded => class::LOADED,
            Status::Error => class::ERROR,
        }
    }
}

/// An [`Image`]'s classes: `image`, its ratio and its status.
pub fn image(classes: String, ratio: Ratio, status: Status) -> String {
    classes!(classes, class::IMAGE, ratio.class(), status.class())
}

/// The picture's classes: `picture`, and `loaded` once it has.
fn picture(status: Status) -> String {
    classes!(
        class::PICTURE,
        (status == Status::Loaded).then_some(class::LOADED)
    )
}

/// The fixed sizes of an [`Avatar`], from the `--avatar-*` tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AvatarSize {
    /// `--avatar-sm`: beside a line of text.
    Small,
    /// `--avatar-md`: the row of a list.
    #[default]
    Medium,
    /// `--avatar-lg`.
    Large,
    /// `--avatar-xl`: a profile's head.
    Huge,
}

impl AvatarSize {
    fn class(self) -> Option<&'static str> {
        match self {
            AvatarSize::Small => Some(class::AVATAR_SMALL),
            AvatarSize::Medium => None,
            AvatarSize::Large => Some(class::AVATAR_LARGE),
            AvatarSize::Huge => Some(class::AVATAR_HUGE),
        }
    }
}

/// An [`Avatar`]'s classes: `avatar` and its size.
pub fn avatar(classes: String, size: AvatarSize) -> String {
    classes!(classes, class::AVATAR, size.class())
}

/// Up to two capital letters of `name`: the first of its first and of its
/// last word.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.next_back().and_then(|w| w.chars().next());
    first
        .into_iter()
        .chain(last)
        .flat_map(char::to_uppercase)
        .collect()
}

/// The status of `src`, and what its `<img>`'s `load` and `error` report to.
#[derive(Clone, Copy)]
struct Loading {
    src: MaybeProp<String>,
    reported: RwSignal<Option<(String, bool)>>,
}

impl Loading {
    fn new(src: MaybeProp<String>) -> Self {
        Self {
            src,
            reported: RwSignal::new(None),
        }
    }

    fn status(self) -> Status {
        let reported = self.reported.try_get().flatten();
        Status::of(
            own(self.src).as_deref(),
            reported.as_ref().map(|(src, ok)| (src.as_str(), *ok)),
        )
    }

    fn report(self, ok: bool) {
        let src = self.src.try_get_untracked().flatten();
        self.reported.try_set(src.map(|src| (src, ok)));
    }
}

/// A picture in a box of a fixed ratio, filling the width it is given. The
/// box draws a placeholder while the picture loads, when it fails and when
/// there is none, so it never changes size between them.
#[component]
pub fn Image(
    /// The picture's box, required.
    ratio: Ratio,
    /// The picture's address; without one the box shows its empty state.
    #[prop(into, optional)]
    src: MaybeProp<String>,
    #[prop(into, optional)] alt: Signal<String>,
    /// The picture loads once it nears the viewport (`loading="lazy"`).
    #[prop(default = true)]
    lazy: bool,
    #[prop(into, optional)] on_load: Option<Callback<Event>>,
    /// Called when the picture could not be loaded, which the box shows.
    #[prop(into, optional)]
    on_error: Option<Callback<ErrorEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let loading = Loading::new(src);
    let (width, height, style) = match ratio {
        Ratio::Explicit(width, height) => (
            Some(width.to_string()),
            Some(height.to_string()),
            Some(format!("--ratio: {width} / {height}")),
        ),
        _ => (None, None, None),
    };
    let has_src = Memo::new(move |_| own(src).is_some());
    let img = move || {
        has_src.get().then(|| {
            view! {
                <img class=move || picture(loading.status())
                    on:load=move |e| {
                        loading.report(true);
                        if let Some(on_load) = on_load {
                            on_load.try_run(e);
                        }
                    }
                    on:error=move |e| {
                        loading.report(false);
                        if let Some(on_error) = on_error {
                            on_error.try_run(e);
                        }
                    }
                    width=width.clone() height=height.clone()
                    loading=lazy.then_some("lazy")
                    alt=move || get(alt)
                    src=text(src) />
            }
        })
    };
    let glyph = Memo::new(move |_| match loading.status() {
        Status::Loading => Some(Glyph::Spinner),
        Status::Error => Some(Glyph::Close),
        Status::Empty => Some(Glyph::Minus),
        Status::Loaded => None,
    });
    let placeholder = move || {
        glyph.get().map(|glyph| {
            view! { <span class=class::PLACEHOLDER><Icon glyph /></span> }
        })
    };
    view! {
        <span class=move || image(own(class).unwrap_or_default(), ratio, loading.status())
            style={style} {..custom_attribute(ATTR, text(testid))}>
            {img}
            {placeholder}
        </span>
    }
}

/// A round portrait of a fixed size, its initials behind the picture.
#[component]
pub fn Avatar(
    /// Whose it is: its initials show until the picture has loaded, and
    /// when there is none or it fails.
    #[prop(into)]
    name: Signal<String>,
    #[prop(into, optional)] src: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<AvatarSize>,
    #[prop(default = true)] lazy: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
) -> impl IntoView {
    let loading = Loading::new(src);
    let has_src = Memo::new(move |_| own(src).is_some());
    let img = move || {
        has_src.get().then(|| {
            view! {
                <img class=move || picture(loading.status()) alt=""
                    on:load=move |_| loading.report(true)
                    on:error=move |_| loading.report(false)
                    loading=lazy.then_some("lazy")
                    src=text(src) />
            }
        })
    };
    view! {
        <span class=move || avatar(own(class).unwrap_or_default(), get(size)) role="img"
            aria-label=move || get(name) {..custom_attribute(ATTR, text(testid))}>
            <span class=class::AVATAR_INITIALS aria-hidden="true">{move || initials(&get(name))}</span>
            {img}
        </span>
    }
}
