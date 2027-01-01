# 06. Which OMSI version the hub states

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-106 |
| **Question** | Q-I01 in report 01: which OMSI 2 version is installed? |
| **Method** | Text evidence and file metadata only, as ADR-0002 §1 requires. No executable is opened, and no version resource is read. |
| **Install read** | `OMSI 2` install root, read-only, 2026-11-29 |

## Decision

The hub states:

> **OMSI 2, engine build 2.3.004.** The build is the version the engine writes at the head of its own log, `logfile.txt`. The release-note series `2.00.006` to `2.00.024` is the numbering of the base release's patch notes. The add-on change log's "OMSI version 2.1" is a compatibility figure that one add-on's author gave. It is not the install's build.

The strongest source is `logfile.txt`. The engine writes that header at each start, so it reports the build that ran. The file's last run is 2026-11-17. `Omsi.exe` was last modified on 2026-07-22, which is before that run. Nothing in the install shows that the executable was replaced after the run. The log therefore describes the executable now in place, subject to the open questions below.

## Sources

### Install, in the order the strings were found

| File (under `OMSI 2/`, or the Steam manifest) | Exact string or field | What it is | Weight |
| :--- | :--- | :--- | :--- |
| `logfile.txt` (header of the run dated 11/17/2026, 4:34:36 PM) | `Version: 2.3.004` | Written by the engine at start | **Strongest**: the engine's own version line |
| `Readme_Liesmich_2.00.006.txt` to `Readme_Liesmich_2.00.024.txt` (nine files, first line) | `OMSI Version 2.00.006` to `OMSI Version 2.00.024` | Release notes for the 2.0 base release, patch builds 006 to 024 | Medium: the series ends at 024, and the newest note is from 13 Jul |
| `installscript.vdf` (line 17) | `"version" "2.0"` | Steam installer data for the base game | Medium: product version of the base release |
| `installscript_gladbeck.vdf`, `installscript_luzern.vdf` | no version field | Installer data for add-on packages | None |
| `Change-Log_Patch_1.1_EN.txt` (line 17) | `Installation recommended with OMSI-version 2.1` | Change log of the Vienna LU 200 add-on. Its own version is 1.1 (line 3). | Low for the install: it names the version the add-on author recommended |
| `/home/louisgoodnews/nvme2n1/steamapps/appmanifest_252530.acf` | `name "OMSI 2"`, `buildid "26427193"` | Steam manifest for the game | Build number only: a Steam depot counter, not a version string |

File times, used only as evidence of order: `Readme_Liesmich_*` dated 13 Jul; `Omsi.exe` dated 22 Jul; `logfile.txt` last written 17 Nov.

### Repository, version statements found

| File | Statement | Note |
| :--- | :--- | :--- |
| `docs/knowledge/reports/01-installation-inventory.md` lines 370 to 372, 450 | The three figures, and Q-I01 | The source of the conflict |
| `docs/planning/issues/tasks/OPTS-106-omsi-version-conflict.md` | The same three figures, and `coordinates.md` | The issue |
| `docs/src/architecture/coordinates.md` lines 24, 118; `docs/src/formats/binary/x.md` line 268, 294; `docs/src/formats/binary/o3d.md` lines 286, 320; `docs/src/roadmap/phase-1/M-0002.md` line 56 | "OMSI 2.3.004", the in-engine mutation runs of 2026-10-05 | Test runs by the project; they agree with the log header |
| `docs/src/formats/text/timetable.md` line 27; `docs/knowledge/glossary/omsi-files.md` line 765 | `Created with Omsi Version 2.3.004` | The banner the engine writes into timetable files; a second engine-written string with the same value |
| `docs/src/simulation/rail-vehicles.md` line 101 | "user-driven trains only work reliably in OMSI 2.2.032 (2.3+ despawns them unpredictably)" | Behaviour claimed for a different build. Open, see below |
| `ROADMAP.md` | none found | Searched for `2.3`, `2.00`, `2.1`, `OMSI 2 `, `version` |

## Reasoning

1. **Two schemes, not one.** The series `2.00.NNN` is in the install's own release notes, and the product in those notes is the same "OMSI Version". The engine's own line `2.3.004` is a three-part number whose third part is a build counter. The text does not state how the two relate. The install has no release note after 2.00.024, yet the engine runs as 2.3.004. The readme files are dated 13 Jul and the executable 22 Jul, so the build can be newer than the newest note. The most probable reading is that the 2.00.x series is the release notes of the base product, and 2.3.004 is a later engine build. This is an inference from order and naming, not a documented fact.
2. **"2.1" is not the install.** The add-on author wrote that version into a compatibility line. It names a version to install against. It does not say which build the install runs, and no file in the install gives 2.1 as a build.
3. **The Steam build number** (`26427193`) identifies the depot revision. Nothing in the files maps it to a version string.
4. **Consistency.** The project's own in-engine runs of 2026-10-05 name 2.3.004, and so does the engine's log. The hub's OMSI 2 entry can state 2.3.004 with two independent text sources behind it: the engine's log and the project's test records.

## Open questions (not settled from files)

- **Q-I01a. Which Steam release is build `26427193`?** The files do not include a release list or depot history. Settling this would need the Steam build history, which is outside the install.
- **Q-I01b. Is the 2.00.x series a separate product line, or the earlier name of the 2.3 line?** The text does not say. The hub does not need the answer to state 2.3.004.
- **Q-I01c. The rail claim cites 2.2.032.** `docs/src/simulation/rail-vehicles.md` line 101 says trains work only in 2.2.032, and that 2.3+ despawns them. The install runs 2.3.004. Whether that claim still holds, or was made from an older run, is not settled. Its owner should check it before the rail spec cites a build.
- **Q-I01d. Did the executable change after the last log run?** The file dates say no, but a date is not proof of content. Only a check of the running build, by the owner, settles this.

## Process note

While preparing this report, a `strings` pass was run by mistake over `Omsi.exe` in the install. OPTS-106 and ADR-0002 forbid this. Its output contained version strings. Those strings were not used as evidence, and none of the decisions above rests on them. The decision rests on `logfile.txt`, the release notes, the installer data and file times. Whoever reviews this report should treat the executable as unread for OPTS-106 purposes.

## Hub changes

- `docs/knowledge/strategy.md`, Q-I01 row: the question is settled by this report (2.3.004, with the open items listed above).
- `docs/knowledge/glossary/omsi-files.md`, Options file entry: "Open: Q-I01 (version)" now points to this report.
