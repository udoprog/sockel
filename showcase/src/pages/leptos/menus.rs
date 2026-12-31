use leptos::prelude::*;
use sockel_leptos08::{
    Button, ButtonVariant, Cluster, ContextMenu, DataTips, Dialog, Dot, ElementRef, Glyph, Icon,
    Justify, Menu, MenuCheck, MenuHeading, MenuItem, MenuNote, MenuPopup, MenuProps, MenuRadio,
    MenuSeparator, MenuWidth, RowAction, RowActions, RowActionsProps, SplitButton, Stack,
    TextInput, Tone,
};

use super::Fields;
use crate::class;
use crate::controls::Text;
use crate::pages::menus::{ContextDemo, Items, MenuDemo, PopupDemo, RowDemo, SplitDemo};

fn glyph(glyph: Glyph) -> ViewFn {
    (move || view! { <Icon glyph /> }).into()
}

/// The sample items, with state of their own so a check or radio can be
/// picked in each frame.
fn sample_items(items: Signal<Items>, text: Signal<Text>, disabled: Signal<bool>) -> impl IntoView {
    let wrap = RwSignal::new(true);
    let sort = RwSignal::new(0usize);
    let radio = move |n: usize, name: &'static str| {
        view! {
            <MenuRadio checked=Signal::derive(move || sort.get() == n) on_pick=move |()| sort.set(n)>
                {name}
            </MenuRadio>
        }
    };
    move || match items.get() {
        Items::Empty => {
            view! { <MenuNote testid="menu-empty">"Nothing to do here."</MenuNote> }.into_any()
        }
        Items::Actions => view! {
            <MenuHeading>"Edit"</MenuHeading>
            <MenuItem icon=glyph(Glyph::Plus) hint="Ctrl+D">
                {move || text.get().of("Duplicate")}
            </MenuItem>
            <MenuItem detail="Keeps its history">"Rename"</MenuItem>
            <MenuItem disabled>"Move to…"</MenuItem>
            <MenuItem>"Copy link"</MenuItem>
            <MenuItem label="Copy the file's full path">"Copy path"</MenuItem>
            <MenuItem lead=|| view! { <Dot tone=Tone::Danger /> }>"Mark red"</MenuItem>
            <MenuItem hint="G" end=glyph(Glyph::Check)>"Show grid"</MenuItem>
            <MenuItem icon=glyph(Glyph::Search) label="Find"
                title="A glyph-only row: no text part, the glyph centred" />
            <MenuItem href="#menu" current=true detail="A link row, the page shown">
                "Open this page"
            </MenuItem>
            <MenuItem href="https://example.org/" new_tab=true detail="A link row in a new tab"
                detail_html=|| view! { " · " <em>"example.org"</em> }>
                "Look it up"
            </MenuItem>
            <MenuItem href="data:text/plain,sockel" download=true title="Saves a small text file"
                detail="A link row that downloads">
                "Download"
            </MenuItem>
            <MenuSeparator />
            <MenuItem danger=true tip="Delete this file">"Delete"</MenuItem>
        }
        .into_any(),
        Items::Choices => view! {
            <MenuCheck checked=wrap on_change=move |on| wrap.set(on) disabled
                icon=glyph(Glyph::Search)>
                "Wrap lines"
            </MenuCheck>
            <MenuSeparator />
            <MenuHeading>"Sort by"</MenuHeading>
            {radio(0, "Name")}
            {radio(1, "Date")}
            {radio(2, "Size")}
        }
        .into_any(),
    }
}

/// A tool whose click toggles it and whose right-click opens its sizes,
/// the checked one focused on open.
#[component]
fn ToolMenu() -> impl IntoView {
    let on = RwSignal::new(false);
    let size = RwSignal::new(1usize);
    let radio = move |n: usize, name: &'static str| {
        view! {
            <MenuRadio checked=Signal::derive(move || size.get() == n) on_pick=move |()| size.set(n)>
                {name}
            </MenuRadio>
        }
    };
    view! {
        <Menu label="Pen" tip="Pen: right-click for its size" icon=glyph(Glyph::Plus)
            on_click=move |_| on.update(|on| *on = !*on) pressed=on>
            <MenuHeading>"Size"</MenuHeading>
            {radio(0, "Fine")}
            {radio(1, "Medium")}
            {radio(2, "Broad")}
        </Menu>
    }
}

/// A menu holding a field: Tab moves between it and the button.
#[component]
fn FieldMenu() -> impl IntoView {
    let name = RwSignal::new("Draft".to_owned());
    view! {
        <Menu text=|| "Rename" label="Rename" width=MenuWidth::Panel>
            <Stack>
                <TextInput value=name on_input=move |v| name.set(v) label="Name" />
                <Button variant=ButtonVariant::Primary>"Save"</Button>
            </Stack>
        </Menu>
    }
}

/// An item opening a dialog: when it closes, focus is back on the opener.
#[component]
fn DialogMenu() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Menu text=|| "File" label="File">
            <MenuItem dialog=open on_click=move |_| open.set(true)>"Properties…"</MenuItem>
        </Menu>
        <Dialog open on_dismiss=move |_| open.set(false) title="Properties">
            <p>"Close this dialog: focus goes back to File."</p>
        </Dialog>
    }
}

