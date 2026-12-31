//! The icons of sockel's own chrome (`style/_icons.scss`): an [`IconSet`]
//! the app provides once at its root, and a built-in set without one.

use std::collections::HashMap;
use std::sync::Arc;

use leptos::prelude::*;

use crate::class;
use crate::props::own;

/// One of sockel's glyphs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Glyph {
    Close,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    Check,
    Plus,
    Minus,
    Spinner,
    Grip,
    Ellipsis,
    Search,
    Eye,
    EyeOff,
    Copy,
    Home,
    Desktop,
    Document,
    Download,
    Music,
    Picture,
    Film,
    Drive,
    Pencil,
    Play,
    Pause,
    Replay,
}

impl Glyph {
    pub const ALL: &[Glyph] = &[
        Glyph::Close,
        Glyph::ChevronDown,
        Glyph::ChevronUp,
        Glyph::ChevronRight,
        Glyph::Check,
        Glyph::Plus,
        Glyph::Minus,
        Glyph::Spinner,
        Glyph::Grip,
        Glyph::Ellipsis,
        Glyph::Search,
        Glyph::Eye,
        Glyph::EyeOff,
        Glyph::Copy,
        Glyph::Home,
        Glyph::Desktop,
        Glyph::Document,
        Glyph::Download,
        Glyph::Music,
        Glyph::Picture,
        Glyph::Film,
        Glyph::Drive,
        Glyph::Pencil,
        Glyph::Play,
        Glyph::Pause,
        Glyph::Replay,
    ];
}

/// The built-in icon's shapes: svg on a 16 unit grid.
fn shapes(glyph: Glyph) -> &'static str {
    match glyph {
        Glyph::Close => r#"<path d="M4 4l8 8M12 4l-8 8"/>"#,
        Glyph::ChevronDown => r#"<path d="M4 6l4 4 4-4"/>"#,
        Glyph::ChevronUp => r#"<path d="M4 10l4-4 4 4"/>"#,
        Glyph::ChevronRight => r#"<path d="M6 4l4 4-4 4"/>"#,
        Glyph::Check => r#"<path d="M3.5 8.5l3 3 6-7"/>"#,
        Glyph::Plus => r#"<path d="M8 3v10M3 8h10"/>"#,
        Glyph::Minus => r#"<path d="M3 8h10"/>"#,
        Glyph::Spinner => r#"<path d="M8 2a6 6 0 1 0 6 6"/>"#,
        Glyph::Grip => {
            r#"<circle cx="5" cy="3" r="1" fill="currentColor" stroke="none"/><circle cx="5" cy="8" r="1" fill="currentColor" stroke="none"/><circle cx="5" cy="13" r="1" fill="currentColor" stroke="none"/><circle cx="11" cy="3" r="1" fill="currentColor" stroke="none"/><circle cx="11" cy="8" r="1" fill="currentColor" stroke="none"/><circle cx="11" cy="13" r="1" fill="currentColor" stroke="none"/>"#
        }
        Glyph::Ellipsis => {
            r#"<circle cx="3" cy="8" r="1" fill="currentColor" stroke="none"/><circle cx="8" cy="8" r="1" fill="currentColor" stroke="none"/><circle cx="13" cy="8" r="1" fill="currentColor" stroke="none"/>"#
        }
        Glyph::Search => r#"<circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14"/>"#,
        Glyph::Eye => {
            r#"<path d="M1.5 8S4 3.5 8 3.5 14.5 8 14.5 8 12 12.5 8 12.5 1.5 8 1.5 8z"/><circle cx="8" cy="8" r="2"/>"#
        }
        Glyph::EyeOff => {
            r#"<path d="M1.5 8S4 3.5 8 3.5 14.5 8 14.5 8 12 12.5 8 12.5 1.5 8 1.5 8z"/><circle cx="8" cy="8" r="2"/><path d="M3 13L13 3"/>"#
        }
        Glyph::Copy => {
            r#"<rect x="5.5" y="5.5" width="8" height="8" rx="1.5"/><path d="M10.5 5.5v-2a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2"/>"#
        }
        Glyph::Home => r#"<path d="M2 7.5L8 2.5l6 5M3.5 6.5v7h3.5v-4h2v4h3.5v-7"/>"#,
        Glyph::Desktop => {
            r#"<rect x="1.5" y="2.5" width="13" height="8.5" rx="1"/><path d="M8 11v3M5.5 14h5"/>"#
        }
        Glyph::Document => {
            r#"<path d="M3.5 1.5h5.5l3.5 3.5v9.5h-9z"/><path d="M9 1.5V5h3.5M6 8.5h4M6 11h4"/>"#
        }
        Glyph::Download => {
            r#"<path d="M8 2v8M4.5 6.5L8 10l3.5-3.5M2.5 10.5v2a1 1 0 0 0 1 1h9a1 1 0 0 0 1-1v-2"/>"#
        }
        Glyph::Music => {
            r#"<path d="M6 12V3.5l7-1.5v8.5"/><circle cx="4.5" cy="12" r="1.5"/><circle cx="11.5" cy="10.5" r="1.5"/>"#
        }
        Glyph::Picture => {
            r#"<rect x="1.5" y="2.5" width="13" height="11" rx="1"/><path d="M1.5 11l4-4 3.5 3.5 2-2 3.5 3.5"/><circle cx="11" cy="5.5" r="1"/>"#
        }
        Glyph::Film => {
            r#"<rect x="2.5" y="1.5" width="11" height="13" rx="1"/><path d="M5 1.5v13M11 1.5v13M2.5 5H5M2.5 8H5M2.5 11H5M11 5h2.5M11 8h2.5M11 11h2.5"/>"#
        }
        Glyph::Drive => {
            r#"<path d="M3 9l1.5-6h7L13 9"/><rect x="1.5" y="9" width="13" height="4.5" rx="1"/><path d="M11 11.25h.01"/>"#
        }
        Glyph::Pencil => r#"<path d="M10.5 3l2.5 2.5-7.5 7.5H3v-2.5zM9 4.5l2.5 2.5"/>"#,
        Glyph::Play => r#"<path d="M5 3l8 5-8 5z" fill="currentColor"/>"#,
        Glyph::Pause => r#"<path d="M5.5 3.5v9M10.5 3.5v9" stroke-width="2.5"/>"#,
        Glyph::Replay => r#"<path d="M3.5 5.5a5.2 5.2 0 1 1-.7 3.3M3.5 2.5v3h3"/>"#,
    }
}

