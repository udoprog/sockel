//! What a FileBrowser lists and what choosing in it does, whatever renders it.

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent};

use crate::file_browser::{Held, Place};
use crate::l10n::{Id, id};
use crate::{Glyph, Str};

/// Whether a [`FileBrowser`](crate::FileBrowser) chooses a file to open, a path to save to or a
/// folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileBrowserMode {
    /// Choose an existing file.
    #[default]
    Open,
    /// Choose a path to save to, which may not exist yet.
    Save,
    /// Choose the listed directory. Only directories are listed, and
    /// `extensions` does not apply.
    Folder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EntryKind {
    Directory,
    File,
    /// Neither, such as a socket: listed, never chosen.
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ListingEntry {
    pub name: String,
    pub kind: EntryKind,
    pub size: Option<u64>,
}

impl ListingEntry {
    #[must_use]
    pub fn new(name: impl Into<String>, kind: EntryKind) -> Self {
        Self {
            name: name.into(),
            kind,
            size: None,
        }
    }

    /// Its size in bytes.
    #[must_use]
    pub fn size(mut self, size: u64) -> Self {
        self.size = Some(size);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlaceKind {
    Home,
    Desktop,
    Documents,
    Downloads,
    Music,
    Pictures,
    Videos,
    /// A file system root, labelled with its path.
    Root,
    /// The app's own, labelled by [`Place::label`] (else its path) and
    /// marked by [`Place::icon`] (else a folder).
    Other,
}

impl PlaceKind {
    pub(crate) fn glyph(self) -> Option<Glyph> {
        Some(match self {
            PlaceKind::Home => Glyph::Home,
            PlaceKind::Desktop => Glyph::Desktop,
            PlaceKind::Documents => Glyph::Document,
            PlaceKind::Downloads => Glyph::Download,
            PlaceKind::Music => Glyph::Music,
            PlaceKind::Pictures => Glyph::Picture,
            PlaceKind::Videos => Glyph::Film,
            PlaceKind::Root => Glyph::Drive,
            PlaceKind::Other => return None,
        })
    }

    /// What it is called, unless its path or the app says.
    pub(crate) fn words(self) -> Option<Id> {
        Some(match self {
            PlaceKind::Home => id!("sockel-file-browser-home"),
            PlaceKind::Desktop => id!("sockel-file-browser-desktop"),
            PlaceKind::Documents => id!("sockel-file-browser-documents"),
            PlaceKind::Downloads => id!("sockel-file-browser-downloads"),
            PlaceKind::Music => id!("sockel-file-browser-music"),
            PlaceKind::Pictures => id!("sockel-file-browser-pictures"),
            PlaceKind::Videos => id!("sockel-file-browser-videos"),
            PlaceKind::Root | PlaceKind::Other => return None,
        })
    }
}

/// One listed directory.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Listing {
    /// Its absolute path.
    pub path: String,
    pub parent: Option<String>,
    /// What joins a directory and a name on the listing machine.
    pub separator: String,
    pub entries: Vec<ListingEntry>,
    /// The name in it the requested path named, when that was not a
    /// directory.
    pub file: Option<String>,
    pub places: Vec<Place>,
    /// Shown in place of its entries, as when it cannot be read; it is still
    /// the listed directory, and in [`FileBrowserMode::Folder`] may be chosen.
    pub notice: Option<String>,
}

impl Listing {
    /// The directory at `path`, its names joined by `separator`, listing
    /// nothing yet.
    #[must_use]
    pub fn new(path: impl Into<String>, separator: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            separator: separator.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn parent(mut self, parent: impl Into<String>) -> Self {
        self.parent = Some(parent.into());
        self
    }

    #[must_use]
    pub fn entries(mut self, entries: Vec<ListingEntry>) -> Self {
        self.entries = entries;
        self
    }

    #[must_use]
    pub fn file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    #[must_use]
    pub fn places(mut self, places: Vec<Place>) -> Self {
        self.places = places;
        self
    }

    #[must_use]
    pub fn notice(mut self, notice: impl Into<String>) -> Self {
        self.notice = Some(notice.into());
        self
    }

    pub(crate) fn join(&self, name: &str) -> String {
        if self.path.ends_with(self.separator.as_str()) {
            format!("{}{name}", self.path)
        } else {
            format!("{}{}{name}", self.path, self.separator)
        }
    }

    fn find(&self, name: &str) -> Option<&ListingEntry> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// Whether it lies inside a hidden directory, where hidden entries are
    /// listed without asking.
    fn within_hidden(&self) -> bool {
        self.path
            .split(self.separator.as_str())
            .any(|c| c.starts_with('.') && c != "." && c != "..")
    }

    /// Its path's segments, the root first: each a label and the path it
    /// lists. A root is its leading separators (`/`) or its first name and
    /// a separator (`C:\\`).
    pub(crate) fn segments(&self) -> Vec<(String, String)> {
        let sep = self.separator.as_str();

        if sep.is_empty() {
            return vec![(self.path.clone(), self.path.clone())];
        }

        let rest = self.path.trim_start_matches(sep);
        let root = self.path.strip_suffix(rest).unwrap_or_default();
        let mut names = rest.split(sep).filter(|name| !name.is_empty());
        let mut segments = Vec::new();
        let mut built = String::new();

        if !root.is_empty() {
            built.push_str(root);
            segments.push((root.to_owned(), built.clone()));
        } else if let Some(first) = names.next() {
            built = format!("{first}{sep}");
            segments.push((first.to_owned(), built.clone()));
        }

        for name in names {
            if !built.ends_with(sep) {
                built.push_str(sep);
            }

            built.push_str(name);
            segments.push((name.to_owned(), built.clone()));
        }

        segments
    }

    /// Its last name, or the whole path at a root.
    pub(crate) fn leaf(&self) -> &str {
        let trimmed = self.path.trim_end_matches(self.separator.as_str());

        match trimmed.rsplit_once(self.separator.as_str()) {
            Some((_, leaf)) if !leaf.is_empty() => leaf,
            _ if trimmed.is_empty() => &self.path,
            _ => trimmed,
        }
    }
}

/// The path of the place listed now, if it is one.
pub(crate) fn current_place(listing: &Listing) -> Option<&str> {
    let mut places = listing.places.iter().map(|place| place.path.as_str());
    places.find(|path| *path == listing.path)
}

/// What a browser shows, apart from what its owner set.
#[derive(Clone, Default)]
pub(crate) struct State {
    pub(crate) listing: Option<Held<Listing>>,
    pub(crate) error: Option<String>,
    pub(crate) loading: bool,
    /// The editable location, the listed path unless being typed.
    pub(crate) location: String,
    /// The chosen name in the listed directory.
    pub(crate) name: String,
    /// The location is being typed instead of shown as segments.
    pub(crate) editing: bool,
    /// What the listed entries are narrowed to.
    pub(crate) find: String,
}

pub(crate) enum Action {
    Reset,
    Loading,
    Listed(FileBrowserMode, Listing),
    Failed(String),
    Location(String),
    Name(String),
    /// Types the location, or shows it as segments again, as listed.
    Editing(bool),
    Find(String),
}

impl State {
    pub(crate) fn change(&mut self, action: Action) {
        match action {
            Action::Reset => *self = Self::default(),
            Action::Loading => {
                self.loading = true;
                self.error = None;
            }
            Action::Listed(mode, listing) => {
                // Saving keeps a typed name while browsing to where it goes.
                if mode == FileBrowserMode::Open || listing.file.is_some() {
                    self.name = listing.file.clone().unwrap_or_default();
                }

                if self.listing.as_ref().is_none_or(|l| l.path != listing.path) {
                    self.find.clear();
                }

                self.location = listing.path.clone();
                self.editing = false;
                self.listing = Some(Held::new(listing));
                self.loading = false;
                self.error = None;
            }
            Action::Failed(error) => {
                self.loading = false;
                self.error = Some(error);
            }
            Action::Location(location) => self.location = location,
            Action::Name(name) => self.name = name,
            Action::Editing(editing) => {
                self.editing = editing;

                if !editing && let Some(listing) = &self.listing {
                    self.location = listing.path.clone();
                }
            }
            Action::Find(find) => self.find = find,
        }
    }
}

/// Whether `name` holds `needle`, already lowercase, ignoring case.
fn matches(needle: &str, name: &str) -> bool {
    needle.is_empty() || name.to_lowercase().contains(needle)
}

pub(crate) fn accepts(extensions: &[Str], name: &str) -> bool {
    extensions.is_empty() || extensions.iter().any(|e| name.ends_with(&**e))
}

/// The path `name` in `listing` chooses, if it may be chosen.
fn chosen(
    mode: FileBrowserMode,
    listing: &Listing,
    name: &str,
    extensions: &[Str],
) -> Option<String> {
    match mode {
        FileBrowserMode::Folder => Some(listing.path.clone()),
        FileBrowserMode::Open => {
            let name = name.trim();

            if !accepts(extensions, name) {
                return None;
            }

            let entry = listing.find(name)?;
            (entry.kind == EntryKind::File).then(|| listing.join(name))
        }
        FileBrowserMode::Save => {
            let name = save_name(listing, name, extensions)?;

            match listing.find(&name).map(|e| e.kind) {
                None | Some(EntryKind::File) => Some(listing.join(&name)),
                _ => None,
            }
        }
    }
}

/// What choosing `name` in `listing` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Choose(String),
    /// Saving over the existing file `name`, once confirmed.
    Replace {
        path: String,
        name: String,
    },
}

impl Choice {
    pub(crate) fn path(&self) -> &str {
        match self {
            Choice::Choose(path) | Choice::Replace { path, .. } => path,
        }
    }
}

pub(crate) fn choice(
    mode: FileBrowserMode,
    listing: &Listing,
    name: &str,
    extensions: &[Str],
) -> Option<Choice> {
    let path = chosen(mode, listing, name, extensions)?;

    match replaced(mode, listing, name, extensions) {
        Some(name) => Some(Choice::Replace { path, name }),
        None => Some(Choice::Choose(path)),
    }
}

/// The existing file saving as `name` replaces.
pub(crate) fn replaced(
    mode: FileBrowserMode,
    listing: &Listing,
    name: &str,
    extensions: &[Str],
) -> Option<String> {
    if mode != FileBrowserMode::Save {
        return None;
    }

    save_name(listing, name, extensions).filter(|name| {
        listing
            .find(name)
            .is_some_and(|e| e.kind == EntryKind::File)
    })
}

/// The name saving as `name` writes in `listing`: trimmed, with the first
/// extension appended when it has none. None for an empty name, `.`, `..`
/// or one holding a separator.
fn save_name(listing: &Listing, name: &str, extensions: &[Str]) -> Option<String> {
    let name = name.trim();

    if matches!(name, "" | "." | "..")
        || name.contains('/')
        || (!listing.separator.is_empty() && name.contains(listing.separator.as_str()))
    {
        return None;
    }

    match extensions.first() {
        Some(first) if !accepts(extensions, name) => Some(format!("{name}{first}")),
        _ => Some(name.to_owned()),
    }
}

/// Which entries of a listing are shown.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Filter {
    mode: FileBrowserMode,
    show_hidden: bool,
    needle: String,
}

/// What is said above the entries.
pub(crate) enum Note {
    Notice(String),
    Words(Id),
}

impl Filter {
    /// The entries for `mode` that hold `find`, hidden ones if `show_hidden`.
    pub(crate) fn new(mode: FileBrowserMode, show_hidden: bool, find: &str) -> Self {
        Self {
            mode,
            show_hidden,
            needle: find.trim().to_lowercase(),
        }
    }

    /// Whether `entry` of `listing` is one to list, found or not.
    fn offers(&self, listing: &Listing, entry: &ListingEntry) -> bool {
        (self.show_hidden || !entry.name.starts_with('.') || listing.within_hidden())
            && (self.mode != FileBrowserMode::Folder || entry.kind == EntryKind::Directory)
    }

    /// The entries shown, in order: none under a notice.
    pub(crate) fn entries<'a>(
        &'a self,
        listing: &'a Listing,
    ) -> impl Iterator<Item = &'a ListingEntry> {
        listing
            .entries
            .iter()
            .filter(|_| listing.notice.is_none())
            .filter(|e| self.offers(listing, e) && matches(&self.needle, &e.name))
    }

    pub(crate) fn note(&self, listing: Option<&Listing>, loading: bool) -> Option<Note> {
        let Some(listing) = listing else {
            return loading.then_some(Note::Words(id!("sockel-file-browser-loading")));
        };

        if let Some(notice) = &listing.notice {
            return Some(Note::Notice(notice.clone()));
        }

        if !listing.entries.iter().any(|e| self.offers(listing, e)) {
            return Some(Note::Words(if self.mode == FileBrowserMode::Folder {
                id!("sockel-file-browser-no-folders")
            } else {
                id!("sockel-file-browser-empty")
            }));
        }

        self.entries(listing)
            .next()
            .is_none()
            .then_some(Note::Words(id!("sockel-file-browser-no-matches")))
    }
}

