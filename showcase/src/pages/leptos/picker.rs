use std::sync::Arc;

use leptos::prelude::*;
use sockel_leptos08::{
    Badge, Button, ButtonSize, ButtonVariant, ChoiceList, ChoicePopup, Cluster, ElementRef, Field,
    Glyph, Icon, Picker, PickerDialogProps, PickerMenu, PickerMenuProps, PickerOption, PickerProps,
    Stack,
};

use super::Fields;
use super::select::control_id;
use crate::class;
use crate::pages::picker::{
    DialogShown, Icons, LANGUAGES, MenuShown, PickerShown, PopupShown, Settings, initial,
};

fn glyph() -> impl IntoView {
    view! { <Icon glyph=Glyph::Search /> }
}

fn tile() -> impl IntoView {
    view! { <span class=class::TILE_ICON>{glyph()}</span> }
}

fn languages(s: Settings) -> Vec<PickerOption<usize>> {
    let languages = LANGUAGES.iter().take(s.count).enumerate();
    let options = languages.map(|(i, &(name, code, native))| {
        let label = if i == 0 {
            s.text.of(name)
        } else {
            name.to_owned()
        };
        let mut option = PickerOption::new(i, label).detail(code).keywords(native);
        option = match s.icons {
            Icons::None => option,
            Icons::Glyph => option.icon(glyph),
            Icons::Tile => option.icon(tile),
            Icons::TileAndField => option.icon(tile).field_icon(glyph),
        };
        if i == 1 {
            option = option.badge(|| view! { <Badge>"New"</Badge> });
        }
        if let Some(group) = s.groups.of(i) {
            option = option.group(group);
        }
        if s.trailing {
            option = option.trailing(move || if i < 9 { "Nordic" } else { "Europe" });
        }
        option.disabled(i == 3).marked(s.marked && i == 2)
    });
    options.collect()
}

pub fn picker(state: ArcRwSignal<PickerShown>, on_change: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let settings = set.get(|s| s.settings);
    let nordic = RwSignal::new(false);
    let options = Signal::derive(move || {
        let s = settings.get();
        let mut options = languages(s);
        if s.filter && nordic.get() {
            options.truncate(9);
        }
        options
    });
    let id = control_id();
    let field_id = id.clone();
    let filters = set.get(|s| s.settings.filter);
    let picker = move || {
        let mut picker = PickerProps::builder()
            .id(id.clone())
            .options(options)
            .page_size(set.get(|s| s.settings.page_size()))
            .busy(set.get(|s| s.settings.busy))
            .sheet(set.get(|s| s.settings.sheet))
            .fit(set.get(|s| s.settings.fit))
            .value(set.get(|s| s.value))
            .on_change(on_change)
            .label("Language")
            .placeholder("Choose a language")
            .variant(set.twin(|s| s.settings.variant))
            .fill(set.get(|s| s.settings.fill))
            .invalid(set.get(|s| s.settings.invalid))
            .disabled(set.get(|s| s.settings.disabled))
            .always_search(set.get(|s| s.settings.always_search))
            .detail_below(set.get(|s| s.settings.detail_below))
            .testid("picker")
            .build();
        picker.filter = filters.get().then(|| {
            let filter = move || {
                view! {
                    <Button size=ButtonSize::Small selected=nordic testid="picker-nordic"
                        on_click=move |_| nordic.update(|on| *on = !*on)>
                        "Nordic only"
                    </Button>
                }
            };
            filter.into()
        });
        Picker(picker)
    };
    let error = set.get(|s| {
        let error = "Pick a language you read.";
        s.settings.invalid.then(|| error.to_owned())
    });
    view! {
        <Stack>
            <Field id=field_id label=|| "Language" error reserve_error=true
                disabled=set.get(|s| s.settings.disabled)>
                {picker}
            </Field>
            <p class=class::SAMPLE>"The trigger holds its width regardless of what is selected. Once there are more than eight options, a ranked search field appears automatically and the popup keeps a fixed height."</p>
        </Stack>
    }
    .into_any()
}

