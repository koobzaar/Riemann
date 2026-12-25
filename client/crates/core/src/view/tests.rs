//! What the overlay says in each situation.

mod arena;
mod damaged;
mod moments;
mod offer;
mod panel;
mod rounds;
mod stage;
mod worth;

use std::collections::BTreeMap;

use super::*;

const LANGUAGES: [&str; 3] = ["en_us", "pt_br", "zh_cn"];

fn every(locale: Locale) -> BTreeMap<&'static str, View> {
    let mayhem = moments::ALL.iter().map(|(name, moment)| (*name, moment.view(locale)));
    mayhem.chain(arena::ALL.iter().map(|(name, moment)| (*name, moment.view(locale)))).collect()
}

/// Every text a player would read in `view`, with where it is: all but the ids and the addresses.
fn texts(view: &View) -> Vec<(String, String)> {
    fn walk(at: &str, value: &serde_json::Value, found: &mut Vec<(String, String)>) {
        match value {
            serde_json::Value::String(text) => found.push((at.to_owned(), text.clone())),
            serde_json::Value::Array(values) => {
                for (index, value) in values.iter().enumerate() {
                    walk(&format!("{at}/{index}"), value, found);
                }
            }
            serde_json::Value::Object(fields) => {
                let codes = [
                    "id", "ids", "icon", "item", "kind", "layout", "mark", "mode", "place", "shape", "state",
                    "tag_tone", "tone",
                ];
                for (name, value) in fields.iter().filter(|(name, _)| !codes.contains(&name.as_str())) {
                    walk(&format!("{at}/{name}"), value, found);
                }
            }
            serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {}
        }
    }
    let mut found = Vec::new();
    walk("", &serde_json::to_value(view).expect("serializable"), &mut found);
    found
}

#[test]
fn a_client_of_any_shape_gets_a_stage_of_at_least_1920_by_1080() {
    let stage = |width: u32, height: u32| {
        let end = DesignPoint::of(width.cast_signed(), height.cast_signed(), Size::new(width, height));
        (end.x.round(), end.y.round())
    };
    assert_eq!(stage(2560, 1440), (1920.0, 1080.0));
    assert_eq!(stage(3440, 1440), (2580.0, 1080.0), "wider, and no lower: the panel fits");
    assert_eq!(stage(1024, 768), (1920.0, 1440.0));
}

#[test]
fn every_text_is_written_in_every_language() {
    let key = |text: &str| text.contains('.') && text.chars().all(|c| c.is_ascii_lowercase() || ".0_".contains(c));
    for language in LANGUAGES {
        for (name, view) in every(Locale::get(language)) {
            for (at, text) in texts(&view) {
                assert!(!key(&text) && !text.contains(['{', '}']), "{language} {name}{at}: {text}");
                assert!(!text.contains("  ") && !text.contains(".."), "{language} {name}{at}: {text}");
            }
        }
    }
}

/// The page's tests, its gallery and the pictures of the README draw these views: the file kept, in
/// English, must hold what the core says. `RIEMANN_SITUATIONS=write` writes it again, and the
/// other languages beside it.
#[test]
fn the_page_is_tested_with_what_the_core_draws() {
    let file = |language: &str| {
        format!("{}/../../app/ui/src/overlay/fixtures/situations/{language}.json", env!("CARGO_MANIFEST_DIR"))
    };
    if std::env::var_os("RIEMANN_SITUATIONS").is_some() {
        for language in LANGUAGES {
            let line = |(name, view): (&str, View)| {
                format!("\"{name}\": {}", serde_json::to_string(&view).expect("serializable"))
            };
            let lines: Vec<String> = every(Locale::get(language)).into_iter().map(line).collect();
            std::fs::write(file(language), format!("{{\n{}\n}}\n", lines.join(",\n"))).expect("the page's folder");
        }
    }
    let kept: BTreeMap<String, serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(file("en_us")).expect("the page's situations")).expect("JSON");
    let now = every(Locale::get("en_us"));
    assert_eq!(kept.keys().map(String::as_str).collect::<Vec<_>>(), now.keys().copied().collect::<Vec<_>>());
    for (name, view) in now {
        let view = serde_json::to_value(view).expect("serializable");
        assert!(kept[name] == view, "{name} changed: run this test with RIEMANN_SITUATIONS=write and look at the page");
    }
}
