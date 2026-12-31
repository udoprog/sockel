use yew::prelude::*;

use sockel_yew023::{
    Button, Chord, Gap, Kbd, Menu, MenuItem, Shortcut, ShortcutHelp, Stack, TextInput, is_apple,
    kbd, shortcut_applies, use_shortcut, use_shortcut_layer, use_shortcut_list,
};

use super::leptos::shortcuts as leptos;
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const CHORDS: &[(&str, &str)] = &[
    ("Mod+Enter", "Mod+Enter"),
    ("?", "?"),
    ("S (Shift+s)", "S"),
    ("Ctrl+Shift+k", "Ctrl+Shift+k"),
    ("ArrowDown", "ArrowDown"),
    ("Escape", "Escape"),
];

pub const ROWS: [&str; 4] = ["Inbox", "Boards", "Sessions", "Settings"];

/// What a shortcut or the demo asks of the page.
#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    Help(bool),
    Step(isize),
    Edit(bool),
    Nothing,
}

/// What the bindings tell the page.
#[derive(Clone, PartialEq)]
pub enum Said {
    /// A shortcut ran: its label, its key and what it does.
    Ran(&'static str, String, Act),
    Did(Act),
    /// How many are active.
    Listed(usize),
}

#[derive(Clone, PartialEq)]
pub struct Bound {
    pub editing: bool,
    pub enabled: bool,
    pub help: bool,
}

#[derive(Clone, PartialEq)]
pub struct Shown {
    pub chord: &'static str,
    pub decorative: bool,
    pub editing: bool,
    pub row: usize,
    pub last: String,
    pub listed: usize,
}

/// The page's shortcuts in a crate, each with its label and what it does.
macro_rules! page_shortcuts {
    ($sockel:ident, $enabled:expr) => {{
        use $sockel::Shortcut;
        let row = |keys, label| Shortcut::new(keys, label).group("Rows").enabled($enabled);
        let edit = |keys, label| Shortcut::new(keys, label).layer("edit").in_fields(true);
        [
            (
                Shortcut::new("?", "Show shortcuts").always(true),
                "Show shortcuts",
                Act::Help(true),
            ),
            (
                row("j", "Next row").or("ArrowDown"),
                "Next row",
                Act::Step(1),
            ),
            (
                row("k", "Previous row").or("ArrowUp"),
                "Previous row",
                Act::Step(-1),
            ),
            (row("e", "Edit the row"), "Edit the row", Act::Edit(true)),
            (
                row("S", "Shut down").group("Session"),
                "Shut down",
                Act::Nothing,
            ),
            (edit("Mod+Enter", "Save"), "Save", Act::Edit(false)),
            (
                edit("Escape", "Stop editing"),
                "Stop editing",
                Act::Edit(false),
            ),
        ]
    }};
}

pub(crate) use page_shortcuts;

#[derive(Properties, PartialEq)]
struct BindProps {
    shortcut: Shortcut,
    label: &'static str,
    act: Act,
    on_said: Callback<Said>,
}

#[function_component]
fn Bind(props: &BindProps) -> Html {
    let (label, act) = (props.label, props.act);
    use_shortcut(
        props.shortcut.clone(),
        props
            .on_said
            .reform(move |e: KeyboardEvent| Said::Ran(label, e.key(), act)),
    );
    Html::default()
}

#[derive(Properties, PartialEq)]
struct BindingsProps {
    bound: Bound,
    on_said: Callback<Said>,
}

#[function_component]
fn Bindings(props: &BindingsProps) -> Html {
    let on_said = &props.on_said;
    use_shortcut_layer("edit".into(), props.bound.editing);
    let listed = use_shortcut_list().len();
    {
        let on_said = on_said.clone();
        use_effect_with(listed, move |&listed| on_said.emit(Said::Listed(listed)));
    }
    let shortcuts = page_shortcuts!(sockel_yew023, props.bound.enabled);
    html! {
        <>
            { for shortcuts.into_iter().map(|(shortcut, label, act)| html! {
                <Bind {shortcut} {label} {act} on_said={on_said.clone()} />
            }) }
            <ShortcutHelp open={props.bound.help}
                on_dismiss={on_said.reform(|_| Said::Did(Act::Help(false)))} />
        </>
    }
}

#[derive(Properties, PartialEq)]
struct ShortcutsDemoProps {
    shown: Shown,
    on_act: Callback<Act>,
}

#[function_component]
fn ShortcutsDemo(props: &ShortcutsDemoProps) -> Html {
    let ShortcutsDemoProps { shown, on_act } = props;
    let typed = use_state(String::new);
    let parsed = Chord::parse(shown.chord);
    let applies = shortcut_applies(None, false, shown.editing.then_some("edit"), false);

    html! {
        <Stack>
            <span class={class::CONTROL_LABEL}>
                <Kbd keys={shown.chord} decorative={shown.decorative} />
                { format!(" · class: {} · aria-keyshortcuts: {} · normalized: {}", kbd().to_string(), parsed.aria(is_apple()), parsed.text()) }
            </span>
            <ul class={class::SAMPLE}>
                { for ROWS.iter().enumerate().map(|(n, name)| html! {
                    <li aria-current={(n == shown.row).then_some("true")}>
                        { if n == shown.row { format!("▸ {name}") } else { format!("  {name}") } }
                        if n == shown.row && shown.editing { { " (editing)" } }
                    </li>
                }) }
            </ul>
            <TextInput value={(*typed).clone()} on_input={bind(&typed)}
                label="Typing" placeholder="Typing here ignores j and k shortcuts" />
            <Menu text={html! { "Row actions" }} label="Row actions">
                <MenuItem keys="e">{ "Edit" }</MenuItem>
                <MenuItem keys="Mod+Enter" hint="saves">{ "Save" }</MenuItem>
                <MenuItem keys="S" danger=true>{ "Shut down" }</MenuItem>
            </Menu>
            <Button onclick={on_act.reform(|_| Act::Help(true))}>{ "Keyboard shortcuts" }</Button>
            <span class={class::CONTROL_LABEL}>
                { format!(
                    "Last triggered: {} · Base shortcuts are {} · {} active in help. Press ? to open help, j or k to move, and e to edit (press Ctrl/Cmd+Enter or Escape to leave edit mode).",
                    if shown.last.is_empty() { "none" } else { shown.last.as_str() },
                    if applies { "active" } else { "paused by the edit layer" },
                    shown.listed,
                ) }
            </span>
        </Stack>
    }
}

#[function_component]
pub fn ShortcutsPage() -> Html {
    let framework = use_framework();
    let chord = use_state(|| "Mod+Enter");
    let decorative = use_state(|| false);
    let editing = use_state(|| false);
    let enabled = use_state(|| true);
    let help = use_state(|| false);
    let row = use_state(|| 0usize);
    let last = use_state(String::new);
    let listed = use_state(|| 0usize);

    let on_said = {
        let (last, listed) = (last.clone(), listed.clone());
        let (help, editing, row) = (help.clone(), editing.clone(), row.clone());
        Callback::from(move |said: Said| {
            let act = match said {
                Said::Ran(label, key, act) => {
                    last.set(format!("{label} ({key})"));
                    act
                }
                Said::Did(act) => act,
                Said::Listed(count) => {
                    listed.set(count);
                    Act::Nothing
                }
            };
            match act {
                Act::Help(on) => help.set(on),
                Act::Edit(on) => editing.set(on),
                Act::Step(by) => {
                    row.set((*row as isize + by).rem_euclid(ROWS.len() as isize) as usize);
                }
                Act::Nothing => {}
            }
        })
    };

    let controls = html! {
        <>
            <Select<&'static str> label="keys" options={CHORDS} value={*chord} on_change={bind(&chord)} />
            <Toggle label="decorative" value={*decorative} on_change={bind(&decorative)} />
            <Toggle label="Editing layer" value={*editing} on_change={bind(&editing)} />
            <Toggle label="Row keys enabled" value={*enabled} on_change={bind(&enabled)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[
            "use_shortcut(Shortcut::new(\"?\", \"Show shortcuts\").always(true), open_help);".into(),
            "use_shortcut(Shortcut::new(\"j\", \"Next row\").or(\"ArrowDown\").group(\"Rows\"), next);".into(),
            "use_shortcut(Shortcut::new(\"Mod+Enter\", \"Save\").layer(\"edit\").in_fields(true), save);".into(),
            "use_shortcut_layer(\"edit\".into(), editing);".into(),
        ],
        El::new("")
            .child(
                El::new("Kbd")
                    .text("keys", &chord)
                    .flag("decorative", *decorative),
            )
            .child(
                El::new("MenuItem")
                    .text("keys", "e")
                    .line("{ \"Edit\" }"),
            )
            .child(
                El::new("ShortcutHelp")
                    .expr("open", "help")
                    .expr("on_dismiss", "close_help"),
            ),
    );

    let shown = Shown {
        chord: *chord,
        decorative: *decorative,
        editing: *editing,
        row: *row,
        last: (*last).clone(),
        listed: *listed,
    };
    let bound = Bound {
        editing: *editing,
        enabled: *enabled,
        help: *help,
    };
    let on_act = on_said.reform(Said::Did);
    // The bindings once: the frames draw the demo twice.
    let (demo, bindings) = match framework {
        Framework::Yew023 => (
            html! { <ShortcutsDemo {shown} {on_act} /> },
            html! { <Bindings {bound} {on_said} /> },
        ),
        Framework::Leptos08 => (
            html! {
                <Island<Shown, Act> state={shown} on_event={on_act}
                    view={leptos::demo as fn(_, _) -> _} />
            },
            html! {
                <Island<Bound, Said> state={bound} on_event={on_said}
                    view={leptos::bindings as fn(_, _) -> _} />
            },
        ),
    };

    html! {
        <>
            <Stack gap={Gap::Loose}>
                <p class={class::PROSE}>
                    { prose("Register keyboard shortcuts with `use_shortcut` and a `Shortcut` \
                       definition—bindings are automatically ignored while typing in an input \
                       field unless marked with `.in_fields(true)`. Use `use_shortcut_layer` to \
                       scope shortcuts to an active mode or view (the most recently activated \
                       layer takes priority), and render `ShortcutHelp` to list active bindings \
                       from the same registry so your help dialog never goes out of date. \
                       Display key combinations with `Kbd` (which renders Apple symbols on \
                       macOS and iOS and key names elsewhere) or with the `keys` prop on \
                       `MenuItem`. Try pressing `?`, `j`, `k`, or `e` below, adjust the \
                       controls, and copy the generated Yew markup from the Code panel.") }
                </p>
                <Demo {controls} {code}>{ demo }</Demo>
            </Stack>
            { bindings }
        </>
    }
}
