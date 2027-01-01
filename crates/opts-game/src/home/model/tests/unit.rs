//! Unit tests of `opts-game/src/home/model.rs`.

use super::*;

fn inputs(omsi_found: bool, catalogue: CatalogueStatus) -> HomeInputs {
    HomeInputs {
        omsi_found,
        catalogue,
        refreshing: false,
        stage: None,
    }
}

#[test]
fn without_omsi_there_is_a_banner_and_no_drive() {
    let i = inputs(false, CatalogueStatus::Unavailable);
    assert_eq!(i.banner(), Some(HomeBanner::NoOmsi));
    assert_eq!(i.drive_block(), DriveBlock::NoOmsi);
}

#[test]
fn an_empty_catalogue_is_reported_but_a_reading_one_is_not_an_error() {
    let empty = inputs(
        true,
        CatalogueStatus::Ready {
            maps: 0,
            vehicles: 3,
        },
    );
    assert_eq!(empty.banner(), Some(HomeBanner::EmptyCatalogue));
    assert_eq!(empty.drive_block(), DriveBlock::Empty);
    let reading = inputs(true, CatalogueStatus::Reading);
    assert_eq!(reading.banner(), None);
    assert_eq!(reading.drive_block(), DriveBlock::Reading);
}

#[test]
fn a_filled_catalogue_blocks_nothing() {
    let i = inputs(
        true,
        CatalogueStatus::Ready {
            maps: 4,
            vehicles: 9,
        },
    );
    assert_eq!(i.banner(), None);
    assert_eq!(i.drive_block(), DriveBlock::None);
}
