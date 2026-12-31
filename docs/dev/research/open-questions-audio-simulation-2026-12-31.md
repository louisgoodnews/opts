# Open questions: audio, vehicle simulation and ISS-043 (ABS, ASR, driver aids)

| Field | Value |
| :--- | :--- |
| **Date** | 2026-12-31 |
| **Scope** | Q-ids and uncertainty marks (❓) in [audio-system](../../src/architecture/audio-system.md), the Q-SND table of [sound_cfg](../../src/formats/text/vehicles/sound_cfg.md), and [docs/src/simulation](../../src/simulation/); ISS-043. ISS-304 and ISS-305 are left out (other work). |
| **Method** | Read docs and code in this worktree (`grep`, `sed -n`, `git log`). No build, no test run. Web search for ISS-043 and for the novel-solutions check only; snippets, no full pages. |
| **Earlier note** | [ISS-043 and ISS-042 (2026-12-23)](iss042-043-abs-asr-soc-2026-12-23.md) already answers the ABS and ASR code questions. This note does not repeat them; it adds open items and stale claims found since. |

## 0. Summary table

| Question | Verdict | Next step |
| :--- | :--- | :--- |
| **Q-AU06** (condition modes 0, 4, 5) | **Stale doc, guessed code.** The docs say these definitions are left out. The code plays them with invented semantics, and a test asserts those semantics. | Owner decision: drop modes 0, 4, 5 (matches the docs) or keep them and label the reading ❓. Fix the doc either way. |
| **Q-BSI-1** (unit of `M_Wheel`) | **Open.** `M_WHEEL_UNIT = 1.0` is a placeholder, but its doc comment says the unit was "read from the scripts". That contradicts Q-BSI-1. | Experiment E1 ([omsi-experiment-protocol](../../src/architecture/omsi-experiment-protocol.md)); reword the code comment now. |
| **Q-AU01** (OMSI fall-off with distance) | **Open.** The code uses a stand-in law. | OMSI experiment (audio-system §11). |
| **Q-AU07** (scenery script variables) | **Open, consistent with code.** | Owner decision on scenery script variables. |
| **Q-AU05** (OMSI AI engine speed) | **Open.** Stand-in gear model. | Compare an AI engine-loop pitch with a recorded OMSI speed trace. |
| **Q-AU03** (output device, latency) | **Open.** No device or latency setting in code. | Settings decision; low priority. |
| **Q-AU04** (tyre surface source) | **Open.** No code reads texture surface values for sound. | Read the texture configuration format in prose; decide. |
| **Q-AU02** (virtual loops keep position) | **Open, as documented.** Not re-checked in code here. | Decide; change code only if wanted. |
| **Q-SND-001** (loop pitch curve) | **Partly settled.** Linear form in use; the exact curve is still a reading. | Compare `ratio^scale` with the linear form on one loop. |
| **Q-SND-002, -003, -006** | **Open.** Parsing exists for some; meaning does not. | OMSI experiment or owner decision (§1.8). |
| **Q-SND-004** (`[viewpoint]` 3 and 4) | **Open.** 2, 6, 5, 1 read from file names. | Check the file names of 3 and 4 in prose; owner decision on the default. |
| **Q-SND-005** (`-1` curve) | **Likely, not proven.** Read as seconds since start. | Compare the fade-in with a recorded starter. |
| **Q-VP-01** (trailer hitch formula) | **Open.** No OMSI reference in the repo. | Joint-angle test (design in articulation-physics). |
| **Q-OSC-G3** (`malfunction_gettime`) | **Open, not implemented.** No code names it. | Recorded run of the breakdown menu. |
| **Q-VS-1** (cable copy order) | **Open.** The architecture page headlines "resolved" but lists the order as remaining. | VS1 rig run with the copy before and after the frames. |
| **ISS-043** (ABS and ASR) | **Code exists and is wired. Missing: tests, sourced thresholds, script-side facts, a live check.** | §3.4. |

**Verified** = read in this worktree (code lines, grep results, git history). **Second hand** = taken from docs or search snippets, not re-checked. Nothing was built or run.

## 1. Audio system and sound configuration

