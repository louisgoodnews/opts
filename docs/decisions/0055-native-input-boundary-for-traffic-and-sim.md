# 0055: Traffic and simulation take plain inputs; the composition root converts from OMSI

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the coordinator (COORD), on the research of AGT-007
- **Research:** AGT-007 on M-0179 (forum RESEARCH entry, 2026-12-05). The blocker reports of AGT-002 (M-0179) and AGT-003 (M-0178) are its input.
- **Supersedes:** none. Extends ADR-0014.
- **ADR:** required. The boundary change amends ADR-0014 ("opts-omsi is a leaf adapter"). The
  amendment is written by the first slice's agent before any code moves; this decision stands until then.

## Context

M-0178 (opts-sim) and M-0179 (opts-traffic, opts-traffic-lanes) cannot stop importing opts-core's OMSI
types as written: the native model (`opts-model`) has no equivalents for the vehicle fields
(`BusManifest`, `BusAxle`, `VehicleExtras`) or the traffic inputs (`MapTile`, `Timetables`, `TtTrip`,
`SplinePath` and others), and the script loader needs OMSI-shaped files.

## Decision

Option (b) of the research, delivered in slices, traffic first:

1. Traffic and simulation take their own plain input structs and no OMSI types in their public API.
2. The composition root (`opts-world-load`, which already reads OMSI) converts OMSI data into those
   inputs. No new native model types are added to `opts-model` for this.
3. Slice S1 (M-0179): `spline_height_offset` moves to `opts-types` (one file; the lanes ratchet goes
   from 3 to 2).
4. Slice S2 (M-0179): traffic entry points (`PathSource`, `segments_from_tile`, `course_from_trip`) take
   the plain inputs; about 17 non-test files change, five callers outside the crate.
5. Slice S3 (M-0178): vehicle inputs (`from_input(&VehicleInput)`) for opts-sim, 21 callers.
6. The script seam (`ConstFile`, `VarList`, `SceneryObject`, `decode_bytes`) becomes its own milestone.
   ADR-0014 keeps scripts OMSI-shaped for now, so that part of M-0178 is deferred, not dropped.

## Consequences

- M-0178 and M-0179 are re-scoped into these slices; their milestone files are updated before the
  slices start.
- The phase 13 README still names a single `opts-omsi` crate; it is stale (the blockers name
  opts-omsi-map, -scenery, -timetable and -vehicles) and is corrected with the first slice.
- The migrations keep the ratchet in `docs/dev/omsi-uses-known.txt`: it is lowered only to measured
  numbers.
