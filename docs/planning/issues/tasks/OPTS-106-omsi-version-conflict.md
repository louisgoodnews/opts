---
id: OPTS-106
type: task
title: "Settle the OMSI version scheme used by the hub"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [c0036e6f]
labels: []
created: 2026-11-27
updated: 2026-12-25
---

# OPTS-106: Settle the OMSI version scheme used by the hub

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-106 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (documentation; the OMSI 2 glossary entry cannot give a version until this is settled) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: the hub states engine build 2.3.004 (`c0036e6f`, report 06); left for the owner: Steam build mapping, the rail claim citing 2.2.032 and source notes in four spec headers |

## Problem

Three version figures are in the install and the docs, and they may not use one scheme.

- `logfile.txt` at the install root: the header of each run says `Version: 2.3.004` (report 01, Install-level files; last run 2026-11-17).
- The release notes `Readme_Liesmich_2.00.0NN.txt`: patch builds 2.00.006 to 2.00.024 (report 01; nine files).
- `Change-Log_Patch_1.1_EN.txt`: the add-on was built for "OMSI version 2.1" (report 01).
- `docs/src/architecture/coordinates.md` line 14: the mesh-space mutation tests were run on "OMSI 2.3.004".

Report 01 Q-I01 asks which engine version is installed. The executable was not opened, as ADR-0002 requires. The version question is also one of the sources the hub must cite for its OMSI 2 entry.

## Goal

The hub states one version rule: which string names the build, and which build each spec observation came from.

## Next

1. Compare the release-note series (2.00.x) with the logfile header (2.3.004) using text evidence only. Decide whether they are the same scheme or two schemes. Record the reasoning in a new report, in our own words.
2. For each spec that gives a version, state in its header which build the observation came from (`[M]` results, census, or inventory).
3. Write the version rule that the OMSI 2 glossary entry will cite.
4. Do not read `Omsi.exe`, any other executable, or any version resource inside a binary. ADR-0002 §1 forbids it, and the reviewer checks this.

## Done when

- [x] A new report records the scheme, with the text evidence that supports it: `docs/knowledge/reports/06-omsi-version.md`.
- [x] Q-I01 is closed with that evidence (strategy row updated). The executable was not used as evidence; an accidental `strings` pass over it is disclosed in report 06.
- [ ] Every spec header that cites a version names the observation source. Not done here: `coordinates.md`, `x.md`, `o3d.md`, `M-0002.md` cite 2.3.004 without a source note. Left for the spec owner.
- [x] The OMSI 2 glossary entry, when written, cites report 06 and uses 2.3.004 only. No OMSI 2 entry exists yet; the options-file entry now points to report 06.
- [ ] `docs/src/simulation/rail-vehicles.md` line 101 (2.2.032) checked against the current build. Open, owner decision.

## Research (2026-12-23)

Desk research note: [iss051-100-106 community facts](../../../dev/research/iss051-100-106-community-facts-2026-12-23.md).

- Answered: no public changelog found that ties 2.3.004 or 2.2.032 to a date or Steam build. Only one store listing snippet shows v2.3.004 for the base game (section 4).
- Still open: the Steam build mapping (SteamDB patch notes not reachable from this run). The source for the rail-feature version is not found; the only 2.2.032 statement is the repo's own, tagged [SDK] without a source.
- Still open for the owner: a runtime check of user-driven trains on a named build. Not run here.
