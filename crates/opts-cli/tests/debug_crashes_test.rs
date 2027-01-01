//! `opts-cli debug crashes <dir>` lists the reports in a folder, newest first (OPTS-192).
//! Uses `CARGO_TARGET_TMPDIR`, not the system temp folder (CLAUDE.md section 3).

use std::path::PathBuf;

use opts_cli::debug::list;

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch folder");
    dir
}

#[test]
fn the_folder_lists_reports_newest_first_and_skips_other_files() {
    let dir = scratch("debug-crashes-order");
    for name in ["opts-crash-100-1.txt", "opts-crash-300-2.txt", "readme.txt"] {
        std::fs::write(dir.join(name), "x").expect("write");
    }
    let times: Vec<u64> = list(&dir)
        .expect("list")
        .iter()
        .map(|r| r.unix_time)
        .collect();
    assert_eq!(times, vec![300, 100]);
}

#[test]
fn an_empty_folder_lists_nothing() {
    let dir = scratch("debug-crashes-empty");
    assert!(list(&dir).expect("list").is_empty());
}
