//! `brands/`: other brands' logos, each brand a folder shipped as a named
//! trug-icons set, holding its README and the owner's SVGs and nothing else.

mod support;

use std::collections::BTreeMap;
use std::path::Path;

use support::{ROOT, icon_sets, package_include};

/// Each brand folder and the names of the files in it.
fn brands() -> BTreeMap<String, Vec<String>> {
    let names = |dir: &Path| {
        let mut names = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                assert!(
                    entry.file_type().unwrap().is_file(),
                    "{}: only files belong in a brand folder",
                    entry.path().display()
                );
                entry.file_name().into_string().unwrap()
            })
            .collect::<Vec<_>>();
        names.sort();
        names
    };
    std::fs::read_dir(Path::new(ROOT).join("brands"))
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().unwrap().is_dir())
        .map(|entry| {
            let brand = entry.file_name().into_string().unwrap();
            (brand, names(&entry.path()))
        })
        .collect()
}

fn readme(brand: &str) -> String {
    std::fs::read_to_string(Path::new(ROOT).join("brands").join(brand).join("README.md")).unwrap()
}

#[test]
fn there_are_brands() {
    assert!(brands().contains_key("github"), "{:?}", brands());
}

#[test]
fn each_brand_has_a_readme_and_only_svgs_beside_it() {
    for (brand, files) in brands() {
        assert!(
            files.iter().any(|file| file == "README.md"),
            "brands/{brand} has no README.md naming its owner and guidelines"
        );
        let others = files
            .iter()
            .filter(|file| *file != "README.md" && !file.ends_with(".svg"))
            .collect::<Vec<_>>();
        assert!(
            others.is_empty(),
            "brands/{brand} holds files that are not the owner's SVGs: {others:?}"
        );
    }
}

#[test]
fn each_svg_is_one_the_brand_readme_lists() {
    for (brand, files) in brands() {
        let readme = readme(&brand);
        for svg in files.iter().filter(|file| file.ends_with(".svg")) {
            assert!(
                readme.contains(&format!("`{svg}`")),
                "brands/{brand}/{svg} is not listed in its README"
            );
        }
    }
}

#[test]
fn each_brand_is_a_named_icon_set_the_package_ships() {
    let expected = brands()
        .into_keys()
        .map(|brand| (brand.clone(), format!("brands/{brand}")))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(icon_sets(), expected);
    assert!(
        package_include().iter().any(|path| path == "/brands"),
        "{:?}",
        package_include()
    );
}

#[test]
fn the_brands_readme_lists_each_brand() {
    let readme = std::fs::read_to_string(Path::new(ROOT).join("brands/README.md")).unwrap();
    for brand in brands().into_keys() {
        assert!(
            readme.contains(&format!("]({brand}/)")),
            "brands/README.md has no row for {brand}"
        );
    }
}
