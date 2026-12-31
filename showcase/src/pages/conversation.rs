//! The pages of the parts a conversation is made of: Lightbox, LogView and
//! Composer.

use yew::prelude::*;

use sockel_yew023::{
    Button, Composer, ComposerMessage, Gap, Glyph, Icon, Image, Lightbox, LightboxItem,
    LightboxKey, LogGroup, LogRow, LogView, Ratio, Stack, composed, composer, composer_draft,
    lightbox, lightbox_key, log_group, log_view, send_chord, set_composer_draft,
};

use super::leptos::{files, log_view as leptos_log, overlays as leptos};
use super::reference::prose;
use crate::class;
use crate::code::{El, snippet_in};
use crate::controls::{Demo, Select, Toggle, bind};
use crate::framework::{Framework, Island, use_framework};

/// A picture of `w` by `h` in a colour, drawn here: no file or network.
fn picture(w: u32, h: u32, hue: u32, label: &str) -> String {
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}' viewBox='0 0 {w} {h}'>\
         <rect width='100%' height='100%' fill='hsl({hue} 55% 45%)'/>\
         <circle cx='{}' cy='{}' r='{}' fill='hsl({hue} 70% 70%)'/>\
         <text x='50%' y='92%' font-family='sans-serif' font-size='{}' fill='white' text-anchor='middle'>{label} {w}×{h}</text></svg>",
        w / 2,
        h / 2,
        w.min(h) / 4,
        (w.min(h) / 12).max(12),
    );
    format!(
        "data:image/svg+xml,{}",
        svg.replace('#', "%23")
            .replace(' ', "%20")
            .replace('<', "%3C")
            .replace('>', "%3E")
            .replace('\'', "%27")
    )
}

/// A picture as either framework's lightbox takes it.
#[derive(Clone, PartialEq)]
pub struct Shot {
    pub src: String,
    pub alt: String,
    pub caption: Option<String>,
    pub href: Option<String>,
}

fn shots(captions: bool, originals: bool) -> Vec<Shot> {
    [
        (1600, 900, 210, "Board"),
        (900, 1400, 30, "Phone"),
        (1200, 1200, 140, "Square"),
        (2400, 600, 280, "Wide"),
    ]
    .into_iter()
    .map(|(w, h, hue, name)| {
        let src = picture(w, h, hue, name);
        Shot {
            alt: format!("{name} screenshot"),
            caption: captions.then(|| {
                format!("{name}: {w} by {h}, a caption under the image that may run to two lines")
            }),
            href: originals.then(|| src.clone()),
            src,
        }
    })
    .collect()
}

fn item(shot: Shot) -> LightboxItem {
    let mut item = LightboxItem::new(shot.src, shot.alt);
    if let Some(caption) = shot.caption {
        item = item.caption(caption);
    }
    if let Some(href) = shot.href {
        item = item.href(href);
    }
    item
}

