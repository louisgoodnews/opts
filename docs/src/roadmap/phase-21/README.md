# 🧰 Phase 21: Content authoring tooling

*Goal: let an AI agent create OPTS content (scenery objects, vehicles, interiors) in Blender, with the project's documentation and an SDK as its context, and have every result checked by the local CI before it reaches the game.*

**Status:** 📝 Proposed 2026-12-25 (owner request: a toolkit for agents that call Blender). Research and strategy are done; ISS-207 (`66f8554c`) and ISS-209 (`950a43d7`) are done, ISS-208 has started.

## Sequencing (proposed)

1. M-0201 research (ISS-201 to ISS-205): six reports in [docs/dev/research/blender-toolkit/](../../../dev/research/blender-toolkit/).
2. Strategy (ISS-206): one implementation strategy built from the reports, with the options the owner must decide.
3. Implementation issues follow the strategy; none is started before the owner accepts it.

## Milestones

| Milestone | Title | Priority | Issues | Request group |
| :--- | :--- | :--- | :--- | :--- |
| [M-0201](M-0201.md) | Blender agent toolkit: research and strategy | 🟡 Medium | ISS-200 to ISS-206 | (blender) |
