# Open questions: timetable, zug, ticketpacks, repaints, environment, fonts, opl, org, engine-config, misc types, itx

Research report, 2026-12-31. Branch `agent/res-formats-b`. No code, test or build was run. Nothing was fetched from the game folder; no OMSI binary or asset was opened. Corpus facts quoted below come from the existing format pages, not re-measured.

## Summary table

| Question | Verdict | Next step |
| :--- | :--- | :--- |
| Q-TT-01 interpolation by index or distance | likely: index (OPTS default, corpus self-test); OMSI itself open | game: debug overlay, unlisted station |
| Q-TT-02 `[profile_otherstopping]` unit | open | game: dwell with and without record |
| Q-TT-03 profile names | partly: name is the key `[addtrip]` refers to (label); `Nachtbus` meaning open | game: profile dialog |
| Q-TT-04 `[priority]`, tour number, busstop 2nd value | open; field order of `[newtour]` conflicts with openOMSI | corpus file order check (needs install files), then game |
| Q-TT-05 `GetTTDelay` definition | open | read `.osc` callers (install files), then game |
| Q-TT-06 stop detection | open | game with debug overlay |
| Q-TT-07 `[StnLink]` values 4 to 8 | open | game: link dialog, change one value |
| Q-TT-08 night lines | open; openOMSI shows `5 & 5N` as two separate names, no rule | game: `Nachtbus` profile, `N` tours |
| Q-TT-09 Mo-Fr tours on holidays | open; forum says editor has separate Holiday day type | game on a holiday date in range (decision 0015) |
| Q-ZUG-01 unknown group name | open | install-file grep of pool names; game for lookup |
| Q-ZUG-02 `.ttp` naming a `.zug` | likely no (weak, second hand) | install-file grep; game |
| Q-ZUG-03 flipped chain vs flipped car | open; openOMSI reverses a coupled section independently | game: 2-car train, reverse one car |
| Q-TP01 voice name numbers/letters | open | game: observe voices per passenger |
| Q-TP02 27 `.otp` without `[voicepath]` | open; wiki says voice path "has to be set" (second hand) | game: pack without voicepath |
| Q-TP03 `.alt` voices | open | game |
| Q-TP04 tickets without mesh | open | game: cash desk |
| Q-RP01 `[CTC]` binding | partly: zero-based integer index, one variable per `[CTC]` (second hand); list order open | game: script variable and list order |
| Q-RP02 default index 0 | open | game |
| Q-RP03 case and leading spaces | open (OPTS trims) | game |
| Q-RP04 `.cti` merge order, duplicates | open (OPTS sorts) | game |
| Q-RP05 `[setvar]` predefined vs declared | open; `_varlist.txt` rule second hand | install-file join (no run), then game |
| Q-ENV01 fog thickness, precip 3-5, groundwet | partly: openOMSI reads groundwet 1st value as wetness; OPTS uses 2nd and 3rd; OPTS mapping likely wrong | game: change one value per preset |
| Q-ENV03 preview images | open | game: situation menu |
| Q-ENV04 `ICAO.txt` | likely: airport list for METAR lookup; picker not confirmed | game UI |
| Q-ENV05 sun-state interpolation | open | game: time-of-day sweep |
| Q-FN01 duplicate font names | open | game: two `.oft` same name |
| Q-FN02 scanned folders | likely: `Fonts` of every content root (second hand) | game: font in an add-on |
| Q-FN03 size mismatch | open | game (low) |
| Q-FN04 `[char]` encoding | partly: openOMSI tries the byte as 1250, 1251, 1252 | game: non-ASCII glyph |
| Q-OPL01 auto-load of `.opl` | open | game (needs the DLL, which is banned to inspect) |
| Q-OPL02 inert variables without DLL | open | game without DLL |
| Q-OPL03 meaning of INEO variables | open; DLL banned, scripts only | `.osc` reading (install files) |
| Q-ORG04 `S.L.kennzeichengroesse` | open | install-file script grep; game |
| Q-ORG05 fleet-number collisions in AI | open | game |
| Q-EC02 `gamectrler` `[axis]` pairs | partly: openOMSI names the wheel-axis slot (0 to 7) | game: bind and read |
| Q-EC03 `[game]` vs `[vehicles]` same name | open | game |
| Q-MS02 `.cti` `[setvar]` scope | likely: belongs to preceding `[item]` (openOMSI lists it under each item) | game or corpus check |
| Q-MS03 `.hum` `[links]` order, 22 vs 28 values | open; openOMSI frame x right, y forward, z up | game: edit one value |
| Q-MS04 `.owt` precip 3-5, groundwet, press | see Q-ENV01; `[press]` hPa, default 1013 (second hand) | game |
| Q-MS06 `.rra` purpose | open (low) | game or corpus |
| Q-MS07 `.rdy` regenerated when missing | open (low); openOMSI ignores them | game: remove one, start |
| Q-MS08 `.ocu` `[type_tour]` | open; openOMSI lists `[number_tour]`, not `[type_tour]` | corpus check, then game |
| Q-01 who reads `.itx` | likely: the game itself (texture download list), not an installer (wiki snippet) | game: missing URL behaviour |
| Q-02 missing URL harmless | open | game, network off |
| Q-03 `https://` | open; OPTS reader rejects it | game or wiki page |
| Q-04 zero-byte file | open | game with `Bremen-Nord.itx` |
| Q-05 destinations only `Vehicles\` and `Sceneryobjects\` | partly: wiki examples name these two; "like" suggests more | corpus check, then game |

Second-hand sources are marked **(2nd hand)**. Verified means read in this repository or fetched from a public page in this session.

## Important findings

1. **Clean-room provenance of openOMSI (decision needed).** openOMSI (`https://github.com/openOMSI-org/openOMSI`, AGPL-3.0, LICENSE fetched) publishes `docs/FORMATS.md`. Its project description says it recreates OMSI 2 and reverse-engineers the original game's code ([Wikipedia](https://en.wikipedia.org/wiki/OMSI_2), second hand). ADR-0002 forbids copying GPL code and text. I used openOMSI only to find facts and cite them; I copied no text. The owner should decide whether openOMSI facts may be cited in our docs at all, since its authors may have derived them from the binary.
2. **Ground wetness (Q-ENV01, Q-MS04): OPTS mapping is probably wrong.** `environment.md` and `opts-bevy/src/weather/effects/surface.rs:41-42` use the second value / 255 as wetness and the third / 120 as puddles. The corpus presets (from `environment.md`): dry `0 0 0`, rain `30.6 255 0`, soaked `78 255 115.9`, icy wet `77.9 133.2 20.9`, snow `1.7 255 0`. The second value is 0, 255, 255, 133.2, 255 and does not order the wetness; the first value does (0, 1.7, 30.6, 77.9, 78). openOMSI's FORMATS.md says the first value is the ground wetness (0..255) (2nd hand, see Finding 1). **Likely**, not proven. Game check: one preset, change only the first value, watch the road. Also `crates/opts-omsi-weather/src/types.rs:104` still says "three values of unknown meaning": a stale comment (CLAUDE.md §10).
3. **`[newtour]` field order (Q-TT-04).** `timetable.md` says three lines: tour name, vehicle group, number. openOMSI writes `[newtour] number ai-group extra` on one line (2nd hand). Either the layout differs by version or one source is wrong. Check the field order in an installed `.ttl` (read-only) before any code change.
4. **Ticket pack voices.** Wiki snippet (2nd hand): a voice path "has to be set" for passengers to speak. This is a candidate answer for Q-TP02 but not verified.
5. **Night lines.** openOMSI's example `[deactivate_lines] 5 & 5N` (2nd hand) shows `5N` as its own line name next to `5`. It is evidence for a naming convention, not for OMSI's night-line rule (Q-TT-08).

