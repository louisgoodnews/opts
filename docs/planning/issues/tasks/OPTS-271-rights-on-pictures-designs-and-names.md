---
id: OPTS-271
type: task
title: "Research: rights on pictures, designs and names"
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

# OPTS-271: Research: rights on pictures, designs and names

## Description

Clarify before the first rebuild, not after it:

- What may be done with a picture under CC BY-SA, and does the licence reach the finished model when the picture was only looked at and measured?
- Which rights exist on the shape of real buses, on manufacturer names, logos and operator liveries?
- What must a pack record so that its origin can be proven?

[ADR-0002](../../../src/adr/0002-clean-room-policy.md) stays: no OMSI screenshot, texture or model is ever a reference. The report is not legal advice; open points go to the owner.

## Done when

- [ ] A report names the rules with sources, separately for private use and for publishing.
- [ ] It proposes the check that OPTS-265 needs.

## Decision brief (2026-12-31)

Two open questions. The ticket says the report is not legal advice and that open points go to the owner (line 29).

### Q1. What may the project publish from pictures of real buses, and with real names or liveries?
- **a. Private use only until a legal review (recommended).** Benefit: no publishing risk. Cost: nothing shareable. Risk: low.
- **b. Publish packs without logos, liveries or names, with a recorded origin.** Benefit: shareable. Cost: a weaker product. Risk: rights in the bus shape remain unresolved.
- **c. Publish freely with disclaimers.** Benefit: fast. Cost: legal exposure. Risk: high.
- **Open inside the ticket:** whether a CC BY-SA licence reaches a model measured from a picture is not answered here (unverified).
- **Recommendation:** a until the legal review is done.

### Q2. Is a lawyer consulted before any publication?
- **a. Yes, before publishing (recommended).** Benefit: a real answer. Cost: money and time. Risk: none.
- **b. No; rely on the research report.** Benefit: cheap. Cost: uncertainty. Risk: unknown.
- **Owner needs:** a decision and, for a, a budget.

Rule that stays: no OMSI screenshot, texture or model is a reference (ADR-0002).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Private use only until the legal review; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Yes, before any publication; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
