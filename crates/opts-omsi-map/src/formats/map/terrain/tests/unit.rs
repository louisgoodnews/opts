//! Unit tests of `opts-omsi-map/src/formats/map/terrain.rs`.

use super::*;

#[test]
fn test_parse_terrain() {
    let mut data = Vec::with_capacity(MapTerrain::STANDARD_FILE_SIZE);
    data.extend_from_slice(&60u32.to_le_bytes());
    for i in 0..(61 * 61) {
        let h = (i as f32) * 0.1;
        data.extend_from_slice(&h.to_le_bytes());
    }
    assert_eq!(data.len(), MapTerrain::STANDARD_FILE_SIZE);

    let terrain = MapTerrain::parse(&data).unwrap();
    assert_eq!(terrain.grid_cells, 60);
    assert_eq!(terrain.heights.len(), 61 * 61);
    assert_eq!(terrain.get_height(0, 0), Some(0.0));
    assert_eq!(terrain.get_height(1, 0), Some(0.1));
    assert_eq!(terrain.get_height(0, 1), Some(6.1));
}
