//! How much of a map's drawn splines does the terrain cover? Rebuilds every tile's terrain as the
//! game does (`carve_terrain` under the ground surfaces of the tile's and its neighbours'
//! splines, on the map's `TileGrid`) and walks the centreline of every drawn spline in 1 m steps:
//! a sample counts as covered when the carved terrain of the tile it lies in is more than 5 cm
//! above the profile's centre surface. Samples are split by whether they lie in the spline's own
//! tile or in a neighbour, and by whether the profile has a ground surface.
//!
//! Usage: `cargo run --release -p opts-bevy --example spline_terrain_cover -- <map dir>`
use std::collections::{BTreeMap, HashMap};

use opts_bevy::install::OmsiInstall;
use opts_bevy::scenery::{extrude_spline_segment, spline_pose};
use opts_core::formats::map::MapManifest;
use opts_importer::map_terrain::terrain_from_bytes;
use opts_importer::map_tile::map_tile_from_bytes;
use opts_importer::spline::spline_from_bytes;
use opts_model::{MapTerrainRecord, MapTileRecord, SplineRecord};
use opts_types::TileGrid;

#[path = "spline_terrain_cover/carve.rs"]
mod carve;
#[path = "spline_terrain_cover/report.rs"]
mod report;
use carve::carve_all;
use report::print_report;

type Tiles = HashMap<(i32, i32), (MapTileRecord, Option<MapTerrainRecord>)>;

/// Reads every `tile_X_Y.map` of the map directory with its optional terrain file.
fn load_tiles(dir: &std::path::Path) -> Tiles {
    let mut tiles: Tiles = HashMap::new();
    for e in std::fs::read_dir(dir).expect("dir").flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(key) = name
            .strip_prefix("tile_")
            .and_then(|s| s.strip_suffix(".map"))
            .and_then(|s| s.split_once('_'))
            .and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
        else {
            continue;
        };
        let Ok(tile) = map_tile_from_bytes(&std::fs::read(e.path()).expect("tile")) else {
            continue;
        };
        let terrain = std::fs::read(dir.join(format!("{name}.terrain")))
            .ok()
            .and_then(|b| terrain_from_bytes(&b).ok());
        tiles.insert(key, (tile, terrain));
    }
    tiles
}

/// Measures the map's tile grid from the splines of all tiles.
fn measure_grid(dir: &std::path::Path, tiles: &Tiles) -> TileGrid {
    let world_coordinates = std::fs::read(dir.join("global.cfg"))
        .ok()
        .and_then(|b| MapManifest::parse(&b).ok())
        .is_some_and(|m| m.world_coordinates);
    let sample: Vec<_> = tiles
        .iter()
        .map(|(k, (t, _))| (*k, t.splines.clone()))
        .collect();
    TileGrid::measure(&sample, world_coordinates).0
}

/// Centre surface height: the profile point nearest the centreline.
fn centre_surface(p: &SplineRecord) -> f32 {
    p.graphical_profiles
        .iter()
        .flat_map(|g| &g.points)
        .min_by(|a, b| a.x.abs().total_cmp(&b.x.abs()))
        .map_or(0.0, |q| q.z)
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("map dir"));
    let root = OmsiInstall::root_from_map_dir(&dir).expect("OMSI root");
    let install = OmsiInstall::new(&root);

    let tiles = load_tiles(&dir);
    let mut profiles: HashMap<String, Option<SplineRecord>> = HashMap::new();
    let mut profile = |sli: &str| {
        profiles
            .entry(sli.to_lowercase())
            .or_insert_with(|| {
                let p = install.find_file(sli)?;
                spline_from_bytes(&std::fs::read(p).ok()?).ok()
            })
            .clone()
    };
    let grid = measure_grid(&dir, &tiles);
    let carved = carve_all(&tiles, &grid, &mut profile);

    // (surface?, own tile?) -> (metres sampled, metres covered); splines with >= 2 m covered.
    let mut tally: BTreeMap<(&str, &str), (u64, u64)> = BTreeMap::new();
    let mut bad_splines: BTreeMap<&str, usize> = BTreeMap::new();
    let mut worst: Vec<(u64, String, (i32, i32), u64)> = Vec::new();
    let mut drawn = 0usize;
    for (key, (tile, _)) in &tiles {
        for s in &tile.splines {
            let Some(p) = profile(&s.sli_file) else {
                continue;
            };
            // Tunnels run under the terrain on purpose.
            if p.only_editor
                || p.flat_width() < 3.0
                || s.sli_file.to_lowercase().contains("tunnel")
                || extrude_spline_segment(&p, s, (0.0, 0.0)).is_empty()
            {
                continue;
            }
            drawn += 1;
            let fp = if p.ground_surface.is_empty() {
                "no surface"
            } else {
                "surface"
            };
            // Centre surface: the profile point nearest the centreline.
            let centre_z = centre_surface(&p);
            let len = s.length_m.max(0.01);
            let steps = len.ceil() as usize;
            let mut covered_here = 0u64;
            for k in 0..=steps {
                let pose = spline_pose(s, len * k as f32 / steps.max(1) as f32);
                let (host, local) = grid.tile_at(
                    bevy::math::DVec2::new(f64::from(pose.x), f64::from(pose.y)),
                    *key,
                );
                let Some(t) = carved.get(&host) else { continue };
                let (lx, ly) = (local.x as f32, local.y as f32);
                let own = if host == *key {
                    "own tile"
                } else {
                    "neighbour tile"
                };
                let e = tally.entry((fp, own)).or_default();
                e.0 += 1;
                if t.height(lx, ly) > pose.z + centre_z + 0.05 {
                    e.1 += 1;
                    covered_here += 1;
                }
            }
            if covered_here >= 2 {
                *bad_splines.entry(fp).or_default() += 1;
                worst.push((covered_here, s.sli_file.clone(), *key, s.id_code));
            }
        }
    }
    print_report(tiles.len(), drawn, (&tally, &bad_splines), &mut worst);
}