pub fn menu(state: ArcRwSignal<MenuShown>, on_pick: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let open = RwSignal::new(false);
    let options = set.get(|s| s.settings);
    let options = Signal::derive(move || languages(options.get()));
    // What the menu is built with.
    let built = set.get(|s| (s.settings.chevron, s.field, s.multi));
    let done = move || {
        view! {
            <Button variant=ButtonVariant::Primary size=ButtonSize::Small
                on_click=move |_| open.set(false)>
                "Done"
            </Button>
        }
        .into_any()
    };
    let menu = move || {
        let (chevron, field, multi) = built.get();
        let mut menu = PickerMenuProps::builder()
            .options(options)
            .on_pick(on_pick)
            .text(|| "Add a language")
            .label("Add a language")
            .always_search(set.get(|s| s.settings.always_search))
            .page_size(set.get(|s| s.settings.page_size()))
            .chevron(chevron)
            .detail_below(set.get(|s| s.settings.detail_below))
            .multi(multi)
            .chosen(set.get(|s| s.added.clone()))
            .open(Signal::derive(move || multi.then(|| open.get())))
            .on_toggle(move |to| open.set(to))
            .field(field)
            .fit(set.get(|s| s.settings.fit))
            .disabled(set.get(|s| s.settings.disabled))
            .testid("picker-menu")
            .build();
        menu.icon = chevron.then(|| (|| view! { <Icon glyph=Glyph::Plus /> }).into());
        menu.children = multi.then(|| -> ChildrenFn { Arc::new(done) });
        PickerMenu(menu)
    };
    let added = set.get(|s| s.added.clone());
    let names = move || {
        let (options, added) = (options.get(), added.get());
        let names = added
            .iter()
            .filter_map(|&i| Some(options.get(i)?.label.clone()));
        let names: Vec<String> = names.collect();
        if names.is_empty() {
            "none".to_owned()
        } else {
            names.join(", ")
        }
    };
    view! {
        <Stack>
            <Cluster>{menu}</Cluster>
            <p class=class::SAMPLE>{move || format!("Added: {}", names())}</p>
        </Stack>
    }
    .into_any()
}

pub fn dialog(state: ArcRwSignal<DialogShown>, on_pick: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let open = RwSignal::new(false);
    let settings = set.get(|s| s.settings);
    let options = Signal::derive(move || languages(settings.get()));
    let value = set.get(|s| s.value);
    let multi = set.get(|s| s.multi);
    let chosen = set.get(|s| s.chosen.clone());
    let pick = move |value| {
        on_pick.run(value);
        if !multi.get_untracked() {
            open.set(false);
        }
    };
    let dialog = move || {
        let mut dialog = PickerDialogProps::builder()
            .open(open)
            .on_dismiss(move |_| open.set(false))
            .title("Languages")
            .options(options)
            .value(value)
            .multi(multi)
            .chosen(chosen)
            .on_pick(pick)
            .testid("picker-dialog")
            .build();
        dialog.actions = multi.get().then(|| {
            let done = move || {
                view! {
                    <Button variant=ButtonVariant::Primary
                        on_click=move |_| open.set(false)>
                        "Done"
                    </Button>
                }
            };
            done.into()
        });
        sockel_leptos08::PickerDialog(dialog)
    };
    view! {
        <Stack>
            <Cluster>
                <Button on_click=move |_| open.set(true)
                    disabled=set.get(|s| s.settings.disabled) testid="picker-dialog-open">
                    "Choose languages"
                </Button>
            </Cluster>
            <ChoiceList options value multi chosen on_pick=pick label="Languages"
                always_search=set.get(|s| s.settings.always_search)
                page_size=set.get(|s| s.settings.page_size()) testid="choice-list" />
            <p class=class::SAMPLE>"The same ChoiceList rendered inline: filtering keeps its height steady, and the dialog opens it with the search field already focused."</p>
            {dialog}
        </Stack>
    }
    .into_any()
}

pub fn popup(state: ArcRwSignal<PopupShown>, on_pick: Callback<usize>) -> AnyView {
    let set = Fields::new(state);
    let opener = ElementRef::new();
    let open = RwSignal::new(false);
    let chosen = set.get(|s| s.chosen.clone());
    let options = Signal::stored(languages(Settings {
        count: 12,
        ..initial()
    }));
    let button = Button(
        sockel_leptos08::ButtonProps::builder()
            .node_ref(opener)
            .variant(ButtonVariant::Ghost)
            .icon(|| view! { <Icon glyph=Glyph::Plus /> })
            .chevron(true)
            .expanded(open)
            .on_click(move |_| open.update(|open| *open = !*open))
            .testid("choice-popup-opener")
            .children(Box::new(move || {
                (move || format!("Readers: {}", chosen.with(Vec::len))).into_any()
            }))
            .build(),
    );
    let close = move || open.set(false);
    view! {
        <Cluster>
            {button.add_any_attr(leptos::attr::aria_haspopup("listbox"))}
            <ChoicePopup anchor=opener open on_dismiss=move |_| close() testid="choice-popup">
                <Stack>
                    <p class=class::SAMPLE>"Choose who can read this item"</p>
                    <ChoiceList options multi=true chosen label="Readers" autofocus=true
                        on_pick />
                    <Cluster>
                        <Button variant=ButtonVariant::Primary on_click=move |_| close()>
                            "Done"
                        </Button>
                    </Cluster>
                </Stack>
            </ChoicePopup>
        </Cluster>
    }
    .into_any()
}
