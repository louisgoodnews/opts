# 🧱 Phase 19: Template Alignment (standard crates)

*Goal: align OPTS to the template project in `local/agentic-starter-for-rust-main`: the three standard crates, `opts-cli` (command protocol for the whole application), `opts-logging` (structured logging per file, module, crate and application) and `opts-debugging` (crash reports, invariants, timing, introspection and health checks), with the template's acceptance rules.*

**Status:** 📝 Proposed 2026-12-09 by the project lead's request. The epic is [OPTS-152](../../../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md). Nothing is implemented yet. The owner decided D1 to D3 on 2026-12-09 (extend `opts-cli`, extend `opts-logging`, keep `opts-debugger` and create `opts-debugging`); D4, the dependency record, comes first.

The checklist is in [`ROADMAP.md`](../../../../ROADMAP.md) (Phase 19); this page holds the details.

## Milestones (execution order)

1. [M-0182 — Standard Crates: cli, logging, debugging](M-0182.md): decisions, then the three crates, the workspace wiring and the documentation rules. Issue [OPTS-152](../../../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md).

## Rules

The template's rules apply: principles and Rust rules in `docs/rules/` of the template, each crate with tests, `///` on every item, a page under `docs/src/`, and files of at most 150 lines (already the OPTS structure rule). The template is read-only input; OPTS keeps its own CLAUDE.md where the two differ.

## Relations

Phase 15 (structure and pre-commit enforcement) provides the line and function limits this phase relies on. The existing `opts-cli` (control-protocol client) and `opts-debugger` (frame and trace tools) are the crates this phase extends or renames, depending on decisions D1 and D3.
