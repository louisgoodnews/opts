//! Unit tests of `opts-holidays/src/calendar.rs`.

use super::*;

#[test]
fn pedestrian_density_factor_respects_day_kind_and_holidays() {
    let holidays = Holidays {
        public: vec![PublicHoliday {
            date: 20261225,
            name: "Christmas".to_owned(),
        }],
        school: vec![SchoolHoliday {
            start: 20260720,
            end: 20260828,
            name: "Sommer".to_owned(),
        }],
    };
    assert_eq!(holidays.pedestrian_density_factor(20261222), 1.0); // Tuesday
    assert_eq!(holidays.pedestrian_density_factor(20260721), 0.85); // School-holiday Tuesday
    assert_eq!(holidays.pedestrian_density_factor(20261226), 0.8); // Saturday
    assert_eq!(holidays.pedestrian_density_factor(20261227), 0.6); // Sunday
    assert_eq!(holidays.pedestrian_density_factor(20261225), 0.6); // Public holiday Friday
}
