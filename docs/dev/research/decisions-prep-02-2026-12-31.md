# Decision preparation, group 02 (2026-12-31)

Index of the decision briefs appended to 24 tickets (group 02). Each brief is the section "## Decision brief (2026-12-31)" at the end of its ticket file. No frontmatter, status or other text was changed. No ticket file was missing.

**Method.** Each ticket was read in full. Its linked notes were checked for existence; the ones that matter for a decision were read or cited from the ticket and marked unverified where they were not opened. Decision memos in `docs/dev/research/decision-memos-2026-12-27.md` were read and cross-referenced (German; the briefs are in English).

**Counts.** 24 tickets handled. 22 have open questions; 2 have none (OPTS-252, OPTS-212). 55 questions in total.

**Note on the group size.** The brief gave 25 tickets; the list file has 24 lines, and all 24 exist.

| Ticket | Title | Questions | Recommended option for the most important question |
| :--- | :--- | :---: | :--- |
| OPTS-252 | Epic: Anima, the OPTS content language | 0 | No open question; ADR-0061 is accepted. |
| OPTS-264 | Epic: vehicles and complex objects from pictures | 2 | Accept the strategy (OPTS-272) after the rights report (OPTS-271) is written. |
| OPTS-265 | Epic: references and facts for a rebuild | 2 | Structured per-vehicle reference file with a licence field; accept only licences the owner lists. |
| OPTS-266 | Epic: a modular system of vehicle parts | 2 | Named joints with fixed transforms; first set for a fictional bus, then a public one. |
| OPTS-267 | Epic: the rebuild loop from pictures | 3 | Measured points in metres from the reference sheet's scale; loop stops on a round cap plus a threshold. |
| OPTS-268 | Epic: from a rebuilt shape to a vehicle for the game | 2 | Budget derived from the frame target and a measured scene; full simulation data later. |
| OPTS-269 | Epic: scripting rebuilt objects with Anima | 1 | Scripts address parts by joint name from the part specification. |
| OPTS-291 | Content fidelity pass (pedestrians, cars, Hamburg, Wuppertal) | 3 | Owner gives a junction for R-42; if none, close R-42 as not reproduced. Measure before Q-SP01. |
| OPTS-042 | Electric bus state of charge is not read | 3 | Keep `electric_battery` as the one source, document both families, decide on the M-0123 card. |
| OPTS-043 | ABS and ASR driver aids are not evidenced | 4 | Keep severity minor; owner checks the script that drives ABS/ASR on an OMSI installation. |
| OPTS-046 | Multiplayer and co-op dispatch have no scope note | 2 | Keep as a deferred vision item; if picked up, server-authoritative, not lockstep. |
| OPTS-047 | Career and progression are promised but not planned | 3 | Career after M-0156, with one money model; owner sets costs and fare. |
| OPTS-048 | Challenges and scoring have no plan | 3 | Challenges inside the scenario editor; session summary as the first output. |
| OPTS-050 | Virtual reality has no decision | 1 | Add a parity row "not planned, long-term vision item". |
| OPTS-073 | Sound events are not wired | 4 | Keep force feedback as read-only vibration values; defer wheel output to M-0035. |
| OPTS-081 | In-game screenshot check of SD200 is not done | 1 | Owner runs the game check against owner-supplied reference screenshots. |
| OPTS-082 | There is no Credits screen | 2 | Accept the Help-page Credits tab now; no new milestone. |
| OPTS-128 | AI buses on the mini map and full-size map | 8 | Confirm the built defaults (heading-only arrow, 24-bus cap, whole course in the hover); then a game run. |
| OPTS-208 | Bench kit: spec check and glTF export | 3 | Owner or tester runs the export twice on a machine with Blender 4.x and records the SHA-256. |
| OPTS-209 | Module 28-assets: Khronos validator and counts | 3 | Owner sets the Node.js floor (current LTS, not the guessed 18); pin the validator version and hash. |
| OPTS-210 | Committed fixtures assets/test/bench | 1 | Fixtures from the kit's export on a machine with Blender; not hand-written. |
| OPTS-211 | Tool wrappers blender_run and asset_validate | 1 | Job folders under the scratch folder; owner sets the timeout value. |
| OPTS-212 | SDK primer, topic index and size guard | 0 | No open question; glTF output is decided (D1). |
| OPTS-213 | OPTS glTF importer rules in Rust | 1 | Move the importer to slice 2; the Blender run is the real blocker either way. |

**Three decisions for the owner first**

1. **OPTS-291 (critical):** give a junction for R-42, or let it close as not reproduced; decide the cold-load target (Q-SP01) after measurement.
2. **OPTS-208 and the Blender chain (OPTS-209, 210, 211, 213):** one Blender 4.x run on a machine the owner controls unblocks AT1 and the fixtures.
3. **OPTS-047 (major):** confirm career after M-0156 (one money model) and set the costs and fare.

**Cross-ticket notes**

- OPTS-043 and its decision memo disagree on the status of the ABS/ASR commit (gate skipped versus WIP without a build). Unverified which is right.
- OPTS-291 links to the M-0090 milestone in phase 10 (`docs/src/roadmap/phase-10/M-0090.md`), not phase 4.
- OPTS-209 says Node 18 is a first guess; whether it is past end of life is unverified here.
