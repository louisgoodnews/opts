//! Unit tests of `opts-hardware/src/store.rs`.

use super::*;
use crate::fact::Fact;

fn scratch(name: &str) -> PathBuf {
    let d = std::env::current_exe()
        .unwrap()
        .with_file_name("test-scratch")
        .join(format!("opts-hw-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn save_load_delete() {
    let d = scratch("store");
    let mut p = HardwareProfile::default();
    p.cpu.logical_cores = Fact::Known(8);
    save(&d, &p).unwrap();
    assert_eq!(load(&d), Some(p));
    assert!(delete(&d));
    assert!(!delete(&d));
    assert_eq!(load(&d), None);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn garbage_and_too_new_files_are_ignored() {
    let d = scratch("garbage");
    fs::create_dir_all(&d).unwrap();
    fs::write(path(&d), "not json").unwrap();
    assert_eq!(load(&d), None);
    fs::write(path(&d), r#"{"schema":99}"#).unwrap();
    assert_eq!(load(&d), None);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn bench_is_reused_only_for_the_same_class() {
    let mut cached = HardwareProfile::default();
    cached.bench.cpu_single_mops = Fact::Known(900);
    cached.bench.measured_for_class = Fact::Known(cached.class_hash());
    let same = with_cached_bench(HardwareProfile::default(), Some(&cached));
    assert_eq!(same.bench.cpu_single_mops, Fact::Known(900));
    let mut other = HardwareProfile::default();
    other.memory.total_mib = Fact::Known(65536);
    assert_eq!(
        with_cached_bench(other, Some(&cached))
            .bench
            .cpu_single_mops,
        Fact::default()
    );
}
