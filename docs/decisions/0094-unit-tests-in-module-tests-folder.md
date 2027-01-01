# 0094: Unit tests live in `<module>/tests/*.rs`

| Field | Value |
| :--- | :--- |
| **Status** | Accepted |
| **Date** | 2027-01-01 |
| **Decided by** | Project lead |
| **Ticket** | [OPTS-337](../planning/issues/tasks/OPTS-337-unit-tests-into-module-tests-folder.md) |
| **Supersedes in part** | [0059](0059-template-alignment-decisions.md) D3 (tests stay in the file they test) |

## Decision

1. A unit test module is not written inline. It lives in `<module>/tests/*.rs`, next to the module it tests:
   for `src/foo.rs`, the file is `src/foo/tests/unit.rs`; for a module root (`lib.rs`, `main.rs`, `mod.rs`),
   it is `<dir>/tests/unit.rs`.
2. The module file declares it as a child module:
   `#[cfg(test)] #[path = "foo/tests/unit.rs"] mod tests;`. Because the test module is a child of the module
   it tests, private items stay reachable from the tests.
3. An integration test (public API only) lives in the `tests/` folder at the root of its crate.

## Why

The template (`agentic-starter-for-rust`) places tests in a `tests/` folder of each module. OPTS has
577 inline test modules, and the owner asked for the template's placement. An integration-only `tests/`
folder would not reach private items, so the unit tests keep access through the `#[path]` child module.

## Consequences

- Size and line rules count code lines of the production file; the test file is a separate file.
- `scripts/migration/move_inline_tests.py` moves the inline modules and is kept until none are left; `--check` fails while one remains.
- The rules in [docs/rules/testing.md](../rules/testing.md) follow this decision.
