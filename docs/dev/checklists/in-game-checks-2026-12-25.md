# In-game checks, 2026-12-25

Items 3, 4, 6, 7 and 8 of section 2 of the [priority list](../../planning/archive/priority-list-2026-12-26.md). Written on 2026-12-25 and brought to `master` on 2026-12-31; the steps were not run. **To verify** marks a step or
value that the repository does not confirm. When a check is done, also update the board line and the priority
list ([CLAUDE.md](../../../CLAUDE.md) section 6). Commit no screenshot and no OMSI content.

## Common setup (all items)

1. Build the commit under test (`cb9d6e43` or later) and note its hash: `python3 scripts/locked.py cargo build --release -p opts-game -p opts-cli`.
   Follow the rustrim `game.lock` rule for every run.
2. In one shell (the binaries are under your target directory; `target/release` is assumed):

   ```sh
   export OMSI="/home/louisgoodnews/nvme2n1/steamapps/common/OMSI 2"   # the default of scripts/visual-ab.sh
   export OUT=/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work/checks-2026-12-25
   export OPTS_CLI_TOKEN=$(openssl rand -hex 16) OPTS_LOG_DIR=$OUT/logs; mkdir -p "$OUT/logs"
   ```

3. **Start** (per item): `target/release/opts-game --omsi-path "$OMSI" --cli-port 44201 <item flags>`.
   `opts-cli` below means `target/release/opts-cli` in a second shell with the same exports.
4. Screenshot: `opts-cli screenshot --name <name>.png` (saved under `~/.local/share/opts/captures`).

## Item 3: M-0122 frame times on an idle machine

**Preconditions:** release build; no build, agent or other game running (note `uptime`); 1920x1080 windowed,
vsync off (default); map `Bad_Huegelsdorf_2020`, vehicle `MAN_SD200/MAN_SD77.bus`, hour 12; poses
[m0122-reference.poses](../../../scripts/visual-views/m0122-reference.poses) (**to verify:** not tuned, not
confirmed as a bus stop).

| Step | Do | Expect |
| :-- | :--- | :--- |
| 1 | Copy `scripts/visual-ab.sh` and `scripts/require-linux.sh` to `$OUT`. In the copy, after `cli sim.pause >/dev/null` add `[ -n "${BLOOM:-}" ] && cli settings.set graphics.bloom "$BLOOM" >/dev/null` and `cli sim.get > "$OUT/$name.sim.json"`. | Two edited lines, repository unchanged. |
| 2 | In `shoot()`, after `sleep 2` add `s=$(wc -l < "$OPTS_DBG_FRAMES"); sleep 10; echo "$1 $s $(wc -l < "$OPTS_DBG_FRAMES")" >> "$OUT/$name.windows"`. | One line per pose with CSV start and end line. |
| 3 | Three interleaved rounds of baseline (`BLOOM` unset), off, low, natural, high. Per run: `TMPDIR=$OUT OPTS_DBG_FRAMES=$OUT/<run>.csv BLOOM=<value> OPTS_BIN=$PWD/target/release/opts-game OPTS_CLI=$PWD/target/release/opts-cli POSE_FILE=$PWD/scripts/visual-views/m0122-reference.poses bash $OUT/visual-ab.sh <run> Bad_Huegelsdorf_2020 MAN_SD200/MAN_SD77.bus` | 15 runs, five screenshots each. |
| 4 | Per window, take column 2 of the CSV (frame time, seconds): average and 99th percentile. | Criterion 1: average at most 16.7 ms, p99 under 25 ms (baseline). |
| 5 | Check `light_quality.level` in each `.sim.json`. **To verify:** the governor can still step later in the run; re-read `opts-cli sim.get` if in doubt. | Level 0; flag any run that is not. |

**Record:** the `.csv`, `.windows`, `.sim.json`, screenshots, commit, load average; a table per setting.
**Write to:** the Status line and Notes of [M-0122](../../src/roadmap/phase-12/M-0122.md). Say whether the earlier
6 ms versus 20 ms gap recurs.

## Item 4: M-0157 breakdowns (acceptance 3)

**Preconditions:** flags `--map-path "$OMSI/maps/Bad_Huegelsdorf_2020" --vehicle-path "$OMSI/Vehicles/MAN_SD200/MAN_SD77.bus" --autostart --windowed`.
**To verify:** that this bus's scripts drive `elec_busbar_main` (without it no fault is raised).

**Distance:** with the fixed seed, the first fault comes after about **190.7 km** of driving with the setting on.
For a short check, set `MEAN_DISTANCE_M` in `crates/opts-sim/src/vehicle/breakdown.rs` to `500.0` in a local
build (fault after about 640 m), **never commit it**, and say so in the result. **To verify:** whether
`opts-cli sim.time_scale <n>` can shorten the real drive instead.

| Step | Do | Expect |
| :-- | :--- | :--- |
| 1 | Start; `opts-cli settings.set vehicle.breakdowns on` (or Settings, Vehicle, Breakdowns). | Answer shows `on`. |
| 2 | `opts-cli vehicle.breakdown` | `mode on`, `failed false`, a `distance_left_m`. |
| 3 | Start the engine, switch lights on, drive. Poll step 2. | `distance_left_m` falls. |
| 4 | Drive until `failed true`. Watch lights, doors, engine. | `flag 1`; main busbar down (lights out). **To verify:** which consumers stop and whether the engine keeps running. |
| 5 | While still moving faster than 0.5 m/s: `opts-cli vehicle.breakdown --repair true` | `refused true`, fault stands. |
| 6 | Stop, repeat the command. | `refused false`, `failed false`; electrics come back. **To verify:** whether switches must be operated again. |
| 7 | `opts-cli settings.set vehicle.breakdowns off`; undo the local edit. | Setting is the default again. |

