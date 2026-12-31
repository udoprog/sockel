use yew::prelude::*;

use super::leptos::toasts as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Button, Field, Gap, Glyph, Icon, SaveBar, SaveBarBox, Stack, TextInput, Toast, ToastHost, Tone,
    field_describedby, toast, toast_host,
};

use super::fields::use_control_id;

use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const TONES: &[(&str, Tone)] = &[
    ("Neutral", Tone::Neutral),
    ("Accent", Tone::Accent),
    ("Success", Tone::Success),
    ("Warning", Tone::Warning),
    ("Danger", Tone::Danger),
];

const DURATIONS: &[(&str, u32)] = &[("8 s", 8000), ("3 s", 3000), ("Until dismissed", 0)];

/// What the page's controls set of a toast.
#[derive(Clone, Copy, PartialEq)]
pub struct Shown {
    pub tone: Tone,
    pub text: Text,
    pub icon: bool,
    pub action: bool,
    pub shortcut: bool,
    pub live: bool,
    pub raised: bool,
    pub duration: u32,
}

/// What a toast told.
pub enum Told {
    Undone,
    Dismissed,
}

/// What the page's controls set of a save bar.
#[derive(Clone, Copy, PartialEq)]
pub struct Bar {
    pub dirty: bool,
    pub busy: bool,
    pub disabled: bool,
    pub discard: bool,
    pub sticky: bool,
    pub text: Text,
    pub status: Text,
}

/// What a save bar told.
pub enum BarTold {
    Saved,
    Discarded,
}

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

