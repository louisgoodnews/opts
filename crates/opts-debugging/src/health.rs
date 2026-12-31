//! Named runtime health checks (ISS-152 story D).
//!
//! Each check returns [`HealthStatus::Pass`] or [`HealthStatus::Fail`] with a human-readable
//! reason. [`HealthCheckRegistry::run_all`] runs every registered check in sorted name order
//! so commands such as `opts-cli debug check` can report overall health without external crates.

use std::collections::BTreeMap;

/// Pass/fail outcome of one health check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthStatus {
    /// The check passed.
    Pass,
    /// The check failed with the given explanation.
    Fail(String),
}

impl HealthStatus {
    /// Returns `true` when the check passed.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self, Self::Pass)
    }
}

/// The result of executing a single named health check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthCheckResult {
    /// Name of the check.
    pub name: String,
    /// Pass/fail outcome and optional failure reason.
    pub status: HealthStatus,
}

impl HealthCheckResult {
    /// Creates a passing result for `name`.
    #[must_use]
    pub fn pass(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status: HealthStatus::Pass,
        }
    }

    /// Creates a failing result for `name` with `reason`.
    #[must_use]
    pub fn fail(name: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status: HealthStatus::Fail(reason.into()),
        }
    }
}

/// Returns `true` when every result in `results` passed.
#[must_use]
pub fn all_passed(results: &[HealthCheckResult]) -> bool {
    results.iter().all(|r| r.status.is_pass())
}

type CheckFn = Box<dyn Fn() -> HealthStatus + Send + Sync>;

/// Registry of named health checks, executed in sorted name order.
#[derive(Default)]
pub struct HealthCheckRegistry {
    checks: BTreeMap<String, CheckFn>,
}

impl HealthCheckRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a named check, replacing any earlier check with the same name.
    pub fn register<F>(&mut self, name: impl Into<String>, check: F)
    where
        F: Fn() -> HealthStatus + Send + Sync + 'static,
    {
        self.checks.insert(name.into(), Box::new(check));
    }

    /// Returns the number of registered checks.
    #[must_use]
    pub fn len(&self) -> usize {
        self.checks.len()
    }

    /// Returns `true` when no checks are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.checks.is_empty()
    }

    /// Runs every registered check in sorted name order.
    #[must_use]
    pub fn run_all(&self) -> Vec<HealthCheckResult> {
        self.checks
            .iter()
            .map(|(name, f)| HealthCheckResult {
                name: name.clone(),
                status: f(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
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
}
