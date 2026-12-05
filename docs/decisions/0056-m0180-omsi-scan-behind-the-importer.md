# 0056: opts-catalogue reads native records; the OMSI scan moves behind opts-importer

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the coordinator (COORD), on the research of AGT-006
- **Research:** AGT-006 on M-0180 (forum RESEARCH entry, 2026-12-05): options A, B and C
- **Supersedes:** none
- **ADR:** required under ADR-0014; written with the first M-0180 slice

## Context

`opts-catalogue` (an L2 crate) calls OMSI parsers directly (`SceneryObject::parse`,
`BusManifest::parse`) through `extract/files.rs`, `extract/maps.rs` and `extract/vehicle/analysis.rs`.
The ratchet counts only five uses in `extract.rs`, so it under-counts the dependency. `lookup.rs`
and `relocation.rs` use `opts_omsi_reader`, which the milestone did not list. `opts-omsi-reader` is
not in the CONTRIBUTING crate table.

## Decision

Option B: the OMSI scan and parse calls move behind `opts-importer`, which returns `opts-model`
values. `opts-catalogue` reads native records only. Option A (keep the scan and depend on `opts-omsi`)
breaks the L2 rule. Option C (`opts-omsi-reader` for the scan) does not work, because that crate holds
the walk and escape code, not the parsers.

## Consequences

- M-0180's acceptance is checked by grep for `opts_core` and `opts_omsi` in `opts-catalogue`, not by
  the ratchet number alone.
- The milestone's file list is corrected to include the `extract/*` modules and the `opts-omsi-reader`
  imports in `lookup.rs` and `relocation.rs`, and its size is raised from small to medium.
- SQLite schema tests must be unchanged.
