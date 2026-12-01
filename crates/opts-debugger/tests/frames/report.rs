//! The text report: the low, the median and the rows it states.

use opts_debugger::frames::{frames_report, Format};

use super::*;

#[test]
fn report_states_the_low_and_the_rows() {
    let text = csv_of(&[0.010, 0.020, 0.030, 0.040, 1.000]);
    let report = frames_report(&text, Format::Csv, 2, 2).expect("report");
    assert!(report.contains("median:      30.000 ms"));
    assert!(report.contains("1 % low:     1000.000 ms"));
    assert!(report.contains("mean of the slowest 1 frames"));
    assert!(report.contains("windows of 2 frames"));
}
