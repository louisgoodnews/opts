---
id: OPTS-270
type: task
title: "Research: findings of the earlier project and the state of the art"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: OPTS-264
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-270: Research: findings of the earlier project and the state of the art

## Description

Two questions.

1. **The owner's earlier project** has already researched a modular system with which an agent rebuilds vehicles from pictures. It is not online at the moment. Take over its findings as soon as it is accessible: what worked, what did not, which parts existed. Do not guess its content before.
2. **State of the art:** camera estimation from single pictures, fitting parametric models to pictures, models that turn pictures into meshes and their licences. The survey of 2026-12-25 ([205](../../../dev/research/blender-toolkit/205-novel-approaches.md)) is the starting point.

## Done when

- [ ] A report in `docs/dev/research/` answers both questions with sources and says what could not be checked.
- [ ] The report names for each approach the cheapest experiment.

## Decision brief (2026-12-31)

One open question: how is the owner's earlier project made accessible?

- **a. Owner supplies the findings (files or a summary) where this session can read them.** Benefit: takes over real findings, as the ticket asks. Cost: owner time. Risk: the files need a licence and secrets check before they enter the repository.
- **b. Do the state-of-the-art part now, and keep part 1 pending (recommended).** Benefit: progress now. Cost: part 1 stays unknown. Risk: duplicate effort.
- **c. Drop part 1.** Benefit: simpler. Cost: prior work is lost.
- **Evidence:** ticket line 25 (not online; do not guess its content). The starting survey is `docs/dev/research/blender-toolkit/205-novel-approaches.md` (its summary was read in part only).
- **Owner needs:** access to the earlier project, when it is available.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Option b: the state-of-the-art part starts now and part 1 stays open. Access to the earlier project remains an owner input; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
