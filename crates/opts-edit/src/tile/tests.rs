//! The tile document's checks.

use super::*;

fn object(id_code: u64) -> NativeObject {
    NativeObject {
        id_code,
        sco_file: "Sceneryobjects/Generic/bench.sco".into(),
        position: [0.0, 0.0, 0.0],
        heading_deg: 0.0,
        pitch_deg: None,
        roll_deg: None,
        flag: 0,
        string_vars: Vec::new(),
    }
}

#[test]
fn a_tile_with_unique_ids_opens() {
    let tile = NativeTile {
        objects: vec![object(1), object(2)],
        ..NativeTile::default()
    };
    let doc = TileDocument::new(tile.clone()).unwrap();
    assert_eq!(doc.tile(), &tile);
    assert_eq!(doc.object(2).map(|o| o.id_code), Some(2));
    assert!(doc.object(3).is_none());
}

#[test]
fn a_repeated_id_is_refused_and_named() {
    let tile = NativeTile {
        objects: vec![object(5), object(6), object(5)],
        ..NativeTile::default()
    };
    assert_eq!(TileDocument::new(tile), Err(EditError::DuplicateId(5)));
}

#[test]
fn an_empty_tile_is_a_valid_document() {
    let doc = TileDocument::new(NativeTile::default()).unwrap();
    assert!(doc.into_tile().objects.is_empty());
}

#[test]
fn a_move_returns_the_old_position_and_an_unknown_id_is_refused() {
    let mut doc = TileDocument::new(NativeTile {
        objects: vec![object(9)],
        ..NativeTile::default()
    })
    .unwrap();
    assert_eq!(doc.move_object(9, [1.0, 2.0, 3.0]), Ok([0.0, 0.0, 0.0]));
    assert_eq!(doc.object(9).map(|o| o.position), Some([1.0, 2.0, 3.0]));
    assert_eq!(doc.move_object(10, [0.0; 3]), Err(EditError::UnknownId(10)));
    assert_eq!(
        doc.move_object(9, [f32::NAN, 0.0, 0.0]),
        Err(EditError::NonFinite)
    );
    assert_eq!(doc.object(9).map(|o| o.position), Some([1.0, 2.0, 3.0]));
}
