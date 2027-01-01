## ✅ Definitions

### Definition of Ready

A work item may enter the **Ready** column only when:

1. It has a milestone reference (`M-NNNN`).
2. Its acceptance criteria are testable and unambiguous.
3. All of its dependencies are met (specs exist, crates are
   available, related items are Done).
4. It fits in a single agent session (roughly one focused hour).
5. It has been reviewed by an adversarial pass (see P-003).

### Definition of Done

A work item may enter the **Done** column only when:

1. All acceptance criteria pass.
2. Tests are written and passing (`cargo test`).
3. `cargo clippy --all-targets -- -D warnings` passes.
4. Every public item has rustdoc (`///`).
5. Every new module has `//!` module documentation.
6. The relevant `docs/crates/<crate>.md` entry is updated.
7. The milestone file's checklist is updated.
8. Commit follows the `<type>(<scope>): <desc> (M-NNNN)` convention.
9. If the work touched a format spec, the spec is updated with any
   new facts and its Open Questions table reflects resolved items.
10. A fix has a test that **fails on the parent commit** of the fix
    (OPTS-022). The failure is recorded in the commit body or the work
    item, with the assertion text. A green suite that does not reach the
    fixed code is not evidence for the fix.
11. A skipped gate or test (for example a pre-commit hook skipped with
    `--no-verify` or a docs-only bypass) is logged in the commit body with
    its reason, and the gates it skipped are run and recorded by hand
    (OPTS-023). Commits under `crates/` run the tests by default.
12. A new feature extends the OPTS scripting language, so that scripts can
    control it (project lead, 2026-12-31). Until the host interface exists
    ([ADR-0061](../src/adr/0061-anima-language.md)), the feature's row in the
    [language coverage register](../dev/language-coverage.md) counts. Fixes,
    refactorings, tests and documentation are not features.

The working rules that apply to every agent and human session (worktrees,
builds, gates, merge flow, board updates, attribution) are in
[CLAUDE.md](../../CLAUDE.md).

---
