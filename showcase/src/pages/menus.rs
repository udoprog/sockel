use yew::prelude::*;

use super::leptos::menus as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Button, ButtonSize, ButtonVariant, Cluster, ContextMenu, DataTips, Dialog, Dot, Gap, Glyph,
    Icon, Menu, MenuCheck, MenuHeading, MenuItem, MenuNote, MenuPopup, MenuRadio, MenuSeparator,
    MenuWidth, RowAction, RowActions, SplitButton, Stack, TextInput,
};

use crate::code::{El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const WIDTHS: &[(&str, MenuWidth)] = &[
    ("Regular", MenuWidth::Regular),
    ("Wide", MenuWidth::Wide),
    ("Wider", MenuWidth::Wider),
    ("Panel", MenuWidth::Panel),
];

const VARIANTS: &[(&str, ButtonVariant)] = &[
    ("Secondary", ButtonVariant::Secondary),
    ("Primary", ButtonVariant::Primary),
    ("Ghost", ButtonVariant::Ghost),
    ("Quiet", ButtonVariant::Quiet),
];

const SIZES: &[(&str, ButtonSize)] = &[
    ("Regular", ButtonSize::Regular),
    ("Small", ButtonSize::Small),
    ("Touch", ButtonSize::Touch),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Items {
    Actions,
    Choices,
    Empty,
}

const ITEMS: &[(&str, Items)] = &[
    ("Actions", Items::Actions),
    ("Checks and radios", Items::Choices),
    ("Empty (a note)", Items::Empty),
];

#[derive(Properties, PartialEq)]
struct ItemsProps {
    items: Items,
    text: Text,
    disabled: bool,
}

#[derive(Clone, PartialEq)]
pub struct MenuDemo {
    pub width: MenuWidth,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub items: Items,
    pub text: Text,
    pub icon_only: bool,
    pub icon: bool,
    pub chevron: bool,
    pub fold: bool,
    pub fold_wide: bool,
    pub tight: bool,
    pub sheet: bool,
    pub keep_mounted: bool,
    pub disabled: bool,
    pub item_disabled: bool,
}

#[derive(Clone, PartialEq)]
pub struct RowDemo {
    pub text: Text,
    pub more: bool,
    pub more_disabled: bool,
    pub tips: bool,
    pub spread: bool,
    pub disabled: bool,
    pub pressed: bool,
}

#[derive(Clone, PartialEq)]
pub struct SplitDemo {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub text: Text,
    pub busy: bool,
    pub disabled: bool,
}

#[derive(Clone, PartialEq)]
pub struct ContextDemo {
    pub width: MenuWidth,
    pub items: Items,
    pub text: Text,
    pub disabled: bool,
}

#[derive(Clone, PartialEq, Properties)]
pub struct PopupDemo {
    pub width: MenuWidth,
    pub items: Items,
    pub at_pointer: bool,
}

/// The sample items, with state of their own so a check or radio can be
/// picked in each frame.
#[function_component]
fn SampleItems(props: &ItemsProps) -> Html {
    let wrap = use_state(|| true);
    let sort = use_state(|| 0usize);
    let picked = use_state(|| None::<&'static str>);
    let pick = |name: &'static str| {
        let picked = picked.clone();
        Callback::from(move |_: MouseEvent| picked.set(Some(name)))
    };
    let label = props.text.of("Duplicate");

    match props.items {
        Items::Empty => {
            html! { <MenuNote testid="menu-empty">{ "Nothing to do here." }</MenuNote> }
        }
        Items::Actions => html! {
            <>
                <MenuHeading>{ "Edit" }</MenuHeading>
                <MenuItem icon={html! { <Icon glyph={Glyph::Plus} /> }} hint="Ctrl+D" onclick={pick("duplicate")}>
                    { label }
                </MenuItem>
                <MenuItem detail="Keeps its history" onclick={pick("rename")}>{ "Rename" }</MenuItem>
                <MenuItem disabled={props.disabled} onclick={pick("move")}>{ "Move to…" }</MenuItem>
                <MenuItem onclick={pick("copy")}>{ "Copy link" }</MenuItem>
                <MenuItem aria_label="Copy the file's full path" onclick={pick("copy-path")}>
                    { "Copy path" }
                </MenuItem>
                <MenuItem lead={html! { <Dot tone={sockel_yew023::Tone::Danger} /> }} onclick={pick("red")}>
                    { "Mark red" }
                </MenuItem>
                <MenuItem hint="G" end={html! { <Icon glyph={Glyph::Check} /> }} onclick={pick("grid")}>
                    { "Show grid" }
                </MenuItem>
                <MenuItem icon={html! { <Icon glyph={Glyph::Search} /> }} aria_label="Find"
                    title="A glyph-only row: no text part, the glyph centred" onclick={pick("find")} />
                <MenuItem href="#menu" current=true detail="A link row, the page shown">{ "Open this page" }</MenuItem>
                <MenuItem href="https://example.org/" new_tab=true detail="A link row in a new tab"
                    detail_html={html! { <>{ " · " }<em>{ "example.org" }</em></> }}>
                    { "Look it up" }
                </MenuItem>
                <MenuItem href="data:text/plain,sockel" download=true title="Saves a small text file"
                    detail="A link row that downloads">{ "Download" }</MenuItem>
                <MenuSeparator />
                <MenuItem danger=true tip="Delete this file" onclick={pick("delete")}>{ "Delete" }</MenuItem>
            </>
        },
        Items::Choices => {
            let radio = |n: usize, name: &'static str| {
                let sort = sort.clone();
                html! {
                    <MenuRadio checked={*sort == n} on_pick={Callback::from(move |()| sort.set(n))}>
                        { name }
                    </MenuRadio>
                }
            };
            let toggle = {
                let wrap = wrap.clone();
                Callback::from(move |on| wrap.set(on))
            };
            html! {
                <>
                    <MenuCheck checked={*wrap} on_change={toggle} disabled={props.disabled}
                        icon={html! { <Icon glyph={Glyph::Search} /> }}>
                        { "Wrap lines" }
                    </MenuCheck>
                    <MenuSeparator />
                    <MenuHeading>{ "Sort by" }</MenuHeading>
                    { radio(0, "Name") }
                    { radio(1, "Date") }
                    { radio(2, "Size") }
                </>
            }
        }
    }
}

/// A tool whose click toggles it and whose right-click opens its sizes,
/// the checked one focused on open.
#[function_component]
fn ToolMenu() -> Html {
    let on = use_state(|| false);
    let size = use_state(|| 1usize);
    let toggle = {
        let on = on.clone();
        Callback::from(move |_: MouseEvent| on.set(!*on))
    };
    let radio = |n: usize, name: &'static str| {
        let size = size.clone();
        html! {
            <MenuRadio checked={*size == n} on_pick={Callback::from(move |()| size.set(n))}>
                { name }
            </MenuRadio>
        }
    };
    html! {
        <Menu label="Pen" tip="Pen: right-click for its size" icon={html! { <Icon glyph={Glyph::Plus} /> }}
            onclick={toggle} pressed={Some(*on)}>
            <MenuHeading>{ "Size" }</MenuHeading>
            { radio(0, "Fine") }
            { radio(1, "Medium") }
            { radio(2, "Broad") }
        </Menu>
    }
}

