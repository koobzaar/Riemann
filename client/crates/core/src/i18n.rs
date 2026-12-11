//! Languages: every user-facing string and number format, one JSON file per language in
//! `client/locales`. A missing key falls back to English, then to the key itself, so a
//! partial translation still renders.

use std::{collections::HashMap, fmt, sync::LazyLock};

use serde::Deserialize;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

const FALLBACK: &str = "en_us";
/// U+2212, the typographic minus the overlay has always shown.
pub const MINUS: char = '\u{2212}';

#[derive(Debug, Clone, Deserialize)]
pub struct Meta {
    /// The language's own name, for the language picker.
    pub name: String,
    /// The backend locale for names and title resolution (`en_us` or `pt_br`).
    pub backend: String,
    /// The Windows OCR language for card titles, as a BCP-47 tag (`en-US`, `pt-BR`); its
    /// language pack must be installed.
    pub ocr_language: String,
    pub decimal: char,
    pub group: char,
}

#[derive(Debug)]
struct Table {
    code: &'static str,
    meta: Meta,
    strings: HashMap<String, String>,
}

#[derive(Deserialize)]
struct File {
    #[serde(rename = "_meta")]
    meta: Meta,
    #[serde(flatten)]
    strings: HashMap<String, String>,
}

static TABLES: LazyLock<Vec<Table>> = LazyLock::new(|| {
    let tables: Vec<Table> = embedded::EMBEDDED
        .iter()
        .map(|(code, json)| {
            // build.rs validated the shape; a field of the wrong type is a build defect too.
            let file: File =
                serde_json::from_str(json).unwrap_or_else(|error| panic!("embedded locales/{code}.json: {error}"));
            Table { code, meta: file.meta, strings: file.strings }
        })
        .collect();
    assert!(tables.iter().any(|t| t.code == FALLBACK), "build.rs requires locales/{FALLBACK}.json");
    tables
});

#[derive(Clone, Copy)]
pub struct Locale {
    table: &'static Table,
    fallback: &'static Table,
}

impl fmt::Debug for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Locale").field(&self.table.code).finish()
    }
}

impl PartialEq for Locale {
    fn eq(&self, other: &Self) -> bool {
        self.table.code == other.table.code
    }
}

impl Eq for Locale {}

impl Default for Locale {
    fn default() -> Self {
        Self::get(FALLBACK)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// `+1.20` / `−1.20` / `0.00` (a value that rounds to zero has no sign).
    Always,
    /// `1.20` / `−1.20`.
    Negative,
}

impl Locale {
    pub fn get(code: &str) -> Self {
        let tables = &*TABLES;
        let find = |wanted: &str| tables.iter().find(|t| t.code == wanted);
        let Some(fallback) = find(FALLBACK) else { unreachable!("TABLES asserts the fallback locale on creation") };
        Self { table: find(code).unwrap_or(fallback), fallback }
    }

    /// The locale for the first of `languages` (BCP-47, most preferred first) that has one.
    /// English otherwise.
    pub fn matching<'a>(languages: impl IntoIterator<Item = &'a str>) -> Self {
        languages.into_iter().find_map(Self::for_language).unwrap_or_else(|| Self::get(FALLBACK))
    }

    /// The locale whose OCR language is `language` (BCP-47), else one of the same primary
    /// language; `None` when the client has neither.
    pub fn for_language(language: &str) -> Option<Self> {
        let primary = |tag: &str| tag.split('-').next().unwrap_or(tag).to_ascii_lowercase();
        let ocr = |t: &&Table| t.meta.ocr_language.eq_ignore_ascii_case(language);
        let same_primary = |t: &&Table| primary(&t.meta.ocr_language) == primary(language);
        TABLES.iter().find(ocr).or_else(|| TABLES.iter().find(same_primary)).map(|table| Self::get(table.code))
    }

    pub fn available() -> impl Iterator<Item = (&'static str, &'static str)> {
        TABLES.iter().map(|t| (t.code, t.meta.name.as_str()))
    }

    pub fn code(self) -> &'static str {
        self.table.code
    }

    pub fn meta(self) -> &'static Meta {
        &self.table.meta
    }

    pub fn backend(self) -> &'static str {
        &self.table.meta.backend
    }

    /// The string for `key` in this language, else in English.
    pub fn lookup(self, key: &str) -> Option<&'static str> {
        self.table.strings.get(key).or_else(|| self.fallback.strings.get(key)).map(String::as_str)
    }

    /// The string for `key`, without placeholders filled; the key itself when missing.
    pub fn t(self, key: &str) -> &str {
        self.lookup(key).unwrap_or(key)
    }

    /// The string for `key` with every `{name}` replaced by its argument.
    pub fn tf(self, key: &str, args: &[(&str, &str)]) -> String {
        self.lookup(key).map_or_else(|| key.to_owned(), |template| fill(template, args))
    }

    /// Every key with its text in this language (English where untranslated), for the UI.
    pub fn strings(self) -> HashMap<&'static str, &'static str> {
        let mut all: HashMap<&'static str, &'static str> =
            self.fallback.strings.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        all.extend(self.table.strings.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        all
    }

    pub fn number(self, value: f64, digits: usize, sign: Sign) -> String {
        if !value.is_finite() {
            return "—".to_owned();
        }
        let plain = format!("{:.digits$}", value.abs());
        let (integer, fraction) = plain.split_once('.').unwrap_or((&plain, ""));
        let mut text = String::with_capacity(plain.len() + plain.len() / 3 + 2);
        for (index, digit) in integer.chars().enumerate() {
            if index > 0 && (integer.len() - index) % 3 == 0 {
                text.push(self.table.meta.group);
            }
            text.push(digit);
        }
        if !fraction.is_empty() {
            text.push(self.table.meta.decimal);
            text.push_str(fraction);
        }
        if shows_zero(&plain) {
            return text;
        }
        match (value > 0.0, sign) {
            (true, Sign::Always) => format!("+{text}"),
            (true, Sign::Negative) => text,
            (false, _) => format!("{MINUS}{text}"),
        }
    }

    /// A win-rate delta in percentage points: `0.021` -> `+2,1 pp`.
    pub fn points(self, delta: f64) -> String {
        self.tf("flow.points", &[("value", &self.number(delta * 100.0, 1, Sign::Always))])
    }

    /// A games count: `1344.2` -> `1.344 jogos`.
    pub fn games(self, sample: f64) -> String {
        self.tf("flow.games", &[("count", &self.number(sample, 0, Sign::Negative))])
    }

    pub fn stats_line(self, delta: f64, sample: f64) -> String {
        format!("{} · {}", self.points(delta), self.games(sample))
    }
}