fn built_in(glyph: Glyph) -> impl IntoView {
    view! {
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"
            inner_html=shapes(glyph)></svg>
    }
}

/// The icons sockel draws with and the app's own, by [`Glyph`] or by name.
/// Provide one with `provide_context`; without one, sockel uses
/// [`IconSet::default`]. Each icon should draw in `currentColor` and fill its
/// box (sockel sizes the box, not the icon). Cloning shares the icons.
#[derive(Clone, Default)]
pub struct IconSet {
    inner: Arc<Icons>,
}

#[derive(Clone, Default)]
struct Icons {
    glyphs: HashMap<Glyph, ViewFn>,
    named: HashMap<String, ViewFn>,
}

impl IconSet {
    /// Replaces one of sockel's glyphs; the others stay built in.
    pub fn with(mut self, glyph: Glyph, icon: impl Into<ViewFn>) -> Self {
        Arc::make_mut(&mut self.inner)
            .glyphs
            .insert(glyph, icon.into());
        self
    }

    /// Adds an app icon under `name`, shown by `<Icon name=.../>`.
    pub fn with_named(mut self, name: impl Into<String>, icon: impl Into<ViewFn>) -> Self {
        Arc::make_mut(&mut self.inner)
            .named
            .insert(name.into(), icon.into());
        self
    }

    /// The icon for `glyph`.
    pub fn get(&self, glyph: Glyph) -> AnyView {
        match self.inner.glyphs.get(&glyph) {
            Some(icon) => icon.run(),
            None => built_in(glyph).into_any(),
        }
    }

    /// The app icon `name`, if the set has it.
    pub fn get_named(&self, name: &str) -> Option<AnyView> {
        self.inner.named.get(name).map(ViewFn::run)
    }
}

/// The app's [`IconSet`], or the built-in one without a provider.
pub fn use_icons() -> IconSet {
    use_context::<IconSet>().unwrap_or_default()
}

/// The icon for `glyph`, from the app's set or the built-in one.
pub fn use_icon(glyph: Glyph) -> AnyView {
    use_icons().get(glyph)
}

/// The app icon `name`; empty, with a debug warning, when the set lacks it.
pub fn use_icon_named(name: &str) -> AnyView {
    use_icons().get_named(name).unwrap_or_else(|| {
        missing(name);
        ().into_any()
    })
}

fn missing(name: &str) {
    if cfg!(all(debug_assertions, target_arch = "wasm32")) {
        leptos::logging::warn!("sockel: no icon named {name:?} in the IconSet");
    }
}

/// The box's classes: `glyph` always, `spin` for the spinner.
pub fn icon(classes: String, glyph: Glyph) -> String {
    classes!(
        classes,
        class::GLYPH,
        (glyph == Glyph::Spinner).then_some(class::SPIN)
    )
}

/// A glyph or named app icon in its fixed `--glyph-size` box: `1em` unless
/// set, so it follows the text, and the same box whatever the set holds,
/// empty for an icon it lacks.
#[component]
pub fn Icon(
    /// One of sockel's glyphs; `name` is used when it is not set.
    #[prop(into, optional)]
    glyph: MaybeProp<Glyph>,
    /// An app icon added with [`IconSet::with_named`].
    #[prop(into, optional)]
    name: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let icons = use_icons();
    let classes = move || {
        let class = own(class).unwrap_or_default();
        match own(glyph) {
            Some(glyph) => icon(class, glyph),
            None => classes!(class, class::GLYPH),
        }
    };
    let content = move || match (own(glyph), own(name)) {
        (Some(glyph), _) => Some(icons.get(glyph)),
        (None, Some(name)) => {
            let icon = icons.get_named(&name);
            if icon.is_none() {
                missing(&name);
            }
            icon
        }
        (None, None) => None,
    };
    view! { <span class=classes aria-hidden="true">{content}</span> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_functions_read_the_apps_set() {
        Owner::new().with(|| {
            assert!(use_icon(Glyph::Close).to_html().contains("M4 4l8 8"));

            let set = IconSet::default()
                .with(Glyph::Close, || view! { <b>"close"</b> })
                .with_named("trash", || view! { <b>"bin"</b> });
            provide_context(set);

            assert!(use_icon(Glyph::Close).to_html().contains("<b>close</b>"));
            assert!(use_icon(Glyph::Check).to_html().contains("M3.5 8.5"));
            assert!(use_icon_named("trash").to_html().contains("<b>bin</b>"));
            assert!(!use_icon_named("nope").to_html().contains("<b>"));
        });
    }
}
