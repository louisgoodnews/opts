# Decision briefs, group 06 (2026-12-31)

Index for the decision briefs appended to 24 tickets in `docs/planning/issues/tasks/`. Each ticket now ends with a section "## Decision brief (2026-12-31)". Statuses, frontmatter and all other text are unchanged (the change adds lines only).

## Method

- All 24 ticket files on the list were present and readable. None was missing.
- Each ticket was read in full, together with the notes it links to where they bear on an open question: the strategy, the gate note, the ADR and the specification parts, the anima review, the audio page, the editor hand-back, decision records 0075 and 0093, and the source pointers named in the tickets.
- Each brief gives the question, 2 to 4 options with benefit, cost and risk, evidence with pointers, a recommendation with the effect of deferral, and what the owner must provide.
- Facts not checked are marked "unverified" in the briefs.

## Table

| Ticket | Title | Open questions | Recommended option for the most important question |
| :--- | :--- | ---: | :--- |
| OPTS-224 | Object-script run path in `opts-game` | 0 | No open question found. Confirm that the recorded answers to D1 to D8 exist in the strategy file. |
| OPTS-226 | Editor MVP: L2 editing buffer and `opts-gui` view | 3 | Keep the `EditableText` view (Option A, per the OPTS-225 verdict). |
| OPTS-227 | Script determinism test and local CI modules 36, 38, 39 | 0 | No open question found. Blocked by OPTS-223 and OPTS-226. |
| OPTS-232 | Gate: run only what the change touches | 1 | Label the full-run figure as an estimate from the gate note; no full gate. |
| OPTS-235 | Gate: commit tier without tests | 2 | Accept the commit tier as the gate for `advance`; the merge check stays. |
| OPTS-238 | Cache lane sample lists and measure the obstacle pass | 2 | Waive the cache (sample build under 10 %) after a default-settings re-run. |
| OPTS-239 | CSR collision grid bench against the HashMap grid | 2 | Accept the no-go (1.35×, below the 1.5× rule); keep the HashMap grid. |
| OPTS-240 | Owner decision: how allocation counts are taken | 1 | Ratify decision 0075 (`stats_alloc`, no OPTS `unsafe`). |
| OPTS-241 | Allocation count and timing of the OMSI tile scanner | 2 | Close as not needed: the sidecar it would justify is already a no-go. |
| OPTS-242 | Measure the apply cost of tile spawns before any spawn batch | 2 | Owner runs the Spandau profile; no spawn-batch code until then. |
| OPTS-251 | Board cards without an issue file, and when `BOARD.md` becomes generated | 2 | Hybrid: keep the board hand-written, generate only the status column and counts. |
| OPTS-253 | Research: one definition of the content language | 3 | Keep the Python compiler as a full second compiler, checked by one conformance suite. |
| OPTS-255 | Anima specification, part 1: types and objects | 3 | Keep lists from 1 and test with authors; adopt the five High review findings (F-01 to F-05). |
| OPTS-256 | Anima specification, part 2: instances | 2 | Make a `place` on an empty slot an error with a new code. |
| OPTS-257 | Anima specification, part 3: world | 3 | Player always agrees to `world.spawn` and `traffic.control`; defer the limits and `migrate`. |
| OPTS-258 | Anima specification, part 4: time and rules | 3 | Keep three faults until measured; defer fuel and conversations until a vehicle or proof needs them. |
| OPTS-260 | Anima lexer | 1 | Make `opts-anima` a new L2 crate, with `opts-script-lang` as the internal form (confirm the ADR wording). |
| OPTS-261 | Anima parser: declarations and types | 0 | No open question found. Depends on OPTS-260. |
| OPTS-262 | Anima parser: statements and expressions | 0 | No open question found. Operator order not verified. |
| OPTS-263 | Anima type checker without ownership | 1 | Split into three slices (names and types; units, traits and impls; results and errors). |
| OPTS-270 | Research: findings of the earlier project and the state of the art | 1 | Do the state-of-the-art part now; take over the earlier findings when the owner supplies them. |
| OPTS-271 | Research: rights on pictures, designs and names | 2 | Private use only until a legal review; no publication before it. |
| OPTS-272 | Strategy: rebuilding vehicles from pictures, and the first slice | 2 | Confirm the first slice (simple solo bus); no paid service until OPTS-270 and OPTS-271 are in. |
| OPTS-277 | Audio spec: `[volcurve]` and OMSI's `[3d]` fall-off | 2 | Accept the inverse-distance stand-in for now; run the OMSI experiment when time allows. |

Total: 40 open questions across 24 tickets. Four tickets have none (OPTS-224, OPTS-227, OPTS-261, OPTS-262); OPTS-224 and OPTS-227 depend on other tickets, and OPTS-261 depends on OPTS-260. The one question for OPTS-260 was found outside its ticket text.

## Notes on the tickets (defects found, not fixed here)

- **OPTS-238:** the cited path `crates/opts-traffic-lanes/.../obstacles.rs:84-133` is wrong. `add_phantoms` is at `crates/opts-traffic/src/obstacles.rs:84`.
- **OPTS-240:** the header says "owner decision", but decision 0075 records the choice as made by the decision agent under owner delegation.
- **OPTS-224:** the ticket says D1 to D8 were accepted on 2026-12-25; the strategy file lists them as questions and shows no answers.
- **OPTS-235:** `scripts/prflow/README.md:48` says `advance` runs the commit tier. I did not read the `advance` code, so the wiring is unverified.
- **OPTS-260:** ADR-0061 makes `opts-script-lang` the internal form of the language, while the ticket creates `opts-anima`. The crate has no row in the `CONTRIBUTING.md` crate table.

## Three decisions the owner should take first

1. **OPTS-251:** whether `BOARD.md` becomes generated, and how the 92 open cards without an issue number are sorted. Status bookkeeping is blocked until this is settled.
2. **OPTS-235 and OPTS-232:** accept the commit tier as the gate for `advance` (gate note question 2), and decide how the timing criterion is met without a full gate.
3. **OPTS-255 (with OPTS-253):** choose for each High review finding F-01 to F-05, since the review says the text cannot be implemented as written; and decide whether the Python compiler stays independent.

Also quick: a yes or no to decision 0075 (OPTS-240).

## Gate

Gate result: see the hand-back. Files changed: 24 ticket files (appended sections only) and this index.
