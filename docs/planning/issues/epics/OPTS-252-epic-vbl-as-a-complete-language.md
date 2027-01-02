---
id: OPTS-252
type: epic
title: "Epic: Anima, the OPTS content language"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0208
blocked_by: []
relates_to: [OPTS-215]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-252: Epic: Anima, the OPTS content language

| Field | Value |
| :--- | :--- |
| **Status** | blocked: the epic waits for OPTS-253, OPTS-255 to OPTS-258 (all blocked) and for the two proofs of M-0208, which need the Anima compiler |

## Description

The project lead asked on 2026-12-31 for VBL to become a complete new language, named Anima: objects separate from
their implementation, instances that may differ in values, behaviour and the type of their parts, immutability by
default, all content domains, a standard library, OPTS functions and a legacy layer that translates `.osc` into
`.anima`. The design is [ADR-0061](../../../src/adr/0061-anima-language.md), accepted on 2026-12-31.

No compiler code is written before the part of the [specification](../../../src/anima/README.md) that it follows.

## Done when

- [ ] The acceptance criteria of [M-0208](../../../src/roadmap/phase-23/M-0208.md) are met.
- [ ] [OPTS-253](../tasks/OPTS-253-research-one-definition-of-the-language.md) (research for the specification) is done.
- [ ] The language specification is written: [part 1](../tasks/OPTS-255-anima-specification-part-1-types-and-objects.md),
      [part 2](../tasks/OPTS-256-anima-specification-part-2-instances.md),
      [part 3](../tasks/OPTS-257-anima-specification-part-3-world.md),
      [part 4](../tasks/OPTS-258-anima-specification-part-4-time-and-rules.md).
- [ ] The stories below exist as issues: proof 1, car 1520 (A1 to A12); proof 2, the stop (B1 to B5).

## Notes

- Found while writing: `opts-vbl` ignores unknown parameters without a message (`crates/opts-vbl/src/lower.rs`).
  The proof must report them.

## Decision brief (2026-12-31)

**No open question found.** The epic records a decided design and a sequence of work. ADR-0061 is accepted (`docs/src/adr/0061-anima-language.md:6`, "Accepted 2026-12-31 by the project lead"). The remaining items are research (OPTS-253) and specification parts (OPTS-255 to OPTS-258, all task files present), plus two proof stories. None asks the owner to choose.

**Observation, not a question.** The Notes say `opts-vbl` ignores unknown parameters without a message (`crates/opts-vbl/src/lower.rs`, cited by the ticket; not opened here, so unverified). The Done-when list already requires the proof to report them.

**Owner needs:** nothing for this ticket.

## Swarm note

2027-01-02 swarm b10: blocked, the epic waits for OPTS-253, OPTS-255 to OPTS-258 (all blocked) and for the two proofs of M-0208, which need the Anima compiler

No item of done-when can be ticked.

2027-01-02 research: scope list, see [anima-bus-tram-scope-2027-01-02.md](../../../dev/research/anima-bus-tram-scope-2027-01-02.md)

2027-01-02 owner answers recorded in [decision 0101](../../../decisions/0101-anima-bus-tram-scope-owner-answers-2027-01-02.md)

2027-01-02 owner: first bus is a diesel-electric hybrid with diesel and electric drive, see [0101](../../../decisions/0101-anima-bus-tram-scope-owner-answers-2027-01-02.md)
