//! Integration tests for size-based rolling and config precedence in `opts-logging`.
//! Uses `CARGO_TARGET_TMPDIR`, not the system temp folder (CLAUDE.md section 3).

use std::io::Write;
use std::path::PathBuf;

use opts_logging::{LogConfig, RotationPolicy, SizeRollingWriter};

fn scratch_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("size-rolling")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create dir");
    dir
}

#[test]
fn size_rolling_writer_creates_numbered_archive_when_limit_exceeded() {
    let dir = scratch_dir("rolls");
    let mut writer = SizeRollingWriter::new(&dir, "opts.log", 12).expect("writer");
    writer.write_all(b"0123456789").expect("first write");
    writer.write_all(b"abcdef").expect("second write rolls");
    writer.flush().expect("flush");

    let archive = std::fs::read_to_string(dir.join("opts.log.1")).expect("archive");
    let active = std::fs::read_to_string(dir.join("opts.log")).expect("active");
    assert_eq!(archive, "0123456789");
    assert_eq!(active, "abcdef");
}

#[test]
fn size_rotation_rejects_zero_max_bytes() {
    let mut cfg = LogConfig::default();
    cfg.files.enabled = true;
    cfg.files.directory = scratch_dir("validate");
    cfg.files.rotation = RotationPolicy::Size { max_bytes: 0 };
    assert!(cfg.validate().is_err());
}

#[test]
fn flag_level_overrides_file_level_in_precedence_loader() {
    let dir = scratch_dir("precedence");
    let file = dir.join("logging.toml");
    std::fs::write(&file, "level = \"warn\"\n").expect("write toml");
    let cfg = LogConfig::load_with_precedence(Some(&file), Some("debug")).expect("load");
    assert_eq!(cfg.level, "debug");
}
