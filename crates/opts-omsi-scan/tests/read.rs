//! `read_text_resolved`: the shared lookup and escape rules, and the text decoding of the read file.

use opts_omsi_reader::ReadError;
use opts_omsi_scan::read_text_resolved;
use std::path::PathBuf;

fn tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("omsi_scan_read_{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("install");
    std::fs::create_dir_all(root.join("Vehicles/Bus")).unwrap();
    std::fs::write(root.join("Vehicles/Bus/bus.bus"), "[currency]\nEUR\n").unwrap();
    // Windows-1252 bytes: "Größe" with ö as 0xF6 (invalid UTF-8, so the fallback applies).
    std::fs::write(root.join("Vehicles/Bus/latin.txt"), b"Gr\xF6\xDFe\n").unwrap();
    // UTF-16LE with BOM.
    let utf16: Vec<u8> = [0xFFu8, 0xFE]
        .into_iter()
        .chain("[mesh]\n".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    std::fs::write(root.join("Vehicles/Bus/wide.cfg"), utf16).unwrap();
    std::fs::write(base.join("secret.txt"), "outside").unwrap();
    root
}

#[test]
fn reads_and_decodes_utf8_by_any_spelling() {
    let root = tree("utf8");
    assert_eq!(
        read_text_resolved(&root, "vehicles\\BUS\\Bus.BUS").unwrap(),
        "[currency]\nEUR\n"
    );
}

#[test]
fn falls_back_to_windows_1252() {
    let root = tree("cp1252");
    assert_eq!(
        read_text_resolved(&root, "Vehicles/Bus/latin.txt").unwrap(),
        "Größe\n"
    );
}

#[test]
fn decodes_utf16_bom() {
    let root = tree("utf16");
    assert_eq!(
        read_text_resolved(&root, "Vehicles/Bus/wide.cfg").unwrap(),
        "[mesh]\n"
    );
}

#[test]
fn escape_above_root_is_rejected_not_read() {
    let root = tree("escape");
    match read_text_resolved(&root, "../secret.txt") {
        Err(ReadError::Escape(rel)) => assert_eq!(rel, "../secret.txt"),
        other => panic!("expected Escape, got {other:?}"),
    }
}

#[test]
fn missing_file_is_not_found() {
    let root = tree("missing");
    assert!(matches!(
        read_text_resolved(&root, "Vehicles/Bus/none.bus"),
        Err(ReadError::NotFound(_))
    ));
}
