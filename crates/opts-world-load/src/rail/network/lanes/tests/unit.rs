//! The lane-to-file table behind the spawn log (OPTS-153): the first file recorded for an id wins.

use super::{record_source_name, source_name};
use std::collections::HashMap;

#[test]
fn source_names_keep_the_first_file_per_id() {
    let mut names = HashMap::new();
    let track = r"Splines\ADDON_Wuppertal\WUP_Schiene.sli";
    let ruede = r"Splines\Ruede\rail_wood_S49.sli";
    record_source_name(&mut names, 4711, track);
    record_source_name(&mut names, 4711, r"Splines\Other.sli");
    record_source_name(&mut names, 9, ruede);
    assert_eq!(source_name(&names, 4711), Some(track));
    assert_eq!(source_name(&names, 9), Some(ruede));
    assert_eq!(source_name(&names, 0), None, "source 0 means no element");
}
