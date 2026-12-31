# Documentation rules

A stale document is a defect, not a cleanup for later (CLAUDE.md section 10). Style and encoding are in
[documentation-standards.md](../src/contributing/documentation-standards.md).

## Where things go

| Kind of document | Place |
| :--- | :--- |
| The book: specifications, architecture, roadmap, contributing | `docs/src/` (built with mdBook) |
| Architecture decision records | `docs/src/adr/NNNN-title.md` |
| All other decisions | [docs/decisions/](../decisions/README.md)`NNNN-title.md` |
| What a crate is for | `docs/crates/<crate>.md` |
| Board, issues, priority list | [docs/planning/](../planning/README.md) |
| Rules, agent contract, prompts, templates, guides | `docs/rules/`, `docs/agents/`, `docs/prompts/`, `docs/templates/`, `docs/guides/` |
| Research reports and hand-backs | `docs/dev/research/` |
| Ratchet lists of the checks | `docs/dev/*-known.txt` |
| User-visible changes | [CHANGELOG.md](../../CHANGELOG.md) under *Unreleased* |

## Rules

- The specification is written before the code. New findings about an OMSI format go back into its page.
- When a path moves, search for its old name everywhere: links, help tables, `include_str!`, allow-lists and
  ratchet files.
- Relative links resolve. *(script)*
- Every public item has rustdoc and every module has `//!`. The template's page per item under `docs/src/` was not
  adopted (decision 0059, D2).
- Dated notes, audits and decision records keep their wording. Only their link targets are updated.

## Decisions

- A decision that changes the project, its build or how work is run MUST be recorded. Use
  [the template](../templates/decision.md), take the next free number and add a row to the
  [index](../decisions/README.md#index).
- A decision that changes the architecture also gets an ADR. The two number spaces are separate.
- A record is not rewritten later. A new one supersedes it, and the old one gets a link to it.