/// Where the keyboard goes once the next listing is shown: into the rows
/// `rows`, onto the one named `name` or else the first.
pub(crate) struct Landing {
    rows: Element,
    name: Option<String>,
}

impl Landing {
    /// Onto the first of the rows in the list `wrapper` holds.
    pub(crate) fn first(wrapper: &Element) -> Option<Self> {
        Some(Self {
            rows: wrapper.first_element_child()?,
            name: None,
        })
    }

    /// Focuses its row, where the rows are `filter`'s of `listing`.
    pub(crate) fn land(self, listing: &Listing, filter: &Filter) {
        let index = self
            .name
            .and_then(|name| filter.entries(listing).position(|e| e.name == name))
            .unwrap_or(0);

        let row = u32::try_from(index)
            .ok()
            .and_then(|index| self.rows.children().item(index))
            .and_then(|row| row.dyn_into::<HtmlElement>().ok());

        if let Some(row) = row {
            _ = row.focus();
        }
    }
}

/// Where a key on a row leads: ArrowRight into a focused directory, and
/// ArrowLeft to the parent, landing back on the row of the directory left.
/// The rows are `filter`'s of `listing`, in the list `wrapper` holds.
pub(crate) fn follow_key(
    e: &KeyboardEvent,
    wrapper: &Element,
    listing: &Listing,
    filter: &Filter,
) -> Option<(String, Landing)> {
    if e.alt_key() || e.ctrl_key() || e.meta_key() || e.shift_key() {
        return None;
    }

    let row = e.target()?.dyn_into::<Element>().ok()?;
    let rows = row.parent_element()?;

    if rows.parent_element().as_ref() != Some(wrapper) {
        return None;
    }

    let (path, name) = match e.key().as_str() {
        "ArrowRight" => {
            let children = rows.children();
            let index =
                (0..children.length()).position(|i| children.item(i).as_ref() == Some(&row))?;
            let entry = filter.entries(listing).nth(index)?;

            if entry.kind != EntryKind::Directory {
                return None;
            }

            (listing.join(&entry.name), None)
        }
        "ArrowLeft" => (listing.parent.clone()?, Some(listing.leaf().to_owned())),
        _ => return None,
    };

    Some((path, Landing { rows, name }))
}

