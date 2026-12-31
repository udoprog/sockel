use yew::prelude::*;

use super::leptos::notices as leptos;
use super::reference::prose;
use crate::class;

use sockel_yew023::{
    Button, ButtonSize, EmptyState, ErrorBox, Gap, Glyph, Icon, Notice, Stack, Tone, empty_state,
    notice,
};

use crate::code::{CodeCard, El, snippet_in, text_node};
use crate::controls::{Demo, Select, Text, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

const TONES: &[(&str, Tone)] = &[
    ("Neutral", Tone::Neutral),
    ("Accent", Tone::Accent),
    ("Success", Tone::Success),
    ("Warning", Tone::Warning),
    ("Danger", Tone::Danger),
];

fn shown(call: &str, classes: &Classes) -> Html {
    html! { <code class={class::CLASS_CALL}>{ format!("{call} → \"{}\"", classes.to_string()) }</code> }
}

/// What the Notice page's controls set.
#[derive(Clone, PartialEq)]
pub struct NoticeShown {
    pub tone: Tone,
    pub text: Text,
    pub icon: bool,
    pub action: bool,
    pub close: bool,
    pub open: bool,
}

#[function_component]
pub fn NoticePage() -> Html {
    let framework = use_framework();
    let tone = use_state(|| Tone::Accent);
    let text = use_state(|| Text::Short);
    let icon = use_state(|| true);
    let action = use_state(|| true);
    let close = use_state(|| true);
    let open = use_state(|| true);
    let closes = use_state(|| 0);

    let controls = html! {
        <>
            <Select<Tone> label="tone" options={TONES} value={*tone} on_change={bind(&tone)} />
            <Select<Text> label="Text" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="icon" value={*icon} on_change={bind(&icon)} />
            <Toggle label="action" value={*action} on_change={bind(&action)} />
            <Toggle label="on_dismiss" value={*close} on_change={bind(&close)} />
            <Toggle label="Shown" value={*open} on_change={bind(&open)} />
        </>
    };

    let closed = {
        let open = open.clone();
        let closes = closes.clone();
        Callback::from(move |()| {
            closes.set(*closes + 1);
            open.set(false);
        })
    };
    let on_dismiss = closed.reform(|_: MouseEvent| ());

    let words = text.of("Your changes were saved");
    let code = snippet_in(
        framework,
        &[],
        El::new("Notice")
            .expr_if(*tone != Tone::Accent, "tone", format!("Tone::{:?}", *tone))
            .expr_if(
                *icon,
                "icon",
                match framework {
                    Framework::Yew023 => "html! { <Icon glyph={Glyph::Check} /> }",
                    Framework::Leptos08 => "|| view! { <Icon glyph=Glyph::Check /> }",
                },
            )
            .expr_if(
                *action,
                "action",
                match framework {
                    Framework::Yew023 => {
                        "html! { <Button size={ButtonSize::Small}>{ \"Undo\" }</Button> }"
                    }
                    Framework::Leptos08 => {
                        "|| view! { <Button size=ButtonSize::Small>\"Undo\"</Button> }"
                    }
                },
            )
            .expr_if(*close, "on_dismiss", "on_dismiss")
            .line_if(!words.is_empty(), text_node(&words)),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Notice` for inline banners, tips, warnings, or confirmation messages \
                   inside a page or form. Set `tone` (default `Tone::Accent`) to style the banner \
                   and pass optional `icon`, `action`, and `on_dismiss` props; when `on_dismiss` is set, \
                   your app handles removing the notice from the page. Warnings and dangers are \
                   announced as `role=\"alert\"` automatically, while other tones use \
                   `role=\"status\"` (override with `alert` or `status` if needed). Try the \
                   controls below and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("notice(tone)", &notice(*tone)) }
                { match framework {
                    Framework::Yew023 => html! {
                        if *open {
                            <Notice tone={*tone}
                                icon={icon.then(|| html! { <Icon glyph={Glyph::Check} /> })}
                                action={action.then(|| html! { <Button size={ButtonSize::Small}>{ "Undo" }</Button> })}
                                on_dismiss={close.then_some(on_dismiss)}>
                                { text.of("Your changes were saved") }
                            </Notice>
                        }
                    },
                    Framework::Leptos08 => {
                        let state = NoticeShown {
                            tone: *tone,
                            text: *text,
                            icon: *icon,
                            action: *action,
                            close: *close,
                            open: *open,
                        };
                        html! {
                            <Island<NoticeShown, ()> {state} on_event={closed}
                                view={leptos::notice as fn(_, _) -> _} />
                        }
                    }
                } }
                <span class={class::CONTROL_LABEL}>
                    { format!("Closed {} times. Closing a notice collapses its space by design; toggle Shown to display it again.", *closes) }
                </span>
            </Demo>
        </Stack>
    }
}

const CAUSES: &[(&str, Text)] = &[
    ("Short", Text::Short),
    ("Long", Text::Long),
    ("Long, unbroken", Text::Unbroken),
    ("None", Text::Empty),
];

pub const CAUSE_LIST: &[&str] = &[
    "error sending request for url (http://localhost/api/items)",
    "connection refused (os error 111)",
];

/// What the ErrorBox page's controls set.
#[derive(Clone, PartialEq)]
pub struct ErrorShown {
    pub text: Text,
    pub titled: bool,
    pub cause: Text,
    pub causes: bool,
    pub retry: bool,
    pub retrying: bool,
    pub icon: bool,
    pub dismiss: bool,
}

impl ErrorShown {
    pub fn cause_text(&self) -> Option<String> {
        (self.cause != Text::Empty).then(|| self.cause.of("TypeError: failed to fetch /api/items"))
    }
}

/// What the ErrorBox asks for.
pub enum ErrorTold {
    Retry,
    Dismiss,
}

#[function_component]
pub fn ErrorBoxPage() -> Html {
    let framework = use_framework();
    let text = use_state(|| Text::Short);
    let titled = use_state(|| true);
    let cause = use_state(|| Text::Short);
    let causes = use_state(|| false);
    let retry = use_state(|| true);
    let retrying = use_state(|| false);
    let retries = use_state(|| 0);
    let icon = use_state(|| false);
    let dismiss = use_state(|| false);
    let dismissed = use_state(|| 0);

    let controls = html! {
        <>
            <Select<Text> label="Message" options={Text::OPTIONS} value={*text} on_change={bind(&text)} />
            <Toggle label="title" value={*titled} on_change={bind(&titled)} />
            <Select<Text> label="cause" options={CAUSES} value={*cause} on_change={bind(&cause)} />
            <Toggle label="causes" value={*causes} on_change={bind(&causes)} />
            <Toggle label="on_retry" value={*retry} on_change={bind(&retry)} />
            <Toggle label="retrying" value={*retrying} on_change={bind(&retrying)} />
            <Toggle label="icon" value={*icon} on_change={bind(&icon)} />
            <Toggle label="on_dismiss" value={*dismiss} on_change={bind(&dismiss)} />
        </>
    };

    let told = {
        let (retries, dismissed) = (retries.clone(), dismissed.clone());
        Callback::from(move |told: ErrorTold| match told {
            ErrorTold::Retry => retries.set(*retries + 1),
            ErrorTold::Dismiss => dismissed.set(*dismissed + 1),
        })
    };
    let on_dismiss = told.reform(|_: MouseEvent| ErrorTold::Dismiss);
    let on_retry = told.reform(|_: MouseEvent| ErrorTold::Retry);
    let cause_text = (*cause != Text::Empty)
        .then(|| AttrValue::from(cause.of("TypeError: failed to fetch /api/items")));

    let cause_list = if *causes {
        CAUSE_LIST.iter().map(|c| AttrValue::Static(c)).collect()
    } else {
        Vec::new()
    };

    let words = text.of("The list is not available right now");
    let code = snippet_in(
        framework,
        &[],
        El::new("ErrorBox")
            .text_if(*titled, "title", "Could not load the items")
            .text_if(
                *cause != Text::Empty,
                "cause",
                &cause.of("TypeError: failed to fetch /api/items"),
            )
            .expr_if(
                *causes,
                "causes",
                format!(
                    "vec![{}]",
                    CAUSE_LIST
                        .iter()
                        .map(|c| format!("{c:?}.into()"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )
            .expr_if(*retry, "on_retry", "on_retry")
            .flag("retrying", *retrying)
            .expr_if(
                *icon,
                "icon",
                match framework {
                    Framework::Yew023 => "html! { \"!\" }",
                    Framework::Leptos08 => "|| \"!\"",
                },
            )
            .expr_if(*dismiss, "on_dismiss", "on_dismiss")
            .line_if(!words.is_empty(), text_node(&words)),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `ErrorBox` when a request or action fails and you want to explain \
                   what went wrong alongside an optional retry action. Pass the main explanation \
                   as children, add an optional `title`, and include technical details through \
                   `cause` (clamped to three lines) or `causes` for a full error chain. Pass \
                   `on_retry` to show a Retry button whose `retrying` flag displays a spinner \
                   without resizing the button, and optionally add `icon` or `on_dismiss` (with \
                   custom `retry_label` or `dismiss_label` if needed). Use the controls below to \
                   configure the error box and copy the generated markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { match framework {
                    Framework::Yew023 => html! {
                        <ErrorBox title={titled.then_some(AttrValue::Static("Could not load the items"))}
                            cause={cause_text} causes={cause_list} on_retry={retry.then_some(on_retry)} retrying={*retrying}
                            icon={icon.then(|| html! { "!" })}
                            on_dismiss={dismiss.then_some(on_dismiss)}>
                            { text.of("The list is not available right now") }
                        </ErrorBox>
                    },
                    Framework::Leptos08 => {
                        let state = ErrorShown {
                            text: *text,
                            titled: *titled,
                            cause: *cause,
                            causes: *causes,
                            retry: *retry,
                            retrying: *retrying,
                            icon: *icon,
                            dismiss: *dismiss,
                        };
                        html! {
                            <Island<ErrorShown, ErrorTold> {state} on_event={told}
                                view={leptos::error_box as fn(_, _) -> _} />
                        }
                    }
                } }
                <span class={class::CONTROL_LABEL}>{ format!("Retried {} times, dismissed {} times", *retries, *dismissed) }</span>
            </Demo>
        </Stack>
    }
}

/// An icon in a tinted circle over the title, hint and action.
const EMPTY_CIRCLE: &str = r#"// style/_sockel.scss
@forward "pkg:sockel-yew023" with (
    $empty-state-icon-box: 3rem,
    $empty-state-icon-radius: var(--radius-pill),
    $empty-state-icon-fill: color-mix(in srgb, var(--accent) 12%, transparent),
    $empty-state-icon-ink: var(--accent-ink, var(--accent)),
    $empty-state-icon-size: var(--text-xl),
    $empty-state-icon-gap: var(--space-2),
    // A compact one stays a row high: its icon unboxed.
    $empty-state-compact-icon-box: auto,
    $empty-state-compact-icon-fill: transparent,
);"#;

/// What the EmptyState page's controls set.
#[derive(Clone, PartialEq)]
pub struct EmptyShown {
    pub title: Text,
    pub hint: Text,
    pub icon: bool,
    pub actions: bool,
    pub compact: bool,
    pub bare_icon: bool,
}

impl EmptyShown {
    /// The hint, empty for none.
    pub fn hint_text(&self) -> String {
        if self.hint == Text::Empty {
            String::new()
        } else {
            self.hint.of("Add one to get started")
        }
    }
}

#[function_component]
pub fn EmptyStatePage() -> Html {
    let framework = use_framework();
    let title = use_state(|| Text::Short);
    let hint = use_state(|| Text::Short);
    let icon = use_state(|| true);
    let actions = use_state(|| true);
    let compact = use_state(|| true);
    let bare_icon = use_state(|| false);

    let controls = html! {
        <>
            <Select<Text> label="title" options={Text::OPTIONS} value={*title} on_change={bind(&title)} />
            <Select<Text> label="hint" options={Text::OPTIONS} value={*hint} on_change={bind(&hint)} />
            <Toggle label="icon" value={*icon} on_change={bind(&icon)} />
            <Toggle label="Actions" value={*actions} on_change={bind(&actions)} />
            <Toggle label="compact" value={*compact} on_change={bind(&compact)} />
            <Toggle label="bare_icon" value={*bare_icon} on_change={bind(&bare_icon)} />
        </>
    };

    let code = snippet_in(
        framework,
        &[],
        El::new("EmptyState")
            .text("title", &title.of("No items yet"))
            .flag("compact", *compact)
            .expr_if(
                *icon,
                "icon",
                match framework {
                    Framework::Yew023 => "html! { <Icon glyph={Glyph::Search} /> }",
                    Framework::Leptos08 => "|| view! { <Icon glyph=Glyph::Search /> }",
                },
            )
            .flag("bare_icon", *icon && *bare_icon)
            .expr_if(
                *hint != Text::Empty,
                "hint",
                match framework {
                    Framework::Yew023 => {
                        format!("html! {{ {:?} }}", hint.of("Add one to get started"))
                    }
                    Framework::Leptos08 => format!("|| {:?}", hint.of("Add one to get started")),
                },
            )
            .line_if(
                *actions,
                match framework {
                    Framework::Yew023 => {
                        "<Button size={ButtonSize::Small}>{ \"Add item\" }</Button>"
                    }
                    Framework::Leptos08 => "<Button size=ButtonSize::Small>\"Add item\"</Button>",
                },
            ),
    );

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `EmptyState` when a list, table, or view has no items to show yet. \
                   Provide a `title` (or leave it empty to show only `hint`), an optional `icon`, \
                   a `hint` explaining the next step, and action buttons as children. Enable \
                   `compact` to keep the empty state to a single row height inside lists and \
                   tables, or `bare_icon` when supplying a custom illustration that does not need \
                   the default icon container. Toggle the controls below and copy the generated \
                   markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                { shown("empty_state(compact)", &empty_state(*compact)) }
                { match framework {
                    Framework::Yew023 => html! {
                        <EmptyState title={title.of("No items yet")} compact={*compact} bare_icon={*bare_icon}
                            icon={icon.then(|| html! { <Icon glyph={Glyph::Search} /> })}
                            hint={(*hint != Text::Empty).then(|| html! { { hint.of("Add one to get started") } })}>
                            if *actions { <Button size={ButtonSize::Small}>{ "Add item" }</Button> }
                        </EmptyState>
                    },
                    Framework::Leptos08 => {
                        let state = EmptyShown {
                            title: *title,
                            hint: *hint,
                            icon: *icon,
                            actions: *actions,
                            compact: *compact,
                            bare_icon: *bare_icon,
                        };
                        html! {
                            <Island<EmptyShown, ()> {state} on_event={Callback::noop()}
                                view={leptos::empty_state as fn(_, _) -> _} />
                        }
                    }
                } }
                <div class={class::SAMPLE}>{ "Sample list row for height comparison" }</div>
            </Demo>
            <p class={class::PROSE}>
                { prose("The icon's box, corners, fill, ink and gap are settings: these put it in \
                   a tinted circle over the title, hint and action. A compact empty state takes \
                   the regular one's box and fill unless its own are set.") }
            </p>
            <CodeCard code={EMPTY_CIRCLE.replace("sockel-yew023", framework.package())} />
        </Stack>
    }
}
