//! Button (`style/_buttons.scss`).

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::class;
use crate::props::{get, is, live, own, state, text};
use crate::testid::ATTR;
use crate::{ElementRef, Glyph, Icon, Spinner, use_navigate};

/// A button's colour: `Secondary` (the plain button) unless set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonVariant {
    #[default]
    Secondary,
    /// The one thing to do here: filled with `--accent`.
    Primary,
    /// No fill, its border kept.
    Ghost,
    /// No fill and no border until hovered: a toolbar's or a row's tools.
    Quiet,
    Danger,
    Success,
    /// No fill, edge, padding or height of its own: its content is its face,
    /// such as a swatch.
    Bare,
}

/// A button's height: `--control-height`, `--control-height-small` or
/// `--touch-height`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonSize {
    #[default]
    Regular,
    Small,
    Touch,
}

class_options! {
    /// A [`Button`]'s classes, for markup that is not one: `button`, its
    /// variant and size, `icon` for an `icon` with no `label` or `after`, `fold`
    /// and `fold-wide`, `selected`, `link`, `wide`, `spread` and `justify`, each
    /// as the button draws it: `ButtonFace::default().variant(ButtonVariant::Primary).classes()`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ButtonFace {
        pub variant: ButtonVariant,
        pub size: ButtonSize,
        pub icon: bool,
        pub label: bool,
        pub after: bool,
        pub fold: bool,
        pub fold_wide: bool,
        pub selected: bool,
        pub link: bool,
        pub wide: bool,
        pub spread: bool,
        pub justify: bool,
    }
}

impl ButtonFace {
    pub fn classes(&self) -> String {
        let icon_only = self.icon && !self.label && !self.after;
        let both = self.icon && self.label;
        classes!(
            class::BUTTON,
            variant_class(self.variant),
            size_class(self.size),
            icon_only.then_some(class::ICON),
            (self.fold && both).then_some(class::FOLD),
            (self.fold_wide && both).then_some(class::FOLD_WIDE),
            self.selected.then_some(class::SELECTED),
            self.link.then_some(class::LINK),
            (self.wide && icon_only).then_some(class::WIDE),
            (self.spread && both).then_some(class::SPREAD),
            (self.justify && both).then_some(class::JUSTIFY)
        )
    }
}

fn variant_class(variant: ButtonVariant) -> Option<&'static str> {
    match variant {
        ButtonVariant::Secondary => None,
        ButtonVariant::Primary => Some(class::PRIMARY),
        ButtonVariant::Ghost => Some(class::GHOST),
        ButtonVariant::Quiet => Some(class::QUIET),
        ButtonVariant::Danger => Some(class::DANGER),
        ButtonVariant::Success => Some(class::SUCCESS),
        ButtonVariant::Bare => Some(class::BARE),
    }
}

fn size_class(size: ButtonSize) -> Option<&'static str> {
    match size {
        ButtonSize::Regular => None,
        ButtonSize::Small => Some(class::SMALL),
        ButtonSize::Touch => Some(class::TOUCH),
    }
}

