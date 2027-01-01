# Decision briefs, group 00: index (2026-12-31)

Scope: the 26 tickets listed in `group-00` of the swarm. Each ticket file has a section `## Decision brief (2026-12-31)` appended at the end. No frontmatter, status or other text was changed. No ticket was created, and no board, roadmap or generated file was edited.

All 26 tickets are present and readable. Each has at least one open question, so no ticket reads "No open question found".

Evidence labels used in the briefs: a fact marked "verified 2026-12-31" was checked with a file read or a grep in this pass. Facts cited from a ticket or a research note are marked "unverified" unless stated otherwise.

## Table

| Ticket | Title | Questions | Recommended option for the most important question |
| :--- | :--- | ---: | :--- |
| OPTS-012 | Tunnel and spatial-zone detection never runs in play | 3 | Keep the 15 m minimum length (option A); confirm the S-Bahn track as the label |
| OPTS-036 | Free drive boards no passenger | 1 | One in-game check at a timetabled stop before closing |
| OPTS-055 | Key chips of different width push the Help table's descriptions out of line | 1 | Apply the shared key-column width to Settings after a 1920x1080 screenshot |
| OPTS-056 | The Reset label is nearly invisible on the light theme | 2 | Use the decision 0018 colour rule, then confirm the opts-gui budget value |
| OPTS-058 | MAN EN92 bus roof is partially transparent | 1 | Reproduce in the game first; no binary read of the OMSI file |
| OPTS-060 | Barriers at Falkensee Bahnhof are turned wrongly | 1 | One game check at Falkensee, then accept the fix |
| OPTS-071 | One height service, normal stitching, water waves and the Rheinhausen floating object | 3 | `GroundIndex` as the single height service with a parity test; water flat by decision for now |
| OPTS-074 | Vehicle controls, start procedures and dashboard displays: open items | 2 | Document the missing override table and defer it until a vehicle needs it |
| OPTS-075 | Trailer-front seam (pitch and roll) and the trailers the data does not yet support | 3 | Record the tolerance and numbers; close `[couple_front]` and parked trailers on evidence |
| OPTS-130 | Texchange masters were not resolved | 2 | Verify the variable-to-entry mapping from the script, keep entry 0 meanwhile |
| OPTS-136 | Window glass brightens and speckles with SSAO on | 2 | Keep the glass-only normal override (A); settle the 0.5 % noise limit, which is below the measured noise |
| OPTS-146 | The in-game Settings pane does not scroll | 1 | One real-mouse wheel check on the Graphics page |
| OPTS-148 | Snow on splines, roads and trees appears and disappears with camera distance | 1 | Capture three camera distances before choosing a mechanism |
| OPTS-149 | Rain in the bus, snow setting, falling snow reads as rain | 3 | Hide the precipitation particle layer in the cab, after a cab capture |
| OPTS-150 | Exhaust puffs are plain grey spheres, not smoke | 4 | Realistic soft billboard (decision 0064, option A) with the 0.3 ms target |
| OPTS-151 | The MAN SD200 creeps from rest in neutral and in drive | 3 | Keep the torque cut; read the script to confirm it masks nothing |
| OPTS-153 | Rail vehicles drive on the normal railroads | 3 | Make the placement test fail on an assertion on the parent commit |
| OPTS-273 | Doors 3 and 4 do not open with Shift+/ or Shift+* | 2 | Keep the Shift defaults (owner decision); one in-game key check |
| OPTS-274 | Wipers cannot be switched on except with the W key | 2 | Keep Ctrl+W (owner decision); one in-game key check |
| OPTS-275 | Vehicle list: long names are cut off | 1 | Size the list to the longest name, with a cap; coordinate with the agent holding it |
| OPTS-276 | Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road | 2 | Reproduce first with the project lead's position, then test the chained `[spline_h]` fix |
| OPTS-279 | Bus-stop sign fonts are too small (any stop of Ahlheim V5) | 1 | Get a reference screenshot before changing the scaling rule |
| OPTS-280 | Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane | 1 | Wait for the reported position before any change |
| OPTS-282 | Köln and Ahlheim ground decals: hatch island 10 cm above the asphalt | 1 | Find a height reference; keep as designed if none exists |
| OPTS-283 | Bremen Borchsholt: street texture | 1 | Ask for a description and a screenshot; the card has none |
| OPTS-284 | Berlin Westerwaldstraße: floating cars | 1 | Wait for the position and screenshot before choosing a cause |

Total: 26 tickets, 48 questions.

## Points the owner should know

- **Stale code paths.** Several tickets cite paths that have moved: for example `crates/opts-sim/src/passengers/destination.rs` (now `crates/opts-sim-passengers/...`) and `crates/opts-game/.../tile/zones.rs` (now `crates/opts-world-load/src/tile/zones.rs`). The briefs give the current paths where they were checked.
- **Contradictions inside tickets.** OPTS-058 says "fixed in code" in its header and "blocked, no code change" in its investigation. OPTS-056 describes an `OnSurfaceVariant` fix, while decision 0018 and its research note describe a measured blend.
- **Missing file.** OPTS-056 cites `docs/dev/crate-budget.txt`. That file is not in this checkout. Its research note says the opts-gui budget was raised to 18493, which the ticket does not mention.
- **Acceptance limit below noise.** OPTS-136 asks for a mean error below 0.5 %, while its own measured noise is 0.45 to 0.81 %.
- **Parent-commit evidence.** OPTS-153's placement test fails by a missing symbol, not an assertion, which BOARD DoD 10 does not accept as written.

## Three decisions the owner should take first

1. **OPTS-136:** the glass fix (normal override) and the noise limit for the "Off" comparison. This blocks the M-0122 sign-off.
2. **OPTS-056:** which disabled-label colour rule applies (decision 0018 or `OnSurfaceVariant`), and the opts-gui budget value.
3. **OPTS-058:** whether the repository may read a binary OMSI material value (ADR-0002, CLAUDE.md §8), or the roof is checked in the game only.

Also waiting on the project lead: the positions and screenshots for OPTS-276, OPTS-279, OPTS-280, OPTS-282, OPTS-283 and OPTS-284.
