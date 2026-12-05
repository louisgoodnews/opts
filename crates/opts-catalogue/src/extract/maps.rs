//! Map entity detection from `global.cfg` and `ailists.cfg`.

use opts_importer::map::{ailist_vehicles, map_from_bytes};
use opts_model::MapRecord;
use rayon::prelude::*;

use crate::scan::FileRec;

use super::{norm, under, EntityDraft, Info};

/// Vehicle references of a map: `(role, raw reference, candidate paths)`.
type Refs = Vec<(&'static str, String, Vec<String>)>;

/// Extracts display metadata and name from an optional map record.
fn extract_map_info(record: Option<&MapRecord>, folder: &str) -> (String, Info) {
    if let Some(m) = record {
        let mut eps: Vec<String> = Vec::new();
        for e in &m.entry_points {
            if !eps.contains(&e.name) {
                eps.push(e.name.clone());
            }
        }
        let friendly = m.friendly_name.clone().unwrap_or_else(|| m.name.clone());
        let display_name = if friendly.is_empty() {
            folder.to_string()
        } else {
            friendly
        };
        (
            display_name.clone(),
            Info::Map {
                friendly_name: display_name,
                description: m.description.join("\n"),
                tile_count: i64::try_from(m.tile_count).unwrap_or(0),
                standard_depot: m.standard_depot.clone().unwrap_or_default(),
                years: m
                    .years
                    .map(|(a, b)| format!("{a} – {b}"))
                    .unwrap_or_default(),
                entry_points: eps.join("\n"),
            },
        )
    } else {
        (
            folder.to_string(),
            Info::Map {
                friendly_name: folder.to_string(),
                description: String::new(),
                tile_count: 0,
                standard_depot: String::new(),
                years: String::new(),
                entry_points: String::new(),
            },
        )
    }
}

/// Turns the vehicle files of a map into references, in order, with the catalogue's normalised
/// candidate path. Duplicates are kept, as the record has them.
fn ailist_refs(vehicles: &[String]) -> Refs {
    vehicles
        .iter()
        .map(|v| ("ai_vehicle", v.clone(), vec![norm(v)]))
        .collect()
}

/// Builds the map info and the vehicle references of one map folder. A `global.cfg` that does not
/// parse leaves the folder name as the only metadata, and its `ailists.cfg` vehicles still count.
fn map_draft_parts(
    global: Option<&[u8]>,
    ailists: Option<&[u8]>,
    folder: &str,
) -> (String, Info, Refs) {
    let record = global.and_then(|b| map_from_bytes(b, ailists).ok());
    let (name, info) = extract_map_info(record.as_ref(), folder);
    let vehicles = match &record {
        Some(r) => r.ailist_vehicles.clone(),
        None => ailists.map(ailist_vehicles).unwrap_or_default(),
    };
    (name, info, ailist_refs(&vehicles))
}

/// Detects map entities from `global.cfg` marker files.
pub(super) fn detect_maps(
    files: &[FileRec],
    read: &(dyn Fn(&str) -> Option<Vec<u8>> + Sync),
) -> Vec<EntityDraft> {
    let map_markers: Vec<&FileRec> = files
        .iter()
        .filter(|f| {
            f.name.eq_ignore_ascii_case("global.cfg")
                && f.rel_path.matches('/').count() == 2
                && f.rel_path.to_lowercase().starts_with("maps/")
        })
        .collect();

    map_markers
        .par_iter()
        .map(|f| {
            let folder = f.dir.rsplit('/').next().unwrap_or("").to_string();
            let global = read(&f.rel_path);
            let ailists = read(&under(&f.dir, "ailists.cfg"));
            let (name, info, refs) =
                map_draft_parts(global.as_deref(), ailists.as_deref(), &folder);
            EntityDraft {
                category: "map",
                mode: "folder",
                name,
                marker: f.rel_path.clone(),
                dir: f.dir.clone(),
                is_playable: true,
                vehicle_class: None,
                alias_of_marker: None,
                mtime: f.mtime,
                info,
                refs,
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "maps_tests.rs"]
mod tests;