/// A button, or a link that looks like one: an optional icon and a label,
/// one height per size, and the same box whether it is pressed, busy,
/// hovered or focused.
///
/// Other events and attributes reach its element as `on:` and `attr:`:
/// `<Button on:keydown=.. attr:aria-controls="menu" attr:tabindex="-1">`.
#[component]
pub fn Button(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    /// The icon, which the app supplies; with no label, the button is the
    /// icon alone and square (`.sockel-icon`).
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// The icon comes after the label.
    #[prop(optional)]
    trailing: bool,
    /// Keep the label's place when there are no children, so `trailing`,
    /// `spread` and `justify` work with an icon alone.
    #[prop(optional)]
    labelled: bool,
    /// Ends in a chevron after the label, as a menu's opener does, beside
    /// a leading icon too.
    #[prop(into, optional)]
    chevron: Signal<bool>,
    /// The icon alone below the phone breakpoint, the label kept for a
    /// screen reader and the chevron not drawn (`.sockel-fold`).
    #[prop(into, optional)]
    fold: Signal<bool>,
    /// The icon alone from the phone breakpoint up, the label kept for a
    /// screen reader (`.sockel-fold-wide`): `fold` the other way round.
    #[prop(into, optional)]
    fold_wide: Signal<bool>,
    /// The icon and the label at the two ends of a button that spans its
    /// container (`.sockel-spread`): only with both an icon and a label.
    #[prop(into, optional)]
    spread: Signal<bool>,
    /// The icon and the label at the two ends (`.sockel-justify`), with no
    /// width of its own. Only with both an icon and a label.
    #[prop(into, optional)]
    justify: Signal<bool>,
    /// An icon-only button as wide as a regular control is high whatever its
    /// size (`.sockel-wide`).
    #[prop(into, optional)]
    wide: Signal<bool>,
    /// A toggle and whether it is on (`aria-pressed`).
    #[prop(into, optional)]
    pressed: MaybeProp<bool>,
    /// The current choice of a set, drawn as a pressed button without being
    /// a toggle (`.sockel-selected`, no `aria-pressed`).
    #[prop(into, optional)]
    selected: Signal<bool>,
    /// Drawn as a text link: no fill, edge, height or padding, accent ink
    /// (`.sockel-link`).
    #[prop(into, optional)]
    link: Signal<bool>,
    /// Working on what it started: a spinner over the label, which keeps
    /// its room (`aria-busy`). A busy button ignores clicks.
    #[prop(into, optional)]
    busy: Signal<bool>,
    /// Busy with the app's own mark: `aria-busy` and ignored clicks, like
    /// `busy`, but the content stays and no spinner is drawn.
    #[prop(into, optional)]
    busy_mark: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Cannot act now but stays focusable and hoverable, so it can say why
    /// (`aria-disabled`, drawn as disabled): a click does nothing.
    #[prop(into, optional)]
    unavailable: Signal<bool>,
    /// Whether what it opens is open (`aria-expanded`).
    #[prop(into, optional)]
    expanded: MaybeProp<bool>,
    /// A link styled as a button (`<a>`); disabled, it loses its `href`. A
    /// plain click on it is the app's [`Navigate`](crate::Navigate), when
    /// it provides one, after `on_click`.
    #[prop(into, optional)]
    href: Option<Signal<String>>,
    /// A submit button of its form (the default is a plain button).
    #[prop(into, optional)]
    submit: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<leptos::ev::MouseEvent>>,
    #[prop(into, optional)] title: MaybeProp<String>,
    /// Its tooltip, shown by `DataTips` (`data-tip`).
    #[prop(into, optional)]
    tip: MaybeProp<String>,
    /// The accessible name, when the label is not the full name or there
    /// is none (`aria-label`).
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] testid: MaybeProp<String>,
    /// The test id of the label's span, as `testid` is of the button.
    #[prop(into, optional)]
    label_testid: MaybeProp<String>,
    /// Content after the label and before the chevron, kept at its size
    /// (`.sockel-button-after`), such as a count badge. An icon with no label
    /// but `after` is not icon-only.
    #[prop(into, optional)]
    after: Option<ViewFn>,
    /// Takes the focus when a dialog or popover opens on it
    /// (`data-autofocus`, which those look for).
    #[prop(into, optional)]
    autofocus: Signal<bool>,
    /// The button, for what opens beside it or a caller that focuses it.
    #[prop(optional)]
    node_ref: ElementRef,
    /// The label.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let (has_icon, has_after) = (icon.is_some(), after.is_some());
    let has_label = labelled || children.is_some();
    let both = has_icon && has_label;
    let classes = move || {
        let options = ButtonFace::default()
            .variant(get(variant))
            .size(get(size))
            .icon(has_icon)
            .label(has_label)
            .after(has_after)
            .fold(get(fold))
            .fold_wide(get(fold_wide))
            .selected(get(selected))
            .link(get(link))
            .wide(get(wide))
            .spread(get(spread))
            .justify(get(justify));
        classes!(options.classes(), own(class))
    };
    let folds = move || {
        classes!(
            (both && get(fold)).then_some(class::FOLD),
            (both && get(fold_wide)).then_some(class::FOLD_WIDE)
        )
    };

    let icon = icon.map(|icon| {
        view! { <span class=class::BUTTON_ICON aria-hidden="true">{live(icon)}</span> }
    });
    let text_label = has_label.then(|| {
        view! {
            <span class=move || classes!(class::BUTTON_LABEL, folds())
                {..custom_attribute(ATTR, text(label_testid))}>
                {children.map(|children| children())}
            </span>
        }
    });
    let (leading, trailing) = if trailing { (None, icon) } else { (icon, None) };
    let after = after.map(|after| view! { <span class=class::BUTTON_AFTER>{live(after)}</span> });
    let end = move || {
        get(chevron).then(|| {
            view! {
                <span class=move || classes!(class::BUTTON_ICON, class::BUTTON_CHEVRON, folds())
                    aria-hidden="true">
                    <Icon glyph=Glyph::ChevronDown />
                </span>
            }
        })
    };
    let content = view! {
        <span class=move || classes!(class::BUTTON_CONTENT, get(busy).then_some(class::BUSY))>
            {leading}{text_label}{trailing}{after}{end}
        </span>
        {move || get(busy).then(|| view! { <span class=class::BUTTON_SPINNER><Spinner /></span> })}
    };

    let navigate = use_navigate();
    let click = move |e: leptos::ev::MouseEvent| {
        if [busy, busy_mark, disabled, unavailable]
            .iter()
            .any(|blocked| blocked.try_get_untracked().unwrap_or_default())
        {
            e.prevent_default();
            return;
        }
        if let Some(on_click) = on_click {
            on_click.try_run(e.clone());
        }
        if let (Some(href), Some(navigate)) = (href, navigate)
            && let Some(href) = href.try_get_untracked()
        {
            navigate.follow(&href, &e);
        }
    };
    let is_busy = move || (get(busy) || get(busy_mark)).then_some("true");
    let focus = move || get(autofocus).then_some("");

    match href {
        Some(href) => view! {
            <a node_ref=node_ref class=classes
                href=move || (!get(disabled)).then(|| get(href))
                aria-expanded=state(expanded)
                aria-disabled=move || (get(disabled) || get(unavailable)).then_some("true")
                aria-busy=is_busy
                aria-pressed=state(pressed)
                title=text(title)
                data-tip=text(tip)
                aria-label=text(label)
                data-autofocus=focus
                on:click={click}
                {..custom_attribute(ATTR, text(testid))}>
                {content}
            </a>
        }
        .into_any(),
        None => view! {
            <button node_ref=node_ref class=classes
                type=move || if get(submit) { "submit" } else { "button" }
                disabled=is(disabled)
                aria-expanded=state(expanded)
                aria-disabled=move || get(unavailable).then_some("true")
                aria-busy=is_busy
                aria-pressed=state(pressed)
                title=text(title)
                data-tip=text(tip)
                aria-label=text(label)
                data-autofocus=focus
                on:click={click}
                {..custom_attribute(ATTR, text(testid))}>
                {content}
            </button>
        }
        .into_any(),
    }
}
