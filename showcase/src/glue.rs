//! The showcase's own glue to phrasebook and trug-manual. Their sockel features
//! implement the traits of the sockel-core on crates.io, which are not those of
//! the one in this repository that the showcase builds against.

use phrasebook::{Catalog, Phrases, Source, lang};
use send_wrapper::SendWrapper;
use sockel_yew023::l10n::{Message, Text, Translate, Translator, ValueKind};
use sockel_yew023::{ManualGroup, ManualItem, ManualNavigation, ManualPage, ManualSource};
use yew::prelude::*;

macro_rules! source {
    ($n:literal) => {
        Source::new(
            lang!(sockel_yew023::l10n::SOURCES[$n].lang()),
            sockel_yew023::l10n::SOURCES[$n].ftl(),
        )
    };
}

const SOURCES: &[Source] = &[source!(0), source!(1)];

/// sockel's catalogs, for the phrasebook.
pub static CATALOG: Catalog =
    Catalog::new("sockel", SOURCES).with_prefix(sockel_yew023::l10n::PREFIX);

/// The app's phrases, as sockel's translator. phrasebook's `Phrases` belongs
/// to one thread, and the page has no other.
struct Words {
    phrases: SendWrapper<Phrases>,
}

impl PartialEq for Words {
    fn eq(&self, other: &Self) -> bool {
        *self.phrases == *other.phrases
    }
}

impl Translate for Words {
    fn translate(&self, message: &Message<'_>) -> Option<Text> {
        if message.args().is_empty() {
            let text = self.phrases.try_text(message.id());
            return text.map(|text| Text::from(String::from(&*text)));
        }
        let mut out = phrasebook::Args::new();
        for (name, value) in message.args().iter() {
            match value.kind() {
                ValueKind::Str(text) => out.set(name, text),
                ValueKind::Int(n) => out.set(name, n),
                ValueKind::Float(n) => out.set(name, n),
                _ => out.set(name, value.to_string()),
            };
        }
        self.phrases.try_msg(message.id(), &out).map(Text::from)
    }
}

#[derive(Properties, PartialEq)]
pub struct ProvideProps {
    pub children: Html,
}

/// Provides the `Phrases` in context to sockel's components.
#[function_component]
pub fn Provide(props: &ProvideProps) -> Html {
    let Some(phrases) = use_context::<Phrases>() else {
        return props.children.clone();
    };
    let translator = Translator::new(Words {
        phrases: SendWrapper::new(phrases),
    });
    html! {
        <ContextProvider<Translator> context={translator}>
            { props.children.clone() }
        </ContextProvider<Translator>>
    }
}

/// A trug-manual manual, as sockel reads one.
pub struct Manual(pub trug_manual::Manual);

impl ManualSource for Manual {
    fn href(&self, route: &str) -> String {
        self.0.href(route)
    }

    fn page(&self, route: &str) -> Option<ManualPage<'_>> {
        let page = self.0.page(route)?;
        let view = ManualPage::new(&page.title, &page.html).with_heading(page.heading);
        Some(match &page.blob {
            Some(blob) => view.with_blob(blob),
            None => view,
        })
    }

    fn navigation(&self) -> ManualNavigation<'_> {
        self.0
            .navigation
            .iter()
            .map(|group| ManualGroup::new(&group.title).with_items(items(&group.items)))
            .collect()
    }
}

fn items(list: &[trug_manual::Item]) -> Vec<ManualItem<'_>> {
    list.iter()
        .map(|item| ManualItem::new(&item.route, &item.label).with_children(items(&item.children)))
        .collect()
}
