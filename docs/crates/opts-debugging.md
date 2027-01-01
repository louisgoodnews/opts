# `opts-debugging`

| Metadata | Value |
| :--- | :--- |
| **Layer** | L0 · Foundation (next to `opts-logging`) |
| **Role** | Runtime debugging toolkit: invariants, crash reports, timing spans, introspection snapshots, health checks |
| **Kind** | Library (`opts_debugging`) |
| **Status** | 🟢 Implemented (std-only; decision 0058 / D4) |
| **Tracking** | [OPTS-152](../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md) Story D, [M-0182](../src/roadmap/phase-19/M-0182.md) |

## 🎯 Purpose

`opts-debugging` provides runtime diagnostics with **zero external dependencies** (std-only) so any
layer may depend on it without pulling in Bevy or `tracing`. Frame/trace file readers remain in
`opts-debugger` (decision D3).

## 🧩 Modules

| Module | Responsibility |
| :--- | :--- |
| `invariant` | `invariant!`, `invariant_eq!`, `invariant_ne!` (active in debug builds or with feature `invariants`) |
| `crash` | Panic hook (`install_panic_hook`), `write_panic_report`, command-line and configuration redaction, bounded `RecentLines` ring |
| `timing` | `TimingSpan`, `TimingReport`, `timed` — lightweight wall-clock duration measurements with optional sink callback |
| `introspect` | `SnapshotRegistry`, `Snapshot`, `SnapshotValue` — named data-only snapshot providers with std-only JSON encoding |
| `health` | `HealthCheckRegistry`, `HealthCheckResult`, `HealthStatus`, `all_passed` — named pass/fail checks |

## 🔗 Related

[opts-cli](opts-cli.md) · [opts-logging](opts-logging.md) · [decision 0058](../decisions/0058-iss152-d4-standard-crate-dependencies.md)
