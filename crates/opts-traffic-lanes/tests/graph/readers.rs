//! Who reads the vehicle-type rules (OPTS-313).

/// Every `.rs` file below `dir`.
fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// OPTS-313, decision 0099: the vehicle-type rules stop AI vehicles only, never the player. Only the
/// traffic (routing, lane changes, spawning) asks a rule whether a vehicle may use a lane; a new
/// reader elsewhere, such as the player's physics, fails this test and needs a new decision.
#[test]
fn only_the_ai_traffic_applies_the_vehicle_type_rules() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(crates).expect("crates").flatten() {
        sources(&entry.path().join("src"), &mut files);
    }
    let readers: Vec<String> = files
        .iter()
        .filter(|f| std::fs::read_to_string(f).is_ok_and(|s| s.contains("rules.allows(")))
        .map(|f| {
            f.strip_prefix(crates)
                .expect("below crates")
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    assert!(!readers.is_empty(), "the traffic applies the rules");
    let elsewhere: Vec<&String> = readers
        .iter()
        .filter(|f| {
            !f.starts_with("opts-traffic/src/") && !f.starts_with("opts-world-load/src/traffic/")
        })
        .collect();
    assert!(
        elsewhere.is_empty(),
        "the rules are applied outside the AI traffic: {elsewhere:?}"
    );
}
