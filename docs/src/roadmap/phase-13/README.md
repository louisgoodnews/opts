# 🏗️ Phase 13: Crate Architecture: Legacy vs. Native Separation

*Goal: a strict boundary between **legacy OMSI data** and **native OPTS data**. Today `opts-core` holds both the OMSI parsers and the data structures the simulation and rendering crates use, so a native OPTS TOML format cannot be added without entangling it with OMSI's quirks. The phase splits parsing and data model into dedicated crates: `opts-omsi` (legacy `.bus`, `.sco`, `.cfg` readers, a leaf adapter), `opts-model` (native TOML read and write) and a shared base crate that both use, so there is no circular dependency.*

**Status:** 🟡 Partly delivered. The crate split was delivered 2026-10-19 on `refactor/crate-separation` (the project lead accepted the recommended answers of ADR-0014 "for now"): the crates `opts-types`, `opts-l10n`, `opts-omsi`, `opts-model`, `opts-importer` and the facade `opts-core` exist, and the ratchet runs in CI. The consumer migration off the `opts-core` facade has **not started**: the engine crates still reach OMSI types through it. It is open as four proposed milestones, see [Consumer migration](#consumer-migration-proposed-not-started). Tracked in [GitHub issue #6](https://github.com/louisgoodnews/opts/issues/6). Three reporting points for the crate split: after the audit (before any code moves), after the execution (before the documentation), and the final report with the merge.

The checklist is in [`ROADMAP.md`](../../../../ROADMAP.md) (Phase 13); this page holds the details.

## Why this is a phase of its own

It touches every crate: on 2026-10-19, 55 files of `opts-bevy`, 49 of `opts-game`, 20 of `opts-sim`, 7 of `opts-traffic` and 6 of `opts-benchmark` import `opts_core::formats::*`, and the game reads the OMSI installation at run time. The work needs an ADR, an importer, and a migration that keeps every step green, so it does not fit into a Phase 999 batch ([M-0129](../phase-999/M-0129.md) keeps the other crate-level decisions).

## Milestones (execution order)

1. [M-0131 — Audit, Options and ADR-0014](M-0131.md): the audit of `opts-core`, three options, a recommendation, the dependency lists, the importer location. **Checkpoint 1.**
2. [M-0132 — New Crates and Shared Types](M-0132.md): scaffolding and the shared domain types in the base crate.
3. [M-0133 — Move the OMSI Parsers into `opts-omsi`](M-0133.md): `git mv`, identical test results.
4. [M-0134 — Native Model, Importer, Workspace Wiring and Documentation](M-0134.md): `opts-model`, the importer, the rest of the workspace, ADR, crate graph, CONTRIBUTING, merge. **Checkpoint 2** before the documentation.

## Rules

No circular dependency; `opts-sim`, `opts-bevy` and `opts-game` do not depend on `opts-omsi`; `opts-omsi` is a leaf adapter; parser behaviour does not change; no OMSI parsing logic is deleted; `git mv` so history follows; no new workspace dependency without approval; nothing to `master` without the project lead's approval.

## Open points for the audit

1. The task says `opts-game` depends on `opts-omsi` "for the importer" and also that it must not. Proposed: a separate `opts-importer` crate that the CLI calls.
2. The game loads OMSI files at run time today; the ADR must say which crate does that without breaking the rule, or record a dated exception.
3. Overlap with M-0129: this phase decides `opts-core`; M-0129 keeps the other crates.

## Consumer migration (proposed, not started)

Planned 2026-12-05 under GitHub issue #6. Nothing in these milestones has started; no code has moved. Each milestone is one consumer crate; the counts are the `scripts/omsi_uses.py` output of that date, not the figures in older notes.

| Milestone | Consumer | Uses (2026-12-05) | Ratchet in `docs/dev/omsi-uses-known.txt` (2026-12-05) | Current uses (2026-12-06) | Current ratchet (2026-12-06) |
| :--- | :--- | ---: | ---: | ---: | ---: |
| [M-0177](M-0177.md) | `opts-bevy` | 149 | 149 | 113 | 113 |
| [M-0178](M-0178.md) | `opts-sim` | 0 (done in S6, `d287e849`) | 0 | 0 | 0 |
| [M-0179](M-0179.md) | `opts-traffic` (+ `opts-traffic-lanes`: 0) | 0 (+0) | 0 (done; `opts-traffic-lanes` 0 since S1) | 0 (+0) | 0 (+0) |
| [M-0180](M-0180.md) | `opts-catalogue` | 0 (done in S7, 3f45b1db) | 0 | 0 | 0 |

The dated columns are the historical baseline and are not refreshed. The current columns are the live `scripts/omsi_uses.py` output and the ratchet file `docs/dev/omsi-uses-known.txt`; they are refreshed when a slice lands.

`opts-gui` and `opts-car-following` count 0 and need no milestone. The order is free, but `opts-catalogue` is the smallest and a good first trial of the pattern. When all four are done, the `opts-core` re-exports (`crates/opts-core/src/lib.rs`) and the `opts-core` dependency of the engine crates can be removed; that final step has no milestone yet.

## The count

`python3 scripts/omsi_uses.py` (2026-12-05) printed:

```
ok   opts-bevy: 149
ok   opts-sim: 25 (known 31: lower the ratchet with --write)
ok   opts-traffic: 15
ok   opts-traffic-lanes: 2 (known 3: lower the ratchet with --write)
ok   opts-car-following: 0
ok   opts-gui: 0
ok   opts-catalogue: 5
```

The Phase 13 numbers in ROADMAP.md (bevy 130, traffic 14) were stale; the script's output is the reference. The ratchet itself is the file `docs/dev/omsi-uses-known.txt`; it only ever lowers, except for the 2026-12-02 raise recorded in that file.

## Open points for the migration

1. Lower the `opts-sim` (31 to 25) and `opts-traffic-lanes` (3 to 2) ratchets with `--write` in the first change that touches those crates; the other crates stay at their numbers until their milestone.
2. `opts-bevy` (`crates/opts-bevy/Cargo.toml:18`) depends directly on `opts-omsi-reader`, a legacy OMSI reader crate (`opts-catalogue` has not depended on it since M-0180 S7). **Decided 2026-12-06 by the project owner:** these reads move behind `opts-importer`, and `opts-omsi-reader` is dropped from `opts-bevy` with no exception (recorded in [M-0177](M-0177.md), deliverable 5). M-0180 is already done, so the decision needs no further action there.
3. The rule is checked by the count only: `scripts/omsi_uses.py` counts uses, not Cargo edges. A direct Cargo dependency on `opts-omsi` in an engine crate would pass the ratchet and must be caught by review, or by a new check (not part of this plan).

