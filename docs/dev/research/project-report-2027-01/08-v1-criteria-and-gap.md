# 08 · What version 1.0 means, and the gap on master

Status: research note, 2027-01-01. Base: `origin/master` at `df9593de`. Ticket IDs refer to `docs/planning/issues/`; milestone IDs (M-NNNN) to `docs/src/roadmap/`. "Met / partly / missing" is judged from the files cited; nothing was built or run.

## 1. The 1.0 definition

**Found in the project documents: no 1.0 criteria.** No file defines a 1.0 release, a 1.0 scope, or a 1.0 checklist. The project's own release language stops at `v0.1.0-alpha`:

- `README.md:5`: "Status: early development — a runnable prototype, not a release."
- `SECURITY.md:5`: "There are no stable releases yet."
- `ROADMAP.md:22` (Phase 7): "CI matrix, packaging, v0.1.0-alpha release". `docs/src/roadmap/phase-7/M-0036.md` is the alpha milestone; the roadmap's only release checkbox is `v0.1.0-alpha` (`ROADMAP.md:312`).
- `docs/src/contributing/release-process.md:1-5`: "Semantic versioning, the changelog and binary publishing are **not yet written**." The gate is for "a `v0.x.0` tag".
- `docs/src/contributing/setup.md:9`: "no crate is split before v1.0.0" (a refactoring gate, not a release definition).
- `docs/src/vision.md:136-138`, Stage 5 (Platform): "A stable public release is available for Windows, Linux, and macOS." This is the closest thing to a 1.0 sentence, and it is a stage, not a version.
- `docs/src/meta/critical-review-2026-10-08.md:257-264` (finding F-021): "Unclear delivery criteria and lack of clear definition of done for the simulator's initial release." The review asked for this to be defined; it still is not.

The owner's framing in the coordinating session is "version 1.0 = the first release that covers all basic functions". That is not written in the repository.

**Proposed 1.0 definition (proposed, not in the docs):** OPTS 1.0 is the first public, packaged release in which a player can install OPTS, point it at their own OMSI 2 installation, choose a map and a vehicle, drive a timetabled route with passengers and AI traffic, save and restore the session, and find the controls, settings and manual without the developer documentation. Content is not shipped; the player supplies it.

The proposal follows the vision's own stages 2 to 5 (`docs/src/vision.md:124-138`: reader, driver, simulator, platform) and the README's "what works today" table (`README.md`, "What works today").

## 2. Criteria table (proposed)

Status is on `origin/master` at `df9593de`. Evidence paths are relative to the repository root.

