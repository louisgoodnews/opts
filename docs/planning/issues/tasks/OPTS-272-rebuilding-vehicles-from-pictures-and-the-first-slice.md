---
id: OPTS-272
type: task
title: "Strategy: rebuilding vehicles from pictures, and the first slice"
status: blocked
resolution: null
priority: low
severity: null
milestone: M-0210
epic: OPTS-264
blocked_by: [OPTS-270, OPTS-271]
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-272: Strategy: rebuilding vehicles from pictures, and the first slice

## Description

One strategy from the research: what the modular system consists of, how the loop measures, what runs on the computer of the author and what needs a paid service, and the smallest first slice.

To examine as the first slice: the outside of a simple solo bus from three pictures and its published dimensions, without interior and without scripts.

## Done when

- [ ] The strategy names the decisions the owner must take, each with a recommendation.
- [ ] The epics OPTS-265 to OPTS-269 are confirmed, changed or dropped, and the first slice has issues.

## Decision brief (2026-12-31)

Two open questions. The ticket's own decisions depend on OPTS-270 and OPTS-271, which are open (lines 11 and 29).

### Q1. Confirm the first slice: the outside of a simple solo bus, from three pictures and its published dimensions, with no interior and no scripts (line 25).
- **a. Confirm (recommended).** Benefit: small and testable. Cost: it may skip the hard part (fitting to pictures). Risk: low.
- **b. A smaller slice, such as one part.** Benefit: even smaller. Cost: less useful.
- **c. A larger slice, such as a whole bus with interior.** Cost: high. Risk: high.
- **Owner needs:** confirm a, b or c.

### Q2. Which steps may use a paid service, and what is the budget?
- **a. No paid service for the first slice (default).** Benefit: no cost. Cost: possibly weaker results. Risk: quality.
- **b. One paid model for the picture-to-mesh step.** Benefit: quality. Cost: money per model. Risk: output licence (see OPTS-271).
- **c. Decide after the OPTS-270 experiments (recommended).** Keep option a until then.
- **Owner needs:** a budget decision or a yes/no to option b.
