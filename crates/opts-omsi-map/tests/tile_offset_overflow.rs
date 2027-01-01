//! Regression test for the `.map` tile reader panic found by the `map_tile_parse` fuzz target
//! (OPTS-005). A string-value count of `usize::MAX` after a record field overflowed the end
//! offset (`pos + count`), which panicked. The reader must return an error instead.
//!
//! The input is a synthetic 66-byte spline-attachment record (no OMSI content).

use opts_omsi_map::formats::map::error::MapParseError;
use opts_omsi_map::formats::map::tile::MapTile;

const OVERFLOWING_COUNT_RECORD: &[u8] =
    b"[splineattachement]\n\x08\n[\n7\n8\n4\n8\n8\n4\n\x03\n8\n8\n4\n\x03\n18446744073709551615";

#[test]
fn string_count_that_overflows_the_offset_is_an_error_not_a_panic() {
    let result = MapTile::parse(OVERFLOWING_COUNT_RECORD);
    match result {
        Err(MapParseError::InvalidNumber { field, .. }) => {
            assert_eq!(field, "string value count");
        }
        other => panic!("expected an InvalidNumber error, got {other:?}"),
    }
}
