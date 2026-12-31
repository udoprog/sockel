//! FileBrowser: a dialog choosing a path on a machine the browser cannot
//! see, to open, to save to or a folder (`style/_file-browser.scss`).
//!
//! It knows nothing of how directories are listed: the owner answers each
//! [`ListRequest`] through `list`.

use std::rc::Rc;

use crate::l10n::Say;
use crate::l10n::args;
use crate::l10n::id;
use crate::l10n::use_translator;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

use crate::placement::focus_lost;
use crate::{
    Button, ButtonSize, ButtonVariant, Cluster, Confirm, Dialog, DialogSize, Field, Gap, Glyph,
    Icon, NavItem, NavList, Notice, PickRow, RowList, SearchField, Stack, TextInput, Tone, class,
    field_describedby,
};

/// Whether a [`FileBrowser`] chooses a file to open, a path to save to or a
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EntryKind {
    Directory,
    File,
    /// Neither, such as a socket: listed, never chosen.
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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
    fn glyph(self) -> Option<Glyph> {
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
}

/// A place offered in the side rail, in the order given.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Place {
    pub kind: PlaceKind,
    pub path: String,
    /// Its label, else the kind's.
    pub label: Option<String>,
    /// Its mark, else the kind's.
    pub icon: Option<Html>,
}

