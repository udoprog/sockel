use std::fmt;
use std::sync::Arc;

#[cfg(feature = "yew023")]
use yew023::html::{ImplicitClone, IntoPropValue};

/// A manual: its pages by route and its navigation, as sockel's `Manual`
/// component reads them. A manual format implements it for its manual type.
///
/// A route is a page's path without the manual's prefix; `""` is the
/// contents.
///
/// It is `Send + Sync`, as a server may render on any thread.
pub trait ManualSource: Send + Sync {
    /// The link to `route`, the manual's prefix included.
    fn href(&self, route: &str) -> String;

    /// The page at `route`, if there is one.
    fn page(&self, route: &str) -> Option<ManualPage<'_>>;

    /// The navigation: the groups shown after the contents.
    fn navigation(&self) -> ManualNavigation<'_>;
}

/// A page of a [`ManualSource`], borrowed from it.
#[derive(Clone, Debug, PartialEq)]
pub struct ManualPage<'a> {
    title: &'a str,
    html: &'a str,
    heading: bool,
    blob: Option<&'a str>,
}

impl<'a> ManualPage<'a> {
    /// The page `title` with the content `html`, trusted as it is, without a
    /// heading of its own and without a link to its source.
    pub fn new(title: &'a str, html: &'a str) -> Self {
        Self {
            title,
            html,
            heading: false,
            blob: None,
        }
    }

    /// Whether `html` starts with its own heading, so the page shows no head
    /// of its own.
    #[must_use]
    pub fn with_heading(mut self, heading: bool) -> Self {
        self.heading = heading;
        self
    }

    /// With a link to the page's source.
    #[must_use]
    pub fn with_blob(mut self, blob: &'a str) -> Self {
        self.blob = Some(blob);
        self
    }

    /// The page's title, for its head and the window title.
    pub fn title(&self) -> &'a str {
        self.title
    }

    /// The page's content, as trusted HTML.
    pub fn html(&self) -> &'a str {
        self.html
    }

    /// Whether [`html`](Self::html) starts with its own heading.
    pub fn has_heading(&self) -> bool {
        self.heading
    }

    /// The link to the page's source.
    pub fn blob(&self) -> Option<&'a str> {
        self.blob
    }
}

/// The navigation of a [`ManualSource`]: groups of pages, collected from them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ManualNavigation<'a> {
    groups: Vec<ManualGroup<'a>>,
}

impl<'a> ManualNavigation<'a> {
    /// The groups, in order.
    pub fn groups(&self) -> &[ManualGroup<'a>] {
        &self.groups
    }
}

impl<'a> FromIterator<ManualGroup<'a>> for ManualNavigation<'a> {
    fn from_iter<I: IntoIterator<Item = ManualGroup<'a>>>(groups: I) -> Self {
        Self {
            groups: groups.into_iter().collect(),
        }
    }
}

/// A group of a [`ManualNavigation`], under a title.
#[derive(Clone, Debug, PartialEq)]
pub struct ManualGroup<'a> {
    title: &'a str,
    items: Vec<ManualItem<'a>>,
}

impl<'a> ManualGroup<'a> {
    /// The group `title`, with no pages in it.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            items: Vec::new(),
        }
    }

    /// With the pages `items` in it.
    #[must_use]
    pub fn with_items(mut self, items: impl IntoIterator<Item = ManualItem<'a>>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The group's title.
    pub fn title(&self) -> &'a str {
        self.title
    }

    /// The pages in the group.
    pub fn items(&self) -> &[ManualItem<'a>] {
        &self.items
    }
}

/// A page in a [`ManualNavigation`], and the pages under it.
#[derive(Clone, Debug, PartialEq)]
pub struct ManualItem<'a> {
    route: &'a str,
    label: &'a str,
    children: Vec<ManualItem<'a>>,
}

impl<'a> ManualItem<'a> {
    /// The page at `route`, named `label`, with no pages under it.
    pub fn new(route: &'a str, label: &'a str) -> Self {
        Self {
            route,
            label,
            children: Vec::new(),
        }
    }

    /// With the pages `children` under it.
    #[must_use]
    pub fn with_children(mut self, children: impl IntoIterator<Item = ManualItem<'a>>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    /// The page's route.
    pub fn route(&self) -> &'a str {
        self.route
    }

    /// The page's name in the navigation.
    pub fn label(&self) -> &'a str {
        self.label
    }

    /// The pages under it.
    pub fn children(&self) -> &[ManualItem<'a>] {
        &self.children
    }
}

/// The `Manual` component's manual, or none while it loads: a `&'static` one,
/// or an `Arc` of one, of any [`ManualSource`]. Equal when they are the same
/// manual.
///
/// An `Arc` of a manual, or an `Option` of an `Arc` or a `&'static` one, goes
/// into the `manual` prop as it is. A bare `&'static` one needs its format to
/// add the conversion, which the orphan rule leaves to the crate defining the
/// manual type:
///
#[cfg_attr(feature = "yew023", doc = "```")]
#[cfg_attr(not(feature = "yew023"), doc = "```ignore")]
/// # use sockel_core::{ManualNavigation, ManualPage, ManualRef, ManualSource};
/// # struct Manual;
/// # impl ManualSource for Manual {
/// #     fn href(&self, route: &str) -> String { route.to_owned() }
/// #     fn page(&self, _: &str) -> Option<ManualPage<'_>> { None }
/// #     fn navigation(&self) -> ManualNavigation<'_> { ManualNavigation::default() }
/// # }
/// # use yew023 as yew;
/// impl yew::html::IntoPropValue<ManualRef> for &'static Manual {
///     fn into_prop_value(self) -> ManualRef {
///         ManualRef::from(self)
///     }
/// }
/// ```
#[derive(Clone, Default)]
pub struct ManualRef {
    manual: Option<Shared>,
}

