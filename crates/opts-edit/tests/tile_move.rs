//! Property tests of moves and undo on a tile document. Inputs come from a fixed pseudo-random
//! sequence (no new dependency), one sequence per seed, so every run tests the same cases.

use opts_edit::{History, TileDocument};
use opts_model::{NativeObject, NativeTile};

/// A small deterministic generator (SplitMix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn coord(&mut self) -> f32 {
        (self.below(20_001) as f32 - 10_000.0) / 8.0
    }
}

fn tile(rng: &mut Rng, count: u64) -> NativeTile {
    NativeTile {
        objects: (1..=count)
            .map(|id| NativeObject {
                id_code: id,
                sco_file: "Sceneryobjects/Generic/bench.sco".into(),
                position: [rng.coord(), rng.coord(), rng.coord()],
                heading_deg: rng.coord(),
                pitch_deg: None,
                roll_deg: None,
                flag: 0,
                string_vars: Vec::new(),
            })
            .collect(),
        ..NativeTile::default()
    }
}

fn positions(tile: &NativeTile) -> Vec<[f32; 3]> {
    tile.objects.iter().map(|o| o.position).collect()
}

#[test]
fn undoing_every_move_restores_the_original_tile() {
    for seed in 0..200 {
        let mut rng = Rng(seed);
        let original = tile(&mut rng, 5);
        let mut doc = TileDocument::new(original.clone()).unwrap();
        let mut history = History::new();
        for _ in 0..30 {
            let id = 1 + rng.below(5);
            let to = [rng.coord(), rng.coord(), rng.coord()];
            history.move_object(&mut doc, id, to).unwrap();
        }
        assert_eq!(history.len(), 30);
        while history.undo(&mut doc).unwrap() {}
        assert!(history.is_empty());
        assert_eq!(doc.tile(), &original, "seed {seed}");
    }
}

#[test]
fn a_move_changes_only_the_moved_object() {
    for seed in 0..200 {
        let mut rng = Rng(seed ^ 0xABCD);
        let mut doc = TileDocument::new(tile(&mut rng, 4)).unwrap();
        let mut history = History::new();
        for _ in 0..20 {
            let before = positions(doc.tile());
            let id = 1 + rng.below(4);
            let to = [rng.coord(), rng.coord(), rng.coord()];
            history.move_object(&mut doc, id, to).unwrap();
            let after = positions(doc.tile());
            for (i, (b, a)) in before.iter().zip(&after).enumerate() {
                if i as u64 + 1 == id {
                    assert_eq!(*a, to, "seed {seed}: moved object takes the new position");
                } else {
                    assert_eq!(a, b, "seed {seed}: other objects do not move");
                }
            }
        }
    }
}

#[test]
fn each_undo_gives_back_the_state_before_that_move() {
    for seed in 0..100 {
        let mut rng = Rng(seed ^ 0x5151);
        let mut doc = TileDocument::new(tile(&mut rng, 3)).unwrap();
        let mut history = History::new();
        let mut states = vec![doc.tile().clone()];
        for _ in 0..15 {
            let id = 1 + rng.below(3);
            let to = [rng.coord(), rng.coord(), rng.coord()];
            history.move_object(&mut doc, id, to).unwrap();
            states.push(doc.tile().clone());
        }
        for expected in states.iter().rev().skip(1) {
            assert!(history.undo(&mut doc).unwrap());
            assert_eq!(doc.tile(), expected, "seed {seed}");
        }
        assert!(!history.undo(&mut doc).unwrap(), "nothing left to undo");
    }
}

#[test]
fn a_refused_move_records_nothing_and_changes_nothing() {
    let mut rng = Rng(7);
    let original = tile(&mut rng, 2);
    let mut doc = TileDocument::new(original.clone()).unwrap();
    let mut history = History::new();
    assert!(history.move_object(&mut doc, 99, [0.0; 3]).is_err());
    assert!(history
        .move_object(&mut doc, 1, [f32::INFINITY, 0.0, 0.0])
        .is_err());
    assert!(history.is_empty());
    assert_eq!(doc.tile(), &original);
}