#[function_component]
pub fn LightboxPage() -> Html {
    let framework = use_framework();
    let captions = use_state(|| true);
    let originals = use_state(|| false);
    let index = use_state(|| None::<usize>);
    let shots = shots(*captions, *originals);

    let controls = html! {
        <>
            <Toggle label="caption" value={*captions} on_change={bind(&captions)} />
            <Toggle label="href" value={*originals} on_change={bind(&originals)} />
        </>
    };
    let code = snippet_in(
        framework,
        &["let items = vec![LightboxItem::new(src, \"Board screenshot\").caption(\"Board\"), ..];".into()],
        El::new("Lightbox")
            .expr("items", "items")
            .expr("index", "shown")
            .expr("on_index", "show")
            .expr("on_dismiss", "close"),
    );
    let on_index = {
        let index = index.clone();
        Callback::from(move |i: usize| index.set(Some(i)))
    };
    let on_dismiss = {
        let index = index.clone();
        Callback::from(move |()| index.set(None))
    };
    let keys = format!(
        "lightbox(zoomed) → \"{}\" · ArrowRight → {:?}",
        lightbox(true).to_string(),
        lightbox_key("ArrowRight", false).map(|k| k == LightboxKey::Next),
    );

    let shown = match framework {
        Framework::Yew023 => {
            let items: Vec<_> = shots.iter().cloned().map(item).collect();
            html! { <Lightbox {items} index={*index} {on_index} {on_dismiss} /> }
        }
        Framework::Leptos08 => html! {
            <Island<(Vec<Shot>, Option<usize>), Option<usize>> state={(shots.clone(), *index)}
                on_event={bind(&index)} view={leptos::lightbox as fn(_, _) -> _} />
        },
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Lightbox` to inspect a gallery of images full-screen over a scrim. \
                   Pass `items` (`Vec<LightboxItem>`, built with `LightboxItem::new(src, alt)` \
                   and optional `.caption(...)` and `.href(...)` for opening the original in a \
                   new tab), `index` (`Option<usize>`—`None` keeps the lightbox closed), \
                   `on_index` to change the active image, and `on_dismiss` to dismiss it. Users \
                   can step with Left/Right arrows or horizontal swipes, zoom \
                   through 1×, 1.5×, 2×, 3× and 4× with `+`, `-`, or double-click, reset with `0`, pan \
                   zoomed images by scrolling, and press Escape or click the backdrop to close \
                   while focus returns to the trigger. Click any thumbnail below to try it, and \
                   copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <div class={class::THUMBS}>
                    { for shots.iter().enumerate().map(|(i, item)| {
                        let index = index.clone();
                        html! {
                            <button type="button" class={class::THUMB} aria-label={format!("Open {}", item.alt)}
                                onclick={Callback::from(move |_| index.set(Some(i)))}>
                                <Image src={item.src.clone()} alt={item.alt.clone()} ratio={Ratio::Square} />
                            </button>
                        }
                    }) }
                </div>
                <code class={class::CLASS_CALL}>{ keys }</code>
                <span class={class::CONTROL_LABEL}>
                    { "Click any thumbnail to open the lightbox. Use the arrow keys or swipe to move between images, press + or - (or double-click) to zoom, press 0 to fit the image to the screen, scroll to pan while zoomed, and press Escape to close." }
                </span>
            </Demo>
            { shown }
        </Stack>
    }
}

/// What the page's controls set of a log: the rows shown, by their first and
/// last, and whether some are groups.
#[derive(Clone, PartialEq)]
pub struct LogShown {
    pub first: usize,
    pub last: usize,
    pub grouped: bool,
}

pub const TOOLS: [&str; 4] = [
    "read src/lib.rs",
    "grep use_shortcut",
    "cargo test",
    "edit README.md",
];

#[function_component]
pub fn LogViewPage() -> Html {
    let framework = use_framework();
    let rows = use_state(|| 12usize);
    // The oldest row still shown: dropping the oldest moves the rows above
    // the reader, which the view keeps in place by their keys.
    let first = use_state(|| 1usize);
    let grouped = use_state(|| true);
    let following = use_state(|| true);

    let add = |n: usize| {
        let rows = rows.clone();
        Callback::from(move |_: MouseEvent| rows.set(*rows + n))
    };
    let drop_oldest = {
        let (first, rows) = (first.clone(), rows.clone());
        Callback::from(move |_: MouseEvent| first.set((*first + 5).min(*rows)))
    };
    let controls = html! {
        <>
            <Toggle label="Grouped" value={*grouped} on_change={bind(&grouped)} />
            <Button onclick={add(1)}>{ "Add a row" }</Button>
            <Button onclick={add(10)}>{ "Add 10" }</Button>
            <Button onclick={drop_oldest}>{ "Drop 5 oldest" }</Button>
        </>
    };
    let yew = framework == Framework::Yew023;
    let code = snippet_in(
        framework,
        &[],
        El::new("LogView")
            .expr(
                "count",
                if yew {
                    "rows.len()"
                } else {
                    "move || rows.read().len()"
                },
            )
            .text("label", "Transcript")
            .expr("on_follow", "set_following")
            .child(if yew {
                El::new("LogRow")
                    .expr("key", "row.id")
                    .expr("row", "row.id")
                    .line("{ row.view() }")
            } else {
                El::new("For")
                    .expr("each", "move || rows.get()")
                    .expr("key", "|row| row.id.clone()")
                    .expr("let", "row")
                    .child(
                        El::new("LogRow")
                            .expr("row", "row.id.clone()")
                            .line("{row.view()}"),
                    )
            })
            .child(if yew {
                El::new("LogGroup")
                    .expr("summary", "html! { \"4 tool calls\" }")
                    .expr("count", "Some(4)")
                    .line("{ for calls.iter().map(row) }")
            } else {
                El::new("LogGroup")
                    .expr("summary", "|| \"4 tool calls\"")
                    .expr("count", "4")
                    .line("{calls.iter().map(row).collect_view()}")
            }),
    );
    let on_follow = {
        let following = following.clone();
        Callback::from(move |on: bool| following.set(on))
    };
    let row = |n: usize| {
        html! {
            <LogRow key={n} row={n.to_string()}>
                <p class={class::LOG_ROW}>{ format!("{n}. A message in the log, as the app renders it.") }</p>
            </LogRow>
        }
    };

    let log = match framework {
        Framework::Yew023 => html! {
            <LogView count={*rows} label="Transcript" {on_follow}>
                { for (*first..=*rows).map(|n| {
                    if *grouped && n % 5 == 0 {
                        html! {
                            <LogRow key={n} row={n.to_string()}>
                            <LogGroup summary={html! { format!("{} tool calls", TOOLS.len()) }} count={Some(TOOLS.len())}>
                                { for TOOLS.iter().map(|t| html! { <p class={class::LOG_ROW}>{ *t }</p> }) }
                            </LogGroup>
                            </LogRow>
                        }
                    } else {
                        row(n)
                    }
                }) }
            </LogView>
        },
        Framework::Leptos08 => {
            let state = LogShown {
                first: *first,
                last: *rows,
                grouped: *grouped,
            };
            html! {
                <Island<LogShown, bool> {state} on_event={on_follow}
                    view={leptos_log::log_view as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `LogView` (`role=\"log\"`) to render append-only streams, chat \
                   transcripts, or build logs inside a fixed-height container. Pass the current \
                   row `count` so rows arriving while the user has scrolled away are counted on \
                   the floating Jump to latest button, `label` for the accessible name, optional \
                   `on_follow` to observe follow state, `jump_label` to customise the button \
                   text, and `live=true` only if screen readers should announce every new row \
                   (`aria-live=\"polite\"`). It follows the end until the reader scrolls up, \
                   however little, and takes it back when they scroll to the end or press the \
                   button. Wrap each row in `LogRow` with a stable `row` key (or put a \
                   `data-log-row` attribute on it) so that, while the user reads above the end, \
                   rows added, removed, or folded above them do not move what they read. Wrap noisy runs of rows in `LogGroup` with a \
                   `summary`, optional `count`, and either uncontrolled (`default_open`) or \
                   controlled (`open` and `on_toggle`) expansion. Try adding rows and scrolling \
                   up below, then copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <div class={class::LOG_BOX}>{ log }</div>
                <span class={class::CONTROL_LABEL}>
                    { format!(
                        "{} rows ({}). Scroll up and add rows to pause auto-follow and see the unread counter, drop the oldest to see the rows in view stay put, then click Jump to latest to return.",
                        *rows + 1 - *first,
                        if *following { "following" } else { "paused" },
                    ) }
                </span>
                <code class={class::CLASS_CALL}>
                    { format!(
                        "log_view(true) → \"{}\" · log_group(true) → \"{}\"",
                        log_view(true).to_string(),
                        log_group(true).to_string(),
                    ) }
                </code>
            </Demo>
        </Stack>
    }
}