#[derive(Clone)]
enum Shared {
    Static(&'static dyn ManualSource),
    Arc(Arc<dyn ManualSource>),
}

impl ManualRef {
    /// No manual: the component shows it loading.
    pub const NONE: Self = Self { manual: None };

    /// A `&'static` manual.
    pub const fn new_static(manual: &'static dyn ManualSource) -> Self {
        Self {
            manual: Some(Shared::Static(manual)),
        }
    }

    /// A shared manual.
    pub fn new(manual: Arc<dyn ManualSource>) -> Self {
        Self {
            manual: Some(Shared::Arc(manual)),
        }
    }

    /// The manual, if there is one.
    pub fn get(&self) -> Option<&dyn ManualSource> {
        match &self.manual {
            Some(Shared::Static(manual)) => Some(*manual),
            Some(Shared::Arc(manual)) => Some(&**manual),
            None => None,
        }
    }
}

impl PartialEq for ManualRef {
    fn eq(&self, other: &Self) -> bool {
        match (self.get(), other.get()) {
            (Some(a), Some(b)) => std::ptr::addr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

#[cfg(feature = "yew023")]
impl ImplicitClone for ManualRef {}

impl fmt::Debug for ManualRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.get() {
            Some(manual) => f
                .debug_tuple("ManualRef")
                .field(&(manual as *const dyn ManualSource))
                .finish(),
            None => f.write_str("ManualRef::NONE"),
        }
    }
}

impl<T> From<&'static T> for ManualRef
where
    T: ManualSource + 'static,
{
    fn from(manual: &'static T) -> Self {
        Self::new_static(manual)
    }
}

impl<T> From<Arc<T>> for ManualRef
where
    T: ManualSource + 'static,
{
    fn from(manual: Arc<T>) -> Self {
        Self::new(manual)
    }
}

impl<T> From<Option<T>> for ManualRef
where
    ManualRef: From<T>,
{
    fn from(manual: Option<T>) -> Self {
        manual.map_or(Self::NONE, Self::from)
    }
}

#[cfg(feature = "yew023")]
impl<T> IntoPropValue<ManualRef> for Arc<T>
where
    T: ManualSource + 'static,
{
    fn into_prop_value(self) -> ManualRef {
        ManualRef::from(self)
    }
}

#[cfg(feature = "yew023")]
impl<T> IntoPropValue<ManualRef> for Option<&'static T>
where
    T: ManualSource + 'static,
{
    fn into_prop_value(self) -> ManualRef {
        ManualRef::from(self)
    }
}

#[cfg(feature = "yew023")]
impl<T> IntoPropValue<ManualRef> for Option<Arc<T>>
where
    T: ManualSource + 'static,
{
    fn into_prop_value(self) -> ManualRef {
        ManualRef::from(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct One(#[allow(dead_code)] u8);

    impl ManualSource for One {
        fn href(&self, route: &str) -> String {
            format!("#/{route}")
        }

        fn page(&self, route: &str) -> Option<ManualPage<'_>> {
            (route.is_empty()).then(|| ManualPage::new("Contents", "<p>Hi</p>"))
        }

        fn navigation(&self) -> ManualNavigation<'_> {
            ManualNavigation::default()
        }
    }

    static ONE: One = One(1);
    static OTHER: One = One(2);

    #[test]
    fn a_manual_crosses_threads() {
        fn crosses<T: Send + Sync>() {}

        crosses::<ManualRef>();
    }

    #[test]
    fn manuals_are_equal_when_they_are_the_same_one() {
        let shared = Arc::new(One(3));
        assert_eq!(ManualRef::from(&ONE), ManualRef::from(&ONE));
        assert_ne!(ManualRef::from(&ONE), ManualRef::from(&OTHER));
        assert_eq!(ManualRef::from(shared.clone()), ManualRef::from(shared));
        assert_ne!(ManualRef::from(&ONE), ManualRef::NONE);
        assert_eq!(ManualRef::from(None::<Arc<One>>), ManualRef::NONE);
        assert_eq!(
            ManualRef::from(&ONE).get().and_then(|m| m.page("")),
            Some(ManualPage::new("Contents", "<p>Hi</p>"))
        );
    }

    #[cfg(feature = "yew023")]
    #[test]
    fn a_manual_is_a_prop_value() {
        let manual: ManualRef = Some(&ONE).into_prop_value();
        assert_eq!(manual, ManualRef::from(&ONE));
        let manual: ManualRef = None::<&'static One>.into_prop_value();
        assert_eq!(manual, ManualRef::NONE);
    }
}
