//! How files get into a drop zone: what it takes, and the drags and pastes
//! it hears of.

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{DragEvent, File, Node};

use crate::window_listener::WindowListener;

/// Why a file was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// Not one of the types the zone accepts.
    Type,
    /// Larger than `max_size`.
    TooLarge,
}

/// Where a zone is, which its overlay draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DropState {
    #[default]
    Idle,
    /// A file is dragged somewhere on the page.
    Dragging,
    /// It is over the zone and would be taken.
    Over,
    /// It is over the zone and would not be taken.
    Refused,
    /// A file taken is being worked on.
    Busy,
    /// The last file was refused or failed.
    Error,
}

/// Whether a file named `name` of media type `kind` (empty when the browser
/// does not know it) is one of `accept`, written as for a file input: media
/// types (`image/png`, `image/*`) and extensions (`.pdf`), separated by
/// commas. An empty `accept` takes anything.
pub fn accepts(accept: &str, name: &str, kind: &str) -> bool {
    if accept.trim().is_empty() {
        return true;
    }

    let name = name.to_ascii_lowercase();
    let kind = kind.to_ascii_lowercase();

    accept
        .split(',')
        .map(|entry| entry.trim().to_ascii_lowercase())
        .any(|entry| {
            if entry.starts_with('.') {
                name.ends_with(&entry)
            } else if let Some(group) = entry.strip_suffix("/*") {
                kind.split_once('/').is_some_and(|(g, _)| g == group)
            } else {
                !entry.is_empty() && entry == kind
            }
        })
}

/// Why a file of `size` bytes would be refused, by type first, then size.
pub fn refusal(
    accept: &str,
    max_size: Option<u64>,
    name: &str,
    kind: &str,
    size: u64,
) -> Option<Refusal> {
    if !accepts(accept, name, kind) {
        Some(Refusal::Type)
    } else if max_size.is_some_and(|max| size > max) {
        Some(Refusal::TooLarge)
    } else {
        None
    }
}

/// A dropped, pasted or picked file, as far as the filter needs.
pub(crate) trait Incoming {
    fn name(&self) -> String;
    fn kind(&self) -> String;
    fn size(&self) -> u64;
}

impl Incoming for File {
    fn name(&self) -> String {
        File::name(self)
    }

    fn kind(&self) -> String {
        self.type_()
    }

    fn size(&self) -> u64 {
        web_sys::Blob::size(self) as u64
    }
}

/// The one way files get in, whether dropped, pasted or picked: the first
/// only unless `multiple`, the ones taken go to `on_files`, and the first
/// refusal to `on_refused`.
pub(crate) fn receive<T: Incoming>(
    accept: &str,
    max_size: Option<u64>,
    multiple: bool,
    mut files: Vec<T>,
    on_files: impl FnOnce(Vec<T>),
    on_refused: impl FnOnce(Refusal),
) -> Option<Refusal> {
    if !multiple {
        files.truncate(1);
    }

    let mut first = None;
    let mut taken = Vec::new();

    for file in files {
        match refusal(accept, max_size, &file.name(), &file.kind(), file.size()) {
            None => taken.push(file),
            Some(why) => _ = first.get_or_insert(why),
        }
    }

    if !taken.is_empty() {
        on_files(taken);
    }

    if let Some(why) = first {
        on_refused(why);
    }

    first
}

/// Whether a dragged file of media type `kind` is one of `accept`, while it
/// is dragged and its name is not known yet: `None` when that cannot be
/// told, since the type is unknown or `accept` names an extension it may have.
fn accepts_kind(accept: &str, kind: &str) -> Option<bool> {
    let by_type = accept.split(',').any(|entry| entry.contains('/'));
    let by_name = accept.split(',').any(|entry| entry.trim().starts_with('.'));

    if kind.is_empty() || !by_type {
        return None;
    }

    let taken = accepts(accept, "", kind);
    (taken || !by_name).then_some(taken)
}

