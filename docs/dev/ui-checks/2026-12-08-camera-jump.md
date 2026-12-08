# Camera: Jump to entry point, free-flight result (M-0084, criterion 4 of 2026-12-02): screenshot check, 2026-12-08

Build: `agent/ci-green` (`fbffbc9b`), `opts-game` debug binary built from that tree. Berlin-Spandau, MAN SD200 - SD77, `--autostart`, windowed 1920x1080, traffic and pedestrians off. Driven through the control protocol on loopback with a token file; screenshots and the captured run log are kept outside the repository in the scratch folder `game-check`, not committed.

This completes the one criterion the 2026-12-02 record left open (criterion 4). The sign-off on the board line stays with the project lead.

## Captures

| File (scratch `game-check/shots`) | Content |
| :--- | :--- |
| `ego-spandau.png` | Start, Ego camera, passenger view, HUD |
| `jump-page.png` | Vehicle menu, Jump to entry point page open, entries listed |
| `jump-done.png` | After `menu.do jump Stadtgrenze`: free camera, bus at a kerbside stop |

## Steps and results

| # | Step | Result |
| :-- | :--- | :--- |
| 1 | `menu.do open`, `menu.do jump` | PASS: Jump page lists the map's entry points, with numbered duplicates |
| 2 | `menu.do jump Stadtgrenze` | PASS: menu closes, camera mode changes Ego to Free, camera translation changes |
| 3 | Active vehicle put at the entry | PASS by eye: the bus stands at a kerb beside a bus stop shelter in `jump-done.png`; the entry's coordinates were not compared with the vehicle's |

## Observations (not checked further)

- `menu.state` reports an empty `free_entries` list on the Jump page. The page itself lists the entries, because it reads the load job directly; the field is refreshed only on the Select page. Harmless to the jump, but the field is misleading when read from the protocol.
- After the jump the bus reports gear D at 1 to 4 km/h, although no drive input was sent in this run. Not investigated.
- The run log has a warning about a malformed `matl` block at `sli` line 84 (`skipping malformed spline block`). Not related to the camera.
