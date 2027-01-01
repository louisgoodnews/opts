---
id: OPTS-333
type: task
title: "Check the repository layout against the current Agentic Starter for Rust template and list the remaining gaps"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0182
epic: OPTS-152
blocked_by: []
relates_to: [OPTS-152, OPTS-332]
commits: [fa765249]
labels: [planning, research]
created: 2027-01-01
updated: 2027-01-01
---

# OPTS-333: Check the repository layout against the current Agentic Starter for Rust template and list the remaining gaps
## Description

The folder layout was adopted from the template project with [decision 0093](../../../decisions/0093-template-structure-adopted.md): `docs/planning/`, `docs/rules/`, `docs/agents/`, `docs/prompts/`, `docs/templates/`, `docs/guides/`, `WORKFLOW.md`, `WELCOME.md`, `scripts/planning/` and `scripts/agents/`. OPTS-152 (epic, done) aligned the standard crates.

The check of 2027-01-01 could not finish this: the template copy `local/agentic-starter-for-rust-main` is not in the container (it was untracked in the repository, see OPTS-152). So it is not known whether the template has changed since 0093 or which of its folders OPTS still lacks.

## Done when

- [x] The owner provides the template (path or repository) to the checking agent, or the checking agent gets it from the source the owner names.
- [x] A table compares every template folder and rule file with the OPTS file, with one line per difference: adopted, adapted (say how), missing, or not wanted (cite a decision).
- [x] Each missing item that is wanted becomes its own ticket, and each not-wanted item gets a decision line in 0093 or a new decision.
- [x] The result is a file in `docs/dev/research/` and a short summary on this ticket.

## Notes

- Result: the report is `docs/dev/research/iss333-template-comparison-2027-01-01.md`. Wanted gaps are [OPTS-335](OPTS-335-rustfmt-toml-from-template.md) and [OPTS-336](OPTS-336-template-prompt-and-item-doc.md); not-wanted items are in the 0093 addendum.
- The template copy was found at `local/agentic-starter-for-rust` after the clone of this session (`e422ec3`).

- Blocked by the missing template copy, not by code. It needs no build.
