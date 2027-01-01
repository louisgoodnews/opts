//! Unit tests of `opts-fleet-number/src/lib.rs`.

use super::*;

#[test]
fn the_seed_draws_a_number_of_the_list() {
    let pool = RegistrationPool::parse("9210\r\n9338\r\n").expect("pool");
    assert_eq!(pick(&pool, 0).as_deref(), Some("9210"));
    assert_eq!(pick(&pool, 7).as_deref(), Some("9338"));
    assert_eq!(
        pick(&pool, 7),
        pick(&pool, 7),
        "the same seed, the same number"
    );
}