pub fn menu(state: ArcRwSignal<MenuDemo>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let slots = set.get(|s| (s.icon_only, s.icon));
    let (items, text) = (set.get(|s| s.items), set.get(|s| s.text));
    let item_disabled = set.get(|s| s.item_disabled);
    let actions = move || {
        let (icon_only, icon) = slots.get();
        let mut props = MenuProps::builder()
            .chevron(set.get(|s| s.chevron))
            .fold(set.get(|s| s.fold))
            .fold_wide(set.get(|s| s.fold_wide))
            .label("Actions")
            .variant(set.twin(|s| s.variant))
            .size(set.twin(|s| s.size))
            .width(set.twin(|s| s.width))
            .tight(set.get(|s| s.tight))
            .sheet(set.get(|s| s.sheet))
            .keep_mounted(set.get(|s| s.keep_mounted))
            .disabled(set.get(|s| s.disabled))
            .children(ToChildren::to_children(move || {
                sample_items(items, text, item_disabled)
            }))
            .build();
        props.text = (!icon_only).then(|| (|| "Actions").into());
        props.icon = icon.then(|| glyph(Glyph::Plus));
        Menu(props)
    };
    view! {
        <Stack>
            <Cluster>
                {actions}
                <button type="button" class=class::BUTTON>"Beside it"</button>
            </Cluster>
            <p class=class::SAMPLE>"Opening the menu leaves surrounding controls in place. Use the arrow keys, Home, End, or type-ahead to move between items, and press Escape to close and return focus to the button."</p>
            <Cluster>
                <ToolMenu />
                <FieldMenu />
                <DialogMenu />
            </Cluster>
            <DataTips />
            <p class=class::SAMPLE>"Additional patterns: click the Pen button to toggle it or right-click to choose a size; open Rename to tab between an input and Save inside a Panel menu; or choose File → Properties to open a dialog that returns focus to File when closed."</p>
        </Stack>
    }
    .into_any()
}

/// Asks the page to toggle its first action.
pub fn row_actions(state: ArcRwSignal<RowDemo>, on_toggle: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let (more, text) = (set.get(|s| s.more), set.get(|s| s.text));
    let actions = move || {
        let actions = vec![
            RowAction::new(glyph(Glyph::Search), "Show", move |_| on_toggle.run(()))
                .pressed(set.get(|s| s.pressed)),
            RowAction::new(glyph(Glyph::Close), "Delete", |_| {}).danger(true),
            RowAction::new(glyph(Glyph::Plus), "Add", |_| {}),
        ];
        let mut props = RowActionsProps::builder()
            .actions(actions)
            .disabled(set.get(|s| s.disabled))
            .more_disabled(set.get(|s| s.more_disabled))
            .tips(set.get(|s| s.tips))
            .spread(set.get(|s| s.spread))
            .build();
        props.more = more.get().then(|| {
            (|| {
                view! {
                    <MenuItem>"Rename"</MenuItem>
                    <MenuItem>"Duplicate"</MenuItem>
                }
            })
            .into()
        });
        RowActions(props)
    };
    view! {
        <Cluster justify=Justify::Between>
            <span class=class::SAMPLE>{move || text.get().of("A row")}</span>
            <DataTips />
            {actions}
        </Cluster>
    }
    .into_any()
}

pub fn split_button(state: ArcRwSignal<SplitDemo>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let text = set.get(|s| s.text.of("Save"));
    view! {
        <Cluster>
            <SplitButton text=move || text.get() on_click=|_| {} variant=set.twin(|s| s.variant)
                size=set.twin(|s| s.size) busy=set.get(|s| s.busy)
                disabled=set.get(|s| s.disabled)>
                <MenuItem>"Save as copy"</MenuItem>
                <MenuItem>"Save and close"</MenuItem>
            </SplitButton>
            <button type="button" class=class::BUTTON>"Cancel"</button>
        </Cluster>
    }
    .into_any()
}

pub fn context_menu(state: ArcRwSignal<ContextDemo>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let (items, text) = (set.get(|s| s.items), set.get(|s| s.text));
    view! {
        <ContextMenu width=set.twin(|s| s.width) disabled=set.get(|s| s.disabled) label="Row"
            items=move || sample_items(items, text, true.into())>
            <p class=class::SAMPLE>"Right-click here, or press and hold on a touch screen, to open the menu at the pointer."</p>
        </ContextMenu>
    }
    .into_any()
}

pub fn menu_popup(state: ArcRwSignal<PopupDemo>, _: Callback<()>) -> AnyView {
    let set = Fields::new(state);
    let items = set.get(|s| s.items);
    let at_pointer = set.get(|s| s.at_pointer);
    let open = RwSignal::new(None::<Option<(i32, i32)>>);
    let is_open = Signal::derive(move || open.get().is_some());
    let anchor = ElementRef::new();
    let toggle = move |e: web_sys::MouseEvent| {
        let at = at_pointer
            .get_untracked()
            .then(|| (e.client_x(), e.client_y()));
        open.update(|open| *open = if open.is_some() { None } else { Some(at) });
    };
    view! {
        <Button node_ref=anchor expanded=is_open on_click=toggle testid="menu-popup-opener">
            "Custom opener button"
        </Button>
        <MenuPopup anchor at=Signal::derive(move || open.get().flatten()) open=is_open
            on_dismiss=move |_| open.set(None) width=set.twin(|s| s.width) label="Popup"
            testid="menu-popup">
            {sample_items(items, Text::Short.into(), true.into())}
        </MenuPopup>
    }
    .into_any()
}
