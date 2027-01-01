//! The `sync_tile_zones` system (OPTS-012): a resident tile with a covered spline must give its
//! zone to the registry. The job is real (`job_for_tests`); the roofed profile is read from a
//! `.sli` file written under the test binary's folder, not /tmp.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use opts_bevy::bevy::prelude::*;
use opts_bevy::spatial_zones::ZoneRegistry;
use opts_core::formats::map::MapSplineInstance;

use super::sync_tile_zones;
use super::tests::east_spline;
use crate::job::job_for_tests;

const ROOF_SLI: &str = "Splines/Fixture/tunnel_roof.sli";
/// The roof of `tests::roofed_profile` in `.sli` text: a 4 m ceiling across 4 m.
const ROOF_TEXT: &str = "[profile]\n0\n[profilepnt]\n-2\n0\n0\n0\n[profilepnt]\n-2\n4\n0\n0\n\
    [profilepnt]\n2\n4\n0\n0\n[profilepnt]\n2\n0\n0\n0\n";

/// Writes the roofed profile under a folder beside the test binary and returns that install root.
/// The folder is keyed by the test name and a process-wide counter, not only the process id: tests
/// in one binary share the process id, so a shared folder let one test's write race another's read.
fn install_with_roof(test: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    let exe = std::env::current_exe().expect("test binary path");
    let root = exe.parent().expect("test binary folder").join(format!(
        "opts_zone_sync_{}_{test}_{unique}",
        std::process::id()
    ));
    let file = root.join(ROOF_SLI);
    std::fs::create_dir_all(file.parent().expect("sli folder")).expect("install folder");
    std::fs::write(&file, ROOF_TEXT).expect("roof profile");
    root
}

/// Runs one `Update` of `sync_tile_zones` with tile (0, 0) resident and holding `splines`.
fn sync_with(test: &str, splines: Vec<MapSplineInstance>) -> ZoneRegistry {
    let mut job = job_for_tests(&install_with_roof(test));
    job.resident.insert((0, 0), Entity::PLACEHOLDER);
    let records: Vec<_> = splines
        .iter()
        .map(opts_importer::map_spline::spline_instance_from)
        .collect();
    job.tile_splines.insert((0, 0), Arc::new(records));
    let mut app = App::new();
    app.insert_resource(job)
        .init_resource::<ZoneRegistry>()
        .add_systems(Update, sync_tile_zones);
    app.update();
    app.world_mut()
        .remove_resource::<ZoneRegistry>()
        .expect("registry")
}

#[test]
fn sync_tile_zones_gives_the_covered_spline_zone_to_the_registry() {
    let registry = sync_with("covered_spline_zone", vec![east_spline(ROOF_SLI, 40.0)]);
    assert!(
        registry.contains((0, 0)),
        "the resident tile is in the registry"
    );
    assert_eq!(
        registry.entity_count(),
        1,
        "the covered spline must reach the registry through sync_tile_zones"
    );
}

#[test]
fn sync_tile_zones_gives_no_zone_for_a_short_covered_spline() {
    let registry = sync_with("short_covered_spline", vec![east_spline(ROOF_SLI, 10.0)]);
    assert!(registry.contains((0, 0)));
    assert_eq!(registry.entity_count(), 0, "10 m is below the 15 m minimum");
}
