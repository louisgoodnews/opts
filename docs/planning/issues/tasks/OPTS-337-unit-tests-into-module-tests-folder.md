---
id: OPTS-337
type: task
title: "Move inline unit-test modules to <module>/tests/*.rs (decision 0094)"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: OPTS-152
blocked_by: []
relates_to: [OPTS-333, OPTS-334]
commits: [32f3a4b3]
labels: [structure, template, tests]
created: 2027-01-01
updated: 2027-01-01
---

# OPTS-337: Move inline unit-test modules to <module>/tests/*.rs (decision 0094)
## Description

The owner's rule (2027-01-01): tests live in `{module}/tests/*.rs` inside a crate; integration tests live in
the `tests/` folder at the crate root. Decision [0094](../../../decisions/0094-unit-tests-in-module-tests-folder.md)
records it. 175 files had an inline `#[cfg(test)] mod tests { ... }` block; the move is done by
`scripts/migration/move_inline_tests.py`, which keeps the module a child of the file it tests, so private items
stay reachable. The pilot crate `opts-debounce` passed its 3 tests before the move was applied across the
workspace.

## Done when

- [ ] `python3 scripts/migration/move_inline_tests.py --check` exits 0 (no inline test module left).
- [ ] `cargo test --workspace --all-features --no-fail-fast` runs the same tests as on `origin/master` (same count per crate; record the counts in the commit body).
- [ ] `rustfmt --check` passes for the moved files.
- [ ] `scripts/structure_audit.py` has no new entry: the test files are not production files.
- [ ] Docs that name the old place (`docs/rules/testing.md`, the standards `docs/src/contributing/standards.md` sections 3.10 and 3.14, CLAUDE.md where it names tests) are updated.
- [ ] The merge check of CLAUDE.md section 4 passes on the commit.

## Notes

- The tool is kept until the check is green, then its use is recorded in this ticket.
- Follow-up: [OPTS-338](OPTS-338-opts-book-out-of-docs-src.md) moves the OPTS book out of `docs/src`.