### 1.1 Q-AU06: condition modes 0, 4 and 5 (stale doc, guessed code)

- **Docs say:** modes 0, 4 and 5 are not understood, and "OPTS plays modes 1 to 3 … and leaves definitions with another mode out" ([sound_cfg.md:399](../../src/formats/text/vehicles/sound_cfg.md); [audio-system §11](../../src/architecture/audio-system.md)). The census gives 749 such definitions (sound_cfg.md:383).
- **Code says:** `compare` in `crates/opts-game/src/sound_logic/levels.rs:9-18` implements all six modes:
  - mode 0: `|variable − value| ≥ 0.05`
  - mode 4: `variable ≥ value − 0.05`
  - mode 5: `variable ≤ value + 0.05`
  - Only −1 and other values return `None` (not played).
- **Test:** `crates/opts-game/src/sound_logic/tests.rs:53-71` asserts these invented semantics.
- **History:** modes 0, 4, 5 were added in commit `1729c400` (2026-10-20, "engine pitch/rooms/conditions"); the code moved in `65a6cfba` (M-0151). The docs were not updated.
- **Why it matters:** mode 0 covers the horn (`cockpit_hupe_volume 3`, sound_cfg.md:391). The mode-0 reading would make the horn play when its volume is *not* 3, which looks backwards. A guess, not a finding.
- **Verdict:** the code and the docs disagree (**verified**). What modes 0, 4 and 5 mean is **open**.
- **Next step:** owner decision. Either return `None` for 0, 4 and 5 (matches the docs; silences about 630 definitions) or keep them and mark the reading ❓ in sound_cfg.md and in the test. Fix the other doc in the same change (CLAUDE.md §10).

### 1.2 Q-AU01: OMSI fall-off with distance (open)

- **Code:** `crates/opts-game/src/scenery_sound.rs:56-58`: `Distance::new(r, max(6r, r + 40 m))`, with `r ≥ 0.5`. The same law is used by the player's and the AI's voices (audio-system §8a).
- **Answer:** no OMSI value is known. The docs say this is a stand-in (audio-system §8a, §11). **Verified** as open.
- **Next step:** the experiment in audio-system §11 (empty map, looping `[sound]` of known range, with and without the fifth `[3d]` value; loudness from `pactl list sink-inputs` or a recording).

### 1.3 Q-AU07: scenery script variables (open, consistent)

- **Code:** `crates/opts-game/src/scenery_sound/values.rs:8-24` maps only the session clock and weather names; any other name returns `None`, which the caller reads as 0.
- **Answer:** the object's own script variables are not read. Matches the docs. **Verified.**
- **Next step:** owner decision whether scenery objects get a script runtime (depends on M-0045, paused).

### 1.4 Q-AU05: engine speed of AI vehicles (open)

- Stand-in gear model (audio-system §9): idle 650 rpm, shifts at 2,100 rpm. The pitch of every AI engine loop depends on it. Second hand (audio-system §9).
- **Next step:** compare an AI bus's engine-loop pitch with a recorded OMSI speed trace. Needs an install; no code change before that.

### 1.5 Q-AU03: output device and latency (open)

- `grep` for device and latency in `crates/opts-audio` finds nothing relevant; Bevy's default device is used. **Verified** by grep.
- **Next step:** a settings decision; low priority.

### 1.6 Q-AU04: tyre surface source (open)

- The audio code does not read `[surface]`, `[moisture]` or `[puddles]`. `grep` of `crates/opts-game/src` for surface and moisture finds only HUD and control-surface files. **Verified** by grep.
- **Next step:** read the texture configuration format in prose (the `x.bmp.cfg` files) and decide whether tyre sound reads it (M-0102).

### 1.7 Q-AU02: virtual loops keep position (open, as documented)

- audio-system §3 item 3 says a returning virtual loop restarts from the beginning. Second hand; not re-checked in code here.
- **Next step:** owner decision; code only if wanted.

### 1.8 Sound configuration (Q-SND-001 to -006)