/// `size` bytes, in binary units past 1023.
pub(crate) fn format_size(size: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

    if size < 1024 {
        return format!("{size} B");
    }

    let mut value = size as f64 / 1024.0;
    let mut unit = "KB";

    for next in UNITS.iter().skip(1) {
        if value < 1024.0 {
            break;
        }

        value /= 1024.0;
        unit = next;
    }

    format!("{value:.1} {unit}")
}

/// A directory's built-in mark: paths on a 16 unit grid.
pub(crate) const FOLDER: &[&str] =
    &["M1.5 4.5a1 1 0 0 1 1-1h3.5l1.5 1.5h6a1 1 0 0 1 1 1v6.5a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1z"];

/// A file's, as [`FOLDER`].
pub(crate) const FILE: &[&str] = &[
    "M4 1.5h5l3.5 3.5v9a.5.5 0 0 1-.5.5H4a.5.5 0 0 1-.5-.5V2a.5.5 0 0 1 .5-.5z",
    "M9 1.5V5h3.5",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::l10n::Args;

    fn listing() -> Listing {
        let entry = |name: &str, kind| ListingEntry::new(name, kind);

        Listing::new("/home/me", "/").parent("/home").entries(vec![
            entry("docs", EntryKind::Directory),
            entry("a.gz", EntryKind::File),
            entry("b.txt", EntryKind::File),
            entry("sock", EntryKind::Other),
        ])
    }

    #[test]
    fn every_place_has_its_own_glyph() {
        let kinds = [
            PlaceKind::Home,
            PlaceKind::Desktop,
            PlaceKind::Documents,
            PlaceKind::Downloads,
            PlaceKind::Music,
            PlaceKind::Pictures,
            PlaceKind::Videos,
            PlaceKind::Root,
        ];
        let glyphs: std::collections::HashSet<_> = kinds.iter().filter_map(|k| k.glyph()).collect();
        assert_eq!(glyphs.len(), kinds.len());
    }

    #[test]
    fn opening_chooses_an_accepted_file_only() {
        let listing = listing();
        let gz = [Str::from(".gz")];
        let open = FileBrowserMode::Open;
        assert_eq!(
            chosen(open, &listing, "a.gz", &gz).as_deref(),
            Some("/home/me/a.gz")
        );
        assert_eq!(chosen(open, &listing, "b.txt", &gz), None);
        assert_eq!(chosen(open, &listing, "docs", &[]), None);
        assert_eq!(chosen(open, &listing, "sock", &[]), None);
        assert_eq!(chosen(open, &listing, "new.gz", &gz), None);
        assert_eq!(chosen(open, &listing, " ", &[]), None);
    }

    #[test]
    fn saving_chooses_a_new_or_existing_file() {
        let mut listing = listing();
        listing.path = "/".into();
        let save = FileBrowserMode::Save;
        assert_eq!(
            chosen(save, &listing, "new.gz", &[]).as_deref(),
            Some("/new.gz")
        );
        assert_eq!(
            chosen(save, &listing, "b.txt", &[]).as_deref(),
            Some("/b.txt")
        );
        assert_eq!(chosen(save, &listing, "docs", &[]), None);
    }

    #[test]
    fn saving_adds_the_first_extension() {
        let listing = listing();
        let save = FileBrowserMode::Save;
        let exts = [Str::from(".ptscan.json"), Str::from(".gz")];
        assert_eq!(
            chosen(save, &listing, " list ", &exts).as_deref(),
            Some("/home/me/list.ptscan.json")
        );
        assert_eq!(
            chosen(save, &listing, "list.ptscan.json", &exts).as_deref(),
            Some("/home/me/list.ptscan.json")
        );
        assert_eq!(
            chosen(save, &listing, "a.gz", &exts).as_deref(),
            Some("/home/me/a.gz")
        );
        assert_eq!(
            chosen(save, &listing, "b.txt", &exts).as_deref(),
            Some("/home/me/b.txt.ptscan.json")
        );
        assert_eq!(
            chosen(save, &listing, "list", &[]).as_deref(),
            Some("/home/me/list")
        );
    }

    #[test]
    fn saving_refuses_names_that_are_not_plain() {
        let mut listing = listing();
        let save = FileBrowserMode::Save;
        let gz = [Str::from(".gz")];

        for name in ["", " ", ".", "..", "a/b", "../a.gz", "/a.gz"] {
            assert_eq!(chosen(save, &listing, name, &gz), None, "{name:?}");
            assert_eq!(save_name(&listing, name, &[]), None, "{name:?}");
        }

        listing.separator = "\\".into();
        assert_eq!(save_name(&listing, "a\\b", &[]), None);
        assert_eq!(save_name(&listing, "a/b", &[]), None);
        assert_eq!(save_name(&listing, "..a", &[]).as_deref(), Some("..a"));
    }

    #[test]
    fn saving_over_an_existing_file_asks_first() {
        let listing = listing();
        let save = FileBrowserMode::Save;
        let gz = [Str::from(".gz")];
        assert_eq!(
            choice(save, &listing, "a", &gz),
            Some(Choice::Replace {
                path: "/home/me/a.gz".into(),
                name: "a.gz".into()
            })
        );
        assert_eq!(
            choice(save, &listing, "b.txt", &[]),
            Some(Choice::Replace {
                path: "/home/me/b.txt".into(),
                name: "b.txt".into()
            })
        );
        assert_eq!(
            choice(save, &listing, "new", &gz),
            Some(Choice::Choose("/home/me/new.gz".into()))
        );
        assert_eq!(choice(save, &listing, "docs", &[]), None);
    }

    #[test]
    fn opening_an_existing_file_chooses_it_at_once() {
        let listing = listing();
        assert_eq!(
            choice(FileBrowserMode::Open, &listing, "b.txt", &[]),
            Some(Choice::Choose("/home/me/b.txt".into()))
        );
    }

    #[test]
    fn saving_a_bare_name_warns_of_the_file_it_replaces() {
        let listing = listing();
        let gz = [Str::from(".gz")];
        let name = save_name(&listing, "a", &gz);
        assert_eq!(name.as_deref(), Some("a.gz"));
        assert!(listing.find("a.gz").is_some());
    }

    #[test]
    fn a_folder_is_the_listed_directory() {
        let listing = listing();
        let folder = FileBrowserMode::Folder;
        let gz = [Str::from(".gz")];
        assert_eq!(
            chosen(folder, &listing, "", &[]).as_deref(),
            Some("/home/me")
        );
        assert_eq!(
            chosen(folder, &listing, "a.gz", &gz).as_deref(),
            Some("/home/me")
        );
        assert_eq!(
            chosen(folder, &listing, "docs", &[]).as_deref(),
            Some("/home/me")
        );
    }

    #[test]
    fn a_leaf_is_the_last_name_or_the_root() {
        let mut listing = listing();
        assert_eq!(listing.leaf(), "me");
        listing.path = "/home/me/".into();
        assert_eq!(listing.leaf(), "me");
        listing.path = "/".into();
        assert_eq!(listing.leaf(), "/");
        listing.path = "C:\\".into();
        listing.separator = "\\".into();
        assert_eq!(listing.leaf(), "C:");
        listing.path = "C:\\Users".into();
        assert_eq!(listing.leaf(), "Users");
    }

    #[test]
    fn hidden_entries_show_inside_a_hidden_directory() {
        let mut listing = listing();
        let hidden = ListingEntry::new(".git", EntryKind::Directory);
        let open = FileBrowserMode::Open;
        assert!(!Filter::new(open, false, "").offers(&listing, &hidden));
        assert!(Filter::new(open, true, "").offers(&listing, &hidden));
        listing.path = "/home/me/.config/app".into();
        assert!(Filter::new(open, false, "").offers(&listing, &hidden));
        listing.path = "/home/me/./app".into();
        assert!(!Filter::new(open, false, "").offers(&listing, &hidden));
        listing.path = "C:\\Users\\.config".into();
        listing.separator = "\\".into();
        assert!(Filter::new(open, false, "").offers(&listing, &hidden));
    }

    fn segments(path: &str, separator: &str) -> Vec<(String, String)> {
        Listing::new(path, separator).segments()
    }

    fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn posix_segments_start_at_the_root() {
        assert_eq!(segments("/", "/"), pairs(&[("/", "/")]));
        assert_eq!(
            segments("/home/me", "/"),
            pairs(&[("/", "/"), ("home", "/home"), ("me", "/home/me")])
        );
        assert_eq!(
            segments("/home//me/", "/"),
            pairs(&[("/", "/"), ("home", "/home"), ("me", "/home/me")])
        );
    }

    #[test]
    fn windows_segments_start_at_the_drive() {
        assert_eq!(segments("C:\\", "\\"), pairs(&[("C:", "C:\\")]));
        assert_eq!(
            segments("C:\\Users\\me", "\\"),
            pairs(&[
                ("C:", "C:\\"),
                ("Users", "C:\\Users"),
                ("me", "C:\\Users\\me")
            ])
        );
        assert_eq!(
            segments("\\\\server\\share", "\\"),
            pairs(&[
                ("\\\\", "\\\\"),
                ("server", "\\\\server"),
                ("share", "\\\\server\\share")
            ])
        );
        assert_eq!(segments("", "/"), pairs(&[]));
        assert_eq!(segments("x", ""), pairs(&[("x", "x")]));
    }

    #[test]
    fn finding_ignores_case() {
        assert!(matches("", "Anything"));
        assert!(matches("doc", "My Documents"));
        assert!(matches("ä", "Äpple"));
        assert!(!matches("zip", "a.gz"));
    }

    #[test]
    fn listing_elsewhere_clears_the_find() {
        let mut state = State::default();
        let open = FileBrowserMode::Open;
        state.change(Action::Listed(open, listing()));
        state.change(Action::Find("doc".into()));
        state.change(Action::Listed(open, listing()));
        assert_eq!(state.find, "doc");
        let mut other = listing();
        other.path = "/home".into();
        state.change(Action::Editing(true));
        state.change(Action::Listed(open, other));
        assert_eq!(state.find, "");
        assert!(!state.editing);
    }

    #[test]
    fn leaving_the_typed_location_shows_the_listed_one() {
        let mut state = State::default();
        state.change(Action::Listed(FileBrowserMode::Open, listing()));
        state.change(Action::Editing(true));
        state.change(Action::Location("/tm".into()));
        assert!(state.editing);
        state.change(Action::Editing(false));
        assert_eq!(state.location, "/home/me");
    }

    #[test]
    fn an_unreadable_folder_is_listed_and_may_be_chosen() {
        let mut locked = listing();
        locked.path = "/home/me/locked".into();
        locked.entries.clear();
        locked.notice = Some("This folder cannot be read.".into());
        let folder = FileBrowserMode::Folder;
        let mut state = State::default();
        state.change(Action::Listed(folder, listing()));
        state.change(Action::Loading);
        state.change(Action::Listed(folder, locked.clone()));
        assert_eq!(state.location, "/home/me/locked");
        assert_eq!(state.error, None);
        assert!(!state.loading);
        assert_eq!(state.listing.as_deref(), Some(&locked));
        assert_eq!(
            chosen(folder, &locked, "", &[]).as_deref(),
            Some("/home/me/locked")
        );
    }

    #[test]
    fn a_failed_listing_keeps_the_previous_one() {
        let folder = FileBrowserMode::Folder;
        let mut state = State::default();
        state.change(Action::Listed(folder, listing()));
        state.change(Action::Loading);
        state.change(Action::Failed("Permission denied".into()));
        assert_eq!(state.location, "/home/me");
        assert_eq!(state.error.as_deref(), Some("Permission denied"));
        assert_eq!(
            state.listing.as_deref().map(|l| l.path.as_str()),
            Some("/home/me")
        );
    }

    #[test]
    fn sizes() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(3 * 1024 * 1024), "3.0 MB");
    }

    #[test]
    fn a_filter_lists_what_it_finds_and_nothing_under_a_notice() {
        let mut listing = listing();
        let names = |filter: Filter, listing: &Listing| {
            let names = filter.entries(listing).map(|e| e.name.clone());
            names.collect::<Vec<_>>()
        };
        let open = FileBrowserMode::Open;
        let all = ["docs", "a.gz", "b.txt", "sock"];
        assert_eq!(names(Filter::new(open, false, ""), &listing), all);
        assert_eq!(
            names(Filter::new(open, false, " B.T "), &listing),
            ["b.txt"]
        );
        let folder = Filter::new(FileBrowserMode::Folder, false, "");
        assert_eq!(names(folder, &listing), ["docs"]);
        listing.notice = Some("Locked".into());
        assert!(names(Filter::new(open, false, ""), &listing).is_empty());
    }

    #[test]
    fn the_note_says_why_nothing_is_listed() {
        let mut listing = listing();
        let note = |mode, find, listing: Option<&Listing>, loading| {
            let note = Filter::new(mode, false, find).note(listing, loading);
            note.map(|note| match note {
                Note::Notice(notice) => notice,
                Note::Words(id) => id.en().render(&Args::new()),
            })
        };
        let (open, folder) = (FileBrowserMode::Open, FileBrowserMode::Folder);
        assert_eq!(note(open, "", None, false), None);
        assert_eq!(note(open, "", None, true).as_deref(), Some("Loading"));
        assert_eq!(note(open, "", Some(&listing), true), None);
        let none = note(open, "zip", Some(&listing), false);
        assert_eq!(none.as_deref(), Some("No matches"));
        listing.entries.remove(0);
        let none = note(folder, "", Some(&listing), false);
        assert_eq!(none.as_deref(), Some("No folders here"));
        listing.entries.clear();
        let none = note(open, "zip", Some(&listing), false);
        assert_eq!(none.as_deref(), Some("Nothing here"));
        listing.notice = Some("Locked".into());
        let none = note(open, "", Some(&listing), false);
        assert_eq!(none.as_deref(), Some("Locked"));
    }

    #[test]
    fn the_current_place_is_the_listed_one() {
        let mut listing = listing().places(vec![Place::new(PlaceKind::Root, "/")]);
        assert_eq!(current_place(&listing), None);
        listing.path = "/".into();
        assert_eq!(current_place(&listing), Some("/"));
    }
}