## Question details

### timetable (`docs/src/formats/text/timetable.md`)

- **Q-TT-01** (`crates/opts-omsi-timetable/src/interpolation.rs:14-16`, default `ByIndex`). The default is index-based because the corpus self-test (`crates/opts-omsi/tests/timetable_corpus/hidden.rs`) predicted 33,948 hidden manual times better by order (88 % vs 75 % within half a minute). That tests prediction, not OMSI. Verdict: likely. Game: debug overlay on a sparse trip, compare an unlisted station's arrival.
- **Q-TT-02** (`trip.rs:30`, comment "❓"). Open. Standing time unit: game test with and without the record. openOMSI lists `[profile_otherstopping]` without a unit (2nd hand).
- **Q-TT-03**. openOMSI describes `[profile] name minutes` and `[addtrip] trip profile departure-minutes` (2nd hand): the name is the key a trip refers to, which supports "label". Verdict: likely label. What `Nachtbus` changes: game.
- **Q-TT-04**. See Finding 3. `[priority]` and the second `[busstop]` value: no source found. Open.
- **Q-TT-05, Q-TT-06**. Open. Answering needs reading the scripts that call `GetTTDelay` (install files, read-only) and a game drive with the overlay.
- **Q-TT-07**. Open. Game: edit one link value in the editor and compare the scheduled run.
- **Q-TT-08**. See Finding 5. Open.
- **Q-TT-09**. `decisions/0015-holidays-deferred-in-day-rule.md` holds the open question. A forum thread (2nd hand, [OMSI WebDisk thread 874](https://reboot.omsi-webdisk.de/community/thread/874-frage-omsi-2-fahrplan/) via search snippet) says the editor offers day types Holiday, Hols (school holidays) and No Hols, and that a holiday must be listed in `holidays.txt` to be seen as one. That suggests a Mo-Fr tour does not run on a holiday unless the holiday day type is chosen. Not verified. openOMSI reads `[holiday]` single days and `[holidays]` ranges from `Holidays.txt`. Game: a date in a `Holidays.txt` range with a Mo-Fr tour (Berlin-Spandau's file ends 2015, so a different map is needed).

### zug (`text/zug.md`)

- **Q-ZUG-01**. `crates/opts-omsi-scenery/src/formats/trains/mod.rs:48-74` treats a bare name as a group. openOMSI calls the second column "a vehicle file (or pool group name)" (2nd hand) but gives no lookup rule. Install-file grep for the group names and their `ailists.cfg` rows, then game.
- **Q-ZUG-02**. openOMSI's timetable section lists no `.zug` reference (2nd hand). Likely no, weakly supported. Install-file grep.
- **Q-ZUG-03**. openOMSI describes a coupled part's reverse flag ("1 = coupled rear end forward") and `[couple_back] file reversed` (2nd hand). A wiki snippet (2nd hand, [Zugverkehr in OMSI 2](https://reboot.omsi-webdisk.de/wiki/entry/122-zugverkehr-in-omsi-2/), not fetched: the host was refused by the agent proxy) says test single cars by changing 0 to 1. The open point is whether the flag flips one car or the whole chain. Game: two-car train, reverse one car.

### ticketpacks (`text/ticketpacks.md`)

- **Q-TP01, Q-TP03, Q-TP04**. No source found. Game: observe voice choice per passenger; a `_alt` voice; a ticket without a mesh at the cash desk.
- **Q-TP02**. Wiki snippet (2nd hand, [Fahrkarten](https://reboot.omsi-webdisk.de/wiki/entry/75-fahrkarten/) via search): the voice path has to be set. Not fetched. Game: a pack with no `[voicepath]`, observe silence or a default.

### repaints (`text/repaints.md`)

- **Q-RP01**. openOMSI (2nd hand) says the integer variable selects "an item by zero-based index; each `[CTC]` group has its own variable" (FORMATS.md, Changing textures by script). A forum snippet (2nd hand, [Zufällige Textur Auswahl](https://reboot.omsi-webdisk.de/community/thread/10510-zufaellige-textur-auswahl/), not fetched) agrees. Still open: whether the list order is sorted alphabetically. OPTS sorts (`crates/opts-repaints/src/model.rs:61`), but that is OPTS's choice, not proof of OMSI's.
- **Q-RP02**. openOMSI writes `[CTC] Colorscheme <folder> 0` with a third value 0 and does not say what it means (2nd hand). Game.
- **Q-RP03, Q-RP04**. OPTS trims names and merges folders (`repaints.md`). No OMSI evidence. Game: two `.cti` with one duplicate item.
- **Q-RP05**. A forum snippet (2nd hand) says a variable counts only if declared in a `_varlist.txt`. A join of the `.cti` `[setvar]` names with the install's `_varlist.txt` files needs the install (read-only, no run). Then game.

### environment (`text/environment.md`)

- **Q-ENV01**. See Finding 2. `[fog]` second value: openOMSI calls it "fog density" with no unit (2nd hand). `[precip]` values 3-5: openOMSI names them only "three more" (2nd hand). Game: one-value-at-a-time tests on a copied `.owt` (must use a test copy, never edit the install).
- **Q-ENV03**. Open. Game: check whether preview images are the situation's saved texture.
- **Q-ENV04**. openOMSI reads `[currWeather_ICAO]` as a METAR lookup (2nd hand). The list file is most likely the picker's source; not confirmed. Game UI.
- **Q-ENV05**. Open. Game: time-of-day sweep and sample a colour.

### fonts (`text/fonts.md`)

- **Q-FN01**. Open. Game: two `.oft` with one name, different bitmaps.
- **Q-FN02**. openOMSI: "Fonts are found by `[newfont]` name in every content root's `Fonts`" (2nd hand). Likely: add-on roots count. Game: font defined only in an add-on.
- **Q-FN03**. Open, low. Game.
- **Q-FN04**. openOMSI: a glyph is also tried as the same byte in code pages 1251, 1250 and 1252 (2nd hand). Partial. Game: non-ASCII glyph.

### opl (`text/opl.md`)

- **Q-OPL01, Q-OPL02, Q-OPL03**. The DLL is not to be inspected (ADR-0002). openOMSI mentions the `GPM` plug-in and `.opl` only in passing (2nd hand). Q-OPL03 needs reading the 11 vehicles' `.osc` (install files, read-only). Q-OPL01 and Q-OPL02 need a game run with and without the DLL: owner decision whether a run without the DLL is allowed.

### org (`text/org.md`)

- **Q-ORG04**. Open. Install-file grep of `S.L.kennzeichengroesse` in `.osc`; game check.
- **Q-ORG05**. Open. Game: AI mode with two buses of one number.

### engine-config (`text/engine-config.md`)

- **Q-EC02**. openOMSI gives the wheel-axis slot 0 to 7 in `gamectrler.cfg` (2nd hand, FORMATS.md, `[openOMSI.WheelAxis]`). Partial. Game: bind an axis and read.
- **Q-EC03**. Open. Game.

### misc types (`text/misc-types.md`)

- **Q-MS02**. openOMSI lists `[item] name variable texture` and `[setvar] name value` as one entry (2nd hand, FORMATS.md line 1712). Likely: `[setvar]` belongs to the preceding item. Corpus or game check.
- **Q-MS03**. openOMSI (2nd hand): `[links]` values are in the model frame, x right, y forward, z up; the 22-value list is given. The 28-value form is not covered. Game: edit one value.
- **Q-MS04**. See Finding 2 and Q-ENV01.
- **Q-MS06**. Open, low.
- **Q-MS07**. openOMSI ignores `.terrain_x.rdy` as "editor cache" (2nd hand). Does not answer OMSI's regeneration. Game: remove one `.rdy`, start a map.
- **Q-MS08**. openOMSI's `.ocu` list has `[number_tour]` and no `[type_tour]` (2nd hand). Corpus check of which keyword is used.

### itx (`docs/src/formats/itx.md`)

- **Q-01**. A wiki snippet (2nd hand, [Textures via Internet](https://reboot.omsi-webdisk.de/wiki/entry/99-textures-via-internet/) and [Internettexturen](https://reboot.omsi-webdisk.de/wiki/entry/58-internettexturen/), via search, not fetched) says the game downloads textures from the URLs in `.itx`, and that the destination path starts with a folder such as `Sceneryobjects` or `Vehicles`. Likely: the game itself reads it. Not an installer.
- **Q-02, Q-03, Q-04**. Open. Game with network off (Q-02); game or the wiki for `https` (Q-03); game with `Bremen-Nord.itx` (zero bytes) (Q-04). OPTS's reader rejects `https` (`crates/opts-omsi-itx/src/lib.rs:105`).
- **Q-05**. Partly: the wiki examples name only `Sceneryobjects` and `Vehicles`, and the word "like" suggests the list is open. Corpus check of destinations (read-only), then game.

## Novel solutions

The owner asked for new ideas. I searched for each idea; "no prior work found" means the searches found none, not that none exists.

1. **Field meaning by correlating corpus values with a named preset.** Put the presets in a table and check whether a candidate field is monotone with a known weather state (the groundwet first value, Finding 2). *What is new:* using the corpus's own preset set as a labelled dataset instead of a single test drive. *Nearest prior work:* [dinorefurb documentation standard](https://dinorefurb.com/documentation-standard/) records each inferred field with its evidence; [velocityra game-file-format list](https://velocityra.github.io/awesome-game-file-format-reversing/full/) collects reversing notes. Neither describes a correlation method. *Risk:* correlation is not cause; a wrong label gives a plausible wrong answer. *Smallest experiment:* the groundwet change in one copied preset (Finding 2).
2. **Differential oracle from the game's own output.** Use the game's timetable display and the debug overlay as the oracle, compare to OPTS's `station_times` output for the same trip, and treat each mismatch as a test. *What is new here:* turning the existing `hidden.rs` self-test into a game-verified oracle. *Nearest prior work:* [recanalyst format notes](https://github.com/goto-bus-stop/recanalyst/wiki/Reverse-Engineering-the-Recorded-Game-File-Format) use behaviour-diffing for an RTS replay format; [reverse-engineering guide](https://dinorefurb.com/documentation-standard/) describes behaviour-equivalence tests. *Risk:* the overlay may not show the internals we need. *Smallest experiment:* one trip with three manual times, compare one hidden station.
3. **Clean-room-safe fact source via public behaviour reports only.** Restrict every fact to wiki and forum text, never to a reimplementation. *What is new:* a provenance rule per fact in the format pages. *Nearest prior work:* openOMSI itself (see Finding 1) is an open reimplementation with its own FORMATS.md. *Risk:* this removes the most detailed source. *Smallest experiment:* re-tag the second-hand facts in this report with source type; no code change.

## What needs the installed game (summary)

- **Game run needed:** Q-TT-02, 06, 07, 08, 09; Q-TP01-04; Q-RP02-04; Q-ENV01 (one-value tests), Q-ENV03, Q-ENV05; Q-FN01, 03, 04; Q-OPL01, 02 (with and without the DLL, owner decision); Q-ORG05; Q-EC03; Q-MS07; Q-02, 04; Q-ZUG-03; Q-TT-01 (overlay); Q-ENV04 (UI); Q-FN02.
- **Install files only, read-only, no run:** Q-TT-04 (`.ttl` field order); Q-TT-05 (`.osc` callers of `GetTTDelay`); Q-ZUG-01 and Q-ZUG-02 (pool names, `.ttp` refs); Q-RP05 (`_varlist.txt` join); Q-OPL03 (`.osc` of 11 vehicles); Q-ORG04 (`.osc` grep); Q-MS08 (`.ocu` keyword census); Q-05 (`.itx` destinations).
- **Answerable without the game:** Q-MS02 (likely, by a corpus check); Q-ZUG-02 (likely no); Q-01 (likely: the game reads `.itx`, second hand). Needs owner decision: Finding 1 and the openOMSI citation policy.

## Commands and checks

- No build, no test, no code change. Commit and `python3 scripts/local_ci.py --fast --strict` are in the hand-back.