fn carries_files(event: &DragEvent) -> bool {
    event.data_transfer().is_some_and(|transfer| {
        transfer
            .types()
            .iter()
            .any(|t| t.as_string().as_deref() == Some("Files"))
    })
}

fn drag_verdict(accept: &str, event: &DragEvent) -> Option<bool> {
    let items = event.data_transfer()?.items();
    let mut verdict = None;

    for i in 0..items.length() {
        let Some(item) = items.get(i) else {
            continue;
        };

        if item.kind() != "file" {
            continue;
        }

        match accepts_kind(accept, &item.type_()) {
            Some(true) => return Some(true),
            Some(false) => verdict = Some(false),
            None => return None,
        }
    }

    verdict
}

pub(crate) fn files_of(list: Option<web_sys::FileList>) -> Vec<File> {
    list.map(|list| (0..list.length()).filter_map(|i| list.get(i)).collect())
        .unwrap_or_default()
}

/// Whether a paste comes from a text field, where it is text.
fn typing(event: &web_sys::Event) -> bool {
    let Some(target) = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return false;
    };

    matches!(
        target.tag_name().to_ascii_lowercase().as_str(),
        "input" | "textarea" | "select"
    ) || target.is_content_editable()
}

/// Whether a file is dragged over the zone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Over {
    #[default]
    No,
    Yes,
    /// It would not be taken.
    Refused,
}

impl Over {
    fn of(accept: &str, event: &DragEvent) -> Self {
        match drag_verdict(accept, event) {
            Some(false) => Self::Refused,
            _ => Self::Yes,
        }
    }
}

/// A drag that entered the zone; `None` when it carries no files, which is
/// left alone.
pub(crate) fn entered(accept: &str, event: &DragEvent) -> Option<Over> {
    carries_files(event).then(|| {
        event.prevent_default();
        Over::of(accept, event)
    })
}

/// A drag that moves over the zone, as [`entered`]; one that is `idle` takes
/// nothing.
pub(crate) fn moved_over(accept: &str, idle: bool, event: &DragEvent) -> Option<Over> {
    let over = entered(accept, event)?;
    if let Some(transfer) = event.data_transfer() {
        let refused = idle || over == Over::Refused;
        transfer.set_drop_effect(if refused { "none" } else { "copy" });
    }
    Some(over)
}

/// Whether a drag left the zone: into a child of it is still over it.
pub(crate) fn left(zone: Option<&Node>, event: &DragEvent) -> bool {
    let target = event.related_target().and_then(|t| t.dyn_into().ok());
    !target
        .zip(zone)
        .is_some_and(|(target, zone): (Node, _)| zone.contains(Some(&target)))
}

/// The files dropped on the zone; `None` when there are none.
pub(crate) fn dropped(event: &DragEvent) -> Option<Vec<File>> {
    carries_files(event).then(|| {
        event.prevent_default();
        files_of(event.data_transfer().and_then(|t| t.files()))
    })
}

/// What a zone that takes files says: its overlay's state.
pub(crate) fn zone_state(
    disabled: bool,
    busy: bool,
    problem: bool,
    over: Over,
    near: bool,
) -> DropState {
    match over {
        _ if disabled => DropState::Idle,
        _ if busy => DropState::Busy,
        _ if problem => DropState::Error,
        Over::Refused => DropState::Refused,
        Over::Yes => DropState::Over,
        Over::No if near => DropState::Dragging,
        Over::No => DropState::Idle,
    }
}