| Id | Verdict (this note) | Evidence | Next step |
| :--- | :--- | :--- | :--- |
| Q-SND-001 | Partly settled. The linear form `1 + (v/ref − 1) × scale` is in use; `ratio^scale` is not excluded. | sound_cfg.md:298; audio-system §10a. `sound_logic/speed.rs` not read here. | By-ear or measured comparison of the two curves on one loop. |
| Q-SND-002 | Open. The fifth `[3d]` value is parsed and not used. | audio-system §8a (second hand: `crates/opts-omsi-sound/src/lib.rs:98-99`). | Same experiment as Q-AU01 (fifth value set and not set). |
| Q-SND-003 | Open. Params 2 and 3 of `[conditionSingle]` have no meaning in the docs. | sound_cfg.md:300, 374-399 (census table). | Owner with an install. |
| Q-SND-004 | Partly settled. 2, 6 interior; 5, 1 exterior; 3 and 4 unknown. | `crates/opts-game/src/sound_logic/viewpoint.rs:10-16` (second hand via the iss304-305 note). | Check file names of 3 and 4 in prose; owner decision on the default. |
| Q-SND-005 | Likely, not proven. `-1` is treated as seconds since the voice started. | `sound_logic/levels.rs` (the `-1` branch); sound_cfg.md:302. | Compare the fade-in with a recorded starter. |
| Q-SND-006 | Open. OPTS reads 0 for an unknown name; OMSI's behaviour is unknown. | sound_cfg.md:303; audio-system §8a. | Cannot be settled from the docs; needs an experiment. |

## 2. Vehicle simulation (docs/src/simulation and the architecture pages they cite)

### 2.1 Q-BSI-1: unit of `M_Wheel` (open, with a contradictory comment)

- **Code:** `crates/opts-sim/src/vehicle/mod.rs:44-50`: `M_WHEEL_UNIT: f32 = 1.0`. The doc comment calls the units "read from the scripts" and cites `docs/src/architecture/script-integration-report.md`.
- **Docs:** Q-BSI-1 (bus-script-integration.md:223; pending-omsi-verification.md:20) says the unit is unknown and needs calibration; vehicle-functions.md:76 agrees.
- **Verdict:** open (**verified** by reading both). The code comment claims more than the docs establish.
- **Next step:** experiment E1 (omsi-experiment-protocol.md:53, three vehicles of known mass). Until then reword the comment to "placeholder; calibration open (Q-BSI-1)".

### 2.2 Q-VP-01: trailer hitch formula (open)

- **Code:** `crates/opts-sim/src/vehicle/trailer.rs:119-144` uses the hitch's finite-difference velocity (`prev_hitch`). vehicle_physics.md:194 describes it and the older `sin(ψ)` form.
- **Answer:** no OMSI reference exists in the repo (vehicle_physics.md:219). **Verified** as open.
- **Next step:** the joint-angle test in [articulation-physics](../../src/architecture/articulation-physics.md).

### 2.3 Q-OSC-G3: `malfunction_gettime` (open, not implemented)

- `grep -rn malfunction crates` finds no code. vehicle-functions.md:199 and :352 name the trigger as a host requirement. **Verified** by grep.
- **Next step:** a recorded run of the breakdown menu; then implement or drop the requirement.

### 2.4 Q-VS-1: order of the control-cable copy (open)

- osc-runtime.md:217 says the copy runs once per step after all engines (head first, then parts front to back). Whether OMSI uses the same order is untested.
- vehicle-scripts-route.md:98 headlines Q-VS-1 as "resolved (2026-10-12)" but lists the order as remaining. The status is mixed.
- **Next step:** VS1 rig run with the copy before and after the frames. Make the headline match the open remainder.

### 2.5 Items marked ❓ in docs/src/simulation (second hand, not re-checked)

