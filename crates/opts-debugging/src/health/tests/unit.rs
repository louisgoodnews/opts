//! Unit tests of `opts-debugging/src/health.rs`.

use super::*;

#[test]
fn registry_runs_checks_in_sorted_order_and_reports_pass_fail() {
    let mut reg = HealthCheckRegistry::new();
    assert!(reg.is_empty());
    reg.register("storage", || HealthStatus::Fail("read-only".to_owned()));
    reg.register("config", || HealthStatus::Pass);
    assert_eq!(reg.len(), 2);

    let results = reg.run_all();
    assert_eq!(
        results,
        vec![
            HealthCheckResult::pass("config"),
            HealthCheckResult::fail("storage", "read-only"),
        ]
    );
    assert!(!all_passed(&results));
    assert!(all_passed(&results[..1]));
}
