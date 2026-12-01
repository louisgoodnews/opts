//! The cash desk (M-0156): the money of the ticket sales, the change the desk owes, and the coins
//! the driver gives back. Money is counted in cents, so every sum is exact.
//!
//! The rules here are OPTS's own. OMSI's change composition (Q-MN04) and bill ranges (Q-MN03) are
//! not known, so this is a stated rule, recorded in
//! `docs/decisions/0028-m0156-change-rule.md`:
//! - Tender: a passenger hands over the smallest coin value that is at least the price, or the
//!   exact price when no coin is that large.
//! - Change: composed largest coin first, one coin after another while a coin no larger than the
//!   rest of the change exists. A sum no coin can make up is kept by the desk.
//! - Coins are given in the order of that composition; a coin out of order is refused.

use std::collections::VecDeque;
use std::sync::{Arc, RwLock};

/// A cash desk shared between the passenger simulation and the vehicle's scripts.
pub type SharedCashDesk = Arc<RwLock<CashDesk>>;

/// Why a sale was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaleError {
    /// The tender is below the price: nothing is sold.
    Short {
        /// Price in cents.
        price_cents: i64,
        /// Tender in cents.
        tendered_cents: i64,
    },
}

/// Why a coin was not given as change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GiveError {
    /// No change is owed.
    NothingOwed,
    /// The coin is not the next one of the composition.
    OutOfOrder {
        /// The coin index the composition wants next.
        expected: usize,
    },
}

/// What the desk has done since it was made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ledger {
    /// Sales made.
    pub sales: u32,
    /// Sales refused (a short tender).
    pub refused: u32,
    /// Prices taken, in cents.
    pub takings_cents: i64,
    /// Money handed over, in cents.
    pub tendered_cents: i64,
    /// Change composed for the sales, in cents (given or still owed).
    pub change_cents: i64,
    /// Change no coin could make up, kept by the desk, in cents.
    pub kept_cents: i64,
    /// Coins given as change, in cents.
    pub given_cents: i64,
}

/// The cash desk: the coin values of the map's currency, the change owed, and the ledger.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CashDesk {
    /// Coin values in cents, in the order the map lists them (`GiveChangeCoin` names one by index).
    coins: Vec<i64>,
    /// Coin indices of the change owed, in the order they are to be given.
    pending: VecDeque<usize>,
    /// What the desk has done.
    pub ledger: Ledger,
}

/// Main-unit value to cents, rounded.
fn to_cents(v: f32) -> i64 {
    (f64::from(v) * 100.0).round() as i64
}

/// Cents to the main unit.
fn to_main(cents: i64) -> f32 {
    cents as f32 / 100.0
}

/// The index of the largest coin no larger than `rest` (the lowest index on a tie).
fn largest_fitting(coins: &[i64], rest: i64) -> Option<usize> {
    coins
        .iter()
        .enumerate()
        .filter(|(_, &v)| v > 0 && v <= rest)
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))
        .map(|(i, _)| i)
}

impl CashDesk {
    /// A desk for the coin values `coin_values` (main currency unit, the map's order).
    #[must_use]
    pub fn new(coin_values: &[f32]) -> Self {
        Self {
            coins: coin_values.iter().map(|&v| to_cents(v)).collect(),
            ..Self::default()
        }
    }

    /// The coin the passenger hands over for `price`: the smallest coin value at least the price,
    /// else the exact price (OPTS's tender rule).
    #[must_use]
    pub fn tender(&self, price: f32) -> f32 {
        let p = to_cents(price);
        let tendered = self
            .coins
            .iter()
            .copied()
            .filter(|&v| v >= p)
            .min()
            .unwrap_or(p);
        to_main(tendered)
    }

    /// Sells for `price` against `tendered`. Returns the change composed for it. A short tender is
    /// refused and nothing changes but the refusal count.
    ///
    /// # Errors
    /// [`SaleError::Short`] when `tendered` is below `price`.
    pub fn sale(&mut self, price: f32, tendered: f32) -> Result<f32, SaleError> {
        let (p, t) = (to_cents(price), to_cents(tendered));
        if t < p {
            self.ledger.refused += 1;
            return Err(SaleError::Short {
                price_cents: p,
                tendered_cents: t,
            });
        }
        let mut rest = t - p;
        let mut composed = Vec::new();
        while let Some(i) = largest_fitting(&self.coins, rest) {
            rest -= self.coins[i];
            composed.push(i);
        }
        self.ledger.sales += 1;
        self.ledger.takings_cents += p;
        self.ledger.tendered_cents += t;
        self.ledger.change_cents += t - p - rest;
        self.ledger.kept_cents += rest;
        self.pending.extend(composed);
        Ok(to_main(t - p))
    }

    /// Change owed, in the main unit.
    #[must_use]
    pub fn owed(&self) -> f32 {
        to_main(self.pending.iter().map(|&i| self.coins[i]).sum())
    }

    /// The coin index the driver gives next, if any change is owed.
    #[must_use]
    pub fn next_coin(&self) -> Option<usize> {
        self.pending.front().copied()
    }

    /// Gives coin `index` as change. Returns its value.
    ///
    /// # Errors
    /// [`GiveError::NothingOwed`] when no change is owed, [`GiveError::OutOfOrder`] when `index`
    /// is not the next coin of the composition.
    pub fn give_coin(&mut self, index: usize) -> Result<f32, GiveError> {
        let expected = self.next_coin().ok_or(GiveError::NothingOwed)?;
        if expected != index {
            return Err(GiveError::OutOfOrder { expected });
        }
        self.pending.pop_front();
        let value = self.coins[index];
        self.ledger.given_cents += value;
        Ok(to_main(value))
    }
}
