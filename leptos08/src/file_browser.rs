//! FileBrowser: a dialog choosing a path on a machine the browser cannot
//! see, to open, to save to or a folder (`style/_file-browser.scss`).
//!
//! It knows nothing of how directories are listed: the owner answers each
//! [`ListRequest`] through `list`.

use std::fmt;
use std::sync::Arc;
pub(crate) use std::sync::Arc as Held;

use leptos::ev::{KeyboardEvent, MouseEvent, dblclick, keydown};
use leptos::html::{Div, Input, Nav};
use leptos::prelude::*;
use leptos::tachys::html::event::on;
use web_sys::HtmlElement;

use crate::l10n::{args, id, use_phrases};
use crate::listing::{
    Action, Choice, EntryKind, FILE, FOLDER, FileBrowserMode, Filter, Landing, Listing,
    ListingEntry, Note, PlaceKind, State, accepts, choice, current_place, follow_key, format_size,
    replaced,
};
use crate::local::{Local, after_render};
use crate::placement::focus_lost;
use crate::props::{get, own};
use crate::testid::part_testid;
use crate::{
    Button, ButtonSize, ButtonVariant, Cluster, Confirm, Dialog, DialogSize, ElementRef, Field,
    Gap, Glyph, Icon, NavItem, NavList, Notice, PickRow, PickRowProps, RowList, SearchField, Stack,
    TextInput, Tone, class,
};

/// A place offered in the side rail, in the order given.
#[derive(Clone)]
#[non_exhaustive]
pub struct Place {
    pub kind: PlaceKind,
    pub path: String,
    /// Its label, else the kind's.
    pub label: Option<String>,
    /// Its mark, else the kind's.
    pub icon: Option<ViewFn>,
}

impl Place {
    #[must_use]
    pub fn new(kind: PlaceKind, path: impl Into<String>) -> Self {
        Self {
            kind,
            path: path.into(),
            label: None,
            icon: None,
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl fmt::Debug for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(stringify!(Place))
            .field("kind", &self.kind)
            .field("path", &self.path)
            .field("label", &self.label)
            .field("icon", &self.icon.is_some())
            .finish()
    }
}

/// Views cannot be compared, so a place with an `icon` equals no other.
impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        self.icon.is_none()
            && other.icon.is_none()
            && self.kind == other.kind
            && self.path == other.path
            && self.label == other.label
    }
}

/// Takes the answer to a [`ListRequest`]. Unlike a `Callback`, it may be run
/// after the browser that asked is gone, and then does nothing.
#[derive(Clone)]
pub struct ListReply {
    run: Arc<dyn Fn(Result<Listing, String>) + Send + Sync>,
}

impl ListReply {
    #[must_use]
    pub fn new(run: impl Fn(Result<Listing, String>) + Send + Sync + 'static) -> Self {
        Self { run: Arc::new(run) }
    }

