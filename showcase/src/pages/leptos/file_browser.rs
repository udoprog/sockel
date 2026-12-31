use leptos::prelude::*;
use sockel_leptos08::{
    Button, Cluster, FileBrowser, ListRequest, Listing, ListingEntry, Place, Stack,
};
use sockel_yew023 as y;

use super::{Fields, Twin};
use crate::class;
use crate::pages::file_browser::{Setup, answer};

const STAR: &str =
    r#"<path d="M8 1.5l1.9 4 4.3.5-3.2 3 .9 4.3L8 11.1l-3.9 2.2.9-4.3-3.2-3 4.3-.5z"/>"#;

fn app_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor"
            stroke-width="1.5" stroke-linejoin="round" aria-hidden="true" focusable="false"
            inner_html=STAR></svg>
    }
}

fn entry(entry: y::ListingEntry) -> ListingEntry {
    let to = ListingEntry::new(entry.name, entry.kind.twin());
    match entry.size {
        Some(size) => to.size(size),
        None => to,
    }
}

fn place(place: y::Place) -> Place {
    let to = Place::new(place.kind.twin(), place.path);
    match place.label {
        Some(label) => to.label(label).icon(app_icon),
        None => to,
    }
}

fn listing(from: y::Listing) -> Listing {
    let mut to = Listing::new(from.path, from.separator)
        .entries(from.entries.into_iter().map(entry).collect())
        .places(from.places.into_iter().map(place).collect());
    to.parent = from.parent;
    to.file = from.file;
    to.notice = from.notice;
    to
}

fn list(request: ListRequest) {
    let result = answer(&request.path, request.nearest);
    request.reply.run(result.map(listing));
}

pub fn file_browser(state: ArcRwSignal<Setup>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let open = RwSignal::new(false);
    let chosen = RwSignal::new(None::<String>);
    let sample = move || match chosen.get() {
        Some(path) => format!("Chosen: {path}"),
        None => "Nothing chosen yet".to_owned(),
    };
    view! {
        <Stack>
            <Cluster>
                <Button on_click=move |_| open.set(true) testid="file-browser-open">
                    "Browse…"
                </Button>
            </Cluster>
            <p class=class::SAMPLE>{sample}</p>
            <FileBrowser open mode=set.twin(|s| s.mode) title=set.get(|s| s.title().to_owned())
                path=set.get(|s| s.path().to_owned())
                extensions=set.get(|s| s.extensions().map(str::to_owned).collect::<Vec<_>>())
                list=list
                on_choose=move |path| {
                    chosen.set(Some(path));
                    open.set(false);
                }
                on_dismiss=move |()| open.set(false) testid="file-browser" />
        </Stack>
    }
    .into_any()
}
