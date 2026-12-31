//! The showcase's own glue to phrasebook and trug-manual. Their sockel features
//! implement the traits of the sockel-core on crates.io, which are not those of
//! the one in this repository that the showcase builds against.

use std::rc::Rc;

use phrasebook::{Catalog, Phrases, Source, lang};
use sockel_yew023::l10n::{Args, Translate, Translator, Value};
use sockel_yew023::{ManualGroup, ManualItem, ManualPage, ManualSource};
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

/// The app's phrases, as sockel's translator.
#[derive(PartialEq)]
struct Words(Phrases);

impl Translate for Words {
    fn message(&self, id: &str, args: &Args<'_>) -> Option<String> {
        let mut out = phrasebook::Args::new();
        for (name, value) in args.iter() {
            match value {
                Value::Str(text) => out.set(name, &**text),
                Value::Int(n) => out.set(name, *n),
                Value::Float(n) => out.set(name, *n),
                _ => out.set(name, value.to_string()),
            };
        }
        self.0.try_msg(id, &out)
    }

    fn text(&self, id: &str) -> Option<Rc<str>> {
        self.0.try_text(id)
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
    html! {
        <ContextProvider<Translator> context={Translator::new(Words(phrases))}>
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
        let view = ManualPage::new(&page.title, &page.html).heading(page.heading);
        Some(match &page.blob {
            Some(blob) => view.blob(blob),
            None => view,
        })
    }

    fn navigation(&self) -> Vec<ManualGroup<'_>> {
        self.0
            .navigation
            .iter()
            .map(|group| ManualGroup::new(&group.title, items(&group.items)))
            .collect()
    }
}

fn items(list: &[trug_manual::Item]) -> Vec<ManualItem<'_>> {
    list.iter()
        .map(|item| ManualItem::new(&item.route, &item.label).children(items(&item.children)))
        .collect()
}
