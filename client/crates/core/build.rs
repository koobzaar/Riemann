//! Embeds every `client/locales/*.json` file, so a new language is one new file. A file that
//! is not a valid locale fails the build, not the overlay.

use std::{env, fmt::Write as _, fs, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let folder = manifest.join("../../locales");
    println!("cargo:rerun-if-changed={}", folder.display());

    let mut files: Vec<(String, String)> = Vec::new();
    for entry in fs::read_dir(&folder).unwrap_or_else(|error| panic!("cannot read {}: {error}", folder.display())) {
        let path = entry.unwrap_or_else(|error| panic!("cannot list {}: {error}", folder.display())).path();
        if !path.is_file() || path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let code = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_else(|| panic!("locale file names are UTF-8: {}", path.display()))
            .to_owned();
        let path = path.canonicalize().unwrap_or_else(|error| panic!("cannot resolve {}: {error}", path.display()));
        let path = path.to_str().unwrap_or_else(|| panic!("locale paths are UTF-8: {}", path.display())).to_owned();
        validate(&code, &path);
        files.push((code, path));
    }
    files.sort();
    assert!(files.iter().any(|(code, _)| code == "en_us"), "locales/en_us.json is the fallback and must exist");

    let mut source = String::from("pub(crate) static EMBEDDED: &[(&str, &str)] = &[\n");
    for (code, path) in &files {
        println!("cargo:rerun-if-changed={path}");
        writeln!(source, "    ({code:?}, include_str!({path:?})),").expect("writing to a String cannot fail");
    }
    source.push_str("];\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR")).join("locales.rs");
    fs::write(&out, source).unwrap_or_else(|error| panic!("cannot write {}: {error}", out.display()));
}

/// A flat object of non-empty strings, plus the `_meta` block.
fn validate(code: &str, path: &str) {
    let text = fs::read_to_string(path).unwrap_or_else(|error| panic!("cannot read {path}: {error}"));
    let json: serde_json::Value =
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("locales/{code}.json is not JSON: {error}"));
    let object = json.as_object().unwrap_or_else(|| panic!("locales/{code}.json is not an object"));
    assert!(object.get("_meta").is_some_and(serde_json::Value::is_object), "locales/{code}.json has no _meta block");
    for (key, value) in object.iter().filter(|(key, _)| *key != "_meta") {
        assert!(value.as_str().is_some_and(|s| !s.is_empty()), "locales/{code}.json: {key} is not a non-empty string");
    }
}
