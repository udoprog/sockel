//! FileBrowser: a dialog choosing a path on a machine the browser cannot
//! see, to open, to save to or a folder (`style/_file-browser.scss`).
//!
//! It knows nothing of how directories are listed: the owner answers each
//! [`ListRequest`] through `list`.

pub(crate) use std::rc::Rc as Held;

use web_sys::{Element, HtmlElement, HtmlInputElement};
use yew::prelude::*;

use crate::l10n::{Say, args, id, use_translator};
use crate::listing::{
    Action, Choice, EntryKind, FILE, FOLDER, FileBrowserMode, Filter, Landing, Listing, Note,
    PlaceKind, State, accepts, choice, current_place, follow_key, format_size, replaced,
};
use crate::placement::focus_lost;
use crate::{
    Button, ButtonSize, ButtonVariant, Cluster, Confirm, Dialog, DialogSize, Field, Gap, Glyph,
    Icon, NavItem, NavList, Notice, PickRow, RowList, SearchField, Stack, TextInput, Tone, class,
    field_describedby,
};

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

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Held<Self>, action: Action) -> Held<Self> {
        let mut state = Held::unwrap_or_clone(self);
        state.change(action);
        Held::new(state)
    }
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
                navigate.emit((path, true));
            } else {
                // Before it opens again, whose focus would be on what goes.
                dispatcher.dispatch(Action::Reset);
                let mut latest = latest.borrow_mut();
                *latest = latest.wrapping_add(1);
            }
        });
    }

    let filter = Filter::new(mode, *show_hidden, &state.find);

    {
        let landing = landing.clone();
        let filter = filter.clone();

        use_effect_with(
            (
                state.listing.clone(),
                state.error.clone(),
                state.loading,
                *show_hidden,
            ),
            move |(listing, error, loading, _)| {
                // Not onto the rows about to be replaced.
                if *loading {
                    return;
                }

                let Some(listing) = listing else {
                    return;
                };

                let landing = landing.borrow_mut().take();

                if let Some(landing) = landing
                    && error.is_none()
                {
                    landing.land(listing, &filter);
                }
            },
        );
    }

    let listing = state.listing.clone();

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

    let chosen = choice.as_ref().map(|choice| choice.path().to_owned());

    let current = state.name.trim();

    let replaces = listing
        .as_ref()
        .is_some_and(|listing| replaced(mode, listing, current, &props.extensions).is_some());

    let row_testid = part_testid(props.testid.as_ref(), "row");

    let rows = listing
        .as_ref()
        .map(|listing| {
            filter
                .entries(listing)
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
                                    .and_then(|rows| Landing::first(&rows));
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
                        let choice =
                            crate::listing::choice(mode, listing, &entry.name, &props.extensions);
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

    let note = filter
        .note(listing.as_deref(), state.loading)
        .map(|note| match note {
            Note::Notice(notice) => AttrValue::from(notice),
            Note::Words(words) => phrases.say(words).into(),
        });

    let places = listing
        .as_ref()
        .filter(|listing| !listing.places.is_empty())
        .map(|listing| {
            let items = listing
                .places
                .iter()
                .map(|place| {
                    let label: AttrValue = match (&place.label, place.kind.words()) {
                        (Some(label), _) => label.clone().into(),
                        (None, Some(words)) => phrases.say(words).into(),
                        (None, None) => place.path.clone().into(),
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

            let value = current_place(listing).map(|path| AttrValue::from(path.to_owned()));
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
                if let Some(input) = location_ref.cast::<HtmlInputElement>() {
                    _ = input.focus();
                    input.select();
                }
            } else if *was_editing.borrow()
                && focus_lost()
                && let Some(button) = edit_ref.cast::<HtmlElement>()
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
            if let Some(nav) = segments_ref.cast::<Element>() {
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
                    <li key={i} class={class::FILE_BROWSER_SEGMENT}>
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

    let on_rows_key = {
        let navigate = navigate.clone();
        let landing = landing.clone();
        let listing = listing.clone();
        let rows_ref = rows_ref.clone();

        Callback::from(move |e: KeyboardEvent| {
            let (Some(listing), Some(rows)) = (&listing, rows_ref.cast::<Element>()) else {
                return;
            };

            if let Some((path, next)) = follow_key(&e, &rows, listing, &filter) {
                e.prevent_default();
                *landing.borrow_mut() = Some(next);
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
                    // One child either way, or what is above would be rebuilt.
                    { error.unwrap_or_default() }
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

fn folder_icon() -> Html {
    glyph(FOLDER)
}

fn file_icon() -> Html {
    glyph(FILE)
}

fn glyph(paths: &[&'static str]) -> Html {
    html! {
        <span class={class::GLYPH} aria-hidden="true">
            <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"
                stroke-linecap="round" stroke-linejoin="round" focusable="false">
                { for paths.iter().map(|d| html!(<path d={*d} />)) }
            </svg>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn an_app_place_has_its_own_label_and_mark() {
        let place = Place::new(PlaceKind::Other, "/data")
            .label("App data")
            .icon(html!(<b>{ "*" }</b>));
        assert_eq!(place.label.as_deref(), Some("App data"));
        assert!(place.icon.is_some());
        assert_eq!(PlaceKind::Other.glyph(), None);
    }

    #[test]
    fn choosing_a_folder_asks_for_no_name() {
        let html = render(FileBrowserMode::Folder);
        assert!(html.contains("Choose"), "{html}");
        assert!(!html.contains("sockel-file-browser-name"), "{html}");
    }

    #[test]
    fn find_names_what_it_finds() {
        assert!(render(FileBrowserMode::Open).contains("Find in folder"));
        assert!(render(FileBrowserMode::Folder).contains("Find folders"));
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
}
