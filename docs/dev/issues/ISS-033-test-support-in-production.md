# ISS-033: Test support in the production library and dead-code allows

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-033 (local register: [issues-2026-11-18](../../audit/issues-2026-11-18.md)) |
| **Severity** | minor (architecture, test hygiene) |
| **Milestone** | [M-0040](../../src/roadmap/phase-5/M-0040.md) Code-quality debt (test support feature-gated 2026-10-11, commit 28249ea8); the structure ratchet is [M-0147](../../src/roadmap/phase-15/README.md) |
| **Audit** | Project audit 2026-11-18, architecture 6 (PRJ-13) |
| **Status** | done 2026-12-02 in `471ae479` (gate, feature, optional `image`, removal check) and `5e324f63` (`test-support` under [dev-dependencies] in opts-game and opts-bevy). Gate `cargo test --workspace --all-features --no-fail-fast`: 497 test binaries, 3594 passed, 0 failed, 8 ignored; `scenes::screens_match_their_goldens_at_1280x720` passes; `cargo check --workspace --all-targets` without features passes; structure, crate graph and roadmap audits pass. Both dead-code allows were already resolved before this change (Problem 2). Decision 0030 (`docs/decisions/0030-opts-gui-test-support-feature.md`) records option b. |

## Problem

The 2026-11-18 audit found two things in the production code.

1. `pub mod testing;` at `crates/opts-gui/src/lib.rs:25` (the 2026-11-18 audit named `opts-game/src/catalogue_service.rs`, where that module is gone) was compiled into every build of opts-gui, so the test helpers and the PNG decoder reached the opts-bevy and opts-game production builds. No production code uses it. Fixed: it is now `#[cfg(any(test, feature = "test-support"))]`, `opts-gui` declares `test-support = ["dep:image"]` with `image` optional, and the five opts-gui integration tests that use it declare `required-features = ["test-support"]`. opts-game and opts-bevy enable the feature under `[dev-dependencies]`.
2. Two non-test `dead_code` allows:
   - `crates/opts-bevy/src/control/mod.rs` (line 56-57): `#[allow(dead_code)] struct ServerGuard(ServerHandle)`. The field is never read; it keeps the control server alive for the app's lifetime. Resolved before this change: the allow is gone (the field is `_handle`).
   - `crates/opts-game/src/help/controls.rs` (line 15-16): `#[cfg_attr(not(test), allow(dead_code))]` on `Binding`. The fields `keys` and `source` are read only by the tests in that file. Resolved before this change: the allow has the justification comment.

## Work

1. Confirm the gate: a production build without `test-support` has no `testing` module; `cargo test -p opts-game` passes. Done (see Status).
2. Try to remove each allow. Justify in a one-line comment what cannot be removed.
3. Removal check: drop the `cfg` gate for one build and show that the production build then compiles the module, then restore with `git checkout`. Done: a temporary `compile_error!` at the top of `testing/mod.rs` made `cargo check -p opts-gui --features test-support` fail and `cargo check -p opts-gui` pass; the file was restored.
4. Update this page, the register row and the board line in the same commit as the code.

## Done when

- The production build (`cargo-lowmem.sh build -p opts-game`) succeeds without the feature, and `cargo-lowmem.sh test -p opts-game` passes.
- Each dead-code allow is either removed, or has a one-line comment that says why it stays.
- The removal check shows the production build change when the gate is removed, and the tree is restored.
- Board line and register row set to done with the commit hash.
