use yew::prelude::*;

use sockel_yew023::{
    Button, Chord, Gap, Kbd, Menu, MenuItem, Shortcut, ShortcutHelp, Stack, TextInput, is_apple,
    kbd, shortcut_applies, use_shortcut, use_shortcut_layer, use_shortcut_list,
};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::{Demo, Select, Toggle, bind};

const CHORDS: &[(&str, &str)] = &[
    ("Mod+Enter", "Mod+Enter"),
    ("?", "?"),
    ("S (Shift+s)", "S"),
    ("Ctrl+Shift+k", "Ctrl+Shift+k"),
    ("ArrowDown", "ArrowDown"),
    ("Escape", "Escape"),
];

const ROWS: [&str; 4] = ["Inbox", "Boards", "Sessions", "Settings"];

#[function_component]
pub fn ShortcutsPage() -> Html {
    let chord = use_state(|| "Mod+Enter");
    let decorative = use_state(|| false);
    let editing = use_state(|| false);
    let enabled = use_state(|| true);
    let help = use_state(|| false);
    let row = use_state(|| 0usize);
    let last = use_state(String::new);

    // The page's bindings, once (the frames below draw its demo twice).
    let said = |label: &'static str, then: Callback<()>| {
        let last = last.clone();
        Callback::from(move |e: KeyboardEvent| {
            last.set(format!("{label} ({})", e.key()));
            then.emit(());
        })
    };
    let step = |by: isize| {
        let row = row.clone();
        Callback::from(move |()| {
            row.set((*row as isize + by).rem_euclid(ROWS.len() as isize) as usize);
        })
    };
    let set = |state: &UseStateHandle<bool>, value: bool| {
        let state = state.clone();
        Callback::from(move |()| state.set(value))
    };
    use_shortcut(
        Shortcut::new("?", "Show shortcuts").always(true),
        said("Show shortcuts", set(&help, true)),
    );
    use_shortcut(
        Shortcut::new("j", "Next row")
            .or("ArrowDown")
            .group("Rows")
            .enabled(*enabled),
        said("Next row", step(1)),
    );
    use_shortcut(
        Shortcut::new("k", "Previous row")
            .or("ArrowUp")
            .group("Rows")
            .enabled(*enabled),
        said("Previous row", step(-1)),
    );
    use_shortcut(
        Shortcut::new("e", "Edit the row")
            .group("Rows")
            .enabled(*enabled),
        said("Edit the row", set(&editing, true)),
    );
    use_shortcut(
        Shortcut::new("S", "Shut down")
            .group("Session")
            .enabled(*enabled),
        said("Shut down", Callback::noop()),
    );
    use_shortcut(
        Shortcut::new("Mod+Enter", "Save")
            .layer("edit")
            .in_fields(true),
        said("Save", set(&editing, false)),
    );
    use_shortcut(
        Shortcut::new("Escape", "Stop editing")
            .layer("edit")
            .in_fields(true),
        said("Stop editing", set(&editing, false)),
    );
    use_shortcut_layer("edit".into(), *editing);
    let listed = use_shortcut_list().len();
    let typed = use_state(String::new);

    let controls = html! {
        <>
            <Select<&'static str> label="keys" options={CHORDS} value={*chord} on_change={bind(&chord)} />
            <Toggle label="decorative" value={*decorative} on_change={bind(&decorative)} />
            <Toggle label="Editing layer" value={*editing} on_change={bind(&editing)} />
            <Toggle label="Row keys enabled" value={*enabled} on_change={bind(&enabled)} />
        </>
    };

    let code = snippet(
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

    let close = {
        let help = help.clone();
        Callback::from(move |_| help.set(false))
    };
    let open = {
        let help = help.clone();
        Callback::from(move |_| help.set(true))
    };
    let parsed = Chord::parse(&chord);
    let applies = shortcut_applies(None, false, editing.then_some("edit"), false);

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
                <Demo {controls} {code}>
                    <Stack>
                        <span class={class::CONTROL_LABEL}>
                            <Kbd keys={*chord} decorative={*decorative} />
                            { format!(" · class: {} · aria-keyshortcuts: {} · normalized: {}", kbd().to_string(), parsed.aria(is_apple()), parsed.text()) }
                        </span>
                        <ul class={class::SAMPLE}>
                            { for ROWS.iter().enumerate().map(|(n, name)| html! {
                                <li aria-current={(n == *row).then_some("true")}>
                                    { if n == *row { format!("▸ {name}") } else { format!("  {name}") } }
                                    if n == *row && *editing { { " (editing)" } }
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
                        <Button onclick={open}>{ "Keyboard shortcuts" }</Button>
                        <span class={class::CONTROL_LABEL}>
                            { format!(
                                "Last triggered: {} · Base shortcuts are {} · {listed} active in help. Press ? to open help, j or k to move, and e to edit (press Ctrl/Cmd+Enter or Escape to leave edit mode).",
                                if last.is_empty() { "none" } else { last.as_str() },
                                if applies { "active" } else { "paused by the edit layer" },
                            ) }
                        </span>
                    </Stack>
                </Demo>
            </Stack>
            <ShortcutHelp open={*help} on_dismiss={close} />
        </>
    }
}
