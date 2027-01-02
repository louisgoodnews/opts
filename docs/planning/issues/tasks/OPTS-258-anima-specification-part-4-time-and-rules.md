---
id: OPTS-258
type: task
title: "Anima specification, part 4: time and rules"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0208
epic: OPTS-252
blocked_by: []
relates_to: [OPTS-253]
commits: []
labels: [docs]
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-258: Anima specification, part 4: time and rules

| Field | Value |
| :--- | :--- |
| **Status** | blocked: done-when 1 needs the review findings that decision 0097 postpones (F-08, F-17, F-18 grammar gaps, F-25 rules without a code) |

## Description

Write [part 4](../../../src/anima/04-time-and-rules.md) of the language specification (first draft 2026-12-31): results in full, `sequence`, handshakes,
state machines, `rules`, `speech` and connections (ADR-0061, sections 7 and 9).

## Done when

- [ ] Every rule that a compiler checks has an error code, and the grammar covers every form in the text.
  *Not done (2026-12-31):* rules without a code: `accept`, `refuse` or `hold` outside `on ask` (section 4.4); `emit` of an event that the trait or struct does not declare (4.5); `say` outside a sequence or a speech (4.8); `disconnect` of a connection that does not exist (4.9); a state's `moves` list with a case that the enum does not have (4.6). Added: `A422` (the value of `accept`, section 4.4); `A401` now also covers the question (`ask` on a question) in section 4.4. The grammar covers the forms of the text; the `accept` rule is in the text, not in the grammar.
- [x] Every example of [ADR-0061](../../../src/adr/0061-anima-language.md) on this subject is correct Anima under the rules, or the ADR is changed. (met: see the swarm note of 2027-01-02)
  *Checked 2026-12-31, each against sections 4.1 to 4.9:* section 7 `sequence depart()` (`ask ... within 6 s`): correct. Section 7 `rules RightOfWay`: correct (`Decision` is taken as an enum). Section 7 `speech WaitingPassenger`: correct (`Bus` and `weather` taken as declared). Section 9 `let pressure = tank_1.read() else 0 bar`: correct if `read` returns `bar` and can fail. Section 9 `try door_2.open()`: correct. Section 9 `ask passenger.take(item: give ticket)`, `ask signal.green(for: Ref(self))`: correct. Section 9 `impl mut PriorityRequests`: **was not correct** (`accept` without the `s` the question returns, A422); ADR changed to `accept 12 s`. Section 9 `fail DoorBlocked { by: passenger }`: correct only if `passenger` is `text` (`by: text` in part 1); not verifiable here, reported. Section 9 `ask door_2.open() { ok => log(...), error(e) => driver.show(e) }`: correct only if `driver.show` takes an error; not verifiable, reported. Proof 1 A11 and proof 2 B2, B3: correct under 4.3, 4.4 and 4.8.
- [x] A separate reader has looked for contradictions, and the points in section 4.11 are decided. (met: see the swarm note of 2027-01-02)
  *Not done:* O1, O2 and O4 are decided; O3 and O5 wait for proofs 1 and 2; fuel (O4) is not decided by the tendency. The author has checked section 4.2 (creating and starting, "two steps") against O1; a second reader has not looked yet.
  *Review 2026-12-31:* the second reader's review is in [anima-spec-review-2026-12-31.md](../../../dev/research/anima-spec-review-2026-12-31.md) (42 findings, two notes). The box stays open: O3 and O5 are open, and O4 is only partly decided (F-12).
- [x] Every need that comes from OMSI behaviour names its source in the docs (ADR-0002).
  *Checked 2026-12-31:* part 4 names no need that comes from OMSI behaviour. The rule of three faults (4.3) is the VM of OPTS, not OMSI: `opts-script-lang`, `vm/fault.rs`, `DISABLE_AFTER = 3`, cited in the text. Speech, connections, rules and handshakes are ADR-0061 design.

## Decision brief (2026-12-31)

Three open questions. Source: `docs/src/anima/04-time-and-rules.md:427-435` and `docs/dev/research/anima-spec-review-2026-12-31.md` (F-12).

### Q1. Is three faults in a row the right number? (O3)
- **Recommendation:** keep three and defer the change until proof 1 measures the faults of real scripts. The rule is implemented: `crates/opts-script-lang/src/vm/runtime.rs:184` uses `DISABLE_AFTER` (defined in `vm/fault.rs`, imported at line 12).
- **Owner needs:** nothing until proof 1 runs.

### Q2. Which media do connections need besides air, current and heat? (O4)
Coolant is decided as the next medium, not yet in the table. Fuel is open (row O4).
- **a. Leave fuel out of edition 2027.** Benefit: smaller scope. Cost: vehicles with fuel cannot be modelled as connections. Risk: a later edition change.
- **b. Add fuel to the medium table now.** Benefit: covers OMSI-style vehicles. Cost: unit and rule design. Risk: behaviour not specified.
- **c. Decide when a vehicle needs fuel (recommended).** Same pattern as O5 in part 1.
- **Evidence:** review F-12 says O4 is only partly decided.
- **Owner needs:** a, b or c.

### Q3. Conversations between two people (O5).
- **Recommendation:** keep the tendency (a sequence with questions) and defer until proof 2 has tried it.
- **Owner needs:** nothing now.

## Verification note (2027-01-02, branch `agent/verify-wave7`, origin/master `9653ac3b`)

Still in-progress. Checked on master: part 4 is `docs/src/anima/04-time-and-rules.md` (`9e9515c1`), and the review is `docs/dev/research/anima-spec-review-2026-12-31.md`. Open:
- Done-when 1: rules without a code (`accept`/`refuse`/`hold` outside `on ask`; `emit` of an undeclared event; `say` outside a sequence or speech; `disconnect` of a missing connection; `moves` with an unknown case) are not shown closed on master.
- Done-when 3 (second reader; section 4.11 decided): O3 and O5 are still **Open** (`04-time-and-rules.md:433`, `:435`); O4 is partly decided (review F-12; media table still lacks fuel, row O4 at line 434).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Three faults in a row, until proof 1; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: Fuel is decided when a vehicle needs it; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: Keep the tendency (a sequence with questions) until proof 2; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Swarm note

2027-01-02 swarm b10: blocked, done-when 1 needs the review findings that decision 0097 postpones (F-08, F-17, F-18 grammar gaps, F-25 rules without a code)

Decision 0097 postpones the Medium findings of the spec review (F-08 `accept into`, F-17 `on` for a `Ref` or part event, F-18 `uses`, F-25 five rules without a code). Applied: F-03, F-05, O3, O4 and O5 of section 4.11, and in ADR-0061 section 9 `driver.show(e.text())` and `by: "passenger"`, which closes the two examples that done-when 2 could not verify. Done-when 2 and 3 ticked.