/// Hears of files dragged anywhere on the page, told to `near`, and keeps
/// those dropped beside a zone from replacing the page.
pub(crate) fn page_drags(near: impl Fn(bool) + Clone + 'static) -> Vec<WindowListener> {
    let depth = Rc::new(Cell::new(0_i32));
    let mut listeners = Vec::new();

    listeners.extend(WindowListener::new("dragenter", {
        let (depth, near) = (depth.clone(), near.clone());
        move |event| {
            if event.dyn_ref::<DragEvent>().is_some_and(carries_files) {
                depth.set(depth.get().saturating_add(1));
                near(true);
            }
        }
    }));

    listeners.extend(WindowListener::new("dragleave", {
        let (depth, near) = (depth.clone(), near.clone());
        move |event| {
            if event.dyn_ref::<DragEvent>().is_some_and(carries_files) {
                depth.set(depth.get().saturating_sub(1).max(0));

                if depth.get() == 0 {
                    near(false);
                }
            }
        }
    }));

    // Dropped elsewhere, a file would replace the page with itself.
    listeners.extend(WindowListener::new("dragover", |event| {
        if let Some(event) = event.dyn_ref::<DragEvent>()
            && !event.default_prevented()
            && carries_files(event)
        {
            event.prevent_default();

            if let Some(transfer) = event.data_transfer() {
                transfer.set_drop_effect("none");
            }
        }
    }));

    for kind in ["drop", "dragend"] {
        let (depth, near) = (depth.clone(), near.clone());

        listeners.extend(WindowListener::new(kind, move |event| {
            if kind == "drop"
                && !event.default_prevented()
                && event.dyn_ref::<DragEvent>().is_some_and(carries_files)
            {
                event.prevent_default();
            }

            depth.set(0);
            near(false);
        }));
    }

    listeners
}

/// Hears of files pasted anywhere but into a text field, unless it is in the
/// element `fields` gives, whose own fields then count too.
pub(crate) fn pastes(
    fields: impl Fn() -> Option<Node> + 'static,
    pasted: impl Fn(Vec<File>) + 'static,
) -> Option<WindowListener> {
    WindowListener::new("paste", move |event| {
        if typing(&event) && !fields().is_some_and(|zone| inside(&zone, &event)) {
            return;
        }

        let files = files_of(
            event
                .dyn_ref::<web_sys::ClipboardEvent>()
                .and_then(|event| event.clipboard_data())
                .and_then(|data| data.files()),
        );

        if !files.is_empty() {
            event.prevent_default();
            pasted(files);
        }
    })
}