/// What the page's controls set of a composer.
#[derive(Clone, PartialEq)]
pub struct ComposerShown {
    pub key: &'static str,
    pub enter_sends: bool,
    pub attachments: bool,
    pub busy: bool,
    pub icon: bool,
    pub icon_only: bool,
    pub attached: bool,
    pub hint: bool,
    pub value: Option<String>,
}

/// What a composer told: the text and how many files it sent, or an edit.
pub enum ComposerTold {
    Sent(String, usize),
    Input(String),
}

const KEYS: &[(&str, &str)] = &[("Session A", "session-a"), ("Session B", "session-b")];

#[function_component]
pub fn ComposerPage() -> Html {
    let framework = use_framework();
    // Each framework's crate keeps drafts of its own.
    type Get = fn(&str) -> Option<String>;
    let (draft, set_draft): (Get, fn(&str, &str)) = match framework {
        Framework::Yew023 => (composer_draft, set_composer_draft),
        Framework::Leptos08 => (
            sockel_leptos08::composer_draft,
            sockel_leptos08::set_composer_draft,
        ),
    };
    let key = use_state(|| "session-a");
    let enter_sends = use_state(|| true);
    let attachments = use_state(|| true);
    let busy = use_state(|| false);
    let icon = use_state(|| true);
    let icon_only = use_state(|| false);
    let attached = use_state(|| false);
    let hint = use_state(|| false);
    let sent = use_state(Vec::<String>::new);
    let controlled = use_state(|| false);
    let value = use_state(String::new);

    let controls = html! {
        <>
            <Select<&'static str> label="draft_key" options={KEYS} value={*key} on_change={bind(&key)} />
            <Toggle label="enter_sends" value={*enter_sends} on_change={bind(&enter_sends)} />
            <Toggle label="attachments" value={*attachments} on_change={bind(&attachments)} />
            <Toggle label="busy" value={*busy} on_change={bind(&busy)} />
            <Toggle label="send_icon" value={*icon} on_change={bind(&icon)} />
            <Toggle label="send_icon_only" value={*icon_only} on_change={bind(&icon_only)} />
            <Toggle label="send_attached" value={*attached} on_change={bind(&attached)} />
            <Toggle label="send_hint" value={*hint} on_change={bind(&hint)} />
            <Toggle label="value (controlled)" value={*controlled} on_change={bind(&controlled)} />
        </>
    };
    let code = snippet_in(
        framework,
        &[],
        El::new("Composer")
            .expr(
                "draft_key",
                match framework {
                    Framework::Yew023 => "Some(session.id.clone())",
                    Framework::Leptos08 => "session.id",
                },
            )
            .text("placeholder", "Message the team")
            .flag("attachments", *attachments)
            .expr_if(!*enter_sends, "enter_sends", "false")
            .expr_if(
                *icon,
                "send_icon",
                match framework {
                    Framework::Yew023 => "Some(html! { <Icon glyph={Glyph::ChevronUp} /> })",
                    Framework::Leptos08 => "Some(chevron)",
                },
            )
            .flag("send_icon_only", *icon_only)
            .flag("send_attached", *attached)
            .flag("send_hint", *hint)
            .flag("busy", *busy)
            .expr_if(
                *controlled,
                "value",
                match framework {
                    Framework::Yew023 => "Some(text.clone().into())",
                    Framework::Leptos08 => "text",
                },
            )
            .expr_if(*controlled, "on_input", "set_text")
            .text("send_tip", "Send (Enter; Shift+Enter starts a new line)")
            .expr("on_send", "send"),
    );
    let on_send = {
        let (sent, value) = (sent.clone(), value.clone());
        Callback::from(move |(text, files): (String, usize)| {
            let mut all = (*sent).clone();
            all.push(format!("{text:?} with {files} files"));
            sent.set(all);
            // Controlled: the app clears the text once the send is confirmed.
            value.set(String::new());
        })
    };
    let on_input = {
        let value = value.clone();
        Callback::from(move |text: String| value.set(text))
    };
    let other = if *key == "session-a" {
        "session-b"
    } else {
        "session-a"
    };
    let kept = draft(other).unwrap_or_default();
    // Seeds the other session's draft once, so switching shows one kept.
    if draft("session-b").is_none() && sent.is_empty() {
        set_draft("session-b", "A draft kept for session B");
    }
    let rule = format!(
        "send_chord({}) = {:?}; composed(\"\\nhi\\n\") = {:?}; composer(busy) → \"{}\"",
        *enter_sends,
        send_chord(*enter_sends),
        composed("\nhi\n"),
        composer(true).to_string(),
    );

    let message = match framework {
        Framework::Yew023 => {
            let on_send = on_send.reform(|m: ComposerMessage| (m.text, m.files.len()));
            html! {
                    <Composer draft_key={AttrValue::from(*key)} placeholder="Message the team"
                        attachments={*attachments} enter_sends={*enter_sends} busy={*busy}
                        send_icon={icon.then(|| html! { <Icon glyph={Glyph::ChevronUp} /> })}
                        send_icon_only={*icon_only} send_attached={*attached} send_hint={*hint}
                        value={controlled.then(|| AttrValue::from((*value).clone()))} {on_input}
                        send_tip="Send (Enter; Shift+Enter starts a new line)"
                        field_testid="composer-field" send_testid="composer-send"
                        {on_send} />
            }
        }
        Framework::Leptos08 => {
            let state = ComposerShown {
                key: *key,
                enter_sends: *enter_sends,
                attachments: *attachments,
                busy: *busy,
                icon: *icon,
                icon_only: *icon_only,
                attached: *attached,
                hint: *hint,
                value: controlled.then(|| (*value).clone()),
            };
            let on_event = Callback::from(move |told: ComposerTold| match told {
                ComposerTold::Sent(text, files) => on_send.emit((text, files)),
                ComposerTold::Input(text) => on_input.emit(text),
            });
            html! {
                <Island<ComposerShown, ComposerTold> {state} {on_event}
                    view={files::composer as fn(_, _) -> _} />
            }
        }
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Use `Composer` at the bottom of a chat, comment thread, or prompt view \
                   for an auto-growing message box with keyboard sending, file attachments, and \
                   draft persistence. Pass `on_send` to receive a `ComposerMessage` containing \
                   the trimmed text and attached files; by default `enter_sends` is true (Enter \
                   sends, Shift+Enter or Alt+Enter inserts a newline), or set `enter_sends={false}` \
                   to send with Ctrl+Enter or Cmd+Enter instead. Set `draft_key` to preserve \
                   unsent drafts across unmounts (readable with `composer_draft` and \
                   `set_composer_draft`), or pass `value` and `on_input` for controlled mode so \
                   your app clears the text only after a send succeeds. Enable `attachments` \
                   (with optional `accept`, `max_size`, and `on_refused`) to support attaching, \
                   pasting, or dropping files, and customise the send button with `send_icon`, \
                   `send_icon_only`, `send_attached`, `send_tip`, `actions`, and `busy`; `send_hint` \
                   shows the chord that sends under it. Try the \
                   controls below and copy the generated Yew markup from the Code panel.") }
            </p>
            <Demo {controls} {code}>
                <Stack>
                    <ul class={class::SAMPLE}>
                        { for sent.iter().map(|s| html! { <li>{ s.clone() }</li> }) }
                    </ul>
                    { message }
                    <span class={class::CONTROL_LABEL}>
                        { format!("Saved draft for the other session: {kept:?}. Drop or paste a file, or click Attach. {rule}") }
                    </span>
                </Stack>
            </Demo>
        </Stack>
    }
}