| # | Criterion (proposed) | Status | Evidence |
|---|---|---|---|
| C1 | **Reader:** OMSI 2 assets load (vehicles, scenery, maps, timetables, scripts) | partly | Parsers list in `README.md` "What works today"; "compiles all 6,062 scripts of the reference corpus" (`README.md`); Phase 3 "🟢 complete" (`ROADMAP.md` phase table); open content defects: OPTS-291 (epic, critical), OPTS-303 (343 missing `.o3d`), OPTS-100 (texture fallback chain). |
| C2 | **Map loading and streaming** of a full map with terrain, roads, scenery, sky | partly | Tile streaming and radius settings, M-0080 done 2026-10-29 (`docs/src/roadmap/phase-4/README.md:19`); terrain and water: OPTS-290 (water, critical), OPTS-071 (height service, bug); Ahlheim bugs OPTS-276, OPTS-280, OPTS-279. |
| C3 | **Vehicle driving:** kinematic and dynamic driving, doors, lights, cockpit controls, articulated buses | partly | `README.md` "Vehicles" and "Scripts" rows; articulated buses, M-0053; Phase 10 M-0077, M-0078 done (`ROADMAP.md:25`). Open: OPTS-074 (vehicle controls, start procedures, dashboard, high), OPTS-075 (trailer seam, high), OPTS-151 (SD200 creep, medium). |
| C4 | **Passengers and timetables:** stops, boarding, tickets, timetable circuits, bus-stop displays | partly | Timetables M-0099 `f16375bc`, M-0155 `4cd96cd1` (`README.md` "Timetables"); free-drive boarding M-0152 `7e465ce7`; cash desk not open, "Not yet" in `README.md`; OPTS-077, OPTS-036 (free drive boards no passenger, high), OPTS-053 (fares, low). |
| C5 | **Simulation of a network:** AI traffic, pedestrians, traffic lights, passenger routing, delays | partly | AI traffic and pedestrians, `README.md` rows "AI traffic" and "Pedestrians"; Phase 4 at 16 of 33 milestones (`ROADMAP.md:19`); passenger journey routing "Not yet" (`README.md`); OPTS-072, OPTS-076, OPTS-054 (roaming vehicles, low). |
| C6 | **Controls and input:** keyboard rebinding, mouse driving, gamepad and wheel, all menus reachable | partly | Keyboard registry M-0142 first slice `73a747be` (2026-12-05), mouse driving M-0143 first slice (`docs/src/roadmap/phase-7/README.md`); gamepad and wheel rebinding open (`controls.rebind` still "Feature not available yet!", `docs/src/roadmap/phase-7/README.md`; M-0035 "Planned", `docs/src/roadmap/phase-7/M-0035.md`); OPTS-049 (low), OPTS-289. |
| C7 | **Sound:** engine, scenery, AI and player sounds, audio settings | partly | Engine and Audio settings M-0027 (`docs/src/roadmap/phase-4/M-0027.md`, `opts-audio` crate); player sound first slice M-0102 (`opts-audio` 11/11, `opts-omsi-sound` 7/7 tests, `docs/src/roadmap/phase-4/M-0102.md`); open: OPTS-073 (announcements, force feedback, scenery and AI gaps, low), OPTS-304 and OPTS-305 (bugs, medium), OPTS-277 (audio spec), OPTS-298 (audio recorded only). |
| C8 | **Graphics** at a default look that is acceptable | partly | Phase 8 first stage "looks too weak" (`ROADMAP.md` phase table, Phase 8 row); Phase 12 in progress; alpha-to-coverage and light calibration open: OPTS-293, OPTS-294, OPTS-292. |
| C9 | **Performance and frame budget** on the reference maps | missing (for 1.0 target) | Tile spawn frames of 40 to 80 ms (OPTS-157, critical), mirror cameras cost about 9 ms of 17 ms (OPTS-158, critical); frame target decision open (OPTS-185, critical); budget ledger OPTS-165 (critical). |
| C10 | **UI and menus:** main menu, new game, loading, HUD, Help, pause | partly | Shell, wizard, HUD and settings done (`ROADMAP.md:24`, Phase 9); Load game is real (`docs/src/roadmap/phase-10/M-0069.md`); open: OPTS-146 (settings pane does not scroll, medium), OPTS-287 (HUD sign-off, medium), OPTS-055 (Help table, low). |
| C11 | **Settings:** every option that a player needs, with a generated reference | partly | Registry, generic page, 22 settings, `settings.*` protocol (`docs/src/roadmap/phase-9/M-0063.md`, status 🟡); settings reference generated (`docs/src/reference/settings.md`); controls rows open (OPTS-285). |
| C12 | **Save and restore** of the session | met (core); partly (sections) | Session save, M-0069 Done 2026-10-13, commit `5fb809fd`, ADR-0011 (`docs/src/roadmap/phase-10/M-0069.md`); passenger-load save section done (`docs/src/roadmap/phase-12/M-0124.md:44`); open: fuel save section (M-0123, `docs/src/roadmap/phase-12/M-0123.md:49`); replay format OPTS-191 (high). |
| C13 | **Career or progression** | missing | OPTS-047 "promised but not planned" (gap, high); first slice decided in `docs/decisions/0080-iss047-career-first-slice-money-after-m0156.md`; Phase 18 proposed. Needed only if the owner puts career in 1.0 (see section 5). |
| C14 | **Accessibility** | partly | Automatic part of M-0065 done, gamepad traversal and golden screenshots, commit `3ec53d6f` (`docs/src/roadmap/phase-9/M-0065.md`); usability test "written; no session held" (same file); screen reader unverified; OPTS-289 open (medium). |
| C15 | **Localisation** (English and German at least) | partly | Language-pack format and discovery M-0083, closed 2026-12-21 (`docs/planning/BOARD.md:309`); `opts-l10n` crate; language-pack trial open (`ROADMAP.md:24`). |
| C16 | **User documentation** (install, controls, troubleshooting, manual) | missing | M-0035 "Planned" (`docs/src/roadmap/phase-7/M-0035.md`); `docs/src/user/` does not exist; the book is spec- and developer-heavy (`docs/src/SUMMARY.md`). |
| C17 | **Release and distribution** (binaries, checksums, release notes, changelog) | missing | M-0034 and M-0036 "Planned" (`docs/src/roadmap/phase-7/README.md`); `.github/workflows/` holds only `ci.yml` and `deploy-docs.yml`; the only tag is `docs-freeze-2026-10-06`; `CHANGELOG.md` has only "Unreleased"; README "Not yet": "packaged releases". |
| C18 | **Architecture gate for a public version:** refactoring cycle and release gate | partly | Gate written (`docs/src/contributing/release-process.md`, M-0126 done), not yet run for a release; Phase 999 continuous (`docs/src/roadmap/phase-999/README.md:16`); structure ratchet in `docs/dev/structure-known.txt`; crate-split OPTS-068, OPTS-085 open (high, epics). |

## 3. Blocking tickets per criterion