/// A menu holding a field: Tab moves between it and the button.
#[function_component]
fn FieldMenu() -> Html {
    let name = use_state(|| AttrValue::Static("Draft"));
    let on_input = {
        let name = name.clone();
        Callback::from(move |v: String| name.set(v.into()))
    };
    html! {
        <Menu text={html! { "Rename" }} label="Rename" width={MenuWidth::Panel}>
            <Stack>
                <TextInput value={(*name).clone()} {on_input} label="Name" />
                <Button variant={ButtonVariant::Primary}>{ "Save" }</Button>
            </Stack>
        </Menu>
    }
}

/// An item opening a dialog: when it closes, focus is back on the opener.
#[function_component]
fn DialogMenu() -> Html {
    let open = use_state(|| false);
    let show = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(true))
    };
    let on_dismiss = {
        let open = open.clone();
        Callback::from(move |_: sockel_yew023::Dismiss| open.set(false))
    };
    html! {
        <>
            <Menu text={html! { "File" }} label="File">
                <MenuItem dialog={Some(*open)} onclick={show}>{ "Properties…" }</MenuItem>
            </Menu>
            <Dialog open={*open} {on_dismiss} title="Properties">
                <p>{ "Close this dialog: focus goes back to File." }</p>
            </Dialog>
        </>
    }
}

