//! The prefetch window of the streamer: it requests as many tile files as the coordinator's
//! in-flight limit allows, in queue order. Runs on a job over an empty install (no game files).

use crate::job::job_for_tests;
use opts_bevy::map_stream::TileParseCoordinator;

use super::prefetch_tiles;

/// A test install with the map folder, so that the tile files can be found by name.
fn install_with_map_folder() -> (tempfile::TempDir, std::path::PathBuf) {
    // Unit tests have no `CARGO_TARGET_TMPDIR`: the scratch folder sits beside the test binary.
    let exe = std::env::current_exe().expect("test binary");
    let scratch = exe.with_file_name("test-scratch");
    std::fs::create_dir_all(&scratch).expect("scratch folder");
    let dir = tempfile::tempdir_in(scratch).expect("temp dir");
    let map = dir.path().join("maps").join("Test");
    std::fs::create_dir_all(&map).expect("map folder");
    (dir, map)
}

#[test]
fn the_window_requests_the_first_queued_tiles_up_to_the_in_flight_limit() {
    let (dir, map) = install_with_map_folder();
    let mut job = job_for_tests(dir.path());
    // A limit above two: the window must follow it, not the old constant of two.
    job.parsed = TileParseCoordinator::new(8);
    for i in 0..10 {
        let key = (0, i);
        let name = format!("tile_0_{i}.map");
        std::fs::write(map.join(&name), b"").expect("tile file");
        job.tile_files.insert(key, name);
        job.queue.push_back(key);
    }

    prefetch_tiles(&mut job);

    for i in 0..8 {
        assert!(job.parsed.is_known((0, i)), "tile {i} is in the window");
    }
    for i in 8..10 {
        assert!(
            !job.parsed.is_known((0, i)),
            "tile {i} is beyond the window"
        );
    }
}