| Criterion | Blocking tickets (open, from `docs/planning/issues/`) |
|---|---|
| C1 Reader | OPTS-291 (epic, critical), OPTS-303 (high), OPTS-100 (high), OPTS-105 and OPTS-107 (low, spec counts) |
| C2 Map loading | OPTS-290 (critical), OPTS-071 (high), OPTS-276, OPTS-280, OPTS-279 (bugs, high), OPTS-314 (epic, high, blocked by OPTS-318) |
| C3 Vehicle driving | OPTS-074 (high), OPTS-075 (high), OPTS-151 (medium), OPTS-306 and OPTS-307 (low); open items of M-0067 and M-0090 (Phase 10, `ROADMAP.md:25`) |
| C4 Passengers and timetables | OPTS-036 (high), OPTS-077 (low, cash desk), OPTS-053 (low, fares) |
| C5 Network simulation | OPTS-072, OPTS-076, OPTS-078, OPTS-054 (all low) |
| C6 Controls | OPTS-049 (low, gamepad and wheel), OPTS-285 (medium, `controls.rebind`), OPTS-289 (medium) |
| C7 Sound | OPTS-073, OPTS-304, OPTS-305, OPTS-277, OPTS-298 |
| C8 Graphics | OPTS-293, OPTS-294, OPTS-292, OPTS-141 (high, visual check), OPTS-133 and OPTS-134 (low, AO) |
| C9 Performance | OPTS-157, OPTS-158, OPTS-160 (critical), OPTS-165, OPTS-180, OPTS-181, OPTS-185, OPTS-186 (critical owner decisions), OPTS-161 (high) |
| C10 UI and menus | OPTS-146 (medium), OPTS-287 (medium), OPTS-286 (low) |
| C11 Settings | OPTS-285 (medium) |
| C12 Save | OPTS-191 (high, replay format), M-0123 fuel section, M-0124 passenger-load section |
| C13 Career | OPTS-047 (gap, high) |
| C14 Accessibility | OPTS-289 (medium); usability test (no ticket, protocol only) |
| C15 Localisation | language-pack trial (Phase 9, no ticket ID found) |
| C16 Documentation | M-0035 (no ticket; Phase 7 milestone) |
| C17 Release | M-0034, M-0036 (no ticket; Phase 7 milestones) |
| C18 Release gate | OPTS-068, OPTS-085 (high, epics) |

Note: the issue list has 174 task files and 55 bug files; this table names only those that bear on a criterion. No ticket was opened by this note.

## 4. What is clearly missing

1. **A written 1.0 definition.** No file has one; F-021 asked for it on 2026-10-08.
2. **Any release pipeline or binary.** M-0034 and M-0036 are planned; no release workflow exists; `CHANGELOG.md` has no version section.
3. **User documentation.** No `docs/src/user/`; M-0035 planned.
4. **Career and progression** (OPTS-047), if it is in scope.
5. **Passenger journey routing, the cash desk and fares** (README "Not yet"; OPTS-077, OPTS-053).
6. **Gamepad and wheel rebinding**, and the usability test and screen-reader check (M-0035, M-0065).
7. **Frame-time budget on the reference maps** (OPTS-157, OPTS-158, OPTS-185).

## 5. Open questions for the owner (scope)

One per line, with a recommendation.

- Is career and progression (OPTS-047) in 1.0, or after it? **Recommendation: after 1.0.** It is a gap with no plan, and decision 0080 already scopes only a first slice.
- Does 1.0 require gamepad and wheel rebinding? **Recommendation: yes for gamepad, deferred for wheel** (wheel needs hardware; M-0035 splits them).
- Is the usability test (five participants, six tasks, `docs/src/meta/usability-test-protocol.md`) a 1.0 gate? **Recommendation: yes**, run it before the release tag, since it is the only check of the first-start flow.
- Which maps are the reference set for 1.0 (OPTS-186 asks about the two others cold)? **Recommendation: Köln, Berlin-Spandau and Ahlheim V5**, the maps already in the field reports.
- Is a frame target of 30 fps on the low settings acceptable for 1.0 (OPTS-185)? **Recommendation: yes for 1.0; 60 fps on the high preset only.**
- Is passenger journey routing (README "Not yet") required, or is a timetable run with passengers enough? **Recommendation: timetable run with passengers is enough for 1.0;** routing after.
- Does 1.0 ship with the OMSI content compatibility defects OPTS-291 and OPTS-303 open? **Recommendation: no for critical items; the Ahlheim and Hamburg set must be clean.**
- Which version number follows the alpha? The roadmap says `v0.1.0-alpha` (M-0036), and the vision says "stable public release". **Recommendation: publish `v0.1.0-alpha`, then `v0.9.x` betas, and call the first stable release `1.0.0`;** record this in `docs/src/contributing/release-process.md`.

## 6. Hand-back

- Branch: `agent/report-v1`, worktree `/home/user/opts-wt-report-v1`.
- Commit: the HEAD of `agent/report-v1` after the commit step (hash in the hand-back message).
- Not built, not run, no code changed. No OMSI asset or text was copied (CLAUDE.md §8).
