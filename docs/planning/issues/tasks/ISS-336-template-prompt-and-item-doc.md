---
id: ISS-336
type: task
title: "Adopt the template's standard-crates prompt and item-doc template, or record why not"
status: done
resolution: completed
priority: low
severity: null
milestone: null
epic: ISS-152
blocked_by: []
relates_to: [ISS-333, ISS-152]
commits: [3e9f1a4d]
labels: [docs, template]
created: 2027-01-01
updated: 2027-01-01
---

# ISS-336: Adopt the template's standard-crates prompt and item-doc template, or record why not
## Description

Two template files are missing from OPTS (found by [ISS-333](../../../dev/research/iss333-template-comparison-2027-01-01.md)):

1. `docs/prompts/standard-crates.md`: the prompt that creates the three standard crates. The rule is in `docs/rules/rust.md` (line 46), but the prompt is the way a new project gets the crates. OPTS has them already (ISS-152), so the prompt is a reference for new crates.
2. `docs/templates/item-doc.md`: the template for documenting a public item (kind, crate, source line, visibility, purpose). OPTS requires rustdoc on every public item (BOARD DoD 4 and 5), and this template gives a shape for the `//!` and item docs.

## Done when

- [x] Each file is either adopted in OPTS's words (paths and crate names changed to `opts-*`) or declined with a reason in [0093](../../../decisions/0093-template-structure-adopted.md).
- [x] If adopted, `docs/prompts/README.md` and `docs/templates/README.md` list the new file.
- [x] Links are checked (`python3 scripts/check_links.py`).

## Notes

- Documentation only. No code.
