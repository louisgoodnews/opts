//! Stop-dependent fares (M-0170, decision 0035): the ticket and price of a ride from the pack's
//! `[ticket]` values, the day-ticket exclusion, and the refusal of the zone rule.
//!
//! The pack is the Berlin_1 shape: a short-distance ticket for up to 6 stops at 1.70, the full
//! ticket for any number of stops at 2.70, and a day ticket at 1.50 that must never price a
//! single ride.

use opts_sim_passengers::passengers::*;

const SHORT: usize = 0;
const FULL: usize = 1;
const DAY: usize = 2;

fn ticket(value: f32, max_stations: u32, day_ticket: bool) -> Ticket {
    Ticket {
        display: String::new(),
        value,
        age_min: 0,
        age_max: 120,
        max_stations,
        probability: 1.0,
        day_ticket,
    }
}

fn berlin_pack() -> TicketBook {
    TicketBook {
        voice: None,
        behaviour: Behaviour::default(),
        tickets: vec![
            ticket(1.70, 6, false),
            ticket(2.70, 0, false),
            ticket(1.50, 0, true),
        ],
    }
}

/// A run of `n` stops, station ids 10, 11, ... in running order.
fn run(n: u32) -> Vec<FareStop> {
    (0..n).map(|i| FareStop { station: 10 + i }).collect()
}

#[test]
fn a_two_stop_ride_is_priced_from_the_short_ticket() {
    let book = berlin_pack();
    let trip = run(4);
    let fare = fare_for_ride(&book, 30, &trip, 0, 2, FareRule::ByStops)
        .expect("a two-stop ride has a ticket");
    assert_eq!(fare.ticket, SHORT);
    assert_eq!(fare.stops, 2);
    assert!((fare.price - 1.70).abs() < 1e-6, "price {}", fare.price);
}

#[test]
fn a_ride_past_the_short_limit_takes_the_full_ticket() {
    let book = berlin_pack();
    let trip = run(9);
    let fare = fare_for_ride(&book, 30, &trip, 0, 8, FareRule::ByStops)
        .expect("an eight-stop ride has a ticket");
    assert_eq!(fare.ticket, FULL);
    assert!((fare.price - 2.70).abs() < 1e-6, "price {}", fare.price);
}

#[test]
fn a_day_ticket_never_prices_a_single_ride() {
    let book = berlin_pack();
    let trip = run(4);
    let fare = fare_for_ride(&book, 30, &trip, 0, 1, FareRule::ByStops)
        .expect("a one-stop ride has a ticket");
    assert_ne!(
        fare.ticket, DAY,
        "the 1.50 day ticket is cheaper and must not win"
    );
    assert!((fare.price - 1.70).abs() < 1e-6, "price {}", fare.price);
}

#[test]
fn the_fare_feeds_the_cash_desk_price_path() {
    let book = berlin_pack();
    let trip = run(4);
    let fare = fare_for_ride(&book, 30, &trip, 0, 2, FareRule::ByStops).expect("fare");
    let mut desk = CashDesk::new(&[0.10, 0.20, 0.50, 1.00, 2.00, 5.00]);
    let tendered = desk.tender(fare.price);
    assert!((tendered - 2.00).abs() < 1e-6, "tendered {tendered}");
    let change = desk
        .sale(fare.price, tendered)
        .expect("a sale at the tender");
    assert!((change - 0.30).abs() < 1e-6, "change {change}");
}

#[test]
fn the_zone_rule_is_not_built_and_prices_nothing() {
    let book = berlin_pack();
    let trip = run(4);
    assert_eq!(
        fare_for_ride(&book, 30, &trip, 0, 2, FareRule::ByZones),
        Err(FareError::ZonesNotBuilt),
        "ByZones must not return a price until a zone source exists"
    );
}

#[test]
fn an_empty_or_backwards_ride_has_no_fare() {
    let book = berlin_pack();
    let trip = run(4);
    assert_eq!(
        fare_for_ride(&book, 30, &trip, 2, 2, FareRule::ByStops),
        Err(FareError::NotForward)
    );
    assert_eq!(
        fare_for_ride(&book, 30, &trip, 2, 1, FareRule::ByStops),
        Err(FareError::NotForward)
    );
}