**Record:** the JSON answers of steps 2, 4, 5, 6; one screenshot failed and one repaired; the distance used.
**Write to:** the Status line of [M-0157](../../src/roadmap/phase-16/M-0157.md) (date, vehicle, result).

## Item 6: OPTS-128 AI buses, look and hover

**Preconditions:** flags `--map-path "$OMSI/maps/Berlin-Spandau" --vehicle-path "<any bus>" --autostart --windowed`
(**to verify:** map folder name), default traffic, `OPTS_DEV_HOUR=12`; a scheduled bus must be on the road
(`opts-cli traffic.scheduled`).

| Step | Do | Expect |
| :-- | :--- | :--- |
| 1 | Wait near a served stop until a scheduled bus is within the mini map's radius. | Route-colour dot with a halo and an arrow inside, turning with the bus. Trains: plain arrows. |
| 2 | Press F6, zoom so the bus is visible. | Same dot and arrow; it moves smoothly. |
| 3 | Hover the dot (within 12 px). | Label: line, destination, every course stop with `HH:MM`, next stop marked `>`. |
| 4 | Hover near the screen edges and on a long course. | Note any clipping or unreadable size (known risk). |
| 5 | Move off the dot; then close with F6. Hover an unscheduled car or bus. | Label disappears; no label for unscheduled traffic. |
| 6 | With the map open: `opts-cli hud.fullmap` | `last_us`, `worst_us` near the 3 to 4.4 ms budget in [minimap.md](../../src/architecture/minimap.md). |

**Record:** screenshots of mini map, full map and label at 1280x720 and 1920x1080; the step 6 answer; map and hour.
**Write to:** the Status row of [OPTS-128](../../planning/issues/stories/OPTS-128-feature-ai-buses-on-the-map.md). Stages 5 and 6 stay open.

## Item 7: M-0152 free-drive boarding (acceptance 3)

**Preconditions:** flags `--map-path "$OMSI/maps/Berlin-Spandau" --vehicle-path "<MAN NL202 EN92 .bus>" --autostart --windowed`
(**to verify:** the `.bus` path), no trip, `gameplay.passengers` on (default). Stop: station `3215086`, used by
the [2026-11-24 run](../../src/roadmap/phase-16/M-0152.md).

| Step | Do | Expect |
| :-- | :--- | :--- |
| 1 | `opts-cli bus.set_timetable --clear true` | No trip is followed. |
| 2 | Drive to the stop (or `opts-cli session.spawn "<absolute bus path>" --stop 3215086`; **to verify:** that it stays a free drive). Wait until people stand there. | Count them; take a screenshot. |
| 3 | Stop at the sign, set the parking brake, open the front door (default `NumpadDivide`). | `opts-cli vehicle.passengers`: `at_stop true`; waiting people approach and board. |
| 4 | Poll step 3 until `approaching` is 0; compare `inside` with the step 2 count. | All shown people board, within capacity. In the earlier run boarding stopped with people left: record it if it recurs. |
| 5 | Negative half (a bus with another destination does not take them). | **To verify / blocked:** the protocol does not expose a waiting person's destination; a visual check with a trip set is only indicative. |

**Record:** two screenshots, the `vehicle.passengers` answers before and after, the log.
**Write to:** the Status line of [M-0152](../../src/roadmap/phase-16/M-0152.md) and of
[OPTS-036](../../planning/issues/bugs/OPTS-036-free-drive-boarding.md).

## Item 8: OPTS-127 resources and loading pipeline

**Preconditions:** flags `--windowed` only (start at the main menu), `OPTS_LOG_LEVEL=info`; map
`Berlin-Spandau` or any large map, any bus. The repository names no list of converted resources to probe,
so this is a smoke test of the converted crates ([OPTS-127](../../planning/issues/epics/OPTS-127-epic-direct-bevy-dependencies.md), stages 1 to 3).

| Step | Do | Expect |
| :-- | :--- | :--- |
| 1 | Main menu, new game wizard: pick map, bus, date (calendar), start. | Every page fills; catalogue listed; no error. |
| 2 | Watch the load. | Finishes; ground, objects, textures, glass, mirrors and pedestrians render. |
| 3 | Drive across several tiles. | New tiles load with the same content. |
| 4 | Spawn a second vehicle: `opts-cli session.spawn "<bus path>"`, then `opts-cli session.respawn`. | It appears complete; `opts-cli session.vehicles` says `alive`. |
| 5 | Press F12 while moving (refusal toast); open and close the pause menu and a dialog; check displays, exhaust smoke, sounds. | All appear as before. |
| 6 | Quit to menu, load a second time; exit. Then `grep -rniE "panic|error|does not exist" "$OUT/logs"`. | No hit that concerns a missing resource or system parameter; report every hit. |

Not covered by these steps (**to verify** how to reach them): benchmark, attachments, consists.
`contains_resource` itself cannot be queried in game.

**Record:** the log folder, screenshots of steps 2 and 4, the grep output.
**Write to:** the Status row of [OPTS-127](../../planning/issues/epics/OPTS-127-epic-direct-bevy-dependencies.md) (runtime checks only;
stage 4 and the owner sign-off stay open).
