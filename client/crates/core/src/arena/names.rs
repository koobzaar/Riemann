//! Names read from the screen, compared so that a wrong letter or a lost accent does not matter.

use crate::api::LiveMapping;

const COLONS: [char; 2] = [':', '：'];

/// `title` from the name on. Arena writes a heading over some names (`Grande Azar: Pacto
/// Nefasto`), and some names begin with one of their own (`Missão: Chapeleiro Maluco`). Chinese has
/// a colon of its own.
pub(crate) fn without_heading<'t>(title: &'t str, locale: &str, catalog: &LiveMapping) -> &'t str {
    let begins_a_name = |heading: &str| {
        catalog
            .augment_names
            .values()
            .filter_map(|names| names.get(locale)?.split_once(COLONS))
            .any(|(own, _)| distance(heading, own) * 4 <= letters(own).len())
    };
    let mut name = title;
    while let Some((heading, rest)) = name.split_once(COLONS)
        && !begins_a_name(heading)
    {
        name = rest.trim_start();
    }
    name
}

pub(super) fn letters(text: &str) -> Vec<char> {
    text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Edits between two names, letters only.
pub(super) fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (letters(a), letters(b));
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let edit = (corner + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], edit);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::fixture;

    #[test]
    fn a_heading_goes_and_a_name_that_begins_like_one_stays_whole() {
        let catalog: LiveMapping = fixture("live_mapping_arena");
        for (read, name) in [
            ("Grande Azar: Pacto Nefasto", "Pacto Nefasto"),
            ("R' Subiu de nível: Laser Orbital", "Laser Orbital"),
            // The glow over a card breaks up a green heading.
            ("t:evicalizae•;:«, Vínculo Espiritual", "«, Vínculo Espiritual"),
            ("Missão: Chapeleiro Maluco", "Missão: Chapeleiro Maluco"),
            ("Missao: Chapeleiro Maluco", "Missao: Chapeleiro Maluco"),
            ("Sorte Grande: Transmutar: Caos", "Transmutar: Caos"),
            ("Fenda Dimensional", "Fenda Dimensional"),
        ] {
            assert_eq!(without_heading(read, "pt_br", &catalog), name);
        }
        assert_eq!(without_heading("Quest: Mad Hatter", "en_us", &catalog), "Quest: Mad Hatter");
    }
}
