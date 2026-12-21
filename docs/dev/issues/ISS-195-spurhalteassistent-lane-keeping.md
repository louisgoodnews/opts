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

1. **Where is the lane?** OMSI road data gives the road surface and its width. Decide whether the lane centre comes from that data, from the lane marking, or from a new per-road setting. Nothing in the docs defines lanes yet.
2. How is it switched on and off, and which speed range does it work in?
3. Does steering input from the driver take over and switch it off, as in most lane-keeping systems?
4. Is it an assist only (it nudges back) or does it hold the lane?
5. Does it apply to the player bus only?

## Acceptance

Not yet testable. Once question 1 is decided, write the criteria: lane-centre error on a straight road and on a curve, takeover by steering, and off state reproducing today's steering exactly.