#[function_component]
pub fn ToastPage() -> Html {
    let framework = use_framework();
    let tone = use_state(|| Tone::Accent);
    let text = use_state(|| Text::Short);
    let icon = use_state(|| true);
    let action = use_state(|| true);
    let shortcut = use_state(|| false);
    let live = use_state(|| false);
    let raised = use_state(|| false);
    let duration = use_state(|| 8000);
    let shows = use_state(|| 0);
    let undone = use_state(|| 0);

    let controls = html! {
        <>
            <Select<Tone> label="tone" options={TONES} value={*tone} on_change={bind(&tone)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="icon" value={*icon} on_change={bind(&icon)} />
            <Toggle label="action" value={*action} on_change={bind(&action)} />
            <Toggle label="shortcut" value={*shortcut} on_change={bind(&shortcut)} />
            <Select<u32> label="duration" options={DURATIONS} value={*duration} on_change={bind(&duration)} />
            <Toggle label="raised" value={*raised} on_change={bind(&raised)} />
            <Toggle label="Live toast" value={*live} on_change={bind(&live)} />
        </>
    };

    let on_action = {
        let (live, undone) = (live.clone(), undone.clone());
        Callback::from(move |()| {
            undone.set(*undone + 1);
            live.set(false);
        })
    };
    let on_dismiss = {
        let live = live.clone();
        Callback::from(move |()| live.set(false))
    };

    let words = text.of("Removed 3 items");
    let glyph = || icon.then(|| html! { <Icon glyph={Glyph::Check} /> });
    let code = snippet_in(
        framework,
        &[],
        El::new("ToastHost").flag("raised", *raised).child(
            El::new("Toast")
                .expr_if(*tone != Tone::Accent, "tone", format!("Tone::{:?}", *tone))
                .expr_if(
                    *icon,
                    "icon",
                    match framework {
                        Framework::Yew023 => "html! { <Icon glyph={Glyph::Check} /> }",
                        Framework::Leptos08 => "|| view! { <Icon glyph=Glyph::Check /> }",
                    },
                )
                .text_if(*action, "action", "Undo")
                .expr_if(*action, "on_action", "on_undo")
                .expr("on_dismiss", "on_dismiss")
                .expr_if(*duration != 8000, "duration", duration.to_string())
                .flag("shortcut", *shortcut)
                .line_if(!words.is_empty(), text_node(&words)),
        ),
    );

    let (sample, live) = match framework {
        Framework::Yew023 => (
            html! {
                <Toast tone={*tone} icon={glyph()} duration=0
                    action={action.then_some(AttrValue::Static("Undo"))}>
                    { words.clone() }
                </Toast>
            },
            html! {
                <>
                if *live {
                    <ToastHost raised={*raised}>
                        <Toast key={*shows} tone={*tone} icon={glyph()} duration={*duration}
                            shortcut={*shortcut}
                            action={action.then_some(AttrValue::Static("Undo"))}
                            on_action={on_action.clone()} on_dismiss={on_dismiss.clone()}>
                            { words.clone() }
                        </Toast>
                    </ToastHost>
                }
                </>
            },
        ),
        Framework::Leptos08 => {
            let state = Shown {
                tone: *tone,
                text: *text,
                icon: *icon,
                action: *action,
                shortcut: *shortcut,
                live: *live,
                raised: *raised,
                duration: *duration,
            };
            let on_event = Callback::from(move |told: Told| match told {
                Told::Undone => on_action.emit(()),
                Told::Dismissed => on_dismiss.emit(()),
            });
            (
                html! {
                    <Island<Shown, Told> {state} on_event={Callback::noop()}
                        view={leptos::toast as fn(_, _) -> _} />
                },
                html! {
                    <Island<Shown, Told> {state} {on_event}
                        view={leptos::live as fn(_, _) -> _} />
                },
            )
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Toast` inside a `ToastHost` to show brief feedback after an action, \
                   optionally with an undo button. `ToastHost` portals toasts to the bottom of the \
                   window in a polite live region so they never shift page layout (set `raised` to \
                   lift them above a bottom bar). On `Toast`, pass a unique `key` per message, \
                   choose a `tone` (default `Tone::Accent`), set `duration` in milliseconds \
                   (default `TOAST_MS`, `8000` ms, or `0` until dismissed), and provide `action`, \
                   `on_action`, and `on_dismiss`. Hovering or focusing a toast pauses its timer, and \
                   enabling `shortcut` wires Ctrl+Z or Cmd+Z outside text inputs to trigger the \
                   action. Use the controls below—including Live toast—and copy the generated Yew \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("toast(tone)", &toast(*tone)) }
                { shown("toast_host(raised)", &toast_host(*raised)) }
                { sample }
                <div class={class::SAMPLE}>{ "Page content beneath the toast host" }</div>
                { live }
                <span class={class::CONTROL_LABEL}>
                    { format!("Undone {} times. Toggle Live toast to show it fixed at the bottom of the window, hover it to pause its timer, or press Ctrl+Z when shortcut is enabled.", *undone) }
                </span>
            </Demo>
        </Stack>
    }
}

#[function_component]
pub fn SaveBarPage() -> Html {
    let framework = use_framework();
    let dirty = use_state(|| true);
    let busy = use_state(|| false);
    let disabled = use_state(|| false);
    let discard = use_state(|| true);
    let sticky = use_state(|| false);
    let text = use_state(|| Text::Short);
    let status = use_state(|| Text::Empty);
    let saves = use_state(|| 0);
    let name = use_state(|| AttrValue::from("Ada"));
    let name_id = use_control_id();

    let controls = html! {
        <>
            <Toggle label="dirty" value={*dirty} on_change={bind(&dirty)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="on_discard" value={*discard} on_change={bind(&discard)} />
            <Toggle label="sticky" value={*sticky} on_change={bind(&sticky)} />
            <Select<Text> label="label" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Select<Text> label="status" options={Text::OPTIONS} value={*status} on_change={bind(&status)} />
        </>
    };

    let on_save = {
        let saves = saves.clone();
        Callback::from(move |_: MouseEvent| saves.set(*saves + 1))
    };
    let on_discard = Callback::from(|_: MouseEvent| ());
    let on_name = {
        let (name, dirty) = (name.clone(), dirty.clone());
        Callback::from(move |value: String| {
            name.set(value.into());
            dirty.set(true);
        })
    };

    let label = text.of("Unsaved changes");
    let status_text = status.of("Could not save: offline");
    let code = snippet_in(
        framework,
        &[],
        El::new("SaveBar")
            .flag("dirty", *dirty)
            .flag("busy", *busy)
            .flag("disabled", *disabled)
            .text_if(*text != Text::Short, "label", &label)
            .expr_if(
                *status != Text::Empty,
                "status",
                match framework {
                    Framework::Yew023 => "html! { <span>{ error }</span> }",
                    Framework::Leptos08 => "move || view! { <span>{error}</span> }",
                },
            )
            .expr_if(*discard, "on_discard", "on_discard")
            .expr("on_save", "on_save")
            .flag("sticky", *sticky),
    );

    let bar = match framework {
        Framework::Yew023 => html! {
                <SaveBar dirty={*dirty} busy={*busy} disabled={*disabled} sticky={*sticky}
                    label={(*text != Text::Short).then_some(label)}
                    status={html! { { status_text } }}
                    on_save={on_save.clone()}
                    on_discard={discard.then_some(on_discard)}>
                    <Button>{ "Preview" }</Button>
                </SaveBar>
        },
        Framework::Leptos08 => {
            let state = Bar {
                dirty: *dirty,
                busy: *busy,
                disabled: *disabled,
                discard: *discard,
                sticky: *sticky,
                text: *text,
                status: *status,
            };
            let on_event = {
                let saves = saves.clone();
                Callback::from(move |told: BarTold| {
                    if let BarTold::Saved = told {
                        saves.set(*saves + 1);
                    }
                })
            };
            html! {
                <Island<Bar, BarTold> {state} {on_event}
                    view={leptos::save_bar as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SaveBar` at the bottom of a form to surface unsaved changes with \
                   Save and Discard buttons. It always reserves its height in the layout and hides \
                   visually when `dirty` is false, so editing the first field never shifts content \
                   below the form. Pass `on_save`, optional `on_discard`, `busy` while saving, \
                   `status` for save errors, and any extra buttons as children; set `sticky` to \
                   pin it to the bottom of a scrolling container while automatically scrolling \
                   focused fields clear of it. By default `guard` is enabled and holds an \
                   `UnloadGuard` (also available via `use_unload_guard`) while `dirty` is true so \
                   the browser warns before closing the tab. Try the controls below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("SaveBarBox::default().dirty(dirty).sticky(sticky).classes()", &SaveBarBox::default().dirty(*dirty).sticky(*sticky).classes()) }
                <Field id={name_id.clone()} label={html! { "Name" }}
                    hint={html! { "When sticky is enabled in a short window, focusing this field scrolls it clear of the save bar." }}>
                    <TextInput id={name_id.clone()} value={(*name).clone()} on_input={on_name}
                        describedby={field_describedby(&name_id, true, false)} />
                </Field>
                { bar }
                <div class={class::SAMPLE}>{ "Content after the form" }</div>
                <span class={class::CONTROL_LABEL}>
                    { format!("Saved {} times. The bar holds its height even when clean, and the browser unload warning stays active only while dirty.", *saves) }
                </span>
            </Demo>
        </Stack>
    }
}