    pub fn run(&self, result: Result<Listing, String>) {
        (self.run)(result);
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
    pub reply: ListReply,
}

impl ListRequest {
    /// A request to list `path`, answered through `reply`. For testing a
    /// listing function.
    #[must_use]
    pub fn new(path: impl Into<String>, nearest: bool, reply: ListReply) -> Self {
        Self {
            path: path.into(),
            nearest,
            reply,
        }
    }
}

/// A file browser's loading or empty note's classes.
pub fn file_browser_note() -> String {
    class::FILE_BROWSER_NOTE.to_owned()
}

/// A file browser's body: its places rail beside the rest.
pub fn file_browser_body() -> String {
    class::FILE_BROWSER_BODY.to_owned()
}

/// A dialog browsing directories the owner lists, to choose a file to open,
/// a path to save to or, in [`FileBrowserMode::Folder`], the listed
/// directory: a rail of places, an editable location, the directory's
/// entries (hidden ones on request) and, saving, a name that warns when it
/// replaces a file and asks before replacing it.
#[component]
pub fn FileBrowser(
    #[prop(into)] open: Signal<bool>,
    #[prop(into, optional)] mode: Signal<FileBrowserMode>,
    #[prop(into)] title: Signal<String>,
    /// Where it opens: a file or a directory, empty for the user's home.
    #[prop(into, optional)]
    path: Signal<String>,
    /// The name suffixes a chosen file must have (`.gz`); any when empty.
    #[prop(into, optional)]
    extensions: Signal<Vec<String>>,
    #[prop(into)] list: Callback<ListRequest>,
    /// The chosen path.
    #[prop(into)]
    on_choose: Callback<String>,
    #[prop(into)] on_dismiss: Callback<()>,
    /// A directory's mark, else a built-in folder.
    #[prop(into, optional)]
    folder_icon: Option<ViewFn>,
    /// A file's mark, else a built-in page.
    #[prop(into, optional)]
    file_icon: Option<ViewFn>,
    /// Its dialog's `data-testid`, and the stem of its parts':
    /// `<testid>-row` on each row, `<testid>-place` on each place,
    /// `<testid>-segment` on each path segment, `<testid>-choose` and
    /// `<testid>-cancel` on its buttons.
    #[prop(into, optional)]
    testid: MaybeProp<String>,
) -> impl IntoView {
    let phrases = use_phrases();
    let folder_icon = folder_icon.unwrap_or_else(|| ViewFn::from(|| glyph(FOLDER)));
    let file_icon = file_icon.unwrap_or_else(|| ViewFn::from(|| glyph(FILE)));

    let state = RwSignal::new(State::default());
    let show_hidden = RwSignal::new(false);
    let replacing = RwSignal::new(None::<(String, String)>);
    let latest = StoredValue::new(0u32);
    let landing = Local::<Landing>::empty();

    let location_ref = NodeRef::<Input>::new();
    let segments_ref = NodeRef::<Nav>::new();
    let edit_ref = ElementRef::new();
    let rows_ref = NodeRef::<Div>::new();

    let is_open = Memo::new(move |_| get(open));
    let listing = Memo::new_with_compare(
        move |_| state.with(|state| state.listing.clone()),
        |before, now| match (
            before.and_then(Option::as_ref),
            now.and_then(Option::as_ref),
        ) {
            (Some(before), Some(now)) => !Held::ptr_eq(before, now),
            (before, now) => before.is_some() || now.is_some(),
        },
    );
    let error = Memo::new(move |_| state.with(|state| state.error.clone()));
    let loading = Memo::new(move |_| state.with(|state| state.loading));
    let editing = Memo::new(move |_| state.with(|state| state.editing));
    let name = Memo::new(move |_| state.with(|state| state.name.clone()));
    let find = Memo::new(move |_| state.with(|state| state.find.clone()));
    let filter = Memo::new(move |_| Filter::new(get(mode), show_hidden.get(), &find.get()));
    let entries = Memo::new(move |_| {
        let (listing, filter) = (listing.get(), filter.get());
        let entries = listing.iter().flat_map(|l| filter.entries(l)).cloned();
        entries.collect::<Vec<_>>()
    });

    let change = move |action| _ = state.try_update(|state| state.change(action));
    let supersede = move || {
        latest.try_update_value(|latest| {
            *latest = latest.wrapping_add(1);
            *latest
        })
    };
    let navigate = move |path: String, nearest: bool, next: Option<Landing>| {
        let Some(serial) = supersede() else {
            return;
        };
        landing.put(next);
        change(Action::Loading);
        let mode = untrack(|| get(mode));
        let reply = ListReply::new(move |result| {
            if latest.try_get_value() == Some(serial) {
                change(match result {
                    Ok(listing) => Action::Listed(mode, listing),
                    Err(error) => Action::Failed(error),
                });
            }
        });
        list.try_run(ListRequest {
            path,
            nearest,
            reply,
        });
    };

    Effect::new(move |_| {
        let open = is_open.get();
        replacing.set(None);
        supersede();
        if open {
            change(Action::Reset);
            // Once the dialog has taken the focus, which a listing would move.
            after_render(move || {
                if is_open.try_get_untracked() == Some(true) {
                    navigate(untrack(|| get(path)), true, None);
                }
            });
        }
    });
    Effect::new(move |_| {
        let (listing, error, loading) = (listing.get(), error.get(), loading.get());
        if loading {
            return;
        }
        let (Some(next), None, Some(listing)) = (landing.take(), error, listing) else {
            return;
        };
        after_render(move || {
            if let Some(filter) = filter.try_get_untracked() {
                next.land(&listing, &filter);
            }
        });
    });
    Effect::new(move |before: Option<bool>| {
        let editing = editing.get();
        if editing || before == Some(true) {
            after_render(move || {
                if !editing {
                    let button = untrack(|| edit_ref.cast::<HtmlElement>());
                    if let Some(button) = button.filter(|_| focus_lost()) {
                        _ = button.focus();
                    }
                } else if let Some(input) = location_ref.try_get_untracked().flatten() {
                    _ = input.focus();
                    input.select();
                }
            });
        }
        editing
    });
    // A long path is scrolled to its end.
    Effect::new(move |_| {
        listing.get();
        if let Some(nav) = segments_ref.get() {
            after_render(move || nav.set_scroll_left(nav.scroll_width()));
        }
    });

    // Replacing an existing file asks first.
    let decide = move |choice: Choice| match choice {
        Choice::Choose(path) => _ = on_choose.try_run(path),
        Choice::Replace { path, name } => _ = replacing.try_set(Some((path, name))),
    };
    let choice_of = move |name: &str| {
        listing
            .get()
            .and_then(|listing| choice(get(mode), &listing, name, &get(extensions)))
    };
    let chosen = Memo::new(move |_| choice_of(&name.get()));

    let head_actions = move || {
        let up = phrases.label(MaybeProp::default(), id!("sockel-file-browser-up"));
        let parent = move || listing.get().and_then(|listing| listing.parent.clone());
        let hidden = Signal::derive(move || {
            phrases.say(match get(mode) {
                FileBrowserMode::Folder => id!("sockel-file-browser-hidden-folders"),
                _ => id!("sockel-file-browser-hidden"),
            })
        });
        let eye = MaybeProp::derive(move || {
            Some(match show_hidden.get() {
                true => Glyph::Eye,
                false => Glyph::EyeOff,
            })
        });
        view! {
            <Button size=ButtonSize::Small variant=ButtonVariant::Quiet
                icon=|| view! { <Icon glyph=Glyph::ChevronUp /> } label=up tip=up
                disabled=Signal::derive(move || parent().is_none())
                on_click=move |_| {
                    if let Some(parent) = untrack(parent) {
                        navigate(parent, false, None);
                    }
                } />
            <Button size=ButtonSize::Small variant=ButtonVariant::Quiet
                icon=move || view! { <Icon glyph=eye /> } pressed=show_hidden
                label=hidden tip=hidden
                on_click=move |_| show_hidden.update(|show| *show = !*show) />
        }
    };

    // What the rail is made of: its buttons stay, and keep the focus, while
    // this does. An icon of the app's is looked up in the latest listing.
    let rail = Memo::new(move |_| {
        let listing = listing.get();
        let places = listing.iter().flat_map(|listing| &listing.places);
        let parts = |p: &Place| (p.kind, p.path.clone(), p.label.clone(), p.icon.is_some());
        places.map(parts).collect::<Vec<_>>()
    });
    let has_places = Memo::new(move |_| !rail.with(Vec::is_empty));
    let place_testid = part_testid(testid, "place");
    let place_icon = {
        let folder_icon = folder_icon.clone();
        move |at: usize, kind: PlaceKind, own_icon: bool| {
            if own_icon {
                let icon = move || listing.get()?.places.get(at)?.icon.clone();
                return ViewFn::from(move || icon().map(|icon| icon.run()));
            }
            match kind.glyph() {
                Some(glyph) => ViewFn::from(move || view! { <Icon glyph /> }),
                None => folder_icon.clone(),
            }
        }
    };
    let items = Signal::derive(move || {
        let testid = own(place_testid);
        let item = |(at, (kind, path, label, own_icon)): (usize, (PlaceKind, String, _, bool))| {
            let label = match (label, kind.words()) {
                (Some(label), _) => label,
                (None, Some(words)) => phrases.say(words),
                (None, None) => path.clone(),
            };
            let item = NavItem::new(path, label).icon(place_icon(at, kind, own_icon));
            match &testid {
                Some(testid) => item.testid(testid),
                None => item,
            }
        };
        rail.get()
            .into_iter()
            .enumerate()
            .map(item)
            .collect::<Vec<_>>()
    });
    let places = move || {
        has_places.get().then(|| {
            let label = phrases.label(
                MaybeProp::default(),
                id!("sockel-file-browser-places-title"),
            );
            let value = MaybeProp::derive(move || {
                let listing = listing.get()?;
                current_place(&listing).map(str::to_owned)
            });
            view! {
                <Stack gap=Gap::Snug class=class::FILE_BROWSER_PLACES>
                    <p class=class::FILE_BROWSER_PLACES_LABEL aria-hidden="true">
                        {move || get(label)}
                    </p>
                    <NavList items value label fold=true
                        on_select=move |path: String| navigate(path, false, None) />
                </Stack>
            }
        })
    };

    let edit = move || change(Action::Editing(true));
    let location = move || {
        let on_key = move |e: KeyboardEvent| match e.key().as_str() {
            // An input method's own keys.
            _ if e.is_composing() => {}
            "Enter" => {
                e.prevent_default();
                let location = state.try_with_untracked(|state| state.location.clone());
                navigate(location.unwrap_or_default(), false, None);
                change(Action::Editing(false));
            }
            "Escape" => {
                e.prevent_default();
                e.stop_propagation();
                change(Action::Editing(false));
            }
            _ => {}
        };
        view! {
            <TextInput value=Signal::derive(move || state.with(|state| state.location.clone()))
                on_input=move |location| change(Action::Location(location)) on_keydown=on_key
                on_blur=move |_| change(Action::Editing(false))
                label=phrases.label(MaybeProp::default(), id!("sockel-file-browser-location"))
                enterkeyhint="go" spellcheck=false busy=loading
                class=classes!(class::GROW, class::BASIS_LG) node_ref=location_ref />
        }
    };
    let segments = Memo::new(move |_| {
        let listing = listing.get();
        let segments = listing.map(|listing| listing.segments());
        let segments = segments.unwrap_or_default().into_iter().enumerate();
        segments.collect::<Vec<_>>()
    });
    let last = Memo::new(move |_| segments.with(|segments| segments.len().checked_sub(1)));
    let segment_testid = part_testid(testid, "segment");
    let segment = move |(at, (label, path)): (usize, (String, String))| {
        view! {
            <li class=class::FILE_BROWSER_SEGMENT>
                {(at > 0).then(|| view! { <Icon glyph=Glyph::ChevronRight /> })}
                <Button size=ButtonSize::Small variant=ButtonVariant::Quiet testid=segment_testid
                    attr:aria-current=move || (last.get() == Some(at)).then_some("location")
                    on_click=move |_| navigate(path.clone(), false, None)>
                    {label}
                </Button>
            </li>
        }
    };
    let path_shown = move || {
        let label = move |id| phrases.label(MaybeProp::default(), id);
        let path_label = label(id!("sockel-file-browser-path"));
        view! {
            <div class=classes!(class::GROW, class::BASIS_LG, class::FILE_BROWSER_PATH)
                aria-busy=move || loading.get().then_some("true")>
                <nav class=class::FILE_BROWSER_SEGMENTS node_ref=segments_ref
                    aria-label=move || get(path_label)>
                    <ol class=classes!(class::PLAIN_LIST, class::FILE_BROWSER_SEGMENT_LIST)>
                        <For each=move || segments.get() key=Clone::clone children=segment />
                    </ol>
                </nav>
                <span class=class::FILE_BROWSER_PATH_SPACE on:click=move |_| edit()
                    aria-hidden="true"></span>
                <Button size=ButtonSize::Small variant=ButtonVariant::Quiet
                    icon=|| view! { <Icon glyph=Glyph::Pencil /> }
                    label=label(id!("sockel-file-browser-edit"))
                    tip=label(id!("sockel-file-browser-edit-tip")) node_ref=edit_ref
                    on_click=move |_| edit() />
            </div>
        }
    };
    let place = move || {
        if editing.get() {
            location().into_any()
        } else {
            path_shown().into_any()
        }
    };

    let find_field = move || {
        let label = Signal::derive(move || {
            phrases.say(match get(mode) {
                FileBrowserMode::Folder => id!("sockel-file-browser-find-folders"),
                _ => id!("sockel-file-browser-find"),
            })
        });
        // Escape clears the text, never the dialog too.
        let on_key = move |e: KeyboardEvent| {
            let empty = find.try_with_untracked(String::is_empty).unwrap_or(true);
            if e.key() == "Escape" && !empty {
                e.stop_propagation();
            }
        };
        view! {
            <SearchField value=find label on_keydown=on_key
                on_input=move |find| change(Action::Find(find))
                class=classes!(class::GROW, class::BASIS_SM) />
        }
    };

    let note = Memo::new(move |_| {
        let (listing, loading) = (listing.get(), loading.get());
        let note = filter.with(|filter| filter.note(listing.as_deref(), loading))?;
        Some(match note {
            Note::Notice(notice) => notice,
            Note::Words(words) => phrases.say(words),
        })
    });
    let note = move || {
        let note = note.get()?;
        Some(view! { <p class=file_browser_note()>{note}</p> })
    };

    let current = Memo::new(move |_| name.with(|name| name.trim().to_owned()));
    let row_testid = part_testid(testid, "row");
    let row = move |entry: ListingEntry| {
        let ListingEntry { name, kind, size } = entry;
        let is_dir = kind == EntryKind::Directory;
        let click = {
            let name = name.clone();
            move |e: MouseEvent| {
                if !is_dir {
                    change(Action::Name(name.clone()));
                    return;
                }
                // The second click of a double-click may meet a row of the
                // directory just opened.
                if e.detail() > 1 {
                    return;
                }
                let listing = listing.try_get_untracked().flatten();
                let rows = rows_ref.try_get_untracked().flatten();
                if let Some(listing) = listing {
                    let next = rows.and_then(|rows| Landing::first(&rows));
                    navigate(listing.join(&name), false, next);
                }
            }
        };
        // Double-click or Enter on a file chooses it, asking before replacing it.
        let picks = move || !is_dir && untrack(|| get(mode)) != FileBrowserMode::Folder;
        let pick = {
            let name = name.clone();
            move || {
                change(Action::Name(name.clone()));
                if let Some(choice) = untrack(|| choice_of(&name)) {
                    decide(choice);
                }
            }
        };
        let press = {
            let pick = pick.clone();
            move |e: KeyboardEvent| {
                if picks() && e.key() == "Enter" {
                    e.prevent_default();
                    pick();
                }
            }
        };
        let double = move |_| {
            if picks() {
                pick();
            }
        };
        let is_current = {
            let name = name.clone();
            move || !is_dir && current.with(|current| *current == name)
        };
        let disabled = {
            let name = name.clone();
            move || match kind {
                EntryKind::Directory => false,
                EntryKind::File => !accepts(&get(extensions), &name),
                EntryKind::Other => true,
            }
        };
        let mark = if is_dir { &folder_icon } else { &file_icon };
        let mut row = PickRowProps::builder()
            .name(move || name.clone())
            .mark(mark.clone())
            .current(Signal::derive(is_current))
            .disabled(Signal::derive(disabled))
            .on_click(click)
            .testid(row_testid)
            .build();
        row.detail = size.map(|size| ViewFn::from(move || format_size(size)));
        PickRow(row).add_any_attr((on(dblclick, double), on(keydown, press)))
    };
    let on_rows_key = move |e: KeyboardEvent| {
        let listing = listing.try_get_untracked().flatten();
        let rows = rows_ref.try_get_untracked().flatten();
        let (Some(listing), Some(rows), Some(filter)) = (listing, rows, filter.try_get_untracked())
        else {
            return;
        };
        if let Some((path, next)) = follow_key(&e, &rows, &listing, &filter) {
            e.prevent_default();
            navigate(path, false, Some(next));
        }
    };

    let saves = Memo::new(move |_| get(mode) == FileBrowserMode::Save);
    let replaces = Memo::new(move |_| {
        let (listing, name) = (listing.get(), name.get());
        listing.is_some_and(|l| replaced(get(mode), &l, &name, &get(extensions)).is_some())
    });
    let name_field = move || {
        saves.get().then(|| {
            let hint = MaybeProp::derive(move || {
                let words = move || phrases.say(id!("sockel-file-browser-replaces"));
                replaces.get().then(|| ViewFn::from(words))
            });
            view! {
                <Field id="sockel-file-browser-name" hint
                    label=move || phrases.say(id!("sockel-file-browser-name"))>
                    <TextInput value=name on_input=move |name| change(Action::Name(name)) />
                </Field>
            }
        })
    };

    let choose_label = move || match get(mode) {
        FileBrowserMode::Open => phrases.say(id!("sockel-file-browser-open")),
        FileBrowserMode::Save => phrases.say(id!("sockel-file-browser-save")),
        FileBrowserMode::Folder => match listing.get() {
            Some(listing) => phrases.say_with(
                id!("sockel-file-browser-choose"),
                &args([("name", listing.leaf())]),
            ),
            None => phrases.say(id!("sockel-file-browser-choose-none")),
        },
    };
    let actions = move || {
        let path = move || chosen.get().map(|choice| choice.path().to_owned());
        view! {
            <Button on_click=move |_| _ = on_dismiss.try_run(())
                testid=part_testid(testid, "cancel")>
                {move || phrases.say(id!("sockel-file-browser-cancel"))}
            </Button>
            <Button variant=ButtonVariant::Primary title=MaybeProp::derive(path)
                disabled=Signal::derive(move || chosen.with(Option::is_none))
                on_click=move |_| {
                    if let Some(choice) = chosen.try_get_untracked().flatten() {
                        decide(choice);
                    }
                }
                testid=part_testid(testid, "choose")>
                {choose_label}
            </Button>
        }
    };

    // The confirm says what it asked until it has gone.
    let asked = Memo::new(move |before: Option<&(String, String)>| {
        let asked = replacing.get().or_else(|| before.cloned());
        asked.unwrap_or_default()
    });
    let confirm_title = move || {
        let (_, name) = asked.get();
        phrases.say_with(
            id!("sockel-file-browser-replace-title"),
            &args([("name", name.as_str())]),
        )
    };
    let explanation = move || {
        let (_, name) = asked.get();
        let folder = listing.get().map(|listing| listing.path.clone());
        phrases.say_with(
            id!("sockel-file-browser-replace-text"),
            &args([
                ("name", name.as_str()),
                ("folder", folder.as_deref().unwrap_or_default()),
            ]),
        )
    };
    let on_accept = move |()| {
        if let Some((path, _)) = replacing.try_update(Option::take).flatten() {
            on_choose.try_run(path);
        }
    };

    let on_dialog_key = move |e: KeyboardEvent| {
        if (e.ctrl_key() || e.meta_key()) && !e.alt_key() && e.key().eq_ignore_ascii_case("l") {
            e.prevent_default();
            edit();
        }
    };
    let failed = move || {
        let error = error.get()?;
        Some(view! { <Notice tone=Tone::Danger>{error}</Notice> })
    };
    let body = move || {
        let row = row.clone();
        view! {
            <div class=file_browser_body()>
                {places}
                <Stack class=class::GROW>
                    <Cluster>{place}{find_field()}</Cluster>
                    {failed}
                    {note}
                    <div node_ref=rows_ref on:keydown=on_rows_key>
                        <RowList tag="div" divided=true boxed=true>
                            <For each=move || entries.get() key=Clone::clone
                                children=row />
                        </RowList>
                    </div>
                    {name_field}
                </Stack>
            </div>
        }
    };

    view! {
        <Dialog open on_dismiss=move |_| _ = on_dismiss.try_run(()) title
            size=DialogSize::WideTall head_actions actions on_keydown=on_dialog_key testid>
            {body()}
        </Dialog>
        <Confirm open=Signal::derive(move || is_open.get() && replacing.with(Option::is_some))
            title=Signal::derive(confirm_title) explanation=Signal::derive(explanation)
            accept=phrases.label(MaybeProp::default(), id!("sockel-file-browser-replace"))
            on_accept on_cancel=move |()| _ = replacing.try_set(None) />
    }
}

fn glyph(paths: &'static [&'static str]) -> impl IntoView {
    let paths = paths.iter().map(|d| view! { <path d=*d></path> });
    view! {
        <span class=class::GLYPH aria-hidden="true">
            <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"
                stroke-linecap="round" stroke-linejoin="round" focusable="false">
                {paths.collect_view()}
            </svg>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_compare_by_what_can_be_compared() {
        let place = || Place::new(PlaceKind::Other, "/data").label("App data");
        assert_eq!(place(), place());
        assert_ne!(place(), place().label("Data"));
        let marked = place().icon(|| "*");
        assert_ne!(marked, marked.clone());
        assert!(format!("{marked:?}").contains("icon: true"));
    }

    #[test]
    fn a_reply_outlives_the_owner_it_was_made_in() {
        let heard = Arc::new(std::sync::Mutex::new(Vec::new()));
        let request = Owner::new().with(|| {
            let heard = heard.clone();
            let reply = ListReply::new(move |result| heard.lock().unwrap().push(result));
            ListRequest::new("/", false, reply)
        });
        request.reply.run(Err("Gone".into()));
        assert_eq!(*heard.lock().unwrap(), [Err("Gone".into())]);
    }
}
