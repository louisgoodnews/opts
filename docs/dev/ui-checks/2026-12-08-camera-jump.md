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

## Follow-up by reading the code (2026-12-08)

No game run was made for this follow-up; each point is from the source.

- **Empty `free_entries` on the Jump page:** `refresh_entries` in `crates/opts-game/src/in_game/vehicle_menu/entries/refresh.rs` returns early unless the page is Select or Formation, so the field is filled only there. The Jump page builds its list from `entry_records()` (`vehicle_menu/rebuild.rs:77`), and the remote `jump <text>` resolves names the same way (`actions/remote/lookup.rs:57`), so the jump itself does not depend on the field. Possible fix: add the Jump page to the gate in `refresh_entries`. Not changed here.
- **Gear D creep:** at zero throttle `EngineSpec::compute_torque` returns 0 (`crates/opts-sim/src/vehicle/drivetrain/specs.rs`), so the engine alone does not move the bus. The motion must come from a non-zero throttle, a slope under the stop, or another input. The 2 cm/s residual in `crates/opts-sim/src/vehicle/chassis.rs:203` is far below 1 km/h. A live check with `vehicle.dynamics` at the stop, with the throttle and the road gradient logged, would settle it. Not run here.
- **`matl` warning at `sli` line 84:** the warning comes from `crates/opts-omsi-scenery/src/formats/scenery/sli/parse.rs:40`, and the case is covered by `parse_tests.rs` (`a_tutorial_fragment_in_a_matl_block_does_not_reject_the_file`), which expects the file to be kept. The warning is the intended skip, not a fault.
