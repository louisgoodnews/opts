# ISS-195: Spurhalteassistent (lane-keeping assist)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | none assigned (owner intake, 2026-12-21) |
| **Status** | open, intake. Not Ready: no milestone (Ready rule 1), and acceptance cannot be written until the lane source is decided (rule 2). |
| **Area** | `opts-bevy` vehicle input and steering; road data in the map loader |

## Summary

Owner story (2026-12-21): "spurhalteassistent" (lane-keeping assistant). The bus steers to keep itself inside its lane while the assist is on.

## Open questions for the owner

1. **Where is the lane centre?** The paths already exist. OMSI map tiles place `[path]` splines (`.sli`) and junction paths (`.sco`); `crates/opts-traffic-lanes` builds them into a `LaneGraph`, which AI traffic follows and "Reset on road" uses (see `docs/src/architecture/ai-traffic.md`, section 3). Decide whether the assist steers to that path.
1a. **How wide is a lane?** Not established. The format docs read so far (`docs/src/formats/text/sli.md`, `sco.md`, `map/tiles.md`) give path geometry and `[rule]` entries, not a lane width. Find the width in the data or decide a value, before a lane-centre error can be measured.
2. How is it switched on and off, and which speed range does it work in?
3. Does steering input from the driver take over and switch it off, as in most lane-keeping systems?
4. Is it an assist only (it nudges back) or does it hold the lane?
5. Does it apply to the player bus only?

## Acceptance

Not yet testable. Once questions 1 and 1a are decided, write the criteria: lane-centre error on a straight road and on a curve, takeover by steering, and off state reproducing today's steering exactly.