| Where | Open item | Status here |
| :--- | :--- | :--- |
| vehicle-dynamics.md:58, 76-77 | `[rot_pnt_long]` meaning; `achse_maxforce` as rated load | `[rot_pnt_long]` is parsed (`crates/opts-omsi-vehicles/src/formats/vehicles/bus/extras.rs:118`); meaning open. |
| vehicle-dynamics.md:62; brakes.rs:15-17 | Brake factor 0.55 and build-up times | Assumed (the code comment says so). Open. |
| vehicle-functions.md:133, 253, 265, 382 | PZB inputs, fare zone logic, cabin fogging, overhead line | Open. Not read. |
| fuel-battery.md:35 | Unit of `engine_tank_content`; charge variable | Covered by the 2026-12-23 note §4. Open. |
| pedestrians.md:22 | Walking speeds (OMSI values) | Open; modelling choice. |
| lane-kinds.md:29 | Narrow road paths meaning bikes | Inferred. Open. |
| rail-vehicles.md:68 | OMSI rail physics | Open; scripts only. |

## 3. ISS-043: ABS, ASR and driver aids

### 3.1 What is in the code (verified)

- `crates/opts-sim/src/vehicle/aids.rs` (130 lines): `wheel_slip` (line 67), `brake_share_for` (ABS, line 77), `drive_share_for` (ASR, line 109). Constants at lines 15-31, each marked `TODO(owner)`.
- Called from `crates/opts-sim/src/vehicle/step/forces.rs:74-81` (ASR, worst driven-wheel slip) and `:113-117` (ABS, per wheel).
- Switches: `crates/opts-game/src/driver_aids.rs` reads `gameplay.abs` and `gameplay.asr` (value `true`) and writes them into the player's `VehicleController` every frame; registered in `crates/opts-game/src/plugin.rs:76`.
- Defaults: off. `docs/src/reference/settings.md:232-233` says `false`.
- Git: commit `53241a8e` is an ancestor of `origin/master` (`git merge-base --is-ancestor`). Its subject is "wip … uncommitted agent work, not built".

### 3.2 What is missing or stale (verified)

- **No tests.** `grep` for `DriverAids`, `brake_share_for`, `drive_share_for`, `wheel_slip` and the switch keys finds no test file.
- **Stale header.** `crates/opts-sim/src/vehicle/brakes.rs:8-9` still says "no ABS"; `forces.rs` contradicts it.
- **Stale doc.** `docs/src/simulation/vehicle-functions.md:122` says ABS "never engages" with chassis-derived speeds. True only off script drive and below 0.01 m/s (2026-12-23 note §2.5).
- **"ABS self-test" comments not reworded.** `crates/opts-bevy/src/vehicle_setup/runner.rs`, `vehicle_setup/tests/stepping.rs` and `crates/opts-game/tests/vehicle_start/census.rs` use the word for the script interlock `bremse_abs_selftest`, not anti-lock (M-0165 work item 4).
- **Thresholds unsourced.** ABS: slip limit 0.15, release step 0.25, reapply 0.02, minimum speed 2 m/s. ASR: slip limit 0.10, cut 0.05, reapply 0.01, floor 0.3. All `TODO(owner)`.
- **Script side unknown.** Which script drives ABS, and what it reads and writes, is not recorded (ISS-043 work item 1). Whether the stock script ABS on top of the aid (double ABS) misbehaves is untested.

### 3.3 What is public (second hand, from search snippets)

