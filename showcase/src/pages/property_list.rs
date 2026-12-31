use yew::prelude::*;

use sockel_yew023::{
    EditKey, Gap, InlineEdit, InlineEditField, Picker, PickerOption, PropertyList, PropertyRow,
    SelectOption, SelectWidth, Stack, Time, TimeStyle, edit_key, now_seconds, property_list,
    property_row,
};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::Select as Control;
use crate::controls::{Demo, Text, Toggle, bind};

const STATUSES: [&str; 5] = ["triage", "ready", "running", "review", "done"];

#[function_component]
pub fn PropertyListPage() -> Html {
    let boxed = use_state(|| false);
    let disabled = use_state(|| false);
    let busy = use_state(|| false);
    let display = use_state(|| true);
    let keep = use_state(|| true);
    let text = use_state(|| Text::Short);
    let title = use_state(|| AttrValue::from("Redesign 2.8: `PropertyList`"));
    let kept = use_state(|| None::<AttrValue>);
    let owner = use_state(|| AttrValue::from(""));
    let description = use_state(|| {
        AttrValue::from("Label and value rows.\nA row edits in place, or opens a picker.")
    });
    let status = use_state(|| 2usize);
    let priority = use_state(|| 1usize);
    let commits = use_state(|| 0u32);
    let opened = use_state(now_seconds);

    let controls = html! {
        <>
            <Toggle label="boxed" value={*boxed} on_change={bind(&boxed)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="display" value={*display} on_change={bind(&display)} />
            <Toggle label="draft" value={*keep} on_change={bind(&keep)} />
            <Control<Text> label="Labels" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
        </>
    };

    let commit = |state: &UseStateHandle<AttrValue>| {
        let (state, commits) = (state.clone(), commits.clone());
        Callback::from(move |value: String| {
            state.set(value.into());
            commits.set(*commits + 1);
        })
    };
    let rename = {
        let (commit, kept) = (commit(&title), kept.clone());
        Callback::from(move |value: String| {
            kept.set(None);
            commit.emit(value);
        })
    };
    let keep_draft = {
        let kept = kept.clone();
        Callback::from(move |text: String| kept.set(Some(text.into())))
    };
    let unsaved = (*kept).clone().filter(|text| *keep && *text != *title);
    let pick = |state: &UseStateHandle<usize>| {
        let (state, commits) = (state.clone(), commits.clone());
        Callback::from(move |value: usize| {
            state.set(value);
            commits.set(*commits + 1);
        })
    };

    let code = snippet(
        &[],
        El::new("PropertyList")
            .text("label", "Card")
            .flag("boxed", *boxed)
            .child(
                El::new("PropertyRow").text("label", "Title").child(
                    El::new("InlineEdit")
                        .expr("value", "title")
                        .expr_if(*display, "display", "markdown(&title)")
                        .text("label", "Title")
                        .expr("on_commit", "rename")
                        .expr_if(*keep, "draft", "draft.clone()")
                        .expr_if(*keep, "on_input", "keep_draft")
                        .flag("disabled", *disabled)
                        .flag("busy", *busy),
                ),
            )
            .child(
                El::new("PropertyRow").text("label", "Status").child(
                    El::new("Picker<Status>")
                        .expr("options", "statuses")
                        .expr("value", "Some(status)")
                        .expr("on_change", "move_to")
                        .text("label", "Status")
                        .flag("fill", true),
                ),
            )
            .child(
                El::new("PropertyRow")
                    .text("label", "Description")
                    .flag("stacked", true)
                    .child(
                        El::new("InlineEdit")
                            .expr("value", "description")
                            .text("label", "Description")
                            .flag("multiline", true)
                            .expr("on_commit", "describe"),
                    ),
            ),
    );

    let label = |words: &str| AttrValue::from(text.of(words));
    let statuses: Vec<PickerOption<usize>> = STATUSES
        .iter()
        .enumerate()
        .map(|(i, name)| PickerOption::new(i, *name))
        .collect();
    let priorities = vec![
        SelectOption::new(0, "Low"),
        SelectOption::new(1, "Normal"),
        SelectOption::new(2, "High"),
    ];
    let enter = edit_key("Enter", false, false, false) == EditKey::Commit;

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `PropertyList` and `PropertyRow` to display an entity's attributes \
                   as aligned label-and-value rows that can be edited in place. By default fields \
                   read as plain text until hovered or focused (set `boxed` on `PropertyList` to \
                   show input borders at rest), and each row holds its height when switching \
                   between reading and editing. Put `InlineEdit` inside a `PropertyRow` for \
                   click-to-edit text—with optional formatted `display` while idle, `placeholder` \
                   when empty, and `multiline` for a textarea with Save and Cancel buttons; \
                   `on_input` reports the text as it is typed, and `draft` starts the next edit \
                   from unsaved text instead of the value—or \
                   place a `Picker` or `Select` (`fill`) that saves immediately on selection. \
                   Press Enter or blur to commit a single line, Ctrl+Enter or Cmd+Enter to save \
                   multiline text, and Escape to cancel. Try the controls below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <PropertyList label="Card" boxed={*boxed}>
                    <PropertyRow label={label("Title")}>
                        <InlineEdit value={(*title).clone()} label="Title" on_commit={rename}
                            display={display.then(|| code_spans(&title))}
                            draft={unsaved.clone()}
                            on_input={if *keep { keep_draft } else { Callback::noop() }}
                            disabled={*disabled} busy={*busy} />
                    </PropertyRow>
                    <PropertyRow label={label("Status")}>
                        <Picker<usize> options={statuses} value={Some(*status)} on_change={pick(&status)}
                            label="Status" fill=true disabled={*disabled} />
                    </PropertyRow>
                    <PropertyRow label={label("Priority")}>
                        <sockel_yew023::Select<usize> options={priorities} value={Some(*priority)}
                            on_change={pick(&priority)} label="Priority" width={SelectWidth::Fill}
                            disabled={*disabled} />
                    </PropertyRow>
                    <PropertyRow label={label("Owner")} hint="Empty until someone takes it">
                        <InlineEdit value={(*owner).clone()} label="Owner" placeholder="Nobody"
                            on_commit={commit(&owner)} disabled={*disabled} />
                    </PropertyRow>
                    <PropertyRow label={label("Created")}>
                        <span><Time at={*opened - 3 * 3600} style={TimeStyle::Ago} /></span>
                    </PropertyRow>
                    <PropertyRow label={label("Description")} stacked=true>
                        <InlineEdit value={(*description).clone()} label="Description" multiline=true
                            on_commit={commit(&description)} disabled={*disabled} />
                    </PropertyRow>
                </PropertyList>
                <code class={class::CLASS_CALL}>
                    { format!(
                        "property_list(boxed) → \"{}\" · property_row(true) → \"{}\" · InlineEditField::default().empty(empty).multiline(multiline).classes() → \"{}\"",
                        property_list(*boxed).to_string(),
                        property_row(true).to_string(),
                        InlineEditField::default().empty(owner.is_empty()).classes()
                            .to_string(),
                    ) }
                </code>
                <span class={class::CONTROL_LABEL}>
                    { format!(
                        "{}Committed {} times. Click a value—or Tab to it and press Enter—to edit. {} commits a single line, Escape cancels, and Ctrl/Cmd+Enter saves multiline text.",
                        unsaved.as_ref().map(|text| format!("Unsaved title: \"{text}\". ")).unwrap_or_default(),
                        *commits,
                        if enter { "Enter or blur" } else { "Blur" },
                    ) }
                </span>
            </Demo>
        </Stack>
    }
}

/// `text` with its backtick spans as code: the stand-in for an app's
/// markdown renderer.
fn code_spans(text: &str) -> Html {
    text.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 {
                html! { <code>{ part }</code> }
            } else {
                html! { { part } }
            }
        })
        .collect()
}
