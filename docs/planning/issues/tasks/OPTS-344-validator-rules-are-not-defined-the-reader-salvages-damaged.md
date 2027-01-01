---
id: OPTS-344
type: task
title: "Validator rules are not defined: the reader salvages damaged files and accepts trailing bytes, but the o3d page defines a strict EOF walk"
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

# OPTS-344: Validator rules are not defined: the reader salvages damaged files and accepts trailing bytes, but the o3d page defines a strict EOF walk

## Description

Gap G6 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

The reader accepts leading junk, text-mode damage and wrapped v1 counts, and it stops at the first unknown tag after the materials so trailing bytes pass (`crates/opts-omsi-binary/src/formats/o3d/parse.rs:26-33`, `:62-110`, `:120-165`). `o3d.md` defines a strict EOF walk. No doc says what a validator must reject.

## Done when

- [ ] `docs/src/editor/validation.md` lists the conditions a mesh validator rejects (trailing bytes, leading junk, wrapped counts), each with a rule id.
- [ ] Each rejected condition has a fixture and a test that fails on the reader's salvage path.
- [ ] The validator is stricter than the reader, and the difference is written down.

## Resolution

Open.
