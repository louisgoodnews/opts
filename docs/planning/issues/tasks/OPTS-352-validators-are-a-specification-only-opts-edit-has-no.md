---
id: OPTS-352
type: task
title: "Validators are a specification only: opts-edit has no validate module, and CheckKind has no mesh or texture kind"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: OPTS-200
blocked_by: []
relates_to: [OPTS-202]
commits: []
labels: [docs, research]
created: 2027-01-01
updated: 2027-01-01
---

# OPTS-352: Validators are a specification only: opts-edit has no validate module, and CheckKind has no mesh or texture kind

## Description

Gap G14 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`docs/src/editor/validation.md` lists SCO-001, VEH-002, AST-002 and REF-005, but `crates/opts-edit/src` has no validate module. `CheckKind` (`crates/opts-importer/src/check.rs:14-30`) has no mesh or texture kind, so `.o3d` and textures are never checked on hot reload.

## Done when

- [ ] Each rule in `validation.md` is either implemented with a test, or its page says it is a specification only, with a link to this ticket.
- [ ] `CheckKind` has a mesh kind and a texture kind, and hot reload runs them, with a test that a damaged `.o3d` is reported.
- [ ] The implementation is checked with the merge check (`python scripts/local_ci.py --changed --strict`).

## Resolution

Open.
