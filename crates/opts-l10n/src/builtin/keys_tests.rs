//! Guards for the vehicle-key texts (`set-vk-*`, `set-vkr-*`) in the shipped packs: a name is a
//! short label without a full stop, and a description is a sentence in the language of its file.
//! A swap between the two (a German name in `-desc` of the English file, an English sentence as
//! the name of the German file) fails both rules.

use super::table_of;
use crate::fluent::{self, Table};

/// The longest name the rule accepts. Labels such as `Interior light, lower right (trams, trains)`
/// are 43 characters; sentences are far longer.
const MAX_NAME_CHARS: usize = 48;

/// Function words that mark an English sentence and do not occur in German text.
const ENGLISH_MARKERS: &[&str] = &[
    "the", "a", "or", "on", "off", "of", "to", "with", "and", "while", "is", "it", "all", "at",
    "once", "this", "by", "for", "from", "its", "your", "you", "when", "hold", "press", "only",
    "up",
];

/// Function words that mark a German sentence.
const GERMAN_MARKERS: &[&str] = &[
    "der", "die", "das", "den", "dem", "des", "ein", "eine", "einen", "und", "oder", "zu", "mit",
    "für", "wird", "ist", "sind", "aus", "ob", "nicht", "gilt", "bei", "von",
];

/// `(key, name, description)` for every vehicle key of `table` that has both messages.
fn vehicle_pairs(table: &Table) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for key in &table.order {
        if !key.starts_with("set-vk") || key.ends_with("-desc") {
            continue;
        }
        let desc_key = format!("{key}-desc");
        if let (Some(name), Some(desc)) = (table.messages.get(key), table.messages.get(&desc_key)) {
            out.push((
                key.clone(),
                fluent::to_source(name),
                fluent::to_source(desc),
            ));
        }
    }
    out
}

/// True when one of the marker words occurs as a whole word in `text`.
fn has_marker(text: &str, markers: &[&str]) -> bool {
    text.split(|c: char| !c.is_alphabetic())
        .map(str::to_lowercase)
        .any(|word| markers.contains(&word.as_str()))
}

/// Loads the built-in table of `lang` and returns its vehicle-key pairs; at least the 49 keys of
/// the registry must be present, so the rules cannot pass by checking nothing.
fn pairs_of(lang: &str) -> Vec<(String, String, String)> {
    let table = table_of(lang).unwrap_or_default();
    let pairs = vehicle_pairs(&table);
    assert!(
        pairs.len() >= 49,
        "{lang}: only {} vehicle-key pairs",
        pairs.len()
    );
    pairs
}

#[test]
fn vehicle_key_names_are_short_labels_without_a_full_stop() {
    for lang in ["en", "de"] {
        for (key, name, _) in pairs_of(lang) {
            assert!(
                !name.ends_with('.'),
                "{lang} {key}: the name ends with a full stop: {name:?}"
            );
            let chars = name.chars().count();
            assert!(
                chars <= MAX_NAME_CHARS,
                "{lang} {key}: the name has {chars} characters: {name:?}"
            );
        }
    }
}

#[test]
fn vehicle_key_descriptions_are_sentences_in_their_own_language() {
    for (lang, markers) in [("en", ENGLISH_MARKERS), ("de", GERMAN_MARKERS)] {
        for (key, _, desc) in pairs_of(lang) {
            assert!(
                has_marker(&desc, markers),
                "{lang} {key}-desc is not a {lang} sentence: {desc:?}"
            );
        }
    }
}