- ABS is typically triggered when a wheel's slip passes a threshold, sometimes with deceleration as a second condition. Some designs change the threshold with road friction and speed. Source: patent summaries, e.g. [US 5211452](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5211452) and [US 5707121](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5707121). Individual designs, not a standard; **not a source for OPTS's numbers**.
- Regulation: UN R13 Annex 13 holds the ABS test requirements; category 2 and 3 systems are exempt from some paragraphs (snippet of the MLIT copy, [UN_R013H.pdf](https://www.mlit.go.jp/jidosha/un/UN_R013H.pdf)). Para 5.2.1.22 for N2 and N3 is **not confirmed**: the search returned no text. R13-H covers passenger cars; N2 and N3 probably fall under R13 (an inference from the titles).
- The 2026-12-23 note cites a Chalmers paper for a pre-set optimal slip of about 0.2, not a truck figure. Not re-read here.

### 3.4 Verdict for ISS-043

| Question | Verdict |
| :--- | :--- |
| Is there ABS and ASR code? | Yes, on master, off by default. |
| Is it wired to the player's vehicle? | Yes (`driver_aids.rs`, `forces.rs`). |
| Is it tested? | No. |
| Are the thresholds sourced? | No. |
| Which script drives it, and does it run? | Open; needs an OMSI install. |
| Live check? | None. |
| Severity | Keep minor (agrees with the 2026-12-23 note). |

**Next steps:** (1) owner or reader: script variables in prose; (2) tests for `brake_share_for`, `drive_share_for`, `wheel_slip` and the switch sync; (3) reword the three "ABS self-test" comments and the `brakes.rs` header; (4) live run with `gameplay.abs` off and on on a script-driven bus; (5) the UNECE text for para 5.2.1.22 once the host is reachable.

## 4. Novel solutions

Owner requirement (2026-12-31). For each topic: what is new, how it works, what was searched, the nearest prior work, the risk and the smallest experiment. Where the search found nothing, it says "no prior work found"; a search cannot prove that nobody has done something. Searches were standard-mode snippet searches (links are the sources read).

### 4.1 Q-AU06: test the condition-mode meanings against the corpus's own paired definitions

- **What is new:** instead of guessing a mode's meaning, test a hypothesis on the installation's own data. For one variable (e.g. `cockpit_hupe_volume`), a mode-0 definition and the mode-1 definitions of the same variable must partition the values. If the horn's value 3 is excluded by mode 0, a sibling with mode 1 at value 3 would contradict it. The check uses only file statistics, not OMSI text, so ADR-0002 is respected.
- **How it works:** tabulate, in prose, `(variable, mode, value, played file)` for each mode-0/4/5 definition; test whether the modes that a variable uses form a consistent partition of its observed values.
- **Search:** "inferring semantics of configuration parameters from usage census game asset files" ([Berkeley static extraction of config options](https://amplab.cs.berkeley.edu/?p=195), [ConfEx](https://arxiv.org/pdf/2008.08656), [JAMER game asset benchmark](https://arxiv.org/pdf/2606.19830)). Nearest: type inference for config keys and usage linking in game projects. They type keys; none infers comparison semantics from a corpus. **No prior work found** for comparison-mode semantics in a game's sound configuration.
- **Risk:** the partition may be consistent with more than one reading; a census can rank readings but not prove one.
- **Smallest experiment:** one variable, the horn (`cockpit_hupe_volume`, sound_cfg.md:391). Tabulate its definitions in prose and see whether a mode-0 reading is consistent with the mode-1 values. Owner decides from the table.

### 4.2 Q-AU01: A/B loudness fit from matched monitor recordings

- **What is new (as far as searched):** record OPTS's and OMSI's output with the same listener pose and the same clip, through the system monitor source, and fit the two-parameter curve (rolloff, cutoff) to the ratio. The stand-in law is then replaced by a fit to measured data rather than by a guess.
- **Search:** "game audio distance attenuation curve measured from recordings rolloff fit" ([Unreal sound attenuation](https://dev.epicgames.com/documentation/unreal-engine/sound-attenuation-in-unreal-engine?lang=en-US), [Roblox DistanceAttenuationMode](https://create.roblox.com/docs/reference/engine/enums/DistanceAttenuationMode.md)). Nearest: engine presets and custom float curves; the search found no measured-and-fitted rolloff in a game engine. **No prior work found** for fitting a game's rolloff from recordings of two engines.
- **Risk:** OMSI's own mixer gain may differ from the clip level; the A/B ratio needs the same clip and gain, or it measures the mixer and not the rolloff.
- **Smallest experiment:** one clip, three distances (2, 10, 30 m) in both games; compare the ratios of the two recordings. Needs an OMSI install and the owner.

### 4.3 ISS-043: derive the ABS slip threshold from the tyre model instead of a constant

- **What is new (for OPTS):** replace `ABS_SLIP_LIMIT` (0.15, a constant `TODO(owner)`) with the slip at the peak of OPTS's own friction curve (`ROAD_FRICTION`, `brakes.rs`), so the threshold follows the surface. This is a published idea in general form; what is new here is that the threshold comes from the game's own tyre model and needs no truck number.
- **Search:** "ABS slip threshold optimisation simulation tyre friction adaptive stopping distance". Nearest: adaptive slip-ratio control from friction estimates ([Chalmers thesis](https://odr.chalmers.se/bitstreams/d76b9888-82b4-4f17-8ac2-ee8ace89c806/download); [Shahed University, Automatika 2019](https://hrcak.srce.hr/file/348113); [arXiv 2306.14730, particle filter with Magic Formula](https://export.arxiv.org/pdf/2306.14730); [Politecnico di Torino NMPC-ABS](https://iris.polito.it/retrieve/handle/11583/2990438/726947)). **Prior work exists** for the general idea; **no prior work found** for deriving OPTS's constants from its own tyre model.
- **Risk:** OPTS's tyre model is itself unvalidated (the 0.85 limit and `ROAD_FRICTION` are assumptions), so a threshold derived from it inherits that error.
- **Smallest experiment:** a unit test (no OMSI needed) that sweeps the slip of the tyre model and checks that the derived threshold sits at the friction peak; then the stopping-distance comparison in the rig with the aid off and on.

### 4.4 ISS-043: ASR from the speed difference of the driven axles (no prior work found in the search)

- **What is new (as far as searched):** cut the drive torque from the speed difference between driven axles instead of wheel slip against road speed, which needs no road-speed estimate. Works also when the road speed is unreliable (a standing start on a low-friction surface).
- **Search:** "traction control ASR commercial vehicle slip" found only the 1987 SAE ASR paper (second hand, cited in the 2026-12-23 note §3.4). **No prior work found** for this specific signal in the search; the axle-speed-difference signal itself is common in automotive traction control, so novelty is weak here.
- **Risk:** low-value if the stock script already drives the drive torque.
- **Smallest experiment:** after the stock behaviour is known (ISS-043 work item 1); compare with the current slip-based cut in the rig.

### 4.5 Audio: golden level tests on the level model (no sound card)

- **What is new:** the level model (`sound_logic`, `Distance`) is deterministic, so a table of expected levels per distance and per curve value could run in CI as a golden test, and any change to the fall-off stand-in would show as a diff. Nothing in this search suggests a specific prior art; the technique is ordinary unit testing. **No prior work found** for a golden table of an OMSI-derived audio stand-in. Risk: the golden values then look like facts. Label them "stand-in" in the test name.

## 5. Verification notes

- Nothing was built or run. Line numbers are from `sed -n` / `grep` in this worktree at commit `bc1d05c2`.
- The web was used for ISS-043 and the novel-solutions check only; the results were patents, product docs and paper snippets. Nothing was fetched in full. Patent summaries are not evidence for any OPTS number.
- Not checked: the Q-AU02 code, `sound_logic/speed.rs`, `viewpoint.rs` directly, and the 749 census.

## Sources (web, snippets only)

- [US 5211452, anti-skid brake system with reset of thresholds](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5211452)
- [US 5707121, ABS to avoid premature engagement](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5707121)
- [UN R13-H, MLIT copy](https://www.mlit.go.jp/jidosha/un/UN_R013H.pdf)
- [Unreal Engine, sound attenuation](https://dev.epicgames.com/documentation/unreal-engine/sound-attenuation-in-unreal-engine?lang=en-US)
- [Roblox, DistanceAttenuationMode](https://create.roblox.com/docs/reference/engine/enums/DistanceAttenuationMode.md)
- [Berkeley AMPLab, static extraction of configuration options](https://amplab.cs.berkeley.edu/?p=195)
- [ConfEx, arXiv 2008.08656](https://arxiv.org/pdf/2008.08656)
- [JAMER, arXiv 2606.19830](https://arxiv.org/pdf/2606.19830)
- [Chalmers thesis, slip control](https://odr.chalmers.se/bitstreams/d76b9888-82b4-4f17-8ac2-ee8ace89c806/download)
- [Automatika 2019, adaptive optimal slip](https://hrcak.srce.hr/file/348113)
- [arXiv 2306.14730, particle filter with Magic Formula](https://export.arxiv.org/pdf/2306.14730)
- [Politecnico di Torino, NMPC-based ABS](https://iris.polito.it/retrieve/handle/11583/2990438/726947)
