//! Unit tests of `opts-world-load/src/rail/ai/tracks.rs`.

use super::*;

fn set(ids: &[u64]) -> Option<Arc<HashSet<u64>>> {
    Some(Arc::new(ids.iter().copied().collect()))
}

#[test]
fn schwebebahn_spec_is_never_placed_on_an_ordinary_rail_lane() {
    // Spec 0: the suspension track's elements; spec 1: an ordinary railroad; spec 2: no data.
    let tracks = [set(&[101, 102]), set(&[201]), None];
    assert_eq!(
        fitting_specs(&tracks, 3, 201),
        vec![1, 2],
        "a lane of the ordinary railroad (element 201) must not take the suspension spec 0"
    );
    assert_eq!(
        fitting_specs(&tracks, 3, 102),
        vec![0, 2],
        "a suspension lane (element 102) takes spec 0 and the unrestricted spec 2"
    );
    assert_eq!(
        fitting_specs(&tracks, 3, 0),
        vec![2],
        "a lane without a source element takes only the unrestricted spec"
    );
}
