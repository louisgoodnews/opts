//! Stop-dependent fares (M-0170, decision 0035): the price of a ride from a boarding stop to an
//! alighting stop, read from the map's [`TicketBook`].
//!
//! Pure logic, no money: the cash desk (M-0156) takes the price of the [`Fare`] it is given.
//! [`FareRule::ByStops`] counts the stops ridden and buys the cheapest single-ride ticket that
//! covers them (`max_stations`, `0` = any number). A day ticket (`dayticket` on `[ticket_2]`)
//! covers a day, not one ride, so it never prices a ride. [`FareRule::ByZones`] is not built:
//! no zone data exists in the map, the ticket pack or `Busstops.cfg`, so it returns
//! [`FareError::ZonesNotBuilt`] instead of a price.

use super::TicketBook;
use tracing::debug;

/// A stop of a trip, in running order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FareStop {
    /// Station id (`Busstops.cfg`), unique per map.
    pub station: u32,
}

/// The rule that sets a ride's price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FareRule {
    /// The cheapest single-ride ticket that covers the stops ridden.
    ByStops,
    /// Zone fares. Not built: no zone source exists yet, so it never prices a ride.
    ByZones,
}

/// The fare of one ride.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fare {
    /// Index of the ticket in the book.
    pub ticket: usize,
    /// Price in the currency's main unit.
    pub price: f32,
    /// Stops ridden after boarding.
    pub stops: u32,
}

/// Why a ride has no fare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FareError {
    /// The ride is empty, runs backwards or leaves the trip.
    NotForward,
    /// No single-ride ticket of the passenger's age covers the stops.
    NoTicket,
    /// [`FareRule::ByZones`] is asked for, and zone fares are not built.
    ZonesNotBuilt,
}

/// The fare for riding from `trip[board]` to `trip[alight]`.
///
/// # Errors
/// [`FareError::NotForward`] when the ride is empty, runs backwards or leaves the trip;
/// [`FareError::ZonesNotBuilt`] for [`FareRule::ByZones`]; [`FareError::NoTicket`] when no
/// single-ride ticket of `age` covers the stops.
pub fn fare_for_ride(
    book: &TicketBook,
    age: u32,
    trip: &[FareStop],
    board: usize,
    alight: usize,
    rule: FareRule,
) -> Result<Fare, FareError> {
    if board >= alight || alight >= trip.len() {
        return Err(FareError::NotForward);
    }
    if rule == FareRule::ByZones {
        return Err(FareError::ZonesNotBuilt);
    }
    let stops = u32::try_from(alight - board).map_err(|_| FareError::NotForward)?;
    let ticket = cheapest_covering(book, age, stops).ok_or(FareError::NoTicket)?;
    let price = book.price(ticket).ok_or(FareError::NoTicket)?;
    debug!(
        board = trip[board].station,
        alight = trip[alight].station,
        fare = price,
        rule = ?rule,
        ticket,
        stops,
        "fare computed"
    );
    Ok(Fare {
        ticket,
        price,
        stops,
    })
}

/// The index of the cheapest single-ride ticket that covers `stops` stops. Day tickets are
/// excluded.
fn cheapest_covering(book: &TicketBook, age: u32, stops: u32) -> Option<usize> {
    book.eligible(age, stops)
        .filter(|(_, t)| !t.day_ticket)
        .min_by(|(_, a), (_, b)| a.value.total_cmp(&b.value))
        .map(|(i, _)| i)
}