impl Place {
    pub fn new(kind: PlaceKind, path: impl Into<String>) -> Self {
        Self {
            kind,
            path: path.into(),
            label: None,
            icon: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: Html) -> Self {
        self.icon = Some(icon);
        self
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

    fn join(&self, name: &str) -> String {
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
    fn segments(&self) -> Vec<(String, String)> {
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
    fn leaf(&self) -> &str {
        let trimmed = self.path.trim_end_matches(self.separator.as_str());

        match trimmed.rsplit_once(self.separator.as_str()) {
            Some((_, leaf)) if !leaf.is_empty() => leaf,
            _ if trimmed.is_empty() => &self.path,
            _ => trimmed,
        }
    }
}

/// Asks the owner to list `path`: a directory, or a file to list the
/// directory of; empty for the user's home. With `nearest`, a missing path
/// lists its closest existing ancestor instead of failing. A newer request
/// replaces an older one, whose answer is then ignored.
#[non_exhaustive]
pub struct ListRequest {
    pub path: String,
    pub nearest: bool,
    pub reply: Callback<Result<Listing, String>>,
}

impl ListRequest {
    /// A request to list `path`, answered through `reply`. For testing a
    /// listing function.
    pub fn new(
        path: impl Into<String>,
        nearest: bool,
        reply: Callback<Result<Listing, String>>,
    ) -> Self {
        Self {
            path: path.into(),
            nearest,
            reply,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct FileBrowserProps {
    pub open: bool,
    #[prop_or_default]
    pub mode: FileBrowserMode,
    pub title: AttrValue,
    /// Where it opens: a file or a directory, empty for the user's home.
    #[prop_or_default]
    pub path: AttrValue,
    /// The name suffixes a chosen file must have (`.gz`); any when empty.
    #[prop_or_default]
    pub extensions: Vec<AttrValue>,
    pub list: Callback<ListRequest>,
    /// The chosen path.
    pub on_choose: Callback<String>,
    pub on_dismiss: Callback<()>,
    /// A directory's mark, else a built-in folder.
    #[prop_or_default]
    pub folder_icon: Option<Html>,
    /// A file's mark, else a built-in page.
    #[prop_or_default]
    pub file_icon: Option<Html>,
    /// Its dialog's `data-testid`, and the stem of its parts':
    /// `<testid>-row` on each row, `<testid>-place` on each place,
    /// `<testid>-segment` on each path segment, `<testid>-choose` and
    /// `<testid>-cancel` on its buttons.
    #[prop_or_default]
    pub testid: Option<AttrValue>,
}

/// The test id of a [`FileBrowser`]'s `part`, if it has one.
fn part_testid(testid: Option<&AttrValue>, part: &str) -> Option<AttrValue> {
    testid.map(|testid| AttrValue::from(format!("{testid}-{part}")))
}

#[derive(Clone, Default, PartialEq)]
struct State {
    listing: Option<Rc<Listing>>,
    error: Option<String>,
    loading: bool,
    /// The editable location, the listed path unless being typed.
    location: String,
    /// The chosen name in the listed directory.
    name: String,
    /// The location is being typed instead of shown as segments.
    editing: bool,
    /// What the listed entries are narrowed to.
    find: String,
}

enum Action {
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

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut state = (*self).clone();

        match action {
            Action::Reset => return Rc::new(State::default()),
            Action::Loading => {
                state.loading = true;
                state.error = None;
            }
            Action::Listed(mode, listing) => {
                // Saving keeps a typed name while browsing to where it goes.
                if mode == FileBrowserMode::Open || listing.file.is_some() {
                    state.name = listing.file.clone().unwrap_or_default();
                }

                if state
                    .listing
                    .as_ref()
                    .is_none_or(|l| l.path != listing.path)
                {
                    state.find.clear();
                }

                state.location = listing.path.clone();
                state.editing = false;
                state.listing = Some(Rc::new(listing));
                state.loading = false;
                state.error = None;
            }
            Action::Failed(error) => {
                state.loading = false;
                state.error = Some(error);
            }
            Action::Location(location) => state.location = location,
            Action::Name(name) => state.name = name,
            Action::Editing(editing) => {
                state.editing = editing;

                if !editing && let Some(listing) = &state.listing {
                    state.location = listing.path.clone();
                }
            }
            Action::Find(find) => state.find = find,
        }

        Rc::new(state)
    }
}

/// Whether `name` holds `needle`, already lowercase, ignoring case.
fn matches(needle: &str, name: &str) -> bool {
    needle.is_empty() || name.to_lowercase().contains(needle)
}

fn accepts(extensions: &[AttrValue], name: &str) -> bool {
    extensions.is_empty() || extensions.iter().any(|e| name.ends_with(&**e))
}

/// The path `name` in `listing` chooses, if it may be chosen.
fn chosen(
    mode: FileBrowserMode,
    listing: &Listing,
    name: &str,
    extensions: &[AttrValue],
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
enum Choice {
    Choose(String),
    /// Saving over the existing file `name`, once confirmed.
    Replace {
        path: String,
        name: String,
    },
}

fn choice(
    mode: FileBrowserMode,
    listing: &Listing,
    name: &str,
    extensions: &[AttrValue],
) -> Option<Choice> {
    let path = chosen(mode, listing, name, extensions)?;

    match replaced(mode, listing, name, extensions) {
        Some(name) => Some(Choice::Replace { path, name }),
        None => Some(Choice::Choose(path)),
    }
}

/// The existing file saving as `name` replaces.
fn replaced(
    mode: FileBrowserMode,
    listing: &Listing,
    name: &str,
    extensions: &[AttrValue],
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
fn save_name(listing: &Listing, name: &str, extensions: &[AttrValue]) -> Option<String> {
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

/// Whether `entry` of `listing` is listed.
fn shown(
    mode: FileBrowserMode,
    listing: &Listing,
    entry: &ListingEntry,
    show_hidden: bool,
) -> bool {
    (show_hidden || !entry.name.starts_with('.') || listing.within_hidden())
        && (mode != FileBrowserMode::Folder || entry.kind == EntryKind::Directory)
}

/// Where the keyboard goes once the next listing is shown: into the rows
/// `rows`, onto the one named `name` or else the first.
struct Landing {
    rows: Element,
    name: Option<String>,
}

/// A file browser's loading or empty note's classes.
pub fn file_browser_note() -> Classes {
    classes!(class::FILE_BROWSER_NOTE)
}

/// A file browser's body: its places rail beside the rest.
pub fn file_browser_body() -> Classes {
    classes!(class::FILE_BROWSER_BODY)
}

/// A dialog browsing directories the owner lists, to choose a file to open,
/// a path to save to or, in [`FileBrowserMode::Folder`], the listed
/// directory: a rail of places, an editable location, the directory's
/// entries (hidden ones on request) and, saving, a name that warns when it
/// replaces a file and asks before replacing it.
#[function_component]
pub fn FileBrowser(props: &FileBrowserProps) -> Html {
    let phrases = use_translator();
    let state = use_reducer(State::default);
    let location_ref = use_node_ref();
    let segments_ref = use_node_ref();
    let edit_ref = use_node_ref();
    let was_editing = use_mut_ref(|| false);
    let latest = use_mut_ref(|| 0u32);
    let landing = use_mut_ref(|| None::<Landing>);
    let rows_ref = use_node_ref();
    let show_hidden = use_state_eq(|| false);
    let replacing = use_state_eq(|| None::<(String, String)>);
    let mode = props.mode;

    let navigate = {
        let dispatcher = state.dispatcher();
        let latest = latest.clone();
        let list = props.list.clone();

        Callback::from(move |(path, nearest): (String, bool)| {
            let serial = {
                let mut latest = latest.borrow_mut();
                *latest = latest.wrapping_add(1);
                *latest
            };

            dispatcher.dispatch(Action::Loading);

            let dispatcher = dispatcher.clone();
            let latest = latest.clone();

            let reply = Callback::from(move |result: Result<Listing, String>| {
                if *latest.borrow() != serial {
                    return;
                }

                dispatcher.dispatch(match result {
                    Ok(listing) => Action::Listed(mode, listing),
                    Err(error) => Action::Failed(error),
                });
            });

            list.emit(ListRequest {
                path,
                nearest,
                reply,
            });
        })
    };

    {
        let navigate = navigate.clone();
        let dispatcher = state.dispatcher();
        let latest = latest.clone();
        let path = props.path.to_string();
        let replacing = replacing.clone();

        use_effect_with(props.open, move |&open| {
            replacing.set(None);

            if open {
                dispatcher.dispatch(Action::Reset);
                navigate.emit((path, true));
            } else {
                let mut latest = latest.borrow_mut();
                *latest = latest.wrapping_add(1);
            }
        });
    }

    {
        let landing = landing.clone();

        use_effect_with(
            (state.listing.clone(), state.error.clone(), *show_hidden),
            move |(listing, error, show_hidden)| {
                let Some(listing) = listing else {
                    return;
                };

                if error.is_some() {
                    landing.borrow_mut().take();
                    return;
                }

                let Some(Landing { rows, name }) = landing.borrow_mut().take() else {
                    return;
                };

                let index = name
                    .and_then(|name| {
                        listing
                            .entries
                            .iter()
                            .filter(|e| shown(mode, listing, e, *show_hidden))
                            .position(|e| e.name == name)
                    })
                    .unwrap_or(0);

                let row = u32::try_from(index)
                    .ok()
                    .and_then(|index| rows.children().item(index))
                    .and_then(|row| row.dyn_into::<HtmlElement>().ok());

                if let Some(row) = row {
                    let _ = row.focus();
                }
            },
        );
    }

    let listing = state.listing.clone();
    let needle = state.find.trim().to_lowercase();

    let set_name = {
        let dispatcher = state.dispatcher();
        Callback::from(move |name: String| dispatcher.dispatch(Action::Name(name)))
    };

    // Replacing an existing file asks first.
    let decide = {
        let on_choose = props.on_choose.clone();
        let replacing = replacing.clone();

        Callback::from(move |choice: Choice| match choice {
            Choice::Choose(path) => on_choose.emit(path),
            Choice::Replace { path, name } => replacing.set(Some((path, name))),
        })
    };

    let choice = listing
        .as_ref()
        .and_then(|listing| choice(mode, listing, &state.name, &props.extensions));

    let chosen = choice.as_ref().map(|choice| match choice {
        Choice::Choose(path) | Choice::Replace { path, .. } => path.clone(),
    });

    let current = state.name.trim();

    let replaces = listing
        .as_ref()
        .is_some_and(|listing| replaced(mode, listing, current, &props.extensions).is_some());

    let row_testid = part_testid(props.testid.as_ref(), "row");

    let rows = listing
        .as_ref()
        .filter(|listing| listing.notice.is_none())
        .map(|listing| {
            listing
                .entries
                .iter()
                .filter(|e| shown(mode, listing, e, *show_hidden) && matches(&needle, &e.name))
                .map(|entry| {
                    let path = listing.join(&entry.name);
                    let is_dir = entry.kind == EntryKind::Directory;

                    let onclick = {
                        let navigate = navigate.clone();
                        let set_name = set_name.clone();
                        let name = entry.name.clone();
                        let (landing, rows_ref) = (landing.clone(), rows_ref.clone());

                        Callback::from(move |e: MouseEvent| {
                            if is_dir {
                                // The second click of a double-click may
                                // meet a row of the directory just opened.
                                if e.detail() > 1 {
                                    return;
                                }
                                *landing.borrow_mut() = rows_ref
                                    .cast::<Element>()
                                    .and_then(|r| r.first_element_child())
                                    .map(|rows| Landing { rows, name: None });
                                navigate.emit((path.clone(), false));
                            } else {
                                set_name.emit(name.clone());
                            }
                        })
                    };

                    // Double-click or Enter on a file chooses it, asking before replacing it.
                    let pick = (!is_dir && mode != FileBrowserMode::Folder).then(|| {
                        let set_name = set_name.clone();
                        let decide = decide.clone();
                        let choice = self::choice(mode, listing, &entry.name, &props.extensions);
                        let name = entry.name.clone();

                        Callback::from(move |()| {
                            set_name.emit(name.clone());

                            if let Some(choice) = &choice {
                                decide.emit(choice.clone());
                            }
                        })
                    });

                    let ondblclick = pick.clone().map(|pick| pick.reform(|_: MouseEvent| ()));

                    let onkeydown = pick.map(|pick| {
                        Callback::from(move |e: KeyboardEvent| {
                            if e.key() == "Enter" {
                                e.prevent_default();
                                pick.emit(());
                            }
                        })
                    });

                    let disabled = match entry.kind {
                        EntryKind::Directory => false,
                        EntryKind::File => !accepts(&props.extensions, &entry.name),
                        EntryKind::Other => true,
                    };

                    let detail = entry.size.map(|size| html!({ format_size(size) }));

                    let mark = if is_dir {
                        props.folder_icon.clone().unwrap_or_else(folder_icon)
                    } else {
                        props.file_icon.clone().unwrap_or_else(file_icon)
                    };

                    html! {
                        <PickRow key={entry.name.clone()} name={html!({ entry.name.clone() })}
                            {detail} {mark} current={!is_dir && entry.name == current}
                            {disabled} {onclick} {ondblclick} {onkeydown}
                            testid={row_testid.clone()} />
                    }
                })
                .collect::<Html>()
        })
        .unwrap_or_default();

    let note = if listing.is_none() && state.loading {
        Some(phrases.say(id!("sockel-file-browser-loading")))
    } else if let Some(notice) = listing.as_ref().and_then(|l| l.notice.clone()) {
        Some(notice.into())
    } else if listing
        .as_ref()
        .is_some_and(|l| !l.entries.iter().any(|e| shown(mode, l, e, *show_hidden)))
    {
        Some(if mode == FileBrowserMode::Folder {
            phrases.say(id!("sockel-file-browser-no-folders"))
        } else {
            phrases.say(id!("sockel-file-browser-empty"))
        })
    } else if listing.as_ref().is_some_and(|l| {
        !l.entries
            .iter()
            .any(|e| shown(mode, l, e, *show_hidden) && matches(&needle, &e.name))
    }) {
        Some(phrases.say(id!("sockel-file-browser-no-matches")))
    } else {
        None
    };

    let places = listing
        .as_ref()
        .filter(|listing| !listing.places.is_empty())
        .map(|listing| {
            let items = listing
                .places
                .iter()
                .map(|place| {
                    let label = match (&place.label, place.kind) {
                        (Some(label), _) => label.as_str().into(),
                        (None, PlaceKind::Home) => phrases.say(id!("sockel-file-browser-home")),
                        (None, PlaceKind::Desktop) => phrases.say(id!("sockel-file-browser-desktop")),
                        (None, PlaceKind::Documents) => {
                            phrases.say(id!("sockel-file-browser-documents"))
                        }
                        (None, PlaceKind::Downloads) => {
                            phrases.say(id!("sockel-file-browser-downloads"))
                        }
                        (None, PlaceKind::Music) => phrases.say(id!("sockel-file-browser-music")),
                        (None, PlaceKind::Pictures) => phrases.say(id!("sockel-file-browser-pictures")),
                        (None, PlaceKind::Videos) => phrases.say(id!("sockel-file-browser-videos")),
                        (None, PlaceKind::Root | PlaceKind::Other) => place.path.as_str().into(),
                    };

                    let icon = match (&place.icon, place.kind.glyph()) {
                        (Some(icon), _) => icon.clone(),
                        (None, Some(glyph)) => html!(<Icon {glyph} />),
                        (None, None) => props.folder_icon.clone().unwrap_or_else(folder_icon),
                    };

                    let item = NavItem::new(place.path.clone(), label).icon(icon);

                    match part_testid(props.testid.as_ref(), "place") {
                        Some(testid) => item.testid(testid),
                        None => item,
                    }
                })
                .collect::<Vec<_>>();

            let value = listing
                .places
                .iter()
                .any(|place| place.path == listing.path)
                .then(|| AttrValue::from(listing.path.clone()));

            let on_select = navigate.reform(|path: AttrValue| (path.to_string(), false));
            let label = phrases.say(id!("sockel-file-browser-places-title"));

            html! {
                <Stack gap={Gap::Snug} class={class::FILE_BROWSER_PLACES}>
                    <p class={class::FILE_BROWSER_PLACES_LABEL} aria-hidden="true">{ label.clone() }</p>
                    <NavList {items} {value} {on_select} {label} fold={true} />
                </Stack>
            }
        });

    let up = {
        let parent = listing.as_ref().and_then(|l| l.parent.clone());
        let disabled = parent.is_none();
        let navigate = navigate.clone();
        let onclick = Callback::from(move |_: MouseEvent| {
            if let Some(parent) = &parent {
                navigate.emit((parent.clone(), false));
            }
        });
        let label = phrases.say(id!("sockel-file-browser-up"));

        html! {
            <Button size={ButtonSize::Small} variant={ButtonVariant::Quiet}
                icon={html!(<Icon glyph={Glyph::ChevronUp} />)}
                label={label.clone()} tip={label} {disabled} {onclick} />
        }
    };

    let hidden = {
        let show_hidden = show_hidden.clone();
        let glyph = if *show_hidden {
            Glyph::Eye
        } else {
            Glyph::EyeOff
        };
        let label = if mode == FileBrowserMode::Folder {
            phrases.say(id!("sockel-file-browser-hidden-folders"))
        } else {
            phrases.say(id!("sockel-file-browser-hidden"))
        };

        html! {
            <Button size={ButtonSize::Small} variant={ButtonVariant::Quiet}
                icon={html!(<Icon {glyph} />)} pressed={Some(*show_hidden)}
                label={label.clone()} tip={label}
                onclick={Callback::from(move |_: MouseEvent| show_hidden.set(!*show_hidden))} />
        }
    };

    let on_location = {
        let dispatcher = state.dispatcher();
        Callback::from(move |location: String| dispatcher.dispatch(Action::Location(location)))
    };

    let on_location_key = {
        let navigate = navigate.clone();
        let dispatcher = state.dispatcher();
        let location = state.location.clone();

        Callback::from(move |e: KeyboardEvent| match e.key().as_str() {
            // An input method's own keys.
            _ if e.is_composing() => {}
            "Enter" => {
                e.prevent_default();
                navigate.emit((location.clone(), false));
                dispatcher.dispatch(Action::Editing(false));
            }
            "Escape" => {
                e.prevent_default();
                e.stop_propagation();
                dispatcher.dispatch(Action::Editing(false));
            }
            _ => {}
        })
    };

    let edit = {
        let dispatcher = state.dispatcher();
        Callback::from(move |()| dispatcher.dispatch(Action::Editing(true)))
    };

    {
        let location_ref = location_ref.clone();
        let edit_ref = edit_ref.clone();
        let was_editing = was_editing.clone();

        use_effect_with(state.editing, move |&editing| {
            if editing {
                if let Some(input) = location_ref.cast::<web_sys::HtmlInputElement>() {
                    _ = input.focus();
                    input.select();
                }
            } else if *was_editing.borrow()
                && focus_lost()
                && let Some(button) = edit_ref.cast::<web_sys::HtmlElement>()
            {
                _ = button.focus();
            }

            *was_editing.borrow_mut() = editing;
        });
    }

    {
        let segments_ref = segments_ref.clone();
        let path = listing.as_ref().map(|l| l.path.clone());

        use_effect_with((path, state.editing), move |_| {
            if let Some(nav) = segments_ref.cast::<web_sys::Element>() {
                nav.set_scroll_left(nav.scroll_width());
            }
        });
    }

    let location = if state.editing {
        let stop_editing = {
            let dispatcher = state.dispatcher();
            Callback::from(move |_: FocusEvent| dispatcher.dispatch(Action::Editing(false)))
        };

        html! {
            <TextInput value={state.location.clone()} on_input={on_location}
                onkeydown={on_location_key}
                onblur={stop_editing}
                label={phrases.say(id!("sockel-file-browser-location"))}
                enterkeyhint="go" spellcheck={false} busy={state.loading}
                class={classes!(class::GROW, class::BASIS_LG)} node_ref={location_ref.clone()} />
        }
    } else {
        let segments = listing.as_ref().map(|l| l.segments()).unwrap_or_default();
        let last = segments.len().checked_sub(1);
        let testid = part_testid(props.testid.as_ref(), "segment");

        let segments = segments
            .into_iter()
            .enumerate()
            .map(|(i, (label, path))| {
                let current = Some(i) == last;
                let onclick = navigate.reform(move |_: MouseEvent| (path.clone(), false));

                html! {
                    <li class={class::FILE_BROWSER_SEGMENT}>
                        if i > 0 {
                            <Icon glyph={Glyph::ChevronRight} />
                        }
                        <Button size={ButtonSize::Small} variant={ButtonVariant::Quiet}
                            current={current.then(|| AttrValue::from("location"))}
                            testid={testid.clone()} {onclick}>{ label }</Button>
                    </li>
                }
            })
            .collect::<Html>();

        let label = phrases.say(id!("sockel-file-browser-edit"));

        html! {
            <div class={classes!(class::GROW, class::BASIS_LG, class::FILE_BROWSER_PATH)} aria-busy={state.loading.then_some("true")}>
                <nav class={class::FILE_BROWSER_SEGMENTS} ref={segments_ref.clone()}
                    aria-label={phrases.say(id!("sockel-file-browser-path"))}>
                    <ol class={classes!(class::PLAIN_LIST, class::FILE_BROWSER_SEGMENT_LIST)}>
                        { segments }
                    </ol>
                </nav>
                <span class={class::FILE_BROWSER_PATH_SPACE} onclick={edit.reform(|_: MouseEvent| ())}
                    aria-hidden="true" />
                <Button size={ButtonSize::Small} variant={ButtonVariant::Quiet}
                    icon={html!(<Icon glyph={Glyph::Pencil} />)} label={label.clone()}
                    tip={phrases.say(id!("sockel-file-browser-edit-tip"))} node_ref={edit_ref.clone()}
                    onclick={edit.reform(|_: MouseEvent| ())} />
            </div>
        }
    };

    let find = {
        let dispatcher = state.dispatcher();
        let empty = state.find.is_empty();
        let label = if mode == FileBrowserMode::Folder {
            phrases.say(id!("sockel-file-browser-find-folders"))
        } else {
            phrases.say(id!("sockel-file-browser-find"))
        };

        // Escape clears the text, never the dialog too.
        let onkeydown = Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Escape" && !empty {
                e.stop_propagation();
            }
        });

        html! {
            <SearchField value={state.find.clone()} {label} {onkeydown}
                on_input={Callback::from(move |find: String| dispatcher.dispatch(Action::Find(find)))}
                class={classes!(class::GROW, class::BASIS_SM)} />
        }
    };

    let on_dialog_key = {
        let edit = edit.clone();

        Callback::from(move |e: KeyboardEvent| {
            if (e.ctrl_key() || e.meta_key()) && !e.alt_key() && e.key().eq_ignore_ascii_case("l") {
                e.prevent_default();
                edit.emit(());
            }
        })
    };

    // ArrowRight opens a focused directory row and ArrowLeft lists the
    // parent, landing back on the row of the directory left.
    let on_rows_key = {
        let navigate = navigate.clone();
        let landing = landing.clone();
        let listing = listing.clone();
        let show_hidden = *show_hidden;
        let needle = needle.clone();
        let rows_ref = rows_ref.clone();

        Callback::from(move |e: KeyboardEvent| {
            if e.alt_key() || e.ctrl_key() || e.meta_key() || e.shift_key() {
                return;
            }

            let Some(listing) = &listing else {
                return;
            };

            let Some(row) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                return;
            };

            let Some(rows) = row.parent_element() else {
                return;
            };

            let wrapper = rows_ref.cast::<Element>();

            if wrapper.is_none() || rows.parent_element() != wrapper {
                return;
            }

            let to = match e.key().as_str() {
                "ArrowRight" => {
                    let children = rows.children();
                    let index = (0..children.length())
                        .position(|i| children.item(i).as_ref() == Some(&row));

                    let entry = index.and_then(|index| {
                        listing
                            .entries
                            .iter()
                            .filter(|e| {
                                shown(mode, listing, e, show_hidden) && matches(&needle, &e.name)
                            })
                            .nth(index)
                    });

                    match entry {
                        Some(entry) if entry.kind == EntryKind::Directory => {
                            Some((listing.join(&entry.name), None))
                        }
                        _ => None,
                    }
                }
                "ArrowLeft" => listing
                    .parent
                    .clone()
                    .map(|parent| (parent, Some(listing.leaf().to_owned()))),
                _ => None,
            };

            if let Some((path, name)) = to {
                e.prevent_default();
                *landing.borrow_mut() = Some(Landing { rows, name });
                navigate.emit((path, false));
            }
        })
    };

    let error = state.error.clone().map(|error| {
        html! {
            <Notice tone={Tone::Danger}>{ error }</Notice>
        }
    });

    let name_field = (mode == FileBrowserMode::Save).then(|| {
        const ID: &str = "sockel-file-browser-name";
        let hint = replaces.then(|| html!({ phrases.say(id!("sockel-file-browser-replaces")) }));
        let describedby = field_describedby(ID, hint.is_some(), false);

        html! {
            <Field id={ID} label={html!({ phrases.say(id!("sockel-file-browser-name")) })} {hint}>
                <TextInput id={ID} value={state.name.clone()} on_input={set_name.clone()}
                    {describedby} />
            </Field>
        }
    });

    let choose = {
        let decide = decide.clone();
        let choice = choice.clone();

        Callback::from(move |_: MouseEvent| {
            if let Some(choice) = &choice {
                decide.emit(choice.clone());
            }
        })
    };

    let confirm = {
        let (path, name) = (*replacing).clone().unzip();
        let name = name.unwrap_or_default();
        let folder = listing.as_ref().map(|l| l.path.clone()).unwrap_or_default();
        let title: AttrValue = phrases
            .say_with(
                id!("sockel-file-browser-replace-title"),
                &args([("name", name.as_str())]),
            )
            .into();
        let explanation: AttrValue = phrases
            .say_with(
                id!("sockel-file-browser-replace-text"),
                &args([("name", name.as_str()), ("folder", folder.as_str())]),
            )
            .into();

        let on_accept = {
            let on_choose = props.on_choose.clone();
            let replacing = replacing.clone();

            Callback::from(move |()| {
                replacing.set(None);

                if let Some(path) = &path {
                    on_choose.emit(path.clone());
                }
            })
        };

        let on_cancel = {
            let replacing = replacing.clone();
            Callback::from(move |()| replacing.set(None))
        };

        html! {
            <Confirm open={props.open && replacing.is_some()} {title} {explanation}
                accept={phrases.say(id!("sockel-file-browser-replace"))} {on_accept} {on_cancel} />
        }
    };

    let choose_label = match mode {
        FileBrowserMode::Open => phrases.say(id!("sockel-file-browser-open")),
        FileBrowserMode::Save => phrases.say(id!("sockel-file-browser-save")),
        FileBrowserMode::Folder => match &listing {
            Some(listing) => phrases
                .say_with(
                    id!("sockel-file-browser-choose"),
                    &args([("name", listing.leaf())]),
                )
                .into(),
            None => phrases.say(id!("sockel-file-browser-choose-none")),
        },
    };

    let actions = html! {
        <>
            <Button onclick={props.on_dismiss.reform(|_| ())}
                testid={part_testid(props.testid.as_ref(), "cancel")}>
                { phrases.say(id!("sockel-file-browser-cancel")) }
            </Button>
            <Button variant={ButtonVariant::Primary} disabled={chosen.is_none()}
                title={chosen.clone()} onclick={choose}
                testid={part_testid(props.testid.as_ref(), "choose")}>{ choose_label }</Button>
        </>
    };

    let head_actions = html! { <>{ up }{ hidden }</> };

    html! {
        <>
        <Dialog open={props.open} on_dismiss={props.on_dismiss.reform(|_| ())}
            title={props.title.clone()} size={DialogSize::WideTall} {head_actions} {actions}
            onkeydown={on_dialog_key} testid={props.testid.clone()}>
            <div class={file_browser_body()}>
                { places }
                <Stack class={class::GROW}>
                    <Cluster>{ location }{ find }</Cluster>
                    { error }
                    if let Some(note) = note {
                        <p class={file_browser_note()}>{ note }</p>
                    }
                    <div ref={rows_ref} onkeydown={on_rows_key}>
                        <RowList tag="div" divided={true} boxed={true}>{ rows }</RowList>
                    </div>
                    { name_field }
                </Stack>
            </div>
        </Dialog>
        { confirm }
        </>
    }
}

/// `size` bytes, in binary units past 1023.
fn format_size(size: u64) -> String {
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

fn folder_icon() -> Html {
    glyph(html! {
        <path d="M1.5 4.5a1 1 0 0 1 1-1h3.5l1.5 1.5h6a1 1 0 0 1 1 1v6.5a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1z" />
    })
}

fn file_icon() -> Html {
    glyph(html! {
        <><path d="M4 1.5h5l3.5 3.5v9a.5.5 0 0 1-.5.5H4a.5.5 0 0 1-.5-.5V2a.5.5 0 0 1 .5-.5z" /><path d="M9 1.5V5h3.5" /></>
    })
}

fn glyph(paths: Html) -> Html {
    html! {
        <span class={class::GLYPH} aria-hidden="true">
            <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"
                stroke-linecap="round" stroke-linejoin="round" focusable="false">
                { paths }
            </svg>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing() -> Listing {
        let entry = |name: &str, kind| ListingEntry::new(name, kind);

        Listing::new("/home/me", "/").parent("/home").entries(vec![
            entry("docs", EntryKind::Directory),
            entry("a.gz", EntryKind::File),
            entry("b.txt", EntryKind::File),
            entry("sock", EntryKind::Other),
        ])
    }

    fn render(mode: FileBrowserMode) -> String {
        render_with(mode, None)
    }

    fn render_with(mode: FileBrowserMode, testid: Option<&str>) -> String {
        let props = FileBrowserProps {
            open: true,
            mode,
            title: "Choose".into(),
            path: AttrValue::default(),
            extensions: Vec::new(),
            list: Callback::noop(),
            on_choose: Callback::noop(),
            on_dismiss: Callback::noop(),
            folder_icon: None,
            file_icon: None,
            testid: testid.map(AttrValue::from),
        };

        futures::executor::block_on(
            yew::LocalServerRenderer::<FileBrowser>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    #[test]
    fn the_note_is_a_class() {
        let names: Vec<_> = file_browser_note()
            .into_iter()
            .map(|c| c.to_string())
            .collect();
        assert_eq!(names, [class::FILE_BROWSER_NOTE]);
    }

    #[test]
    fn the_body_is_a_class() {
        let names: Vec<_> = file_browser_body()
            .into_iter()
            .map(|c| c.to_string())
            .collect();
        assert_eq!(names, [class::FILE_BROWSER_BODY]);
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
    fn it_is_a_wide_tall_dialog_with_rows() {
        let html = render(FileBrowserMode::Open);
        assert!(html.contains(class::DIALOG), "{html}");
        assert!(html.contains(class::ROW_LIST), "{html}");
        assert!(html.contains("Open"), "{html}");
        assert!(!html.contains("sockel-file-browser-name"), "{html}");
    }

    #[test]
    fn saving_asks_for_a_name() {
        let html = render(FileBrowserMode::Save);
        assert!(html.contains("id=\"sockel-file-browser-name\""), "{html}");
        assert!(html.contains("File name"), "{html}");
    }

    #[test]
    fn opening_chooses_an_accepted_file_only() {
        let listing = listing();
        let gz = [AttrValue::from(".gz")];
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
        let exts = [AttrValue::from(".ptscan.json"), AttrValue::from(".gz")];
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
        let gz = [AttrValue::from(".gz")];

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
        let gz = [AttrValue::from(".gz")];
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
        let gz = [AttrValue::from(".gz")];
        let name = save_name(&listing, "a", &gz);
        assert_eq!(name.as_deref(), Some("a.gz"));
        assert!(listing.find("a.gz").is_some());
    }

    #[test]
    fn an_app_place_has_its_own_label_and_mark() {
        let place = Place::new(PlaceKind::Other, "/data")
            .label("App data")
            .icon(html!(<b>{ "*" }</b>));
        assert_eq!(place.label.as_deref(), Some("App data"));
        assert!(place.icon.is_some());
        assert_eq!(PlaceKind::Other.glyph(), None);
    }

    #[test]
    fn a_folder_is_the_listed_directory() {
        let listing = listing();
        let folder = FileBrowserMode::Folder;
        let gz = [AttrValue::from(".gz")];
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
    fn choosing_a_folder_asks_for_no_name() {
        let html = render(FileBrowserMode::Folder);
        assert!(html.contains("Choose"), "{html}");
        assert!(!html.contains("sockel-file-browser-name"), "{html}");
    }

    #[test]
    fn hidden_entries_show_inside_a_hidden_directory() {
        let mut listing = listing();
        let hidden = ListingEntry::new(".git", EntryKind::Directory);
        let open = FileBrowserMode::Open;
        assert!(!shown(open, &listing, &hidden, false));
        assert!(shown(open, &listing, &hidden, true));
        listing.path = "/home/me/.config/app".into();
        assert!(shown(open, &listing, &hidden, false));
        listing.path = "/home/me/./app".into();
        assert!(!shown(open, &listing, &hidden, false));
        listing.path = "C:\\Users\\.config".into();
        listing.separator = "\\".into();
        assert!(shown(open, &listing, &hidden, false));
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
    fn find_names_what_it_finds() {
        assert!(render(FileBrowserMode::Open).contains("Find in folder"));
        assert!(render(FileBrowserMode::Folder).contains("Find folders"));
    }

    #[test]
    fn listing_elsewhere_clears_the_find() {
        let state = Rc::new(State::default());
        let open = FileBrowserMode::Open;
        let state = state.reduce(Action::Listed(open, listing()));
        let state = state.reduce(Action::Find("doc".into()));
        let state = state.reduce(Action::Listed(open, listing()));
        assert_eq!(state.find, "doc");
        let mut other = listing();
        other.path = "/home".into();
        let state = state.reduce(Action::Editing(true));
        let state = state.reduce(Action::Listed(open, other));
        assert_eq!(state.find, "");
        assert!(!state.editing);
    }

    #[test]
    fn leaving_the_typed_location_shows_the_listed_one() {
        let state = Rc::new(State::default());
        let state = state.reduce(Action::Listed(FileBrowserMode::Open, listing()));
        let state = state.reduce(Action::Editing(true));
        let state = state.reduce(Action::Location("/tm".into()));
        assert!(state.editing);
        let state = state.reduce(Action::Editing(false));
        assert_eq!(state.location, "/home/me");
    }

    #[test]
    fn an_unreadable_folder_is_listed_and_may_be_chosen() {
        let mut locked = listing();
        locked.path = "/home/me/locked".into();
        locked.entries.clear();
        locked.notice = Some("This folder cannot be read.".into());
        let folder = FileBrowserMode::Folder;
        let state = Rc::new(State::default()).reduce(Action::Listed(folder, listing()));
        let state = state.reduce(Action::Loading);
        let state = state.reduce(Action::Listed(folder, locked.clone()));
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
        let state = Rc::new(State::default()).reduce(Action::Listed(folder, listing()));
        let state = state.reduce(Action::Loading);
        let state = state.reduce(Action::Failed("Permission denied".into()));
        assert_eq!(state.location, "/home/me");
        assert_eq!(state.error.as_deref(), Some("Permission denied"));
        assert_eq!(
            state.listing.as_deref().map(|l| l.path.as_str()),
            Some("/home/me")
        );
    }

    #[test]
    fn parts_take_test_ids_from_the_browser() {
        assert_eq!(
            part_testid(Some(&AttrValue::from("fb")), "row").as_deref(),
            Some("fb-row")
        );
        assert_eq!(part_testid(None, "row"), None);

        let html = render_with(FileBrowserMode::Folder, Some("fb"));
        assert!(html.contains("data-testid=\"fb-choose\""), "{html}");
        assert!(html.contains("data-testid=\"fb-cancel\""), "{html}");
        assert!(!render(FileBrowserMode::Folder).contains("data-testid"));
    }

    #[test]
    fn sizes() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(3 * 1024 * 1024), "3.0 MB");
    }
}
