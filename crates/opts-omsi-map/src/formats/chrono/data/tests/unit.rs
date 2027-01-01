//! Unit tests of `opts-omsi-map/src/formats/chrono/data.rs`.

use super::*;
use crate::formats::map::AiLists;

const BASE: &str = "header comment\r\n\r\n[aigroup_2]\r\nNormalCars\r\n\r\nvehicles\\a.bus\t5\r\n[end]\r\n\r\n***\r\n[aigroup_depot]\r\nHof Spandau\r\nSpandau 1986\r\n\r\n[aigroup_depot_typgroup_2]\r\nvehicles\\SD77.bus\r\n2701\r\n[end]\r\n\r\n[aigroup_depot_typgroup_2]\r\nvehicles\\SD81.bus\r\n2801\r\n[end]\r\n\r\n[aigroup_2]\r\nTrucks\r\nvehicles\\t.ovh\t1\r\n[end]\r\n";

/// Groups replace by group name, depots by depot name, new units are appended, the rest of
/// the base stays.
#[test]
fn update_replaces_groups_and_depots_by_name() {
    let update = "[aigroup_2]\r\nnormalcars\r\n\r\nvehicles\\golf.bus\t7\r\n[end]\r\n\r\n[aigroup_depot]\r\nHof Spandau\r\nSpandau 1990\r\n\r\n[aigroup_depot_typgroup_2]\r\nvehicles\\EN92.bus\r\n6100\r\n[end]\r\n\r\n[aigroup_2]\r\nGDRCars\r\nvehicles\\trabi.ovh\t3\r\n[end]\r\n";
    let merged = merge_ailists(BASE, update);
    assert!(merged.starts_with("header comment"));
    let lists = AiLists::parse(merged.as_bytes());
    let names: Vec<&str> = lists.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, vec!["normalcars", "Trucks", "GDRCars"]);
    assert_eq!(lists.groups[0].entries[0].vehicle, "vehicles\\golf.bus");
    assert!(merged.contains("Spandau 1990") && merged.contains("6100"));
    assert!(
        !merged.contains("Spandau 1986") && !merged.contains("SD81"),
        "{merged}"
    );
    assert!(merged.contains("***"));
    // The depot block was replaced in place: before Trucks.
    assert!(merged.find("6100").unwrap() < merged.find("Trucks").unwrap());
}

#[test]
fn an_empty_update_keeps_the_base() {
    let merged = merge_ailists(BASE, "");
    assert_eq!(
        AiLists::parse(merged.as_bytes()),
        AiLists::parse(BASE.as_bytes())
    );
}
