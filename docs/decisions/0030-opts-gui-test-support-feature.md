# 0030: opts-gui's test helpers move behind a test-support feature, not into a new crate

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the research recommendation (option b) |
| **Scope** | OPTS-033; `crates/opts-gui/src/lib.rs` (`pub mod testing`); the `image` dependency |

## Context
`crates/opts-gui/src/lib.rs:25` declares `pub mod testing` with no gate, so the test helpers and the PNG decoder are compiled into every production build of opts-gui, and so into opts-bevy and opts-game. No production code uses it. OPTS-033's text names a module that no longer exists; the live leak is this one.

## Options
a. A dev-only crate depending on opts-gui under dev-dependencies. A new crate needs a layer and Bevy ADR, and cannot serve opts-gui's own unit tests (two copies of the crate).
b. A `test-support` feature on opts-gui gating the module (`cfg(any(test, feature = "test-support"))`), `image` optional and enabled by the feature, dependents enabling it under dev-dependencies. Chosen.
c. Move each helper into the tests that use it. Rejected: duplicates the shared rules and golden helpers.

## Decision
Option b. No new crate, no change to the layer table.

## Consequences
A build without the feature has no `testing` module; the removal check must build without `--all-features`, since the gate's `--all-features` would hide a missing `required-features` entry.
