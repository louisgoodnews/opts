//! Tests of the built-in tables: they parse cleanly and the German pack passes the checks.

use super::*;

#[test]
fn shipped_tables_parse_without_a_single_diagnostic() {
    for (lang, sources) in [("en", ENGLISH), ("de", GERMAN)] {
        for (name, text) in sources {
            let t = fluent::parse(text);
            assert!(
                t.diagnostics.is_empty(),
                "{lang} {name}: {:?}",
                t.diagnostics
            );
        }
    }
}

#[test]
fn german_passes_the_pack_checks_against_english() {
    let reference = english();
    let de = table_of("de").unwrap();
    let checked = super::super::check::validate(&de, "de", "de", &reference);
    let errors: Vec<_> = checked
        .issues
        .iter()
        .filter(|i| i.severity == super::super::check::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let s = super::super::check::stats(&reference, &checked.table, "de");
    assert!(s.missing.is_empty(), "{:?}", s.missing);
    assert!(s.percent() > 98.0, "{}", s.percent());
}
