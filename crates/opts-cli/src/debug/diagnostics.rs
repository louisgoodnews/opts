//! Client-side introspection (`debug dump`) and health checks (`debug check`) built on
//! `opts-debugging`'s registries (OPTS-152 story D, OPTS-192).

use opts_debugging::health::{all_passed, HealthCheckRegistry, HealthStatus};
use opts_debugging::introspect::{Snapshot, SnapshotRegistry, SnapshotValue};
use serde_json::{json, Map, Value};

use crate::client::ClientConfig;
use crate::exit;
use crate::output::{render_result, OutputMode};
use crate::protocol::PROTOCOL_VERSION;
use crate::run::out;

/// Builds the default snapshot registry for the local `opts-cli` client.
#[must_use]
pub fn client_snapshots(config: &ClientConfig) -> SnapshotRegistry {
    let host = config.host.clone();
    let port = i64::from(config.port);
    let timeout_ms = i64::try_from(config.timeout.as_millis()).unwrap_or(i64::MAX);
    let token_set = config.token.is_some();

    let mut reg = SnapshotRegistry::new();
    reg.register("build", || {
        Snapshot::new()
            .with("opts_cli", env!("CARGO_PKG_VERSION"))
            .with("protocol_version", PROTOCOL_VERSION)
            .with("rust_version", env!("CARGO_PKG_RUST_VERSION"))
            .with("invariants_feature", opts_debugging::INVARIANTS_FEATURE)
    });
    reg.register("client", move || {
        Snapshot::new()
            .with("host", host.as_str())
            .with("port", port)
            .with("timeout_ms", timeout_ms)
            .with("token_set", token_set)
    });
    reg
}

/// Builds the default health-check registry for the local `opts-cli` client.
#[must_use]
pub fn client_health_checks(config: &ClientConfig) -> HealthCheckRegistry {
    let host = config.host.clone();
    let port = config.port;
    let timeout_ms = config.timeout.as_millis();

    let mut reg = HealthCheckRegistry::new();
    reg.register("host_non_empty", move || {
        pass_if(!host.trim().is_empty(), "host is empty")
    });
    reg.register("port_nonzero", move || {
        pass_if(port > 0, "port must be greater than 0")
    });
    reg.register("protocol_version", || {
        pass_if(!PROTOCOL_VERSION.is_empty(), "protocol version is empty")
    });
    reg.register("timeout_nonzero", move || {
        pass_if(timeout_ms > 0, "timeout must be greater than 0")
    });
    reg
}

fn pass_if(cond: bool, msg: &str) -> HealthStatus {
    if cond {
        HealthStatus::Pass
    } else {
        HealthStatus::Fail(msg.to_owned())
    }
}

/// Runs `debug dump` and prints all collected snapshots as human text or JSON.
#[must_use]
pub fn dump(mode: OutputMode, args: &[String], config: &ClientConfig) -> u8 {
    if !args.is_empty() {
        errln!("`debug dump` takes no arguments");
        return exit::USAGE;
    }
    let snapshots = client_snapshots(config).collect();
    match mode {
        OutputMode::Json => {
            let map: Map<String, Value> = snapshots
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
            if let Some(text) = render_result(mode, "debug.dump", &Value::Object(map)) {
                out(&text);
            }
        }
        OutputMode::Human => {
            for (name, snap) in snapshots {
                out(&format!("[{name}]"));
                for (k, v) in snap.fields {
                    out(&format!("{k}: {}", value_to_json(v)));
                }
            }
        }
        OutputMode::Quiet => {}
    }
    exit::SUCCESS
}

/// Runs `debug check` and returns `0` when all checks pass or `1` when any fail.
#[must_use]
pub fn check(mode: OutputMode, args: &[String], config: &ClientConfig) -> u8 {
    if !args.is_empty() {
        errln!("`debug check` takes no arguments");
        return exit::USAGE;
    }
    let results = client_health_checks(config).run_all();
    let ok = all_passed(&results);
    match mode {
        OutputMode::Json => {
            let checks: Vec<Value> = results
                .iter()
                .map(|r| match &r.status {
                    HealthStatus::Pass => json!({ "name": r.name, "status": "pass" }),
                    HealthStatus::Fail(reason) => {
                        json!({ "name": r.name, "status": "fail", "reason": reason })
                    }
                })
                .collect();
            if let Some(text) =
                render_result(mode, "debug.check", &json!({ "ok": ok, "checks": checks }))
            {
                out(&text);
            }
        }
        OutputMode::Human => {
            for r in &results {
                match &r.status {
                    HealthStatus::Pass => out(&format!("PASS  {}", r.name)),
                    HealthStatus::Fail(reason) => out(&format!("FAIL  {}: {reason}", r.name)),
                }
            }
        }
        OutputMode::Quiet => {}
    }
    if ok {
        exit::SUCCESS
    } else {
        exit::FAILURE
    }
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
