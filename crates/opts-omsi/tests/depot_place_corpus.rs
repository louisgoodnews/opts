//! Corpus test of the depot-place filter (decision 0031): over the placed objects of an
//! installation, the `[depot]` objects that are dropped are the editor-only dummies and the
//! crossings, and the rest are kept. Reads `OMSI_PATH`, or the default install folder; skipped
//! when neither is a folder.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use opts_omsi::formats::map::MapTile;
use opts_omsi::formats::scenery::SceneryObject;

const DEFAULT_ROOT: &str = "/home/louisgoodnews/nvme2n1/steamapps/common/OMSI 2";

fn install() -> Option<PathBuf> {
    let root = std::env::var_os("OMSI_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_ROOT));
    root.is_dir().then_some(root)
}

/// Every `.sco` file below `dir` (recursive).
fn sco_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            sco_files(&p, out);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("sco")) {
            out.push(p);
        }
    }
}

/// The `tile_*.map` files of every map folder.
fn tile_maps(maps: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(folders) = std::fs::read_dir(maps) else {
        return out;
    };
    for folder in folders.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        let Ok(files) = std::fs::read_dir(&folder) else {
            continue;
        };
        out.extend(files.flatten().map(|e| e.path()).filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("tile_") && n.ends_with(".map"))
        }));
    }
    out.sort();
    out
}

#[test]
fn the_depot_filter_keeps_the_real_depots_of_the_installation() {
    let Some(root) = install() else {
        eprintln!("OMSI install not found (OMSI_PATH): skipped");
        return;
    };
    let mut files = Vec::new();
    sco_files(&root.join("Sceneryobjects"), &mut files);
    let flagged_files = files
        .iter()
        .filter(|f| {
            std::fs::read(f)
                .ok()
                .and_then(|b| SceneryObject::parse(&b).ok())
                .is_some_and(|s| s.depot)
        })
        .count();

    // Each `.sco` is read once; the placements are counted per object record.
    let mut cache: HashMap<String, Option<SceneryObject>> = HashMap::new();
    let (mut placements, mut kept, mut dropped) = (0usize, 0usize, 0usize);
    let mut referenced: BTreeSet<String> = BTreeSet::new();
    for tile in tile_maps(&root.join("maps")) {
        let Ok(bytes) = std::fs::read(&tile) else {
            continue;
        };
        let Ok(map) = MapTile::parse(&bytes) else {
            continue;
        };
        for obj in &map.objects {
            let sco = cache.entry(obj.sco_file.clone()).or_insert_with(|| {
                std::fs::read(root.join(obj.sco_file.replace('\\', "/")))
                    .ok()
                    .and_then(|b| SceneryObject::parse(&b).ok())
            });
            let Some(sco) = sco.as_ref().filter(|s| s.depot) else {
                continue;
            };
            placements += 1;
            referenced.insert(obj.sco_file.clone());
            if sco.is_depot_place(&obj.sco_file) {
                kept += 1;
            } else {
                dropped += 1;
            }
        }
    }
    eprintln!(
        "depot filter: {flagged_files} flagged .sco files, {} referenced by placements, \
         {placements} placements, {kept} kept, {dropped} dropped",
        referenced.len()
    );
    assert_eq!(flagged_files, 71, "flagged .sco files");
    assert_eq!(placements, 71, "placements of a depot object");
    assert_eq!(kept, 52, "kept depot placements");
    assert_eq!(dropped, 19, "dropped depot placements");
}
