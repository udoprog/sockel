use yew::prelude::*;

use sockel_yew023::{
    Button, Chip, Cluster, Gap, LinkTabs, NavItem, NavList, Navigate, NavigateRequest, Stack,
    TabItem, plain_click, use_navigate,
};

use super::reference::prose;
use crate::class;
use crate::code::{El, snippet};
use crate::controls::{Demo, Toggle, bind};

/// The demo's routes, as links: a query on this page's address, so a link
/// the router does not take loads this page again with it.
const ROUTES: [(&str, &str); 3] = [("a", "Inbox"), ("b", "Drafts"), ("c", "Sent")];

fn href(route: &str) -> String {
    format!("?route={route}#navigate")
}

/// The route an address's query names, `a` when none.
fn route_of(href: &str) -> String {
    href.split_once("route=")
        .map(|(_, rest)| rest.split(['&', '#']).next().unwrap_or_default())
        .filter(|route| !route.is_empty())
        .unwrap_or("a")
        .to_owned()
}

/// The page's own query, which a link loaded without the router sets.
#[cfg(target_arch = "wasm32")]
fn loaded_route() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .map_or_else(|| "a".to_owned(), |search| route_of(&search))
}

#[cfg(not(target_arch = "wasm32"))]
fn loaded_route() -> String {
    "a".to_owned()
}

#[derive(Properties, PartialEq)]
struct LinksProps {
    route: String,
}

/// The links, each a sockel component with an `href`, plus an app's own
/// anchor following the router with `use_navigate`.
#[function_component]
fn Links(props: &LinksProps) -> Html {
    let navigate = use_navigate();
    let tabs: Vec<TabItem> = ROUTES
        .iter()
        .map(|(route, label)| TabItem::new(*route, *label).href(href(route)))
        .collect();
    let items: Vec<NavItem> = ROUTES
        .iter()
        .map(|(route, label)| NavItem::new(*route, *label).href(href(route)))
        .collect();
    let value = Some(AttrValue::from(props.route.clone()));
    let own_href = AttrValue::from(href("a"));
    let own = {
        let to = own_href.clone();
        Callback::from(move |e: MouseEvent| {
            if let Some(navigate) = &navigate {
                navigate.follow(&to, &e);
            }
        })
    };

    html! {
        <Stack>
            <LinkTabs tabs={tabs} value={value.clone()} label="Mailbox" />
            <Cluster>
                <Button href={href("b")}>{ "Drafts" }</Button>
                <Chip href={href("c")}>{ "Sent" }</Chip>
                <a href={own_href} onclick={own}>{ "Inbox (own anchor)" }</a>
            </Cluster>
            <NavList items={items} {value} label="Folders" />
        </Stack>
    }
}

#[function_component]
pub fn NavigatePage() -> Html {
    let router = use_state(|| true);
    let route = use_state(loaded_route);
    let last = use_state(|| None::<(String, bool)>);

    let controls = html! {
        <Toggle label="router" value={*router} on_change={bind(&router)} />
    };

    let navigate = {
        let (route, last) = (route.clone(), last.clone());
        use_memo((), move |()| {
            Navigate::new(move |request: NavigateRequest| {
                route.set(route_of(&request.href));
                last.set(Some((
                    request.href.to_string(),
                    plain_click(&request.event),
                )));
            })
        })
    };

    let code = snippet(
        &[
            "let navigate = use_memo((), |()| {".to_owned(),
            "    Navigate::new(|request: NavigateRequest| {".to_owned(),
            "        // Push `request.href` onto the history and show its route.".to_owned(),
            "    })".to_owned(),
            "});".to_owned(),
        ],
        El::new("ContextProvider<Navigate>")
            .expr("context", "(*navigate).clone()")
            .line("<App />"),
    );

    let links = html! { <Links route={(*route).clone()} /> };
    let status = match &*last {
        Some((href, _)) => format!("Navigated in the app to {href}"),
        None => "No navigation in the app yet".to_owned(),
    };

    html! {
        <Stack gap={Gap::Loose}>
            <p class={class::PROSE}>
                { prose("Provide a `Navigate` once at the root of an app with client-side routing, \
                   and a plain click on the `href` of a `Button`, `Chip`, `MenuItem`, `LinkTabs` \
                   tab, `NavList` entry or `BottomNav` section calls it instead of loading the page: \
                   the primary button with no modifier key, to the same origin, in the same tab and \
                   not a download. Other clicks, and links to a fragment (`#…`) only, stay the \
                   browser's, and so does a click a component's own `onclick` prevents. Without the \
                   context nothing changes. For the app's own anchors, `use_navigate` gives the \
                   router and `Navigate::follow` takes the click; `plain_click` tells whether a \
                   click is one to take. Turn the router off below and the links load the page.") }
            </p>
            <Demo {controls} {code}>
                <span class={class::CONTROL_LABEL} data-testid="navigate-status">{ status }</span>
                if *router {
                    <ContextProvider<Navigate> context={(*navigate).clone()}>
                        { links }
                    </ContextProvider<Navigate>>
                } else {
                    { links }
                }
            </Demo>
        </Stack>
    }
}

#[cfg(test)]
mod tests {
    use super::route_of;

    #[test]
    fn a_route_is_read_from_the_query() {
        assert_eq!(route_of("?route=b#navigate"), "b");
        assert_eq!(route_of("?route=c"), "c");
        assert_eq!(route_of(""), "a");
        assert_eq!(route_of("?route=#navigate"), "a");
    }
}
