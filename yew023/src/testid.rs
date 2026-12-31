//! The attribute the components write their test ids to.
//!
//! `data-testid` unless the app builds with `SOCKEL_TEST_ID_ATTR` set (see the
//! crate docs). `html!` takes no attribute name from an expression, so a
//! component builds its element and [`with_testid`] adds the attribute to it
//! before it is returned, so the attribute is on the element when it mounts.

use std::rc::Rc;
use yew::virtual_dom::{AttributeOrProperty, VNode};
use yew::{AttrValue, Html};

pub(crate) use sockel_core::testid::ATTR;

/// `node` with the test id `id` on it, when it is one element and there is an
/// id. A node that is not one element is returned as it is.
pub(crate) fn with_testid(mut node: Html, id: Option<impl Into<AttrValue>>) -> Html {
    if let (Some(id), VNode::VTag(tag)) = (id, &mut node) {
        // The element was built by the caller just now, so it is not shared.
        if let Some(tag) = Rc::get_mut(tag) {
            // Yew drops a literal attribute (`role="a"`) of an element with
            // only literals when its attributes become a map, so they become
            // plain attributes first.
            for value in tag.attributes.get_mut_index_map().values_mut() {
                if let AttributeOrProperty::Static(literal) = *value {
                    *value = AttributeOrProperty::Attribute(AttrValue::Static(literal));
                }
            }
            tag.add_attribute(ATTR, id);
        } else {
            debug_assert!(false, "a test id on an element that is shared");
        }
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use yew::prelude::*;

    #[derive(Properties, PartialEq)]
    struct Props {
        id: Option<AttrValue>,
    }

    #[function_component]
    fn Probe(props: &Props) -> Html {
        with_testid(html! { <div role="a" /> }, props.id.clone())
    }

    fn render(id: Option<&str>) -> String {
        futures::executor::block_on(
            yew::LocalServerRenderer::<Probe>::with_props(Props {
                id: id.map(AttrValue::from),
            })
            .hydratable(false)
            .render(),
        )
    }

    #[test]
    fn an_element_gets_the_attribute() {
        // `data-testid` unless the build sets SOCKEL_TEST_ID_ATTR.
        assert_eq!(
            render(Some("x")),
            format!("<div role=\"a\" {ATTR}=\"x\"></div>")
        );
    }

    #[test]
    fn default_renders_data_testid() {
        if option_env!("SOCKEL_TEST_ID_ATTR").is_none() {
            assert!(render(Some("x")).contains("data-testid=\"x\""));
        }
    }

    #[test]
    fn no_id_writes_no_attribute() {
        assert_eq!(render(None), "<div role=\"a\"></div>");
    }
}
