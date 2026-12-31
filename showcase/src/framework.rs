//! The frameworks the showcase renders components with. The app itself is
//! Yew; a component ported to another framework is mounted inside it by an
//! [`Island`], from the same controls and under the same stylesheet.

use std::fmt;

use leptos::mount::mount_to;
use leptos::prelude::{AnyView, ArcRwSignal, Callback as LeptosCallback, Get, GetUntracked, Set};
use send_wrapper::SendWrapper;
use sockel_leptos08::l10n::provide_translator;
use sockel_yew023::l10n::Translator;
use yew::prelude::*;

/// What the components are shown in: a context the sidebar's control sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Framework {
    #[default]
    Yew023,
    Leptos08,
}

impl Framework {
    pub const OPTIONS: &[(&str, Framework)] = &[
        ("Yew 0.23", Framework::Yew023),
        ("Leptos 0.8", Framework::Leptos08),
    ];

    /// The macro its markup is written in.
    pub fn markup(self) -> &'static str {
        match self {
            Framework::Yew023 => "html!",
            Framework::Leptos08 => "view!",
        }
    }

    pub fn package(self) -> &'static str {
        match self {
            Framework::Yew023 => "sockel-yew023",
            Framework::Leptos08 => "sockel-leptos08",
        }
    }

    pub fn krate(self) -> &'static str {
        match self {
            Framework::Yew023 => "sockel_yew023",
            Framework::Leptos08 => "sockel_leptos08",
        }
    }

    /// `markup` as it is passed to a slot of a component.
    pub fn slot(self, markup: &str) -> String {
        match self {
            Framework::Yew023 => format!("html! {{ {markup} }}"),
            Framework::Leptos08 => format!("|| view! {{ {markup} }}"),
        }
    }

    /// `text` as it is passed to a slot of a component.
    pub fn words(self, text: &str) -> String {
        match self {
            Framework::Yew023 => format!("html! {{ {text:?} }}"),
            Framework::Leptos08 => format!("|| {text:?}"),
        }
    }

    /// `text` as a field's error, which is a slot in Yew alone.
    pub fn message(self, text: &str) -> String {
        match self {
            Framework::Yew023 => self.words(text),
            Framework::Leptos08 => format!("{text:?}"),
        }
    }
}

impl fmt::Display for Framework {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Framework::Yew023 => "Yew",
            Framework::Leptos08 => "Leptos",
        })
    }
}

/// The ids of the pages which show their component in Leptos too.
pub const LEPTOS_PAGES: &[&str] = &[
    "action-group",
    "action-row",
    "app-shell",
    "avatar",
    "badge",
    "bottom-nav-more",
    "brand-logo",
    "button",
    "card",
    "card-grid",
    "cast-player",
    "checkbox",
    "chip",
    "chip-item",
    "chip-select",
    "choice",
    "choice-popup",
    "cluster",
    "code-editor",
    "code-snippet",
    "color-select",
    "composer",
    "confirm",
    "confirm-inline",
    "confirm-popover",
    "context-menu",
    "count",
    "dialog",
    "diff-view",
    "disclosure",
    "drop-zone",
    "empty-state",
    "error-box",
    "field",
    "file-browser",
    "filter-picker",
    "form-rows",
    "hover-card",
    "icon",
    "icon-button",
    "image",
    "input-group",
    "lanes",
    "library-toolbar",
    "lightbox",
    "loadable",
    "log-view",
    "manual",
    "mask-icon",
    "menu",
    "menu-popup",
    "nav-list",
    "notice",
    "option-card",
    "page-head",
    "pager",
    "panel",
    "pick-row",
    "picker",
    "picker-dialog",
    "picker-menu",
    "pill",
    "popover",
    "property-list",
    "quantity-field",
    "reason-button",
    "reorder",
    "reorder-tree",
    "row-actions",
    "row-list",
    "save-bar",
    "seam",
    "search-field",
    "search-select",
    "secret-input",
    "section-head",
    "segmented",
    "select",
    "selection-bar",
    "shortcuts",
    "skeleton",
    "sort-header",
    "spinner",
    "split-button",
    "split-view",
    "stack",
    "status-label",
    "stepper",
    "switch",
    "table",
    "tabs",
    "terminal",
    "text-diff",
    "text-input",
    "time",
    "toast",
    "tool-band",
    "toolbar",
    "tooltip",
];

#[hook]
pub fn use_framework() -> Framework {
    use_context().unwrap_or_default()
}

#[derive(Properties)]
pub struct IslandProps<T: PartialEq, E: 'static> {
    /// What the page's controls set, which the view follows as a signal.
    pub state: T,
    /// What the component asks for, handed back to the page.
    pub on_event: Callback<E>,
    pub view: fn(ArcRwSignal<T>, LeptosCallback<E>) -> AnyView,
}

impl<T: PartialEq, E> PartialEq for IslandProps<T, E> {
    fn eq(&self, other: &Self) -> bool {
        self.state == other.state
            && self.on_event == other.on_event
            && std::ptr::fn_addr_eq(self.view, other.view)
    }
}

fn island<T, E>(
    view: fn(ArcRwSignal<T>, LeptosCallback<E>) -> AnyView,
    state: &ArcRwSignal<T>,
    on_event: LeptosCallback<E>,
    words: &ArcRwSignal<Option<Translator>>,
) -> AnyView {
    if let Some(first) = words.get_untracked() {
        let words = words.clone();
        provide_translator(move || words.get().unwrap_or_else(|| first.clone()));
    }
    view(state.clone(), on_event)
}

/// A Leptos root in a box of its own, which takes no part in the layout: it
/// is mounted once, follows `state` and the app's translator, and is unmounted
/// with this component.
#[function_component]
pub fn Island<T, E>(props: &IslandProps<T, E>) -> Html
where
    T: Clone + PartialEq + Send + Sync + 'static,
    E: 'static,
{
    let node = use_node_ref();
    let state = use_memo((), |()| ArcRwSignal::new(props.state.clone()));
    let on_event = use_mut_ref(|| props.on_event.clone());
    if let Ok(mut on_event) = on_event.try_borrow_mut() {
        on_event.clone_from(&props.on_event);
    }

    let translator = use_context::<Translator>();
    let words = use_memo((), |()| ArcRwSignal::new(translator.clone()));
    {
        let words = words.clone();
        use_effect_with(translator, move |next| {
            if words.try_get_untracked().as_ref() != Some(next) {
                words.set(next.clone());
            }
        });
    }
    {
        let state = state.clone();
        use_effect_with(props.state.clone(), move |next| {
            if state.try_get_untracked().as_ref() != Some(next) {
                state.set(next.clone());
            }
        });
    }
    {
        let node = node.clone();
        let view = props.view;
        use_effect_with((), move |()| {
            // Leptos wants its callbacks `Send`; the page has one thread.
            let on_event = SendWrapper::new(on_event);
            let on_event = LeptosCallback::new(move |event| {
                // Reading it on another thread, or while it is set, would panic.
                let on_event = on_event
                    .valid()
                    .then(|| on_event.try_borrow().ok().map(|on_event| on_event.clone()))
                    .flatten();
                if let Some(on_event) = on_event {
                    on_event.emit(event);
                }
            });
            let root = node
                .cast::<web_sys::HtmlElement>()
                .map(|root| mount_to(root, move || island(view, &state, on_event, &words)));
            move || drop(root)
        });
    }

    html! { <div ref={node} class={sockel_yew023::class::CONTENTS} /> }
}
