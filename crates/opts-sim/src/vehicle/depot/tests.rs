//! The depot service (M-0158): the wash and the timed tanking, each refused away from a depot and
//! while the vehicle moves.

use super::*;
use crate::vehicle::fuel::{FuelKind, FuelMode};

fn at_depot_stopped() -> DepotContext {
    DepotContext {
        at_depot: true,
        speed_m_s: 0.0,
    }
}

fn half_empty_diesel() -> FuelState {
    FuelState {
        kind: FuelKind::Diesel,
        capacity: 240.0,
        content: 120.0,
        mode: FuelMode::Realistic,
        script_owned: false,
    }
}

#[test]
fn a_wash_at_a_stopped_depot_clears_the_dirt() {
    let mut s = VehicleSurface {
        dirt: 0.8,
        ..VehicleSurface::default()
    };
    assert_eq!(wash(&mut s, 100.0, at_depot_stopped()), Ok(()));
    assert_eq!(s.dirt, 0.0);
    assert_eq!(s.wiped_at, Some(100.0));
}

#[test]
fn a_wash_away_from_a_depot_is_refused_and_keeps_the_dirt() {
    let mut s = VehicleSurface {
        dirt: 0.8,
        ..VehicleSurface::default()
    };
    let away = DepotContext {
        at_depot: false,
        speed_m_s: 0.0,
    };
    assert_eq!(wash(&mut s, 100.0, away), Err(DepotRefusal::NotAtDepot));
    assert_eq!(s.dirt, 0.8);
    assert_eq!(s.wiped_at, None);
}

#[test]
fn a_wash_while_moving_is_refused() {
    let mut s = VehicleSurface {
        dirt: 0.8,
        ..VehicleSurface::default()
    };
    let moving = DepotContext {
        at_depot: true,
        speed_m_s: -2.0,
    };
    assert_eq!(wash(&mut s, 5.0, moving), Err(DepotRefusal::Moving));
    assert_eq!(s.dirt, 0.8);
}

#[test]
fn tanking_takes_the_missing_content_over_the_fill_rate() {
    // 120 units missing at 60 units per minute: two minutes.
    let t = Tanking::start(&half_empty_diesel(), at_depot_stopped()).expect("at a depot");
    assert!((t.seconds_left - 120.0).abs() < 1e-4);
}

#[test]
fn tanking_refills_only_when_its_time_has_run_out() {
    let mut fuel = half_empty_diesel();
    let mut t = Tanking::start(&fuel, at_depot_stopped()).expect("at a depot");
    assert!(!t.step(&mut fuel, 60.0), "one minute of two is not done");
    assert_eq!(fuel.content, 120.0, "the store fills only at the end");
    assert!(t.step(&mut fuel, 60.0));
    assert_eq!(fuel.content, fuel.capacity);
    assert_eq!(t.seconds_left, 0.0);
}

#[test]
fn a_full_store_takes_no_time() {
    let fuel = FuelState::full(FuelKind::Diesel, 240.0);
    let t = Tanking::start(&fuel, at_depot_stopped()).expect("at a depot");
    assert_eq!(t.seconds_left, 0.0);
}

#[test]
fn tanking_away_from_a_depot_or_while_moving_is_refused() {
    let fuel = half_empty_diesel();
    let away = DepotContext {
        at_depot: false,
        speed_m_s: 0.0,
    };
    assert_eq!(Tanking::start(&fuel, away), Err(DepotRefusal::NotAtDepot));
    let moving = DepotContext {
        at_depot: true,
        speed_m_s: 3.0,
    };
    assert_eq!(Tanking::start(&fuel, moving), Err(DepotRefusal::Moving));
}

#[test]
fn a_slow_creep_below_the_stopped_speed_still_counts_as_stopped() {
    let ctx = DepotContext {
        at_depot: true,
        speed_m_s: STOPPED_BELOW_M_S * 0.5,
    };
    assert_eq!(ctx.check(), Ok(()));
}

#[test]
fn a_bus_at_a_placed_depot_object_is_at_a_depot() {
    let places = [Vec2::new(100.0, 200.0)];
    let ctx = DepotContext::at_places(&places, Vec2::new(103.0, 198.0), 0.0);
    assert!(ctx.at_depot);
    assert_eq!(ctx.check(), Ok(()));
}

#[test]
fn a_bus_away_from_every_depot_place_is_not_at_a_depot() {
    let places = [Vec2::new(100.0, 200.0), Vec2::new(-50.0, 0.0)];
    let ctx = DepotContext::at_places(&places, Vec2::new(160.0, 200.0), 0.0);
    assert!(!ctx.at_depot);
    assert_eq!(ctx.check(), Err(DepotRefusal::NotAtDepot));
    assert!(
        !at_depot_place(&[], Vec2::ZERO),
        "no depot places on the map"
    );
}

#[test]
fn a_moving_bus_at_a_depot_place_is_still_refused() {
    let places = [Vec2::new(0.0, 0.0)];
    let ctx = DepotContext::at_places(&places, Vec2::ZERO, 3.0);
    assert_eq!(ctx.check(), Err(DepotRefusal::Moving));
}
