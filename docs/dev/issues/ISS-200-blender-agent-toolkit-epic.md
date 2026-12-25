# ISS-200: Epic: Blender agent toolkit for OPTS content

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../src/roadmap/phase-21/M-0201.md) |
| **Status** | open: proposed 2026-12-25 |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | epic |

## Summary

An AI agent creates OPTS content (scenery objects, vehicles, interiors) in Blender. The toolkit gives the agent an SDK: the documentation for each content type, a Blender-side API, export and validation steps, and checks in the local CI. This epic owns the research stories ISS-201 to ISS-205, the strategy ISS-206 and the implementation issues the strategy creates.

## Children

- ISS-201 to ISS-206 (research and strategy)
- Implementation issues: created by ISS-206

## Acceptance criteria

- Stories ISS-201 to ISS-206 are closed with their reports in `docs/dev/research/blender-toolkit/`.
- An accepted strategy exists and names the owner decisions.
- Implementation issues for the first slice exist and reference this epic.
- No format, game code or asset changes under this epic until the owner accepts the strategy.
