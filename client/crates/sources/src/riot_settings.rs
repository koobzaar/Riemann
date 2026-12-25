//! The language League shows its texts in, from the Riot client's settings next to the game:
//! `<install>/Game/League of Legends.exe` reads `<install>/Config/LeagueClientSettings.yaml`,
//! whose `globals.locale` is the game language (`pt_BR`). Tencent's install keeps the client, and
//! its settings, in `<install>/LeagueClient`.

use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

use riemann_core::source::SourceError;

/// The settings file is a few KB; anything this large is not it.
const MAX_BYTES: u64 = 1 << 20;

/// The game's language as Riot writes it (`pt_BR`); `None` when the install has no settings
/// file or the file names no language.
pub fn game_language(game_exe: &Path) -> Result<Option<String>, SourceError> {
    let install = game_exe.parent().and_then(Path::parent).filter(|install| !install.as_os_str().is_empty());
    let Some(install) = install else { return Ok(None) };
    for client in [install.to_owned(), install.join("LeagueClient")] {
        let language = settings_language(&client.join("Config").join("LeagueClientSettings.yaml"))?;
        if language.is_some() {
            return Ok(language);
        }
    }
    Ok(None)
}

fn settings_language(path: &Path) -> Result<Option<String>, SourceError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(SourceError::Unavailable(format!("{}: {error}", path.display()))),
    };
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| SourceError::Unavailable(format!("{}: {error}", path.display())))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(SourceError::Invalid(format!("{} is too large", path.display())));
    }
    let text =
        String::from_utf8(bytes).map_err(|error| SourceError::Invalid(format!("{}: {error}", path.display())))?;
    Ok(globals_locale(&text))
}

/// `locale` directly inside the `globals:` mapping, read by indentation: the file is plain
/// block YAML.
fn globals_locale(yaml: &str) -> Option<String> {
    // Notepad saves with a byte order mark.
    let yaml = yaml.strip_prefix('\u{feff}').unwrap_or(yaml);
    // The `globals:` line's indent, and its entries' once the first one is seen.
    let mut globals: Option<(usize, Option<usize>)> = None;
    for line in yaml.lines() {
        let code = without_comment(line).trim_end();
        let text = code.trim_start();
        if text.is_empty() {
            continue;
        }
        let indent = code.len() - text.len();
        if globals.is_some_and(|(outer, _)| indent <= outer) {
            globals = None;
        }
        match globals {
            None => {
                if text == "globals:" {
                    globals = Some((indent, None));
                }
            }
            Some((_, ref mut entries)) => {
                let entries = *entries.get_or_insert(indent);
                if let Some(value) = text.strip_prefix("locale:").filter(|_| indent == entries) {
                    return language_tag(value.trim());
                }
            }
        }
    }
    None
}

/// The line before a `#` that starts a comment (at the start or after a space).
fn without_comment(line: &str) -> &str {
    let start = line.char_indices().find(|&(at, c)| c == '#' && (at == 0 || line[..at].ends_with(char::is_whitespace)));
    start.map_or(line, |(at, _)| &line[..at])
}

/// A Riot locale (`pt_BR`, `es_419`), quoted or not.
fn language_tag(value: &str) -> Option<String> {
    let unquoted =
        ['"', '\''].into_iter().find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote)).unwrap_or(value);
    let mut parts = unquoted.split('_');
    let language = parts.next()?;
    let valid = (2..=3).contains(&language.len())
        && language.bytes().all(|b| b.is_ascii_alphabetic())
        && parts.all(|part| (2..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric()));
    valid.then(|| unquoted.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_locale_is_the_one_under_globals() {
        let yaml = "install:\n    patcher:\n        locale: \"en_US\"\n    globals:\n        locale: \"pt_BR\"\n        region: \"BR\"\n    other:\n        locale: \"ko_KR\"\n";
        assert_eq!(globals_locale(yaml).as_deref(), Some("pt_BR"));
        assert_eq!(
            globals_locale("install:\n    globals:\n        region: \"BR\"\n    x:\n        locale: \"ko_KR\"\n"),
            None
        );
        assert_eq!(globals_locale("globals:\n  locale: \"<script>\"\n"), None, "not a language tag");
    }

    #[test]
    fn a_tencent_install_keeps_its_settings_in_the_client_folder() {
        let install = std::env::temp_dir().join(format!("riemann-tencent-{}", std::process::id()));
        let config = install.join("LeagueClient").join("Config");
        std::fs::create_dir_all(&config).expect("a temporary folder");
        std::fs::write(config.join("LeagueClientSettings.yaml"), "install:\n    globals:\n        locale: \"zh_CN\"\n")
            .expect("a temporary file");
        let language = game_language(&install.join("Game").join("League of Legends.exe"));
        std::fs::remove_dir_all(&install).expect("the folder made above");
        assert_eq!(language.expect("readable").as_deref(), Some("zh_CN"));
    }
}
