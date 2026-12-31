use leptos::prelude::*;
use sockel_leptos08::{
    Button, Chord, Kbd, Menu, MenuItem, ShortcutHelp, Stack, TextInput, is_apple, kbd,
    shortcut_applies, use_shortcut, use_shortcut_layer, use_shortcut_list,
};

use super::Fields;
use crate::class;
use crate::pages::shortcuts::{Act, Bound, ROWS, Said, Shown, page_shortcuts};

/// The page's shortcuts, once, and their help.
pub fn bindings(state: ArcRwSignal<Bound>, on_said: Callback<Said>) -> AnyView {
    let set = Fields::new(state);
    let enabled = set.get(|s| s.enabled);
    for (at, (_, label, act)) in page_shortcuts!(sockel_leptos08, true)
        .into_iter()
        .enumerate()
    {
        let shortcut = Signal::derive(move || {
            let all = page_shortcuts!(sockel_leptos08, enabled.get());
            all[at].0.clone()
        });
        use_shortcut(shortcut, move |e: web_sys::KeyboardEvent| {
            on_said.run(Said::Ran(label, e.key(), act));
        });
    }
    use_shortcut_layer("edit".to_owned(), set.get(|s| s.editing));
    let listed = use_shortcut_list();
    Effect::new(move |_| on_said.run(Said::Listed(listed.read().len())));
    view! {
        <ShortcutHelp open=set.get(|s| s.help)
            on_dismiss=move |_| on_said.run(Said::Did(Act::Help(false))) />
    }
    .into_any()
}

pub fn demo(state: ArcRwSignal<Shown>, on_act: Callback<Act>) -> AnyView {
    let set = Fields::new(state);
    let typed = RwSignal::new(String::new());
    let chord = set.get(|s| s.chord);
    let named = move || {
        let parsed = Chord::parse(chord.get());
        format!(
            " · class: {} · aria-keyshortcuts: {} · normalized: {}",
            kbd(),
            parsed.aria(is_apple()),
            parsed.text()
        )
    };
    let rows = ROWS.iter().enumerate().map(move |(n, name)| {
        let here = set.get(move |s| s.row == n);
        let editing = set.get(move |s| s.row == n && s.editing);
        view! {
            <li aria-current=move || here.get().then_some("true")>
                {move || if here.get() { format!("▸ {name}") } else { format!("  {name}") }}
                {move || editing.get().then_some(" (editing)")}
            </li>
        }
    });
    let shown = set.get(Shown::clone);
    let status = move || {
        let shown = shown.get();
        let applies = shortcut_applies(None, false, shown.editing.then_some("edit"), false);
        format!(
            "Last triggered: {} · Base shortcuts are {} · {} active in help. Press ? to open help, j or k to move, and e to edit (press Ctrl/Cmd+Enter or Escape to leave edit mode).",
            if shown.last.is_empty() {
                "none"
            } else {
                &shown.last
            },
            if applies {
                "active"
            } else {
                "paused by the edit layer"
            },
            shown.listed,
        )
    };
    view! {
        <Stack>
            <span class=class::CONTROL_LABEL>
                <Kbd keys=Signal::derive(move || chord.get().to_owned())
                    decorative=set.get(|s| s.decorative) />
                {named}
            </span>
            <ul class=class::SAMPLE>{rows.collect_view()}</ul>
            <TextInput value=typed on_input=move |v| typed.set(v)
                label="Typing" placeholder="Typing here ignores j and k shortcuts" />
            <Menu text=|| "Row actions" label="Row actions">
                <MenuItem keys="e">"Edit"</MenuItem>
                <MenuItem keys="Mod+Enter" hint="saves">"Save"</MenuItem>
                <MenuItem keys="S" danger=true>"Shut down"</MenuItem>
            </Menu>
            <Button on_click=move |_| on_act.run(Act::Help(true))>"Keyboard shortcuts"</Button>
            <span class=class::CONTROL_LABEL>{status}</span>
        </Stack>
    }
    .into_any()
}
