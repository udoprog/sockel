//! Button (`style/_buttons.scss`).

use crate::testid::with_testid;
use crate::{Glyph, Icon, Spinner, class};
use yew::prelude::*;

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

#[derive(Properties, Default, PartialEq)]
pub struct ButtonProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub size: ButtonSize,
    /// The icon, which the app supplies; with no label, the button is the
    /// icon alone and square (`.sockel-icon`).
    #[prop_or_default]
    pub icon: Option<Html>,
    /// The icon comes after the label.
    #[prop_or_default]
    pub trailing: bool,
    /// Ends in a chevron after the label, as a menu's opener does, beside
    /// a leading icon too.
    #[prop_or_default]
    pub chevron: bool,
    /// The icon alone below the phone breakpoint, the label kept for a
    /// screen reader and the chevron not drawn (`.sockel-fold`). At another
    /// breakpoint, the app's own class includes the `button-folded` mixin.
    #[prop_or_default]
    pub fold: bool,
    /// The icon alone from the phone breakpoint up, the label kept for a
    /// screen reader (`.sockel-fold-wide`): `fold` the other way round.
    #[prop_or_default]
    pub fold_wide: bool,
    /// The icon and the label at the two ends of a button that spans its
    /// container (`.sockel-spread`), as a collapsible head's title and
    /// chevron: only with both an icon and a label.
    #[prop_or_default]
    pub spread: bool,
    /// The icon and the label at the two ends (`.sockel-justify`), with no
    /// width of its own: the context (a block parent, a flex rule) decides
    /// it. `spread` is this and the container's full width. Only with both
    /// an icon and a label.
    #[prop_or_default]
    pub justify: bool,
    /// Never icon-only, even with empty children: the label slot is drawn, so
    /// `trailing`, `spread` and `justify` work for a button with an icon and
    /// no label, such as a label-less select.
    #[prop_or_default]
    pub labelled: bool,
    /// An icon-only button as wide as a regular control is high
    /// (`--control-height`) whatever its size (`.sockel-wide`), its height
    /// the size's: a small icon button that stays as wide as a regular one.
    #[prop_or_default]
    pub wide: bool,
    /// A toggle and whether it is on (`aria-pressed`).
    #[prop_or_default]
    pub pressed: Option<bool>,
    /// The current choice of a set, drawn as a pressed button without being
    /// a toggle (`.sockel-selected`, no `aria-pressed`): pair it with
    /// `current` or `checked` for assistive tech.
    #[prop_or_default]
    pub selected: bool,
    /// Drawn as a text link: no fill, edge, height or padding, accent ink
    /// (`.sockel-link`).
    #[prop_or_default]
    pub link: bool,
    /// Working on what it started: a spinner over the label, which keeps
    /// its room (`aria-busy`). A busy button ignores clicks.
    #[prop_or_default]
    pub busy: bool,
    /// Busy with the app's own mark: `aria-busy` and ignored clicks, like
    /// `busy`, but the content stays and no spinner is drawn.
    #[prop_or_default]
    pub busy_mark: bool,
    #[prop_or_default]
    pub disabled: bool,
    /// Cannot act now but stays focusable and hoverable, so it can say why
    /// (`aria-disabled`, drawn as disabled): a click does nothing.
    #[prop_or_default]
    pub unavailable: bool,
    /// The button's element, for what anchors beside it.
    #[prop_or_default]
    pub node_ref: NodeRef,
    /// Whether what it opens is open (`aria-expanded`).
    #[prop_or_default]
    pub expanded: Option<bool>,
    /// The id of what it shows or hides (`aria-controls`).
    #[prop_or_default]
    pub controls: Option<AttrValue>,
    /// What it opens (`aria-haspopup`: `"menu"`, `"listbox"`, `"dialog"`).
    #[prop_or_default]
    pub haspopup: Option<AttrValue>,
    /// A link styled as a button (`<a>`); disabled, it loses its `href`. A
    /// plain click on it is the app's [`Navigate`](crate::Navigate), when
    /// it provides one, after `onclick`.
    #[prop_or_default]
    pub href: Option<AttrValue>,
    /// A submit button of its form (the default is a plain button).
    #[prop_or_default]
    pub submit: bool,
    /// The form it submits when it stands outside it (`form`, an id).
    #[prop_or_default]
    pub form: Option<AttrValue>,
    /// Hidden (`hidden`), its place and `.sockel-button` display aside: it
    /// is not drawn, whatever display the button's classes give.
    #[prop_or_default]
    pub hidden: bool,
    /// The tab order (`tabindex`): `"-1"` for a button reached by script
    /// or by arrow keys, as the unselected members of a roving group.
    #[prop_or_default]
    pub tabindex: Option<AttrValue>,
    /// More `data-*` attributes (`("data-state", ..)`) the app's code reads.
    #[prop_or_default]
    pub data: Vec<(&'static str, AttrValue)>,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    #[prop_or_default]
    pub onmouseenter: Callback<MouseEvent>,
    #[prop_or_default]
    pub onmouseleave: Callback<MouseEvent>,
    #[prop_or_default]
    pub onpointerdown: Callback<PointerEvent>,
    #[prop_or_default]
    pub onmousedown: Callback<MouseEvent>,
    /// A click of a non-primary button, the middle one included.
    #[prop_or_default]
    pub onauxclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub ondragenter: Callback<DragEvent>,
    #[prop_or_default]
    pub ondragover: Callback<DragEvent>,
    #[prop_or_default]
    pub ondragleave: Callback<DragEvent>,
    #[prop_or_default]
    pub ondrop: Callback<DragEvent>,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    /// Inline style on the element, such as custom properties the app's
    /// own rules read.
    #[prop_or_default]
    pub style: Option<AttrValue>,
    /// Its tooltip, shown by [`DataTips`](crate::DataTips) (`data-tip`).
    #[prop_or_default]
    pub tip: Option<AttrValue>,
    /// The accessible name, when the label is not the full name or there
    /// is none (`aria-label`).
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub testid: Option<AttrValue>,
    /// The test id of the label's span, as `testid` is of the button.
    #[prop_or_default]
    pub label_testid: Option<AttrValue>,
    /// Content after the label and before the chevron, kept at its size
    /// (`.sockel-button-after`), such as a count badge. An icon with no label
    /// but `after` is not icon-only: the button is as wide as its content.
    #[prop_or_default]
    pub after: Option<Html>,
    /// Takes the focus when a dialog or popover opens on it
    /// (`data-autofocus`, which those look for).
    #[prop_or_default]
    pub autofocus: bool,
    /// A role other than a button's, such as `menuitemradio` or `switch`.
    #[prop_or_default]
    pub role: Option<AttrValue>,
    /// Whether a `menuitemradio`, `menuitemcheckbox` or `switch` is on
    /// (`aria-checked`).
    #[prop_or_default]
    pub checked: Option<bool>,
    /// The current item of a set, as `page` or `step` (`aria-current`).
    #[prop_or_default]
    pub current: Option<AttrValue>,
    /// The label.
    #[prop_or_default]
    pub children: Html,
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
    pub fn classes(&self) -> Classes {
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

impl ButtonProps {
    fn options(&self) -> ButtonFace {
        ButtonFace::default()
            .variant(self.variant)
            .size(self.size)
            .icon(self.icon.is_some())
            .label(self.labelled || !is_empty(&self.children))
            .after(self.after.is_some())
            .fold(self.fold)
            .fold_wide(self.fold_wide)
            .selected(self.selected)
            .link(self.link)
            .wide(self.wide)
            .spread(self.spread)
            .justify(self.justify)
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

pub(crate) fn is_empty(html: &Html) -> bool {
    match html {
        Html::VList(list) => list.iter().all(is_empty),
        Html::VText(text) => text.text.is_empty(),
        _ => false,
    }
}

/// A button, or a link that looks like one: an optional icon and a label,
/// one height per size, and the same box whether it is pressed, busy,
/// hovered or focused.
#[function_component]
pub fn Button(props: &ButtonProps) -> Html {
    let has_label = props.labelled || !is_empty(&props.children);
    let fold = props.fold && props.icon.is_some() && has_label;
    let fold_wide = props.fold_wide && props.icon.is_some() && has_label;
    let class = classes!(props.options().classes(), props.class.clone());

    let icon = props
        .icon
        .clone()
        .map(|icon| html! { <span class={class::BUTTON_ICON} aria-hidden="true">{ icon }</span> });
    let label = has_label.then(|| {
        with_testid(
            html! {
                <span class={classes!(
                    class::BUTTON_LABEL,
                    fold.then_some(class::FOLD),
                    fold_wide.then_some(class::FOLD_WIDE)
                )}>
                    { props.children.clone() }
                </span>
            },
            props.label_testid.clone(),
        )
    });
    let after = props
        .after
        .clone()
        .map(|after| html! { <span class={class::BUTTON_AFTER}>{ after }</span> });
    let chevron = props.chevron.then(|| {
        html! {
            <span class={classes!(
                class::BUTTON_ICON,
                class::BUTTON_CHEVRON,
                fold.then_some(class::FOLD),
                fold_wide.then_some(class::FOLD_WIDE)
            )} aria-hidden="true">
                <Icon glyph={Glyph::ChevronDown} />
            </span>
        }
    });
    let content = html! {
        <span class={classes!(class::BUTTON_CONTENT, props.busy.then_some(class::BUSY))}>
            if props.trailing { { for label } { for icon } } else { { for icon } { for label } }
            { for after }
            { for chevron }
        </span>
    };
    let spinner = props.busy.then(|| {
        html! { <span class={class::BUTTON_SPINNER}><Spinner /></span> }
    });

    let navigate = crate::use_navigate();
    let onclick = {
        let onclick = crate::navigate::link_click(
            Some(props.onclick.clone()),
            props.href.as_ref(),
            navigate.as_ref(),
        );
        let blocked = props.busy || props.busy_mark || props.disabled || props.unavailable;
        Callback::from(move |e: MouseEvent| {
            if blocked {
                e.prevent_default();
            } else if let Some(onclick) = &onclick {
                onclick.emit(e);
            }
        })
    };
    let busy = (props.busy || props.busy_mark).then_some("true");
    let unavailable = props.unavailable.then_some("true");
    let pressed = props.pressed.map(|on| on.to_string());
    let expanded = props.expanded.map(|on| on.to_string());
    let checked = props.checked.map(|on| on.to_string());

    let mut node = match &props.href {
        Some(href) => with_testid(
            html! {
                <a {class} ref={props.node_ref.clone()}
                    aria-expanded={expanded.clone()}
                    aria-controls={props.controls.clone()}
                    aria-haspopup={props.haspopup.clone()}
                    href={(!props.disabled).then(|| href.clone())}
                    aria-disabled={(props.disabled || props.unavailable).then_some("true")}
                    aria-busy={busy}
                    aria-pressed={pressed}
                    title={props.title.clone()}
                    style={props.style.clone()}
                    data-tip={props.tip.clone()}
                    aria-label={props.label.clone()}
                    data-autofocus={props.autofocus.then_some("")}
                    role={props.role.clone()}
                    tabindex={props.tabindex.clone()}
                    aria-checked={checked.clone()}
                    aria-current={props.current.clone()}
                    hidden={props.hidden}
                    {onclick}
                    onkeydown={props.onkeydown.clone()}
                    onmouseenter={props.onmouseenter.clone()}
                    onmouseleave={props.onmouseleave.clone()}
                    onpointerdown={props.onpointerdown.clone()}
                    onmousedown={props.onmousedown.clone()}
                    onauxclick={props.onauxclick.clone()}
                    ondragenter={props.ondragenter.clone()}
                    ondragover={props.ondragover.clone()}
                    ondragleave={props.ondragleave.clone()}
                    ondrop={props.ondrop.clone()}
                >
                    { content }{ for spinner }
                </a>
            },
            props.testid.clone(),
        ),
        None => with_testid(
            html! {
                <button ref={props.node_ref.clone()}
                    aria-expanded={expanded.clone()}
                    aria-controls={props.controls.clone()}
                    aria-haspopup={props.haspopup.clone()}
                    type={if props.submit { "submit" } else { "button" }}
                    form={props.form.clone()}
                    hidden={props.hidden}
                    {class}
                    disabled={props.disabled}
                    aria-disabled={unavailable}
                    aria-busy={busy}
                    aria-pressed={pressed}
                    title={props.title.clone()}
                    style={props.style.clone()}
                    data-tip={props.tip.clone()}
                    aria-label={props.label.clone()}
                    data-autofocus={props.autofocus.then_some("")}
                    role={props.role.clone()}
                    tabindex={props.tabindex.clone()}
                    aria-checked={checked.clone()}
                    aria-current={props.current.clone()}
                    {onclick}
                    onkeydown={props.onkeydown.clone()}
                    onmouseenter={props.onmouseenter.clone()}
                    onmouseleave={props.onmouseleave.clone()}
                    onpointerdown={props.onpointerdown.clone()}
                    onmousedown={props.onmousedown.clone()}
                    onauxclick={props.onauxclick.clone()}
                    ondragenter={props.ondragenter.clone()}
                    ondragover={props.ondragover.clone()}
                    ondragleave={props.ondragleave.clone()}
                    ondrop={props.ondrop.clone()}
                >
                    { content }{ for spinner }
                </button>
            },
            props.testid.clone(),
        ),
    };

    if let Html::VTag(tag) = &mut node {
        for (name, value) in &props.data {
            std::rc::Rc::make_mut(tag).add_attribute(name, value.clone());
        }
    }

    node
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(classes: Classes) -> Vec<String> {
        classes.into_iter().map(|c| c.to_string()).collect()
    }

    fn render(props: ButtonProps) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Button>::with_props(props)
                .hydratable(false)
                .render(),
        )
    }

    fn props() -> ButtonProps {
        ButtonProps {
            class: Classes::new(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            icon: None,
            trailing: false,
            chevron: false,
            fold: false,
            fold_wide: false,
            spread: false,
            justify: false,
            labelled: false,
            wide: false,
            form: None,
            hidden: false,
            tabindex: None,
            data: Vec::new(),
            pressed: None,
            selected: false,
            link: false,
            busy: false,
            busy_mark: false,
            disabled: false,
            unavailable: false,
            node_ref: NodeRef::default(),
            expanded: None,
            controls: None,
            haspopup: None,
            href: None,
            submit: false,
            onclick: Callback::noop(),
            onkeydown: Callback::noop(),
            onmouseenter: Callback::noop(),
            onmouseleave: Callback::noop(),
            onpointerdown: Callback::noop(),
            onmousedown: Callback::noop(),
            onauxclick: Callback::noop(),
            ondragenter: Callback::noop(),
            ondragover: Callback::noop(),
            ondragleave: Callback::noop(),
            ondrop: Callback::noop(),
            title: None,
            style: None,
            tip: None,
            label: None,
            testid: None,
            label_testid: None,
            after: None,
            autofocus: false,
            role: None,
            checked: None,
            current: None,
            children: html! { "Save" },
        }
    }

    #[test]
    fn each_variant_is_its_modifier() {
        let of = |variant| names(ButtonFace::default().variant(variant).classes());
        assert_eq!(of(ButtonVariant::Secondary), [class::BUTTON]);
        assert_eq!(of(ButtonVariant::Primary), [class::BUTTON, class::PRIMARY]);
        assert_eq!(of(ButtonVariant::Ghost), [class::BUTTON, class::GHOST]);
        assert_eq!(of(ButtonVariant::Quiet), [class::BUTTON, class::QUIET]);
        assert_eq!(of(ButtonVariant::Danger), [class::BUTTON, class::DANGER]);
        assert_eq!(of(ButtonVariant::Success), [class::BUTTON, class::SUCCESS]);
    }

    #[test]
    fn each_size_is_its_modifier() {
        let of = |size| names(ButtonFace::default().size(size).classes());
        assert_eq!(of(ButtonSize::Regular), [class::BUTTON]);
        assert_eq!(of(ButtonSize::Small), [class::BUTTON, class::SMALL]);
        assert_eq!(of(ButtonSize::Touch), [class::BUTTON, class::TOUCH]);
    }

    #[test]
    fn icon_only_and_fold_are_modifiers() {
        assert_eq!(
            names(ButtonFace::default().icon(true).fold(true).classes()),
            [class::BUTTON, class::ICON],
            "an icon alone does not fold"
        );
        assert_eq!(
            names(
                ButtonFace::default()
                    .icon(true)
                    .fold(true)
                    .label(true)
                    .classes()
            ),
            [class::BUTTON, class::FOLD]
        );
    }

    #[test]
    fn selected_and_link_are_modifiers() {
        let plain = render(props());
        assert!(!plain.contains(class::SELECTED) && !plain.contains(class::LINK));
        let html = render(ButtonProps {
            selected: true,
            link: true,
            ..props()
        });
        assert!(html.contains(class::SELECTED), "{html}");
        assert!(html.contains(class::LINK), "{html}");
        assert!(!html.contains("aria-pressed"), "{html}");
    }

    #[test]
    fn a_chevron_ends_it_after_the_icon_and_label() {
        let html = render(ButtonProps {
            icon: Some(html! { <svg /> }),
            chevron: true,
            children: html! { "Presets" },
            ..props()
        });
        let icon = format!("class=\"{}\"", class::BUTTON_ICON);
        let chevron = format!("class=\"{} {}\"", class::BUTTON_ICON, class::BUTTON_CHEVRON);
        assert_eq!(html.matches(&icon).count(), 1, "{html}");
        assert_eq!(html.matches(&chevron).count(), 1, "{html}");
        assert!(html.find("Presets") < html.find(&chevron), "{html}");
    }

    #[test]
    fn an_icon_without_a_label_is_icon_only() {
        let html = render(ButtonProps {
            icon: Some(html! { <svg /> }),
            children: Html::default(),
            ..props()
        });
        assert!(
            html.contains(&format!("{} {}", class::BUTTON, class::ICON)),
            "{html}"
        );
        assert!(!html.contains(class::BUTTON_LABEL), "{html}");
    }

    #[test]
    fn after_follows_the_label_and_precedes_the_chevron() {
        let html = render(ButtonProps {
            chevron: true,
            after: Some(html! { <b>{ "3" }</b> }),
            ..props()
        });
        let label = html.find(class::BUTTON_LABEL).unwrap();
        let after = html.find(class::BUTTON_AFTER).unwrap();
        let chevron = html.rfind(class::BUTTON_ICON).unwrap();
        assert!(label < after && after < chevron, "{html}");
        assert!(html.contains("<b>3</b>"), "{html}");
        assert!(!render(props()).contains(class::BUTTON_AFTER));
    }

    #[test]
    fn after_makes_an_icon_button_not_icon_only() {
        let html = render(ButtonProps {
            icon: Some(html! { <svg /> }),
            children: Html::default(),
            after: Some(html! { "3" }),
            ..props()
        });
        assert!(
            !html.contains(&format!("{} {}", class::BUTTON, class::ICON)),
            "{html}"
        );
    }

    #[test]
    fn label_testid_is_on_the_label_only_when_given() {
        let html = render(ButtonProps {
            label_testid: Some("save-label".into()),
            ..props()
        });
        assert!(html.contains("data-testid=\"save-label\""), "{html}");
        assert!(!render(props()).contains("data-testid"));
        let none = render(ButtonProps {
            label_testid: Some("x-label".into()),
            children: Html::default(),
            ..props()
        });
        assert!(!none.contains("x-label"), "{none}");
    }

    #[test]
    fn an_empty_text_is_no_label() {
        let html = render(ButtonProps {
            icon: Some(html! { <svg /> }),
            children: html! { <>{ String::new() }if false { { "x" } }</> },
            ..props()
        });
        assert!(html.contains(class::ICON), "{html}");
        assert!(!html.contains(class::BUTTON_LABEL), "{html}");
    }

    #[test]
    fn fold_wide_marks_the_button_and_its_label() {
        let html = render(ButtonProps {
            icon: Some(html! { <svg /> }),
            fold_wide: true,
            ..props()
        });
        assert!(
            html.contains(&format!("{} {}", class::BUTTON, class::FOLD_WIDE)),
            "{html}"
        );
        assert!(
            html.contains(&format!("{} {}\"", class::BUTTON_LABEL, class::FOLD_WIDE)),
            "{html}"
        );
        let html = render(ButtonProps {
            fold_wide: true,
            ..props()
        });
        assert!(!html.contains(class::FOLD_WIDE), "{html}");
    }

    #[test]
    fn a_role_says_whether_it_is_checked_and_current() {
        let html = render(ButtonProps {
            role: Some(AttrValue::from("menuitemradio")),
            checked: Some(true),
            current: Some(AttrValue::from("page")),
            ..props()
        });
        for attr in [
            "role=\"menuitemradio\"",
            "aria-checked=\"true\"",
            "aria-current=\"page\"",
        ] {
            assert!(html.contains(attr), "{attr}: {html}");
        }
    }

    #[test]
    fn data_form_and_hidden_are_attributes() {
        let html = render(ButtonProps {
            data: vec![("data-state", AttrValue::from("on"))],
            form: Some("poll-form".into()),
            hidden: true,
            submit: true,
            ..props()
        });
        for attr in ["data-state=\"on\"", "form=\"poll-form\"", "hidden"] {
            assert!(html.contains(attr), "{attr}: {html}");
        }
        let html = render(props());
        for attr in ["data-state", "form=", "hidden"] {
            assert!(!html.contains(attr), "{attr}: {html}");
        }
    }

    #[test]
    fn wide_is_for_an_icon_alone() {
        let wide = |label: Html| {
            render(ButtonProps {
                icon: Some(html! { <svg /> }),
                wide: true,
                children: label,
                ..props()
            })
        };
        assert!(wide(Html::default()).contains(class::WIDE));
        assert!(!wide(html! { "Open" }).contains(class::WIDE));
    }

    #[test]
    fn spread_needs_an_icon_and_a_label() {
        let spread = |icon: Option<Html>, label: Html| {
            render(ButtonProps {
                icon,
                spread: true,
                children: label,
                ..props()
            })
        };
        assert!(spread(Some(html! { <svg /> }), html! { "Open" }).contains(class::SPREAD));
        assert!(!spread(None, html! { "Open" }).contains(class::SPREAD));
        assert!(!spread(Some(html! { <svg /> }), Html::default()).contains(class::SPREAD));
    }

    #[test]
    fn justify_needs_an_icon_and_a_label() {
        let justify = |icon: Option<Html>, label: Html| {
            render(ButtonProps {
                icon,
                justify: true,
                children: label,
                ..props()
            })
        };
        assert!(justify(Some(html! { <svg /> }), html! { "Open" }).contains(class::JUSTIFY));
        assert!(!justify(None, html! { "Open" }).contains(class::JUSTIFY));
        assert!(!justify(Some(html! { <svg /> }), Html::default()).contains(class::JUSTIFY));
    }

    #[test]
    fn labelled_keeps_an_empty_button_from_being_icon_only() {
        let html = render(ButtonProps {
            icon: Some(html! { <svg /> }),
            labelled: true,
            justify: true,
            children: Html::default(),
            ..props()
        });
        assert!(!html.contains(class::ICON), "{html}");
        assert!(html.contains(class::BUTTON_LABEL), "{html}");
        assert!(html.contains(class::JUSTIFY), "{html}");
    }

    #[test]
    fn tabindex_is_an_attribute_only_when_given() {
        let html = render(ButtonProps {
            tabindex: Some("-1".into()),
            ..props()
        });
        assert!(html.contains("tabindex=\"-1\""), "{html}");
        assert!(!render(props()).contains("tabindex"));
    }

    #[test]
    fn autofocus_marks_the_button_for_a_dialog() {
        let html = render(ButtonProps {
            autofocus: true,
            ..props()
        });
        assert!(html.contains("data-autofocus"), "{html}");
        assert!(!render(props()).contains("data-autofocus"));
    }

    #[test]
    fn fold_marks_the_button_and_its_label() {
        let html = render(ButtonProps {
            icon: Some(html! { <svg /> }),
            fold: true,
            ..props()
        });
        assert!(
            html.contains(&format!("{} {}\"", class::BUTTON, class::FOLD)),
            "{html}"
        );
        assert!(
            html.contains(&format!("{} {}\"", class::BUTTON_LABEL, class::FOLD)),
            "{html}"
        );
        // Without an icon there is nothing to fold to.
        let html = render(ButtonProps {
            fold: true,
            ..props()
        });
        assert!(!html.contains(class::FOLD), "{html}");
    }

    #[test]
    fn style_renders_only_when_given() {
        let html = render(ButtonProps {
            style: Some("--tint: red".into()),
            ..props()
        });
        assert!(html.contains("style=\"--tint: red\""), "{html}");

        let html = render(ButtonProps {
            style: Some("--tint: red".into()),
            href: Some("/x".into()),
            ..props()
        });
        assert!(html.contains("style=\"--tint: red\""), "{html}");

        assert!(!render(props()).contains("style="), "{html}");
    }

    #[test]
    fn busy_mark_sets_aria_busy_and_leaves_the_content() {
        let html = render(ButtonProps {
            busy_mark: true,
            ..props()
        });
        assert!(html.contains("aria-busy=\"true\""), "{html}");
        assert!(html.contains(">Save</span>"), "{html}");
        assert!(!html.contains(class::BUTTON_SPINNER), "{html}");
        assert!(!html.contains(class::BUSY), "{html}");
    }

    #[test]
    fn busy_sets_aria_busy_and_keeps_the_label() {
        let html = render(ButtonProps {
            busy: true,
            ..props()
        });
        assert!(html.contains("aria-busy=\"true\""), "{html}");
        assert!(html.contains(">Save</span>"), "{html}");
        assert!(html.contains(class::BUTTON_SPINNER), "{html}");
        assert!(
            html.contains(&format!("{} {}", class::BUTTON_CONTENT, class::BUSY)),
            "{html}"
        );

        let html = render(props());
        assert!(!html.contains("aria-busy"), "{html}");
        assert!(!html.contains(class::BUTTON_SPINNER), "{html}");
    }

    #[test]
    fn pressed_sets_aria_pressed() {
        let html = render(ButtonProps {
            pressed: Some(false),
            ..props()
        });
        assert!(html.contains("aria-pressed=\"false\""), "{html}");
        assert!(!render(props()).contains("aria-pressed"));
    }

    #[test]
    fn a_disabled_link_is_aria_disabled_without_its_href() {
        let link = || ButtonProps {
            href: Some("/next".into()),
            ..props()
        };
        let html = render(link());
        assert!(html.starts_with("<a"), "{html}");
        assert!(html.contains("href=\"/next\""), "{html}");
        assert!(!html.contains("aria-disabled"), "{html}");

        let html = render(ButtonProps {
            disabled: true,
            ..link()
        });
        assert!(html.contains("aria-disabled=\"true\""), "{html}");
        assert!(!html.contains("href"), "{html}");
    }

    #[test]
    fn an_unavailable_button_is_aria_disabled_and_stays_enabled() {
        let html = render(ButtonProps {
            unavailable: true,
            ..props()
        });
        assert!(html.contains("aria-disabled=\"true\""), "{html}");
        assert!(!html.contains(" disabled"), "{html}");
    }

    #[test]
    fn an_opener_says_what_it_opens_and_whether_it_is_open() {
        let html = render(ButtonProps {
            expanded: Some(true),
            haspopup: Some("menu".into()),
            ..props()
        });
        assert!(html.contains("aria-expanded=\"true\""), "{html}");
        assert!(html.contains("aria-haspopup=\"menu\""), "{html}");
        assert!(!render(props()).contains("aria-expanded"));
    }

    #[test]
    fn a_toggle_names_what_it_controls() {
        let html = render(ButtonProps {
            expanded: Some(true),
            controls: Some("fields".into()),
            ..props()
        });
        assert!(html.contains("aria-controls=\"fields\""), "{html}");
        let link = render(ButtonProps {
            href: Some("/x".into()),
            controls: Some("fields".into()),
            ..props()
        });
        assert!(
            link.starts_with("<a") && link.contains("aria-controls=\"fields\""),
            "{link}"
        );
        assert!(!render(props()).contains("aria-controls"));
    }

    #[test]
    fn a_tip_is_its_data_tip() {
        let html = render(ButtonProps {
            tip: Some("Saves the draft".into()),
            ..props()
        });
        assert!(html.contains("data-tip=\"Saves the draft\""), "{html}");
        assert!(!render(props()).contains("data-tip"));
    }

    #[test]
    fn a_disabled_button_is_disabled() {
        let html = render(ButtonProps {
            disabled: true,
            ..props()
        });
        assert!(html.starts_with("<button"), "{html}");
        assert!(html.contains("disabled"), "{html}");
    }
}
