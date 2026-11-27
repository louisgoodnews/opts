//! Tests of the `escapes` reader on synthetic log lines written in this file. No real log content.

use opts_debugger::escapes::{escapes_report, parse_escapes, render_csv, Format, Tally};

const OTHER: &str = "2026-01-01T00:00:00.000Z  INFO   opts_bevy  loaded a scene  {n=3}";
const ESC_A: &str = "2026-01-01T00:00:01.000Z  WARN   opts_omsi_reader::escape  rejected an install path that climbs above the install root  {reference=../secret.txt, from=/fixture/install/Vehicles/X}";
const ESC_B: &str = "2026-01-01T00:00:02.000Z  WARN   opts_omsi_reader::escape  rejected an install path that climbs above the install root  {reference=Sceneryobjects/../../a.bmp, from=/fixture/install/Sceneryobjects/Foo/texture}";

fn log(lines: &[&str]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

#[test]
fn counts_events_and_ignores_other_lines() {
    let text = log(&[OTHER, ESC_A, OTHER, ESC_A, ESC_B]);
    let report = parse_escapes(&text);
    assert_eq!(report.events, 3);
    assert_eq!(report.malformed, 0);
}

#[test]
fn references_are_tallied_most_frequent_first() {
    let text = log(&[ESC_B, ESC_A, ESC_A]);
    let report = parse_escapes(&text);
    assert_eq!(
        report.references,
        vec![
            Tally {
                key: "../secret.txt".to_string(),
                count: 2
            },
            Tally {
                key: "Sceneryobjects/../../a.bmp".to_string(),
                count: 1
            },
        ]
    );
}

#[test]
fn directories_are_tallied_by_their_path() {
    let text = log(&[ESC_A, ESC_A, ESC_B]);
    let report = parse_escapes(&text);
    assert_eq!(report.directories.len(), 2);
    assert_eq!(report.directories[0].key, "/fixture/install/Vehicles/X");
    assert_eq!(report.directories[0].count, 2);
    assert_eq!(report.directories[1].count, 1);
}

#[test]
fn an_event_missing_a_field_is_malformed() {
    let no_fields = "2026-01-01T00:00:03.000Z  WARN   opts_omsi_reader::escape  rejected";
    let only_reference =
        "2026-01-01T00:00:04.000Z  WARN   opts_omsi_reader::escape  rejected  {reference=x.sco}";
    let report = parse_escapes(&log(&[no_fields, only_reference]));
    assert_eq!(report.events, 2);
    assert_eq!(report.malformed, 2);
    assert_eq!(report.references.len(), 1);
    assert!(report.directories.is_empty());
}

#[test]
fn a_line_on_the_target_at_another_level_is_not_counted() {
    let info =
        "2026-01-01T00:00:05.000Z  INFO   opts_omsi_reader::escape  note  {reference=a, from=b}";
    assert_eq!(parse_escapes(&log(&[info])).events, 0);
}

#[test]
fn an_empty_log_gives_an_empty_report() {
    let report = parse_escapes("");
    assert_eq!(report.events, 0);
    let table = escapes_report("", Format::Table);
    assert!(table.contains("escape events:       0"));
    assert!(table.contains("(none)"));
}

#[test]
fn table_names_the_counts_and_the_references() {
    let table = escapes_report(&log(&[ESC_A, ESC_A, ESC_B]), Format::Table);
    assert!(table.contains("escape events:       3"));
    assert!(table.contains("distinct references: 2"));
    assert!(table.contains("         2  ../secret.txt"));
    assert!(table.contains("         1  Sceneryobjects/../../a.bmp"));
}

#[test]
fn csv_has_a_header_and_one_row_per_key() {
    let csv = escapes_report(&log(&[ESC_A, ESC_B]), Format::Csv);
    let rows: Vec<&str> = csv.lines().collect();
    assert_eq!(rows[0], "kind,value,count");
    assert_eq!(rows[1], "events,,2");
    assert_eq!(rows[2], "malformed,,0");
    assert!(rows.contains(&"reference,../secret.txt,1"));
    assert!(rows.contains(&"directory,/fixture/install/Sceneryobjects/Foo/texture,1"));
}

#[test]
fn csv_quotes_a_value_with_a_comma_and_doubles_its_quotes() {
    let text = "2026-01-01T00:00:06.000Z  WARN   opts_omsi_reader::escape  rejected  {reference=\"a,b\".bmp, from=/x}";
    let csv = render_csv(&parse_escapes(text));
    assert!(
        csv.lines()
            .any(|row| row == "reference,\"\"\"a,b\"\".bmp\",1"),
        "{csv}"
    );
}
