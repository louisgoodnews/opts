//! Unit tests of `opts-benchmark/src/scenery/mapgen.rs`.

use super::*;

#[test]
fn generated_map_parses_back() {
    let dir = {
        let d = std::env::current_exe()
            .unwrap()
            .with_file_name("test-scratch");
        std::fs::create_dir_all(&d).unwrap();
        tempfile::tempdir_in(d).unwrap()
    };
    let w = MapWriter {
        dir: dir.path().join("map"),
        anchor: DEFAULT_ANCHOR.into(),
    };
    w.write_initial().unwrap();
    let strings = vec!["OPTS-A1".to_string()];
    w.write_tile(Some((
        "Sceneryobjects/OPTS_Test/box.sco",
        &strings,
        Placement::default(),
    )))
    .unwrap();
    let m = MapManifest::parse(&std::fs::read(w.dir.join("global.cfg")).unwrap()).unwrap();
    assert_eq!(m.entry_points[0].id_code, 1);
    let t = MapTile::parse(&std::fs::read(w.tile_path()).unwrap()).unwrap();
    assert_eq!(t.objects.len(), 2);
    assert_eq!(t.objects[1].sco_file, r"Sceneryobjects\OPTS_Test\box.sco");
    assert_eq!(t.objects[1].heading_deg, OBJECT_HEADING_DEG);
    assert_eq!(t.objects[1].string_vars, strings);
}
