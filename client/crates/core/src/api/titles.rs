//! Card titles resolved from the catalog alone: OCR usually reads a title exactly, and such a
//! read needs no round trip to the backend. Anything else is the backend's fuzzy match.

use std::{
    collections::{BTreeMap, HashMap},
    ops::Bound,
};

use super::LocalizedNames;

/// The catalog names of one kind, by locale, keyed as `title_key` writes them.
#[derive(Debug, Clone, Default)]
pub struct TitleIndex {
    by_locale: HashMap<String, BTreeMap<String, Vec<String>>>,
}

impl TitleIndex {
    pub fn new(names: &LocalizedNames) -> Self {
        let mut by_locale: HashMap<String, BTreeMap<String, Vec<String>>> = HashMap::new();
        for (id, localized) in names {
            for (locale, name) in localized {
                let key = title_key(name);
                if key.is_empty() {
                    continue;
                }
                let ids = by_locale.entry(locale.clone()).or_default().entry(key).or_default();
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
        }
        Self { by_locale }
    }

    /// The ids whose name in `locale` is exactly `text`. None when a longer name starts with
    /// it: a two-line title whose second line was not read.
    pub fn exact(&self, locale: &str, text: &str) -> &[String] {
        let Some(names) = self.by_locale.get(locale) else { return &[] };
        let key = title_key(text);
        let mut from = names.range::<str, _>((Bound::Included(key.as_str()), Bound::Unbounded));
        let Some(ids) = from.next().filter(|(name, _)| **name == key).map(|(_, ids)| ids) else { return &[] };
        // Keys hold only letters, digits and single spaces, and a space sorts before all of
        // them: a longer name that starts with this one is the next key.
        let longer = from
            .next()
            .is_some_and(|(name, _)| name.strip_prefix(key.as_str()).is_some_and(|rest| rest.starts_with(' ')));
        if longer { &[] } else { ids }
    }
}

/// Lowercase letters and digits, every other run of characters one space. Accents are kept:
/// a read that lost one is the backend's to match.
fn title_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    for word in text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()) {
        if !key.is_empty() {
            key.push(' ');
        }
        key.extend(word.chars().flat_map(char::to_lowercase));
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(names: &[(&str, &str)]) -> TitleIndex {
        let names = names
            .iter()
            .map(|(id, name)| ((*id).to_owned(), HashMap::from([("pt_br".to_owned(), (*name).to_owned())])))
            .collect();
        TitleIndex::new(&names)
    }

    #[test]
    fn an_exact_read_resolves_but_a_cut_or_shared_name_does_not() {
        let titles = index(&[
            ("ascension", "Ascensão"),
            ("ascension_ii", "Ascensão II"),
            ("soul_siphon", "Sifão de Almas"),
            ("twin_a", "Gêmeos"),
            ("twin_b", "Gêmeos"),
        ]);
        assert_eq!(titles.exact("pt_br", "  sifão  DE almas! "), ["soul_siphon"]);
        assert_eq!(titles.exact("pt_br", "Ascensão II"), ["ascension_ii"]);
        assert!(titles.exact("pt_br", "Ascensão").is_empty(), "the second line may be missing");
        assert_eq!(titles.exact("pt_br", "Gêmeos").len(), 2, "the caller needs one id");
        assert!(titles.exact("pt_br", "Sifao de Almas").is_empty(), "a lost accent is the backend's");
        assert!(titles.exact("en_us", "Sifão de Almas").is_empty(), "only the language read");
    }
}
