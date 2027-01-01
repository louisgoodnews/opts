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

Run on 2026-12-08 after the first check: `opts-game` debug build from `agent/open-items-followup`, Berlin-Spandau with MAN SD200 - SD77, `--autostart --windowed --camera ego --traffic 0 --pedestrians 0 --no-hot-reload`, control port 44201, shut down by `shutdown` at the end. Run files are in the scratch folder `game-check/open-items-170858`, not committed. The rustrim game on port 44301 was stopped beforehand at the owner's request.

- **Empty `free_entries` on the Jump page (reproduced live):** `menu.state` shows `free_entries` empty on the Jump page, and also on the Main page before any Select visit. Source: `refresh_entries` in `crates/opts-game/src/in_game/vehicle_menu/entries/refresh.rs` returns early unless the page is Select or Formation. `refresh_entries` in `crates/opts-game/src/in_game/vehicle_menu/entries/refresh.rs` returns early unless the page is Select or Formation, so the field is filled only there. The Jump page builds its list from `entry_records()` (`vehicle_menu/rebuild.rs:77`), and the remote `jump <text>` resolves names the same way (`actions/remote/lookup.rs:57`), so the jump itself does not depend on the field. Possible fix: add the Jump page to the gate in `refresh_entries`. Not changed here.
- **Creep (reproduced live, cause probable, not proven):** after the jump, with the parking brake on and the gear in neutral, speed stayed at 0.0 m/s for 20 s. With the parking brake released and gear `drive` set (throttle 0.0 from `drive.controls`), speed rose from 0.09 to 0.69 m/s over 18 s. In neutral on the same spot it rose from 0.92 to 1.00 m/s over 9 s. The engine cannot account for the motion: `EngineSpec::compute_torque` returns 0 at zero throttle (`crates/opts-sim/src/vehicle/drivetrain/specs.rs`). The 2 cm/s residual in `crates/opts-sim/src/vehicle/chassis.rs:203` is far below these speeds.

  **Update 2026-12-08 (settled, see [OPTS-151](../../planning/issues/bugs/OPTS-151-bus-creeps-in-neutral-and-on-flat-ground.md)):** the slope explanation is wrong. With the new `terrain.height` probe (protocol 1.39) the spot is flat (grade 0.0 % at the start), and the bus creeps in neutral as well as in drive, with the throttle at zero. The motion comes from the vehicle script's drive torque (`m_wheel`, 520 to 865 N·m), which does not follow the selected gear.
- **`matl` warning at `sli` line 84:** the warning comes from `crates/opts-omsi-scenery/src/formats/scenery/sli/parse.rs:40`, and the case is covered by `parse_tests.rs` (`a_tutorial_fragment_in_a_matl_block_does_not_reject_the_file`), which expects the file to be kept. The warning is the intended skip, not a fault. Reproduced live: five `matl` warnings on line 84 (`invalid number for matl index '== START =='`) and one `path` warning on line 120 (`invalid number for path type '1.5'`), with no panic.
