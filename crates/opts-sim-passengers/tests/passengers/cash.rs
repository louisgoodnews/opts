//! The cash desk (M-0156): a passenger pays the pack price, the change follows the OPTS rule, and
//! a short payment is refused.

use super::*;
use std::sync::{Arc, RwLock};

fn coins() -> Vec<f32> {
    vec![0.05, 0.10, 0.50, 1.00, 2.00]
}

fn desk(values: &[f32]) -> SharedCashDesk {
    Arc::new(RwLock::new(CashDesk::new(values)))
}

#[test]
fn a_passenger_pays_the_pack_price_at_the_desk() {
    let mut s = sim(1.0, 0.0, 7);
    let d = desk(&coins());
    s.set_cash_desk(d.clone());
    s.board(30, 3, 0);
    run(&mut s, 40.0, &open());
    let ev = s.take_events();
    let sold = ev
        .iter()
        .find_map(|e| match e {
            Event::Sold {
                price,
                paid,
                change,
                ..
            } => Some((*price, *paid, *change)),
            _ => None,
        })
        .expect("a sale");
    assert!((sold.0 - 2.5).abs() < 1e-6, "the pack price");
    assert!(
        (sold.1 - 2.5).abs() < 1e-6,
        "no coin is 2.50 or more, so the exact price is tendered"
    );
    assert!(sold.2.abs() < 1e-6, "nothing to give back");
    assert!((s.revenue - 2.5).abs() < 1e-6);
    let ledger = d.read().expect("desk").ledger;
    assert_eq!((ledger.sales, ledger.takings_cents), (1, 250));
}

#[test]
fn change_is_composed_largest_coin_first() {
    let mut d = CashDesk::new(&coins());
    let tender = d.tender(1.10);
    assert!(
        (tender - 2.00).abs() < 1e-6,
        "the smallest coin at least 1.10 is 2.00"
    );
    let change = d.sale(1.10, tender).expect("sold");
    assert!((change - 0.90).abs() < 1e-6);
    assert!((d.owed() - 0.90).abs() < 1e-6);
    // 0.90 is 0.50 + 4 x 0.10: the 0.50 first (index 2), then the 0.10s (index 1).
    assert_eq!(d.next_coin(), Some(2));
    assert_eq!(d.give_coin(1), Err(GiveError::OutOfOrder { expected: 2 }));
    assert!((d.give_coin(2).expect("0.50") - 0.50).abs() < 1e-6);
    for _ in 0..4 {
        assert_eq!(d.next_coin(), Some(1));
        d.give_coin(1).expect("0.10");
    }
    assert!(d.owed().abs() < 1e-6);
    assert_eq!(d.give_coin(1), Err(GiveError::NothingOwed));
    assert_eq!(d.ledger.given_cents, 90);
}

#[test]
fn a_short_payment_is_refused_and_nothing_is_owed() {
    let mut d = CashDesk::new(&coins());
    let err = d.sale(2.50, 2.00).expect_err("short");
    assert_eq!(
        err,
        SaleError::Short {
            price_cents: 250,
            tendered_cents: 200
        }
    );
    assert_eq!(d.ledger.refused, 1);
    assert_eq!(d.ledger.sales, 0);
    assert!(d.owed().abs() < 1e-6);
}

#[test]
fn a_sum_no_coin_makes_up_stays_with_the_desk() {
    let mut d = CashDesk::new(&[0.10]);
    let change = d.sale(1.00, 1.03).expect("sold");
    assert!((change - 0.03).abs() < 1e-6, "the change is reported");
    assert!(d.owed().abs() < 1e-6, "no coin makes 0.03");
    assert_eq!(d.ledger.kept_cents, 3);
}
