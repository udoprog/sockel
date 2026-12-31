use yew::prelude::*;

use sockel_yew023::{DropState, DropZone, Gap, Refusal, Stack, accepts, drop_zone, refusal};

use super::leptos::files as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const ACCEPTS: &[(&str, &str)] = &[
    ("Images", "image/*"),
    ("Documents", ".pdf,.txt"),
    ("Anything", ""),
];
const SIZES: &[(&str, Option<u64>)] = &[("No limit", None), ("1 KB", Some(1024))];

/// What the page's controls set.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub accept: &'static str,
    pub max_size: Option<u64>,
    pub words: String,
    pub multiple: bool,
    pub pick: bool,
    pub paste: bool,
    pub tall: bool,
    pub busy: bool,
    pub error: bool,
    pub disabled: bool,
}

/// What the zone told: the names of the files it took, or why it did not.
pub enum Told {
    Taken(Vec<String>),
    Refused(Refusal),
}

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

#[function_component]
pub fn DropZonePage() -> Html {
    let framework = use_framework();
    let accept = use_state(|| "image/*");
    let max_size = use_state(|| None::<u64>);
    let text = use_state(|| Text::Short);
    let multiple = use_state(|| false);
    let pick = use_state(|| true);
    let paste = use_state(|| false);
    let tall = use_state(|| false);
    let busy = use_state(|| false);
    let error = use_state(|| false);
    let disabled = use_state(|| false);
    let taken = use_state(String::new);
    let refused = use_state(|| None::<Refusal>);

    let controls = html! {
        <>
            <Select<&'static str> label="accept" options={ACCEPTS} value={*accept} on_change={bind(&accept)} />
            <Select<Option<u64>> label="max_size" options={SIZES} value={*max_size} on_change={bind(&max_size)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="multiple" value={*multiple} on_change={bind(&multiple)} />
            <Toggle label="pick" value={*pick} on_change={bind(&pick)} />
            <Toggle label="paste" value={*paste} on_change={bind(&paste)} />
            <Toggle label="tall" value={*tall} on_change={bind(&tall)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="error" value={*error} on_change={bind(&error)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };

    let words = text.of("Drop images here");
    let code = snippet_in(
        framework,
        &[],
        El::new("DropZone")
            .text_if(!accept.is_empty(), "accept", &accept)
            .expr_if(max_size.is_some(), "max_size", "Some(1024)")
            .flag("multiple", *multiple)
            .flag("paste", *paste)
            .flag("tall", *tall)
            .expr_if(*pick, "pick", "\"Choose a file\"")
            .expr_if(
                *busy,
                "busy",
                match framework {
                    Framework::Yew023 => "Some(\"Uploading\".into())",
                    Framework::Leptos08 => "\"Uploading\"",
                },
            )
            .expr_if(
                *error,
                "error",
                match framework {
                    Framework::Yew023 => "Some(\"Upload failed\".into())",
                    Framework::Leptos08 => "\"Upload failed\"",
                },
            )
            .flag("disabled", *disabled)
            .expr("on_files", "on_files")
            .expr("on_refused", "on_refused")
            .line_if(!words.is_empty(), text_node(&words)),
    );

    let on_names = {
        let taken = taken.clone();
        let refused = refused.clone();
        Callback::from(move |files: Vec<String>| {
            refused.set(None);
            taken.set(files.join(", "));
        })
    };
    let on_refused = bind_some(&refused);

    let state = if *disabled {
        DropState::Idle
    } else if *busy {
        DropState::Busy
    } else if *error {
        DropState::Error
    } else {
        DropState::Idle
    };

    let zone = match framework {
        Framework::Yew023 => {
            let on_files = on_names
                .reform(|files: Vec<web_sys::File>| files.iter().map(|file| file.name()).collect());
            html! {
                <DropZone accept={*accept} max_size={*max_size} multiple={*multiple} paste={*paste} tall={*tall}
                    pick={pick.then_some(AttrValue::Static("Choose a file"))}
                    busy={busy.then_some(AttrValue::Static("Uploading"))}
                    error={error.then_some(AttrValue::Static("Upload failed"))}
                    disabled={*disabled} {on_files} {on_refused}>
                    <p class={class::CONTROL_LABEL}>{ words }</p>
                </DropZone>
            }
        }
        Framework::Leptos08 => {
            let state = Shown {
                accept: *accept,
                max_size: *max_size,
                words,
                multiple: *multiple,
                pick: *pick,
                paste: *paste,
                tall: *tall,
                busy: *busy,
                error: *error,
                disabled: *disabled,
            };
            let on_event = Callback::from(move |told: Told| match told {
                Told::Taken(names) => on_names.emit(names),
                Told::Refused(why) => on_refused.emit(why),
            });
            html! {
                <Island<Shown, Told> {state} {on_event}
                    view={leptos::drop_zone as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `DropZone` to let users drop, paste, or pick files for upload \
                   without resizing the surrounding area. Drag-over, refusal, `busy`, and `error` \
                   states render as an overlay inside the zone's existing border, so no message \
                   or transition changes its dimensions. Pass `on_files` to handle accepted \
                   `Vec<web_sys::File>` entries, `accept` (MIME types or extensions such as \
                   `\"image/*\"` or `\".pdf,.txt\"`), optional `max_size` in bytes, `multiple`, \
                   and `on_refused` to react to `Refusal::Type` or `Refusal::TooLarge`. Pass \
                   `pick` to include a file-picker button, `paste` to accept pasted files outside \
                   text inputs, and `tall` to keep the overlay label visible when the zone \
                   scrolls. Try the controls below and copy the generated Yew markup from the \
                   Code panel.") }
            </p>
            <Demo {controls} {code}>
                { zone }
                <span class={class::CONTROL_LABEL}>
                    { format!("Accepted files: {}", if taken.is_empty() { "none" } else { taken.as_str() }) }
                </span>
                <span class={class::CONTROL_LABEL}>{ format!("Last refusal: {:?}", *refused) }</span>
                <code class={class::CLASS_CALL}>
                    { format!("accepts({:?}, \"a.png\", \"image/png\") → {}", *accept, accepts(&accept, "a.png", "image/png")) }
                </code>
                <code class={class::CLASS_CALL}>
                    { format!("refusal({:?}, {:?}, \"a.png\", \"image/png\", 2048) → {:?}", *accept, *max_size, refusal(&accept, *max_size, "a.png", "image/png", 2048)) }
                </code>
                { shown("drop_zone(state, disabled)", &drop_zone(state, *disabled)) }
            </Demo>
        </Stack>
    }
}

fn bind_some<T: Clone + 'static>(state: &UseStateHandle<Option<T>>) -> Callback<T> {
    let state = state.clone();
    Callback::from(move |value| state.set(Some(value)))
}
