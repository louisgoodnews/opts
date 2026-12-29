//! `debug.dump` and `debug.check`: remote introspection snapshots and health checks backed by
//! `opts-debugging` (ISS-152 Story D, protocol 1.41.0).

use bevy::ecs::world::World;
use bevy::prelude::Resource;
use opts_cli::protocol::PROTOCOL_VERSION;
use opts_debugging::health::{all_passed, HealthCheckRegistry, HealthStatus};
use opts_debugging::introspect::{Snapshot, SnapshotRegistry, SnapshotValue};
use serde_json::{json, Map, Value};

use crate::control::state::{ControlRegistry, Outcome};

/// Bevy resource holding registered `opts-debugging` snapshot providers and health checks.
#[derive(Resource)]
pub struct DebugDiagnostics {
    /// Named data-only snapshot providers served by `debug.dump`.
    pub snapshots: SnapshotRegistry,
    /// Named pass/fail health checks served by `debug.check`.
    pub checks: HealthCheckRegistry,
}

impl Default for DebugDiagnostics {
    fn default() -> Self {
        let mut snapshots = SnapshotRegistry::new();
        snapshots.register("build", || {
            Snapshot::new()
                .with("opts_bevy", env!("CARGO_PKG_VERSION"))
                .with("protocol_version", PROTOCOL_VERSION)
                .with("invariants_feature", opts_debugging::INVARIANTS_FEATURE)
        });

        let mut checks = HealthCheckRegistry::new();
        checks.register("protocol_version", || {
            if PROTOCOL_VERSION.is_empty() {
                HealthStatus::Fail("protocol version is empty".to_owned())
            } else {
                HealthStatus::Pass
            }
        });

        Self { snapshots, checks }
    }
}

/// Registers `debug.dump` and `debug.check`.
pub fn register(r: &mut ControlRegistry) {
    r.register("debug.dump", debug_dump);
    r.register("debug.check", debug_check);
}

fn debug_dump(world: &mut World, _params: &Value) -> Outcome {
    let default_diag;
    let diag = match world.get_resource::<DebugDiagnostics>() {
        Some(res) => res,
        None => {
            default_diag = DebugDiagnostics::default();
            &default_diag
        }
    };
    let snapshots: Map<String, Value> = diag
        .snapshots
        .collect()
        .into_iter()
        .map(|(name, snap)| {
            let fields = snap
                .fields
                .into_iter()
                .map(|(k, v)| (k, value_to_json(v)))
                .collect();
            (name, Value::Object(fields))
        })
        .collect();
    Outcome::ok(json!({ "snapshots": snapshots }))
}

fn debug_check(world: &mut World, _params: &Value) -> Outcome {
    let default_diag;
    let diag = match world.get_resource::<DebugDiagnostics>() {
        Some(res) => res,
        None => {
            default_diag = DebugDiagnostics::default();
            &default_diag
        }
    };
    let results = diag.checks.run_all();
    let ok = all_passed(&results);
    let checks: Vec<Value> = results
        .iter()
        .map(|r| match &r.status {
            HealthStatus::Pass => json!({ "name": r.name, "status": "pass" }),
            HealthStatus::Fail(reason) => {
                json!({ "name": r.name, "status": "fail", "reason": reason })
            }
        })
        .collect();
    Outcome::ok(json!({ "ok": ok, "checks": checks }))
}

fn value_to_json(value: SnapshotValue) -> Value {
    match value {
        SnapshotValue::Bool(b) => Value::Bool(b),
        SnapshotValue::Int(n) => Value::Number(n.into()),
        SnapshotValue::Float(f) => {
            serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)
        }
        SnapshotValue::Text(s) => Value::String(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_and_check_answer_with_default_diagnostics() {
        let mut world = World::new();
        let Outcome::Done(Ok(dump)) = debug_dump(&mut world, &Value::Null) else {
            panic!("expected Ok dump");
        };
        assert_eq!(
            dump["snapshots"]["build"]["protocol_version"],
            PROTOCOL_VERSION
        );

        let Outcome::Done(Ok(check)) = debug_check(&mut world, &Value::Null) else {
            panic!("expected Ok check");
        };
        assert_eq!(check["ok"], true);
        assert!(check["checks"].is_array());
    }
}
