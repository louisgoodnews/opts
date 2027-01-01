//! The entity cap of a tile subtree spawn (OPTS-157): a tile with more objects than the cap is
//! spawned over several frames. The objects are editor-only bus stops (one entity each), so no
//! game data is needed.

use super::*;
use opts_bevy::bevy::ecs::world::CommandQueue;
use opts_model::MapTileRecord;
use opts_stream_budget::TILE_SPAWN_ENTITY_CAP;
use std::time::Duration;

const OBJECTS: usize = 2 * TILE_SPAWN_ENTITY_CAP + 200;
const STOP: &str = "Sceneryobjects\\stop.sco";

fn build_of(root: Entity) -> TileBuild {
    let object = |i: usize| MapObjectRecord {
        flag: 0,
        sco_file: STOP.into(),
        id_code: i as u64,
        position: [0.0; 3],
        heading_deg: 0.0,
        pitch_deg: None,
        roll_deg: None,
        string_vars: Vec::new(),
    };
    let record = MapTileRecord {
        objects: (0..OBJECTS).map(object).collect(),
        ..Default::default()
    };
    TileBuild {
        key: (0, 0),
        tile: TileParts::new(record),
        origin: (0.0, 0.0),
        root,
        children: Vec::new(),
        charged: 0,
        terrain: None,
        terrain_input: None,
        next_neighbour: 0,
        attached: Vec::new(),
        splines_failed_before: 0,
        phase: Phase::Objects,
        next_object: 0,
        order: None,
    }
}

#[test]
fn a_tile_subtree_spawn_stops_at_the_entity_cap_and_continues() {
    // Unit tests have no `CARGO_TARGET_TMPDIR`: the scratch folder sits beside the test binary.
    let exe = std::env::current_exe().expect("test binary");
    let scratch = exe.with_file_name("test-scratch");
    std::fs::create_dir_all(&scratch).expect("scratch folder");
    let dir = tempfile::tempdir_in(scratch).expect("temp dir");
    std::fs::create_dir(dir.path().join("Sceneryobjects")).expect("folder");
    let sco = "[onlyeditor]\r\n\r\n[busstop]\r\n";
    std::fs::write(dir.path().join("Sceneryobjects/stop.sco"), sco).expect("sco");
    let mut job = crate::job::job_for_tests(dir.path());
    let mut stats = WorldStats::default();
    let mut world = World::new();
    let root = world.spawn_empty().id();
    job.building = Some(build_of(root));
    let (mut meshes, mut materials) = (Assets::default(), Assets::default());
    let mut images = Assets::default();
    let mut frames = Vec::new();
    let mut done = false;
    while !done && frames.len() < 10 {
        let mut queue = CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &world);
        let mut budget = FrameBudget::new(Duration::MAX).with_entity_cap(TILE_SPAWN_ENTITY_CAP);
        done = advance(
            (&mut job, &mut stats, &mut commands),
            (&mut meshes, &mut materials, &mut images, None),
            None,
            &mut budget,
        );
        queue.apply(&mut world);
        let children = world.get::<Children>(root).map_or(0, |c| c.len());
        frames.push(children - frames.iter().sum::<usize>());
    }
    let cap = TILE_SPAWN_ENTITY_CAP;
    assert_eq!(frames, vec![cap, cap, 200], "entities spawned per frame");
}