/// Whether `value` shows as zero with `digits` decimals. Decided on the formatted digits (as
/// Python's correctly rounded `round`), so a sign or a tone never contradicts the number shown.
pub fn rounds_to_zero(value: f64, digits: usize) -> bool {
    /// Sees the digits as they are written, without keeping them.
    struct Zeros(bool);
    impl fmt::Write for Zeros {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            self.0 &= shows_zero(s);
            Ok(())
        }
    }
    let mut zeros = Zeros(true);
    value.is_finite() && fmt::write(&mut zeros, format_args!("{:.digits$}", value.abs())).is_ok() && zeros.0
}

fn shows_zero(formatted: &str) -> bool {
    formatted.bytes().all(|b| b == b'0' || b == b'.')
}

fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let name = &after[..close];
                match args.iter().find(|(key, _)| *key == name) {
                    Some((_, value)) => out.push_str(value),
                    None => {
                        out.push('{');
                        out.push_str(name);
                        out.push('}');
                    }
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push_str(&rest[open..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_locale_parses_and_names_its_backend() {
        assert_eq!(TABLES.len(), embedded::EMBEDDED.len(), "a locale file failed to parse");
        for table in TABLES.iter() {
            assert!(matches!(table.meta.backend.as_str(), "en_us" | "pt_br"), "{}", table.code);
        }
    }

    #[test]
    fn every_placeholder_of_a_translation_exists_in_english() {
        // A translator who renames `{count}` would silently print the raw placeholder.
        let english = Locale::get("en_us");
        for (code, _) in Locale::available() {
            let locale = Locale::get(code);
            for (key, text) in &locale.table.strings {
                assert!(english.lookup(key).is_some(), "{code} has a key English lacks: {key}");
                let theirs = placeholders(text);
                let ours = placeholders(english.t(key));
                assert_eq!(theirs, ours, "{code} {key}");
            }
        }
    }

    fn placeholders(text: &str) -> Vec<&str> {
        let mut names: Vec<&str> =
            text.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(name, _)| name)).collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn numbers_follow_the_python_overlay() {
        let pt = Locale::get("pt_br");
        let en = Locale::get("en_us");
        assert_eq!(pt.number(1344.0, 0, Sign::Negative), "1.344");
        assert_eq!(en.number(1234567.891, 2, Sign::Always), "+1,234,567.89");
        assert_eq!(pt.number(-0.4567, 2, Sign::Always), "\u{2212}0,46");
        // Rounds to zero at the shown digits: no sign, even for a tiny negative.
        assert_eq!(pt.number(-0.004, 2, Sign::Always), "0,00");
        assert_eq!(en.number(0.0049, 2, Sign::Always), "0.00");
        assert_eq!(en.number(f64::NAN, 2, Sign::Always), "—");
        assert_eq!(pt.points(0.021), "+2,1 pp");
        assert_eq!(pt.stats_line(-0.0126, 15764.4), "\u{2212}1,3 pp · 15.764 jogos");
        // Binary floats: 0.0125 * 100 is 1.2499…, so Python and Rust both show 1,2.
        assert_eq!(pt.points(-0.0125), "\u{2212}1,2 pp");
        // Exact halves round to even, as Python's `round`.
        assert_eq!((en.games(2.5), en.games(3.5)), ("2 games".to_owned(), "4 games".to_owned()));
        assert!(rounds_to_zero(0.0049, 2) && !rounds_to_zero(0.0051, 2) && !rounds_to_zero(f64::NAN, 2));
    }

    #[test]
    fn windows_languages_pick_the_closest_locale() {
        assert_eq!(Locale::matching(["pt-BR", "en-US"]).code(), "pt_br");
        assert_eq!(Locale::matching(["de-DE", "pt-PT"]).code(), "pt_br", "same language, other region");
        assert_eq!(Locale::matching(["de-DE"]).code(), "en_us");
        assert_eq!(Locale::matching([]).code(), "en_us");
    }

    #[test]
    fn missing_keys_and_arguments_degrade_visibly() {
        let pt = Locale::get("pt_br");
        assert_eq!(pt.tf("no.such.key", &[]), "no.such.key");
        assert_eq!(pt.t("no.such.key"), "no.such.key");
        assert_eq!(fill("a {x} b {y", &[("x", "1")]), "a 1 b {y");
        assert_eq!(fill("{unknown}", &[]), "{unknown}");
        assert_eq!(Locale::get("xx_yy").code(), "en_us");
    }
}
