# Report 08: readers of `.prt`, `.hole`, `.dsc` and `.mp3`

| Metadata | Value |
| :--- | :--- |
| **Report** | Closes [report 02](02-format-coverage.md) Code-vs-spec row 8 (`.prt`, `.hole`, `.dsc` unverified) and answers the `.mp3` question |
| **Date** | Trace of 2026-11-29; written and spot-checked 2027-01-02 |
| **Ticket** | [OPTS-102](../../planning/issues/tasks/OPTS-102-prt-hole-dsc-mp3-reader-trace.md) |
| **Source** | [iss102-readers-2026-11-29.md](../../dev/research/iss102-readers-2026-11-29.md) (method, install counts and open questions) |

Report 02 is not edited; this report supersedes it for these four extensions.

## Status per extension

| Type | Status in OPTS code | Loaders traced |
| :--- | :--- | :--- |
| `.prt` | `[K]` No reader. | Tile list (`opts-omsi-map` `formats/map/global/parse/environment.rs`), tile sibling joins in `opts-world-load` (`tile_ground/terrain.rs:35` reads `.terrain`, `tile_ground/water_splines.rs:25` reads `.water`) |
| `.hole` | `[K]` No reader. | The same tile loaders; the mesh loader `crates/opts-bevy/src/loader.rs:52` reads `o3d` only |
| `.dsc` | `[K]` Read for weather `<Name>_<LANG>.dsc` (`crates/opts-omsi-weather/src/folder.rs:155-171`) and `Chrono_<LANG>.dsc` (`crates/opts-omsi-map/src/formats/chrono/entry/scan.rs:67-68`). No reader for map `global_<LANG>.dsc` or vehicle `.dsc`. | Weather catalogue, chrono scan, situation and envir loaders |
| `.mp3` | `[K]` No reader. Sound clips are decoded as WAV only (`crates/opts-game/src/audio_content.rs:23-24`). | Sound lookup, audio decode |

Spot check (2027-01-02): `folder.rs` lines 155-171 filter on `.dsc`, split the stem at the last `_` and read the file, as stated.

## Not shown

- ❓ Whether OMSI itself opens `.map.prt`, `.o3d.hole`, `global_<LANG>.dsc`, vehicle `.dsc` or `.mp3` files. No runtime test is planned ([decision 0095](../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md), OPTS-102 Q1).
- `[C]` No scanned config names an `.mp3` (330,005 files, 2026-11-29); 18 `.mp3` files exist and are unexplained.
- The count of config files that name `.prt`, `.hole` or `.dsc` did not finish on 2026-11-29 and needs the OMSI install.