#[function_component]
pub fn MenuPage() -> Html {
    let framework = use_framework();
    let width = use_state(MenuWidth::default);
    let variant = use_state(ButtonVariant::default);
    let size = use_state(ButtonSize::default);
    let items = use_state(|| Items::Actions);
    let text = use_state(|| Text::Short);
    let icon_only = use_state(|| false);
    let icon = use_state(|| false);
    let chevron = use_state(|| false);
    let fold = use_state(|| false);
    let fold_wide = use_state(|| false);
    let tight = use_state(|| false);
    let sheet = use_state(|| false);
    let keep_mounted = use_state(|| false);
    let disabled = use_state(|| false);
    let item_disabled = use_state(|| true);

    let controls = html! {
        <>
            <Select<MenuWidth> label="width" options={WIDTHS} value={*width} on_change={bind(&width)} />
            <Select<ButtonVariant> label="variant" options={VARIANTS} value={*variant} on_change={bind(&variant)} />
            <Select<ButtonSize> label="size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Select<Items> label="Items" options={ITEMS} value={*items} on_change={bind(&items)} />
            <Select<Text> label="Item text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="icon only" value={*icon_only} on_change={bind(&icon_only)} />
            <Toggle label="icon" value={*icon} on_change={bind(&icon)} />
            <Toggle label="chevron (with an icon)" value={*chevron} on_change={bind(&chevron)} />
            <Toggle label="fold (icon-only on phones)" value={*fold} on_change={bind(&fold)} />
            <Toggle label="fold_wide (icon-only on desktop)" value={*fold_wide} on_change={bind(&fold_wide)} />
            <Toggle label="tight" value={*tight} on_change={bind(&tight)} />
            <Toggle label="sheet (on a phone)" value={*sheet} on_change={bind(&sheet)} />
            <Toggle label="keep_mounted" value={*keep_mounted} on_change={bind(&keep_mounted)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
            <Toggle label="an item disabled" value={*item_disabled} on_change={bind(&item_disabled)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("Menu")
            .expr_if(!*icon_only, "text", "html! { \"Actions\" }")
            .expr_if(*icon, "icon", "html! { <Icon glyph={Glyph::Plus} /> }")
            .flag("chevron", *chevron)
            .flag("fold", *fold)
            .flag("fold_wide", *fold_wide)
            .text("label", "Actions")
            .variant("variant", *variant)
            .variant("size", *size)
            .variant("width", *width)
            .flag("tight", *tight)
            .flag("sheet", *sheet)
            .flag("keep_mounted", *keep_mounted)
            .flag("disabled", *disabled)
            .child(
                El::new("MenuItem")
                    .text("hint", "Ctrl+D")
                    .expr("onclick", "duplicate")
                    .line(text_node(&text.of("Duplicate"))),
            )
            .line("<MenuSeparator />")
            .child(
                El::new("MenuItem")
                    .flag("danger", true)
                    .line(text_node("Delete")),
            ),
    );

    let demo = match framework {
        Framework::Yew023 => html! {
            <>
                <Stack>
                    <Cluster>
                        <Menu text={if *icon_only { Html::default() } else { html! { "Actions" } }}
                            icon={icon.then(|| html! { <Icon glyph={Glyph::Plus} /> })}
                            chevron={*chevron} fold={*fold} fold_wide={*fold_wide}
                            label="Actions" variant={*variant} size={*size} width={*width}
                            tight={*tight} sheet={*sheet} keep_mounted={*keep_mounted} disabled={*disabled}>
                            <SampleItems items={*items} text={*text} disabled={*item_disabled} />
                        </Menu>
                        <button type="button" class={classes!(class::BUTTON)}>{ "Beside it" }</button>
                    </Cluster>
                    <p class={class::SAMPLE}>{ "Opening the menu leaves surrounding controls in place. Use the arrow keys, Home, End, or type-ahead to move between items, and press Escape to close and return focus to the button." }</p>
                    <Cluster>
                        <ToolMenu />
                        <FieldMenu />
                        <DialogMenu />
                    </Cluster>
                    <DataTips />
                    <p class={class::SAMPLE}>{ "Additional patterns: click the Pen button to toggle it or right-click to choose a size; open Rename to tab between an input and Save inside a Panel menu; or choose File → Properties to open a dialog that returns focus to File when closed." }</p>
                </Stack>
            </>
        },
        Framework::Leptos08 => {
            let state = MenuDemo {
                width: *width,
                variant: *variant,
                size: *size,
                items: *items,
                text: *text,
                icon_only: *icon_only,
                icon: *icon,
                chevron: *chevron,
                fold: *fold,
                fold_wide: *fold_wide,
                tight: *tight,
                sheet: *sheet,
                keep_mounted: *keep_mounted,
                disabled: *disabled,
                item_disabled: *item_disabled,
            };
            html! {
                <Island<MenuDemo, ()> {state} on_event={Callback::noop()}
                    view={leptos::menu as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Menu` to group secondary actions, view options, or navigation links \
                   behind a button. Compose its contents from `MenuItem` (with optional `icon`, `lead`, `end`, \
                   `detail`, `hint`, `keys`, `href`, `danger`, and `disabled` props), `MenuCheck`, \
                   `MenuRadio`, `MenuHeading`, `MenuSeparator`, and `MenuNote`. Configure the \
                   trigger with `text`, `icon`, `label`, `variant`, `size`, and `fold`, and size the popup \
                   with `width` (`MenuWidth::Regular`, `Wide`, `Wider`, or `Panel`), `tight`, \
                   `sheet`, or `keep_mounted`. Arrow keys, Home, End, and type-ahead navigate the \
                   list, and Escape closes it while returning focus to the opener. Try the \
                   controls and examples below, then copy the generated Yew markup from the Code \
                   panel.") }
            </p>
            <Demo {controls} {code}>{ demo }</Demo>
        </Stack>
    }
}

#[function_component]
pub fn RowActionsPage() -> Html {
    let framework = use_framework();
    let text = use_state(|| Text::Short);
    let more = use_state(|| true);
    let disabled = use_state(|| false);
    let more_disabled = use_state(|| false);
    let tips = use_state(|| false);
    let spread = use_state(|| false);
    let pressed = use_state(|| false);

    let controls = html! {
        <>
            <Select<Text> label="Row text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="more (a menu)" value={*more} on_change={bind(&more)} />
            <Toggle label="more_disabled" value={*more_disabled} on_change={bind(&more_disabled)} />
            <Toggle label="tips" value={*tips} on_change={bind(&tips)} />
            <Toggle label="spread" value={*spread} on_change={bind(&spread)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };
    let toggle_pressed = {
        let pressed = pressed.clone();
        Callback::from(move |()| pressed.set(!*pressed))
    };
    let toggle = toggle_pressed.reform(|_: MouseEvent| ());
    let actions = vec![
        RowAction::new(html! { <Icon glyph={Glyph::Search} /> }, "Show", toggle).pressed(*pressed),
        RowAction::new(
            html! { <Icon glyph={Glyph::Close} /> },
            "Delete",
            Callback::noop(),
        )
        .danger(true),
        RowAction::new(
            html! { <Icon glyph={Glyph::Plus} /> },
            "Add",
            Callback::noop(),
        ),
    ];

    let code = snippet_in(
        framework,
        &[
            "let actions = vec![".to_owned(),
            "    RowAction::new(show_icon, \"Show\", show).pressed(shown),".to_owned(),
            "    RowAction::new(delete_icon, \"Delete\", delete).danger(true),".to_owned(),
            "    RowAction::new(add_icon, \"Add\", add),".to_owned(),
            "];".to_owned(),
        ],
        El::new("RowActions")
            .expr("actions", "actions")
            .expr_if(
                *more,
                "more",
                "Some(html! { <MenuItem>{ \"Rename\" }</MenuItem> })",
            )
            .flag("more_disabled", *more_disabled)
            .flag("tips", *tips)
            .flag("spread", *spread)
            .flag("disabled", *disabled),
    );

    let demo = match framework {
        Framework::Yew023 => html! {
            <>
                <Cluster justify={sockel_yew023::Justify::Between}>
                    <span class={class::SAMPLE}>{ text.of("A row") }</span>
                    <DataTips />
                    <RowActions {actions} disabled={*disabled} more_disabled={*more_disabled} tips={*tips}
                        spread={*spread}
                        more={more.then(|| html! {
                            <>
                                <MenuItem>{ "Rename" }</MenuItem>
                                <MenuItem>{ "Duplicate" }</MenuItem>
                            </>
                        })} />
                </Cluster>
            </>
        },
        Framework::Leptos08 => {
            let state = RowDemo {
                text: *text,
                more: *more,
                more_disabled: *more_disabled,
                tips: *tips,
                spread: *spread,
                disabled: *disabled,
                pressed: *pressed,
            };
            html! {
                <Island<RowDemo, ()> {state} on_event={toggle_pressed}
                    view={leptos::row_actions as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `RowActions` at the trailing edge of a list or table row for quick \
                   icon actions paired with an optional overflow menu. Pass inline buttons as \
                   `Vec<RowAction>` built with `RowAction::new(icon, label, onclick)` (plus \
                   `.danger(true)` or `.pressed(...)`), and pass extra `MenuItem` elements in `more` \
                   to render an ellipsis menu button at the end. Destructive actions are sorted \
                   last and stay visually muted until hovered, while `tips=true` adds `data-tip` \
                   tooltips (requiring `DataTips` on the page) and `disabled` or `more_disabled` \
                   locks controls without changing row width. On a phone, `spread` fills the line \
                   with the destructive actions and the menu at its far end. Configure the \
                   controls below and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>{ demo }</Demo>
        </Stack>
    }
}

#[function_component]
pub fn SplitButtonPage() -> Html {
    let framework = use_framework();
    let variant = use_state(|| ButtonVariant::Primary);
    let size = use_state(ButtonSize::default);
    let text = use_state(|| Text::Short);
    let busy = use_state(|| false);
    let disabled = use_state(|| false);

    let controls = html! {
        <>
            <Select<ButtonVariant> label="variant" options={VARIANTS} value={*variant} on_change={bind(&variant)} />
            <Select<ButtonSize> label="size" options={SIZES} value={*size} on_change={bind(&size)} />
            <Select<Text> label="Label" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="disabled" value={*disabled} on_change={bind(&disabled)} />
        </>
    };
    let label = text.of("Save");
    let code = snippet_in(
        framework,
        &[],
        El::new("SplitButton")
            .expr("text", format!("html! {}", text_node(&label)))
            .expr("onclick", "save")
            .expr_if(
                *variant != ButtonVariant::Primary,
                "variant",
                format!("ButtonVariant::{:?}", *variant),
            )
            .variant("size", *size)
            .flag("busy", *busy)
            .flag("disabled", *disabled)
            .line("<MenuItem>{ \"Save as copy\" }</MenuItem>")
            .line("<MenuItem>{ \"Save and close\" }</MenuItem>"),
    );

    let demo = match framework {
        Framework::Yew023 => html! {
            <>
                <Cluster>
                    <SplitButton text={html! { { label } }} onclick={Callback::noop()}
                        variant={*variant} size={*size} busy={*busy} disabled={*disabled}>
                        <MenuItem>{ "Save as copy" }</MenuItem>
                        <MenuItem>{ "Save and close" }</MenuItem>
                    </SplitButton>
                    <button type="button" class={classes!(class::BUTTON)}>{ "Cancel" }</button>
                </Cluster>
            </>
        },
        Framework::Leptos08 => {
            let state = SplitDemo {
                variant: *variant,
                size: *size,
                text: *text,
                busy: *busy,
                disabled: *disabled,
            };
            html! {
                <Island<SplitDemo, ()> {state} on_event={Callback::noop()}
                    view={leptos::split_button as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `SplitButton` when one action is the clear default and a few \
                   variations belong a single click away. Pass the main button's label in \
                   `text` and handler in `onclick`, and provide `MenuItem` children for the \
                   attached dropdown menu. Both halves share the same `variant` (defaulting to \
                   `ButtonVariant::Primary`) and `size`, and setting `busy` shows a spinner on \
                   the main button without shifting neighbouring controls while disabling the \
                   menu. Use the controls below to configure the button and copy the generated \
                   Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>{ demo }</Demo>
        </Stack>
    }
}

#[function_component]
pub fn ContextMenuPage() -> Html {
    let framework = use_framework();
    let width = use_state(MenuWidth::default);
    let items = use_state(|| Items::Actions);
    let text = use_state(|| Text::Short);
    let disabled = use_state(|| false);

    let controls = html! {
        <>
            <Select<MenuWidth> label="width" options={WIDTHS} value={*width} on_change={bind(&width)} />
            <Select<Items> label="Items" options={ITEMS} value={*items} on_change={bind(&items)} />
            <Select<Text> label="Item text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="disabled (browser menu)" value={*disabled} on_change={bind(&disabled)} />
        </>
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("ContextMenu")
            .expr(
                "items",
                "html! { <MenuItem onclick={copy}>{ \"Copy\" }</MenuItem> }",
            )
            .variant("width", *width)
            .flag("disabled", *disabled)
            .line("<div class=\"row\">{ \"Right-click or long-press me\" }</div>"),
    );

    let demo = match framework {
        Framework::Yew023 => html! {
            <>
                <ContextMenu width={*width} disabled={*disabled} label="Row"
                    items={html! { <SampleItems items={*items} text={*text} disabled=true /> }}>
                    <p class={class::SAMPLE}>{ "Right-click here, or press and hold on a touch screen, to open the menu at the pointer." }</p>
                </ContextMenu>
            </>
        },
        Framework::Leptos08 => {
            let state = ContextDemo {
                width: *width,
                items: *items,
                text: *text,
                disabled: *disabled,
            };
            html! {
                <Island<ContextDemo, ()> {state} on_event={Callback::noop()}
                    view={leptos::context_menu as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Wrap any row, card, or canvas in `ContextMenu` to open a Sockel menu at \
                   the pointer on right-click or touch long-press. Pass the menu entries in \
                   `items` using `MenuItem`, `MenuCheck`, `MenuRadio`, and `MenuSeparator`, and \
                   place the target markup as children; the wrapper uses `display: contents` so \
                   it never disrupts flex or grid layout. Configure `width`, `tight`, `within`, \
                   an accessible `label`, and `on_toggle`, or set `disabled=true` to restore the \
                   browser's native context menu. A second right-click while the menu is open \
                   reaches it too. Try right-clicking the sample box below and copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>{ demo }</Demo>
        </Stack>
    }
}

#[function_component]
fn PopupFrame(props: &PopupDemo) -> Html {
    let open = use_state(|| None::<Option<(i32, i32)>>);
    let anchor = use_node_ref();
    let onclick = {
        let (open, at_pointer) = (open.clone(), props.at_pointer);
        Callback::from(move |e: MouseEvent| {
            let at = at_pointer.then(|| (e.client_x(), e.client_y()));
            open.set(if open.is_some() { None } else { Some(at) });
        })
    };
    let on_dismiss = {
        let open = open.clone();
        Callback::from(move |_| open.set(None))
    };

    html! {
        <>
            <Button node_ref={anchor.clone()} expanded={Some(open.is_some())} {onclick}
                testid="menu-popup-opener">
                { "Custom opener button" }
            </Button>
            <MenuPopup {anchor} at={open.flatten()} open={open.is_some()} {on_dismiss}
                width={props.width} label="Popup" testid="menu-popup">
                <SampleItems items={props.items} text={Text::Short} disabled=true />
            </MenuPopup>
        </>
    }
}

#[function_component]
pub fn MenuPopupPage() -> Html {
    let framework = use_framework();
    let width = use_state(MenuWidth::default);
    let items = use_state(|| Items::Actions);
    let at_pointer = use_state(|| false);

    let controls = html! {
        <>
            <Select<MenuWidth> label="width" options={WIDTHS} value={*width} on_change={bind(&width)} />
            <Select<Items> label="Items" options={ITEMS} value={*items} on_change={bind(&items)} />
            <Toggle label="at (pointer position)" value={*at_pointer} on_change={bind(&at_pointer)} />
        </>
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("MenuPopup")
            .expr("anchor", "anchor.clone()")
            .expr_if(*at_pointer, "at", "Some((x, y))")
            .expr("open", "*open")
            .expr("on_dismiss", "close")
            .variant("width", *width)
            .line("<MenuHeading>{ \"Edit\" }</MenuHeading>")
            .line("<MenuItem onclick={copy}>{ \"Copy\" }</MenuItem>")
            .line("<MenuSeparator />")
            .line("<MenuNote>{ \"Follows the grid\" }</MenuNote>"),
    );
    let demo = match framework {
        Framework::Yew023 => html! {
            <PopupFrame width={*width} items={*items} at_pointer={*at_pointer} />
        },
        Framework::Leptos08 => {
            let state = PopupDemo {
                width: *width,
                items: *items,
                at_pointer: *at_pointer,
            };
            html! {
                <Island<PopupDemo, ()> {state} on_event={Callback::noop()}
                    view={leptos::menu_popup as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `MenuPopup` when you render your own trigger control—or want to open \
                   a menu programmatically at viewport coordinates—while keeping the same keyboard \
                   navigation and `MenuItem` children as `Menu`. Control visibility with `open` \
                   and `on_dismiss`, anchor it to an element via `anchor` (`NodeRef`) or place it \
                   at specific pixel coordinates via `at` (`Option<(i32, i32)>`), and configure \
                   `side`, `align`, `width`, `tight`, `sheet`, and `keep_mounted`. Try opening \
                   the popup anchored to the button or at the click position below, then copy the \
                   generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>{ demo }</Demo>
        </Stack>
    }
}
