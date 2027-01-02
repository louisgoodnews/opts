//! Tests of the control server path policy: reads, writes, `..` segments and symbolic links.

use super::*;

fn temp(name: &str) -> PathBuf {
    let p = std::env::current_exe()
        .unwrap()
        .with_file_name("test-scratch")
        .join(format!("opts_paths_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("temp dir");
    p
}

#[test]
fn reads_and_writes_stay_inside_their_roots() {
    let (read, write, other) = (temp("r"), temp("w"), temp("o"));
    std::fs::write(read.join("a.cfg"), "x").expect("file");
    std::fs::write(other.join("b.cfg"), "x").expect("file");
    let policy = PathPolicy {
        read_roots: vec![read.clone()],
        write_roots: vec![write.clone()],
    };
    assert!(policy.check_read(&read.join("a.cfg")).is_ok());
    assert_eq!(
        policy.check_read(&other.join("b.cfg")).unwrap_err().code,
        code::FORBIDDEN_PATH
    );
    assert_eq!(
        policy.check_read(&read.join("missing")).unwrap_err().code,
        code::NOT_FOUND
    );
    assert!(policy.check_write(&write.join("shot.png")).is_ok());
    assert_eq!(
        policy
            .check_write(&other.join("shot.png"))
            .unwrap_err()
            .code,
        code::FORBIDDEN_PATH
    );
}

#[test]
fn dot_dot_segments_cannot_escape() {
    let (read, other) = (temp("r2"), temp("o2"));
    std::fs::write(other.join("secret"), "x").expect("file");
    let policy = PathPolicy {
        read_roots: vec![read.clone()],
        write_roots: vec![read.clone()],
    };
    let sneaky = read
        .join("..")
        .join(other.file_name().expect("name"))
        .join("secret");
    assert_eq!(
        policy.check_read(&sneaky).unwrap_err().code,
        code::FORBIDDEN_PATH
    );
    let sneaky_write = read.join("..").join("evil.png");
    assert_eq!(
        policy.check_write(&sneaky_write).unwrap_err().code,
        code::FORBIDDEN_PATH
    );
}

#[cfg(unix)]
#[test]
fn symlinks_are_resolved_before_the_check() {
    let (read, other) = (temp("r3"), temp("o3"));
    std::fs::write(other.join("secret"), "x").expect("file");
    std::os::unix::fs::symlink(&other, read.join("link")).expect("symlink");
    let policy = PathPolicy {
        read_roots: vec![read.clone()],
        write_roots: vec![],
    };
    assert_eq!(
        policy
            .check_read(&read.join("link").join("secret"))
            .unwrap_err()
            .code,
        code::FORBIDDEN_PATH
    );
}

#[cfg(unix)]
#[test]
fn a_write_whose_target_is_a_symlink_to_outside_is_refused() {
    let (write, other) = (temp("w4"), temp("o4"));
    std::fs::write(other.join("secret"), "keep").expect("file");
    std::os::unix::fs::symlink(other.join("secret"), write.join("shot.png")).expect("symlink");
    let policy = PathPolicy {
        read_roots: vec![],
        write_roots: vec![write.clone()],
    };
    assert_eq!(
        policy
            .check_write(&write.join("shot.png"))
            .unwrap_err()
            .code,
        code::FORBIDDEN_PATH
    );
    assert_eq!(
        std::fs::read_to_string(other.join("secret")).expect("file"),
        "keep"
    );
}

#[cfg(unix)]
#[test]
fn a_write_below_a_directory_symlink_to_outside_is_refused() {
    let (write, other) = (temp("w5"), temp("o5"));
    std::os::unix::fs::symlink(&other, write.join("link")).expect("symlink");
    let policy = PathPolicy {
        read_roots: vec![],
        write_roots: vec![write.clone()],
    };
    assert_eq!(
        policy
            .check_write(&write.join("link").join("new.png"))
            .unwrap_err()
            .code,
        code::FORBIDDEN_PATH
    );
}