/// Whether an event's target is inside `zone`.
fn inside(zone: &Node, event: &web_sys::Event) -> bool {
    event
        .target()
        .and_then(|t| t.dyn_into::<Node>().ok())
        .is_some_and(|target| zone.contains(Some(&target)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMAGES: &str = "image/png,image/jpeg,image/webp";
    const DOCS: &str = ".pdf, .TXT";

    #[test]
    fn a_dragged_file_may_have_an_accepted_extension() {
        assert_eq!(accepts_kind(".pdf,image/*", "application/pdf"), None);
        assert_eq!(accepts_kind(".pdf,image/*", "image/png"), Some(true));
        assert_eq!(accepts_kind("image/*", "application/pdf"), Some(false));
    }

    #[test]
    fn images_by_type() {
        assert!(accepts(IMAGES, "a.png", "image/png"));
        assert!(accepts(IMAGES, "", "image/webp"));
        assert!(accepts(IMAGES, "x", "IMAGE/JPEG"));
        assert!(!accepts(IMAGES, "a.gif", "image/gif"));
        assert!(!accepts(IMAGES, "a.png", ""));
        assert!(accepts("image/*", "a.gif", "image/gif"));
        assert!(!accepts("image/*", "a.txt", "text/plain"));
    }

    #[test]
    fn documents_by_extension() {
        assert!(accepts(DOCS, "List.PDF", ""));
        assert!(accepts(DOCS, "notes.txt", "text/plain"));
        assert!(!accepts(DOCS, "notes.txt.zip", "application/zip"));
        assert!(accepts(".pdf,image/*", "a.png", "image/png"));
    }

    #[test]
    fn empty_accept_takes_anything() {
        assert!(accepts("", "a.bin", ""));
        assert!(accepts("  ", "a.bin", "application/octet-stream"));
    }

    #[test]
    fn size_is_checked_after_type() {
        assert_eq!(refusal(IMAGES, Some(10), "a.png", "image/png", 10), None);
        assert_eq!(
            refusal(IMAGES, Some(10), "a.png", "image/png", 11),
            Some(Refusal::TooLarge)
        );
        assert_eq!(
            refusal(IMAGES, Some(10), "a.gif", "image/gif", 99),
            Some(Refusal::Type)
        );
        assert_eq!(refusal(IMAGES, None, "a.png", "image/png", u64::MAX), None);
    }

    #[test]
    fn while_dragging() {
        assert_eq!(accepts_kind(IMAGES, "image/png"), Some(true));
        assert_eq!(accepts_kind(IMAGES, "application/pdf"), Some(false));
        assert_eq!(accepts_kind(IMAGES, ""), None);
        assert_eq!(accepts_kind(DOCS, "application/zip"), None);
    }

    #[derive(Clone, Debug, PartialEq)]
    struct Fake(&'static str, &'static str, u64);

    impl Incoming for Fake {
        fn name(&self) -> String {
            self.0.into()
        }

        fn kind(&self) -> String {
            self.1.into()
        }

        fn size(&self) -> u64 {
            self.2
        }
    }

    /// What `receive` hands on: the files taken, then the refusals.
    fn run(multiple: bool, files: Vec<Fake>) -> (Vec<Vec<Fake>>, Vec<Refusal>, Option<Refusal>) {
        let (mut taken, mut refused) = (Vec::new(), Vec::new());
        let first = receive(
            IMAGES,
            Some(100),
            multiple,
            files,
            |files| taken.push(files),
            |why| refused.push(why),
        );
        (taken, refused, first)
    }

    #[test]
    fn dropped_and_pasted_files_take_the_same_route() {
        let png = Fake("a.png", "image/png", 5);
        let gif = Fake("b.gif", "image/gif", 5);
        let big = Fake("c.png", "image/png", 500);

        // The drop, paste and pick handlers all call `take`, which is
        // `receive`: the same files give the same result whichever way in.
        let (taken, refused, first) = run(true, vec![png.clone(), gif, big]);
        assert_eq!(taken, [vec![png.clone()]]);
        assert_eq!(refused, [Refusal::Type]);
        assert_eq!(first, Some(Refusal::Type));

        let (taken, refused, first) = run(true, vec![png.clone()]);
        assert_eq!(taken, [vec![png]]);
        assert!(refused.is_empty());
        assert_eq!(first, None);
    }

    #[test]
    fn one_file_unless_multiple() {
        let a = Fake("a.png", "image/png", 5);
        let b = Fake("b.png", "image/png", 5);

        assert_eq!(run(false, vec![a.clone(), b.clone()]).0, [vec![a.clone()]]);
        assert_eq!(run(true, vec![a.clone(), b.clone()]).0, [vec![a, b]]);
    }

    #[test]
    fn nothing_taken_emits_only_the_refusal() {
        let (taken, refused, _) = run(true, vec![Fake("a.png", "image/png", 500)]);
        assert!(taken.is_empty());
        assert_eq!(refused, [Refusal::TooLarge]);
    }

    #[test]
    fn a_busy_zone_or_its_problem_is_said_over_a_drag() {
        let of = |busy, problem| zone_state(false, busy, problem, Over::Yes, true);
        assert_eq!(of(true, true), DropState::Busy);
        assert_eq!(of(false, true), DropState::Error);
        assert_eq!(of(false, false), DropState::Over);
        assert_eq!(
            zone_state(false, false, false, Over::No, true),
            DropState::Dragging
        );
        assert_eq!(
            zone_state(true, true, true, Over::Yes, true),
            DropState::Idle
        );
    }
}
