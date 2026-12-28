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
        if self.begins(locale, text) { &[] } else { self.named(locale, text) }
    }

    /// The ids whose name in `locale` is `text`, be it also the beginning of a longer name.
    pub fn named(&self, locale: &str, text: &str) -> &[String] {
        let ids = self.by_locale.get(locale).and_then(|names| names.get(&title_key(text)));
        ids.map_or(&[], Vec::as_slice)
    }

    /// Whether a longer name in `locale` starts with `text` and goes on with another word.
    pub fn begins(&self, locale: &str, text: &str) -> bool {
        let Some(names) = self.by_locale.get(locale) else { return false };
        let key = title_key(text);
        let after = (Bound::Excluded(key.as_str()), Bound::Unbounded);
        names
            .range::<str, _>(after)
            .map_while(|(name, _)| name.strip_prefix(key.as_str()))
            .any(|rest| rest.starts_with(' ') || unspaced(&key, rest))
    }
}

/// Whether `after` follows `before` without a space: one of the two is Chinese there.
fn unspaced(before: &str, after: &str) -> bool {
    let chinese = |c: Option<char>| c.is_some_and(|c| matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}'));
    chinese(before.chars().next_back()) || chinese(after.chars().next())
}

/// Lowercase letters and digits, every other run of characters one space, or none next to a
/// Chinese character: OCR puts spaces between those. Accents are kept: a read that lost one is
/// the backend's to match.
fn title_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    for word in text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()) {
        if !key.is_empty() && !unspaced(&key, word) {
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

    #[test]
    fn a_chinese_title_resolves_with_the_spaces_ocr_puts_in_it_unless_a_longer_one_begins_with_it() {
        let titles =
            index(&[("chaos", "质变：混沌"), ("dawn", "升级：花晓之剑"), ("dash", "冲刺"), ("dash_ii", "冲刺大师")]);
        assert_eq!(titles.exact("pt_br", "质 变 : 混 沌"), ["chaos"]);
        assert_eq!(titles.exact("pt_br", "升级 花晓 之剑"), ["dawn"]);
        assert!(titles.exact("pt_br", "冲 刺").is_empty(), "the rest may be missing");
    }
}
