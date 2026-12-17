# Glossary: Vehicles and scripts

| Metadata | Value |
| :--- | :--- |
| **Scope** | Vehicle definition files, vehicle configuration files, the script language and its vocabulary, repaints, and the vehicle-side transit files (`.zug`, `.hof`) |
| **Date** | 2026-11-27 |
| **Strategy** | [Knowledge hub strategy](../strategy.md) (sections 3 to 5 apply to every entry here) |
| **Back to** | [Knowledge hub index](../README.md) |
| **Status of this file** | 🟡 Draft, written by one glossary writer; not yet reviewed |

## How to read the tags

Each claim carries one tag from the strategy (section 3.1). The tags used here:

| Tag | Used here for |
| :---: | :--- |
| **[C]** | A count. The entry gives the scan date and the command or script, or says that the command is not recorded and so the count is ❓. |
| **[H]** | A file layout or a file name seen in the corpus. Layout facts are taken from the spec page, which records the sample files it used. This writer did not reopen the sample files, so the entry's `Verified` line says what was checked. |
| **[K]** | A fact about what OPTS code does. The path and line are at commit `b137f417`, checked by `grep` or `ls` on 2026-11-27. |
| **[M]** | Not used. No spec page in this scope cites a Mutation Kit test ID for a behaviour, so no `[M]` tag is accepted here (ISS-098). |
| **[R]** | Not used in this file. |
| **📚** | A community wiki fact that the spec page restates. Facts only. |
| **❓** | Unverified. Always followed by a Q-ID. |

Two rules applied to the spec pages in this scope:

- A spec header or section that says a behaviour is "verified" without a test ID is treated as an unverified claim (ISS-098). The entry marks it ❓.
- A count quoted from a spec page with no command recorded is marked ❓ in the entry. The strategy has no Q-ID for "count not re-run", so the `Open` field says so and the gap is listed in the writer's report.

Spec-page statuses (🟢, 🟡, 🔴) are not copied. The status column below describes the term as OPTS sees it (strategy section 5.2).

## Index

| Term | Kind | Status |
| :--- | :--- | :---: |
| [Bus file](#bus-file) | file format | 🟢 |
| [Callback](#callback) | script construct | 🟡 |
| [Consist](#consist) | OPTS concept | 🟡 |
| [Constant file](#constant-file) | file format | 🟢 |
| [CTC](#ctc) | abbreviation (expansion unknown) | 🟡 |
| [CTCTexture](#ctctexture) | file format keyword | 🟡 |
| [Event](#event) | OMSI concept | 🟡 |
| [Event identifiers](#event-identifiers) | file (generated list) | 🟢 |
| [Head unit](#head-unit) | OPTS concept | 🔴 |
| [Hof file](#hof-file) | file format | 🟢 |
| [IBIS](#ibis) | abbreviation (expansion not established) | 🟡 |
| [Main script](#main-script) | script construct | 🟡 |
| [Model config](#model-config) | file format | 🟡 |
| [OVH file](#ovh-file) | file format | 🟡 |
| [Passenger cabin config](#passenger-cabin-config) | file format | 🟢 |
| [Paths config](#paths-config) | file format | 🟢 |
| [Predefined variable](#predefined-variable) | OMSI concept | 🟡 |
| [Register](#register) | script construct | 🟡 |
| [Repaint](#repaint) | OMSI concept | 🟡 |
| [Repaint preset file](#repaint-preset-file) | file format | 🟡 |
| [Repaint template file](#repaint-template-file) | file format | 🟡 |
| [Script file](#script-file) | file format | 🟢 |
| [Script set](#script-set) | OMSI concept | 🟡 |
| [Setvar](#setvar) | script construct | 🟡 |
| [Sound config](#sound-config) | file format | 🟡 |
| [Trailer](#trailer) | OMSI concept | 🟡 |
| [Train consist file](#train-consist-file) | file format | 🟢 |
| [Trigger](#trigger) | OMSI concept | 🟡 |
| [Variable list](#variable-list) | file format | 🟡 |

Twenty-nine entries. Cross-domain terms (Route, Line, Course, Tour, Run, Depot as a facility, Bevy `Event`, Agent) are defined in the other glossary files and are not defined here. Where this file mentions them, the text says so.

---

### Bus file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (keyword manifest, file name `*.bus`) |
| **Domain** | Vehicles and scripts |
| **Definition** | The keyword manifest that defines one drivable vehicle and names the model, sound, script, variable and constant files it loads. |
| **Spec** | [`.bus` vehicle definition](../../src/formats/text/vehicles/bus.md) |
| **Report** | [01](../reports/01-installation-inventory.md) (file counts); [04 §Reference relations](../reports/04-reference-graph.md) (reference resolution) |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/bus.rs:206` (`parse_bus`); `crates/opts-omsi-vehicles/src/formats/vehicles/bus/blocks.rs:9` (`extract_counted_list`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [C] [H] [K] ❓ Q-006 |
| **Status** | 🟢 Specified |
| **Open** | Q-003 (the meaning of the second line of `[couple_back]`, see [Trailer](#trailer)). Not blocking for the definition. |
| **Aliases** | `.bus` |
| **Not to be confused with** | [OVH file](#ovh-file): the same keyword grammar for non-player vehicles. A `.bus` is the player's vehicle; a `.ovh` is not offered in the vehicle selection. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Model config](#model-config), [Sound config](#sound-config), [Script set](#script-set), [Variable list](#variable-list), [Constant file](#constant-file), [Passenger cabin config](#passenger-cabin-config), [Paths config](#paths-config), [Trailer](#trailer), [Setvar](#setvar) |

Notes:

- The file is CP1252 text. It has no comment syntax: a line counts only when it begins with a keyword in square brackets and the keyword stands alone on its line [H] (`bus.md`, General Syntax; samples `MAN_GN92_main.bus` and `MAN_GN92_trail.bus`).
- A counted list (`[script]`, `[varnamelist]`, `[constfile]`, `[stringvarnamelist]`) is a count line followed by that many paths [H] (`bus.md`, Script System).
- The spec says that OMSI crashes when a count does not match the paths, and that OPTS logs and goes on [H] (`bus.md`, Error Handling). The crash is ❓ Q-006, a project-lead resolution that no OMSI test records. [K] `extract_counted_list` (`blocks.rs:9`) reads at most the declared count and writes no log line itself (re-checked 2026-12-14). A caller that logs the WARN was not found in this pass; 04 row 4 says the caller was not checked either.
- `[scriptshare]` makes a trailer use the script system of the previous vehicle [H] (`osc.md`, Relationship; `bus.md`, Script System).
- Mirror cameras: each `[add_camera_reflexion]` or `[add_camera_reflexion_2]` tag feeds one mirror texture by its order in the file [H] (`bus.md`, Cameras). The parser is at `crates/opts-omsi-vehicles/src/formats/vehicles/bus/parse/cameras.rs:19` [K].
- The driver camera sign of `x` is open in the spec (last paragraph of `bus.md`). The conversion is `camera_preset_to_bevy_transform` at `crates/opts-bevy/src/coords.rs:67` [K]. The sign is not settled here.
- Counts: 1,497 `.bus` files install-wide and 1,492 under `Vehicles/` [C] (01, scan 2026-11-27, `find` over the whole install). 02's matrix gives 1,485 [C] (inventory of 2026-10-04). ISS-107 covers the difference.
- The spec's parser metadata was corrected under ISS-103. `bus.md` now names `opts_omsi_vehicles::formats::vehicles::bus` (re-checked 2026-12-14); the old `opts_core::formats::bus` path is gone from the spec. The real module is `opts-omsi-vehicles` [K].

---

### Callback

| Field | Value |
| :--- | :--- |
| **Kind** | Script construct (an engine service called from a script) |
| **Domain** | Vehicles and scripts |
| **Definition** | An engine service that a vehicle script calls with the `(M.V.name)` accessor. Arguments are pushed before the call and the result is pushed after it. |
| **Spec** | [Engine callbacks: inferred signatures](../../src/formats/text/vehicles/callbacks.md); [Predefined variables, callback lists](../../src/formats/text/vehicles/predefined-variables.md) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (term "Callback") |
| **Code home** | `crates/opts-sim/src/script/callbacks/table.rs:33` (row `getterminusstring`; the table has 45 rows); `crates/opts-sim/src/script/vm/external.rs` (an unknown name is logged once and ignored). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] ❓ Q-PV01 |
| **Status** | 🟡 Draft |
| **Open** | Q-PV01 (argument lists and results are inferred, not verified). Blocking for any exact arity or result type. |
| **Aliases** | `(M.V.name)`; "engine callback" (spec term) |
| **Not to be confused with** | Rust or Bevy functions and systems. A callback is named in an OMSI list and called from a script; it is not a function pointer. |
| **Verified** | 2026-12-14, spec and code (row count and one row only), glossary editor |
| **Related** | [Predefined variable](#predefined-variable), [Script file](#script-file), [Model config](#model-config) (script texture canvases), [Hof file](#hof-file) (the data most callbacks read) |

Notes:

- The install's `program/` lists name 25 vehicle callbacks, 3 scenery-object callbacks and 17 script-texture callbacks [H] (`predefined-variables.md`, Source files). The lists give no argument lists. The table in `opts-sim` has 45 rows [K], which matches the 45 names.
- The arity and type of each callback are inferred from call sites [H] (`callbacks.md`, Method). The method's analysis scripts are not in the repository, so the counts it gives (64,792 call sites, 39 names used) are ❓ Q-PV01. The arities in `callbacks/table.rs` are not checked against the spec here.
- `predefined-variables.md` has a table headed "Verified Argument & Calling Conventions (M-0094)". It cites no test ID. Under ISS-098 it is not accepted as a mutation result, so it is ❓ Q-PV01.
- `callbacks.md` says an unimplemented callback that leaves its arguments on the stack misaligns every later operation of the script [H]. The VM ignores an unknown external name and logs it once [K] (`vm/external.rs`). Whether the stack is left unchanged for the ignored call is not traced here: ❓ Q-PV01.
- Script texture (`ST*`) callbacks draw into canvases declared by `[scripttexture]` in a [Model config](#model-config) [H] (`callbacks.md`, Script-texture API). `GetFontIndex` and `TextLength` resolve `.oft` fonts by their `[newfont]` name [H]. The spec's claim that `STLoadTex` takes a path relative to the vehicle's texture folder is ❓ Q-PV01.
- The timetable and `.hof` callbacks read the active timetable and the `.hof` tables [H] (`callbacks.md`, `.hof` group). The timetable data belongs to the maps-and-traffic glossary, which is not merged here.

---

### Consist

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (the word is also used for train consist files) |
| **Domain** | Vehicles and scripts |
| **Definition** | The whole coupled vehicle that the player drives: a head segment and the segments coupled behind it, handled as one unit. |
| **Spec** | - (defined in the architecture pages, not in a format page: [articulation](../../src/architecture/articulation.md), [bus script integration](../../src/architecture/bus-script-integration.md)) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (term "Consist": 124 doc hits, 130 crate hits; counts are noisy) |
| **Code home** | `crates/opts-sim/src/script/consist.rs`; `crates/opts-bevy/src/consist_scripts.rs:44` (`run_parts`); `crates/opts-consist-plan/src/lib.rs:68` (`plan`). Checked by `ls` and `grep`, 2026-11-27. |
| **Evidence** | [K] ❓ Q-ART-13 |
| **Status** | 🟡 Draft |
| **Open** | Q-ART-13 (what the second line of `[couple_back]` means and how OMSI handles a chain that refers back). Blocks the chain rules. |
| **Aliases** | "articulated vehicle" (usage in the architecture pages) |
| **Not to be confused with** | [Train consist file](#train-consist-file): a `.zug` list of AI train cars. A consist is the vehicle the player drives. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Trailer](#trailer), [Head unit](#head-unit), [Bus file](#bus-file) |

Notes:

- The module that plans where each file of a consist goes is `opts-consist-plan` [K] (`lib.rs:1` describes "the head's `[couple_back]` chain and the cars of a train").
- The architecture pages say that one script state is kept per consist (`bus-script-integration.md`, decision D1). That is a design decision, marked ❓ Q-ART-13 here. Whether the code does it is not checked.
- The spec for chain depth says OPTS stops at 40 segments (`MAX_SEGMENTS`) [H] (`bus.md`, Chain depth). No constant of that name exists in the repository: `grep -rn MAX_SEGMENTS crates` returns nothing, 2026-11-27 [K]. The depth rule is ❓ Q-ART-13.

---

### Constant file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (keyword text, file name pattern `*_constfile.txt`) |
| **Domain** | Vehicles and scripts |
| **Definition** | A text file of tuning values for a vehicle's scripts: named scalar constants and named one-dimensional curves that scripts read and never write. |
| **Spec** | [Constant files](../../src/formats/text/vehicles/const.md) |
| **Report** | - |
| **Code home** | `crates/opts-omsi-text/src/formats/constfile.rs:19` (`ConstFile`), `:37` (`parse`); loaded by `crates/opts-sim/src/script/load.rs:51` (`load_script_files`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] |
| **Status** | 🟢 Specified |
| **Open** | Q-CST-001 (are curve ends held or extrapolated; the spec assumes held), Q-CST-002 (override order across files). Neither blocks the definition. |
| **Aliases** | `[const]`, `[newcurve]`, `[pnt]` |
| **Not to be confused with** | [Variable list](#variable-list): constants are not declared there and have their own namespace. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Script file](#script-file) (reads constants with `(C.L.name)` and curves with `(F.L.name)`), [Bus file](#bus-file) |

Notes:

- The keyword `[const]` takes two lines, a name and a float. `[newcurve]` takes a name, then `[pnt]` pairs of x and y [H] (`const.md`, Syntax). Any line that is not a keyword is a comment [H].
- Constants are 32-bit floats in one namespace per kind, and later definitions replace earlier ones [H] (`const.md`, Semantics). The override rule is the spec's assumption (Q-CST-002).
- Sample counts (445 `[const]`, 110 `[newcurve]`, 496 `[pnt]`) are from three sample files [H]. They are not corpus counts.
- The `.bus` count of `[constfile]` resolution is 19,510 of 19,530 (04, 2026-11-27, scratch scanner) [C].

---

### CTC

| Field | Value |
| :--- | :--- |
| **Kind** | Abbreviation (keyword name in a model or scenery config). The expansion is unknown. |
| **Domain** | Vehicles and scripts |
| **Definition** | The `[CTC]` keyword names a repaint switch and the texture folder whose `.cti` presets it offers. |
| **Spec** | [Repaint system](../../src/formats/text/repaints.md); [Model config](../../src/formats/text/vehicles/model_cfg.md) (global statements) |
| **Report** | [03 §5 open question 2](../reports/03-terminology-audit.md) (expansion of `[CTC]` not in any spec); strategy section 8.2 row "CTC" |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/model/ast/texture.rs` and `model/ast/config.rs` (keyword contains the name); `crates/opts-repaints/src/discover.rs`. Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] ❓ CTC (expansion) |
| **Status** | 🟡 Draft |
| **Open** | CTC (strategy section 8.2): the expansion is not established. The repaint selection rule is Q-RP01 (see [Repaint](#repaint)). |
| **Aliases** | `[CTC]` |
| **Not to be confused with** | [CTCTexture](#ctctexture): the texture slot that a `[CTC]` switch fills. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [CTCTexture](#ctctexture), [Repaint](#repaint), [Repaint preset file](#repaint-preset-file), [Model config](#model-config) |

Notes:

- The expansion is **not** given here. `model_cfg.md` puts a heading "Color Texture Change" on the `[CTC]` section, and the code's doc comments say the same (`crates/opts-omsi-vehicles/src/formats/vehicles/model/ast/texture.rs:33`) [K]. No source is given for that expansion in either place, and the repaints page uses `CTC` as a name only. The hub does not adopt it (03 open question 2; strategy section 8.2). The spec heading and the code comments are candidates for correction once the expansion is established.
- A `[CTC]` has a name, a texture folder and an optional default index [H] (`repaints.md`, The chain; `model_cfg.md`, Global statements, where the third line is optional).
- The name `Colorscheme` is the most common name of a `[CTC]` [H] (`repaints.md`). The spec gives a share of 88 % with no command recorded (❓ Q-RP01). The name is also an engine-predefined variable [H] (`predefined-variables.md`).
- The spec's block counts (1,745 `[CTC]`, 10,453 `[CTCTexture]` in `.cfg`) are dated 2026-10-04 and have no recorded command: ❓. No Q-ID covers "count not re-run" (see the writer's report).

---

### CTCTexture

| Field | Value |
| :--- | :--- |
| **Kind** | File format keyword (in a model or scenery config) |
| **Domain** | Vehicles and scripts |
| **Definition** | A named texture slot and its default texture file, filled by a repaint of the `[CTC]` switch it follows. |
| **Spec** | [Model config](../../src/formats/text/vehicles/model_cfg.md) (global statements); [Repaint system](../../src/formats/text/repaints.md) |
| **Report** | - |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/model/ast/texture.rs`; `crates/opts-repaints/src/lib.rs`. Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] ❓ Q-RP02 |
| **Status** | 🟡 Draft |
| **Open** | Q-RP02 (whether default index `0` means "the `[CTCTexture]` defaults" or "the first repaint alphabetically"). |
| **Aliases** | - |
| **Not to be confused with** | [CTC](#ctc): the switch that owns the slot. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [CTC](#ctc), [Repaint preset file](#repaint-preset-file) |

Notes:

- The keyword takes two lines: a slot name and the default texture file [H] (`model_cfg.md`). Presets (`.cti`) fill slots by string match [H] (`repaints.md`).
- The share of declared slots (81 %, 3,017 of 3,704 pairs) is not found in the spec pages on re-check (2026-12-14). It is not repeated here; if it is restored, it is ❓ until its lookup is in the repository.
- The earlier note that `repaints.md` says a chosen repaint is not applied to the running vehicle is not in the spec (re-checked 2026-12-14). The code has a runtime base-texture swap: `swap_base_textures` at `crates/opts-bevy/src/model/repaint_swap.rs:16` (M-0032, commit `1d7224ba`, 2026-12-05) [K]. Which slots it changes, and whether the in-game selection calls it, is not traced here.

---

### Event

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (script output) |
| **Domain** | Vehicles and scripts |
| **Definition** | A name that a vehicle script raises with an accessor such as `(T.L.name)`; sound configs and announcements consume it. |
| **Spec** | [OMSI events and triggers](../../src/formats/text/vehicles/events.md); [`.osc` language](../../src/formats/text/vehicles/osc.md) (Calls, triggers, events) |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (conflict 5: OMSI event against Bevy `Event`) |
| **Code home** | `crates/opts-sim/src/script/compiler/token.rs:47-49` (accessor kinds local, front, sound); `crates/opts-sim/src/script/compiler/bytecode.rs:118` (`EventKind`); `crates/opts-sim/src/script/vm/step.rs:130` (raise); `crates/opts-sim/src/script/vm/external.rs:67-69` (queues the event); `crates/opts-sim/src/script/mod.rs:61` (`ScriptEvent`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [C] (census) ❓ Q-OSC-007 |
| **Status** | 🟡 Draft |
| **Open** | Q-OSC-007 (does `(T.L.name)` run a `{trigger:name}` of the same name). Blocks the event-to-trigger link. Q-EV-1 (which engine-raised names exist), Q-EV-3 (order of raisers in one frame). |
| **Aliases** | `(T.L.name)`, `(T.F.name)`, `(T.S.name)`; `ev_` names (the usual naming, [H] in sound configs) |
| **Not to be confused with** | **Bevy `Event`** (a Bevy message type; defined in the engine-and-project glossary, not merged into this file). **[Trigger](#trigger)** is the input into a script; an event is the output of a script. |
| **Verified** | 2026-11-27, spec and code, glossary writer |
| **Related** | [Trigger](#trigger), [Event identifiers](#event-identifiers), [Sound config](#sound-config) |

Notes:

- Three accessor kinds exist: local `(T.L)`, front `(T.F)`, which carries the top string as a payload, and sound `(T.S)` [K] (`token.rs:47-49`). The spec gives one `(T.S)` name and its meaning as ❓ Q-OSC-008.
- The payload is not carried. `ScriptEvent` has only a kind and a name [K] (`mod.rs:61`). The raise path pushes the kind and name only [K] (`external.rs:69`). The spec says the same (`events.md`, section 4).
- The raise path does not run a trigger of the same name. It queues the event [K] (`vm/external.rs:67-69`). Whether OMSI does run one is ❓ Q-OSC-007.
- Events are handed to the host after the step that raised them, in raise order [K] (`run.rs:74`, `drain_events`).
- The vehicle path keeps at most 256 events per step and drops the rest without a log line [K] (`crates/opts-bevy/src/vehicle_script/system.rs:87`). The AI path keeps at most 8 pending events per frame [K] (`crates/opts-world-load/src/sound_hooks.rs:55-59`, `AiEvents::raise`). Both caps are dropped events, not logged. The spec cites `crates/opts-game/src/vehicle_sound/events.rs` for the AI cap; that path does not hold it.
- Census counts: 2,150 distinct names raised by `(T.L)`, 63,005 `(T.L)` sites, 15 payload names, 1,528 of the raised names bound by a sound trigger [C] (`scripts/omsi_event_census.py`, run 2026-11-24, as recorded in `events.md`, section 6.4). The 2026-11-16 scratch census gave 2,194 names and 64,669 sites; the spec does not reconcile the two.
- The player sound layer receives the raised names through `fire_player_triggers` [K] (`crates/opts-game/src/player_sound/triggers.rs:87`). That every matching voice plays, with no priority, is the spec's reading of that function (`events.md`, O5); the body was not read here, so it is not a checked fact.

---

### Event identifiers

| Field | Value |
| :--- | :--- |
| **Kind** | File (generated list, one identifier per line) |
| **Domain** | Vehicles and scripts |
| **Definition** | The committed list of every event and trigger identifier found in the installed scripts, key bindings, mouse hot-spots and sound configs. |
| **Spec** | [OMSI events and triggers](../../src/formats/text/vehicles/events.md), section 6.4 |
| **Report** | - |
| **Code home** | `docs/src/formats/text/vehicles/event-identifiers.txt` (8,279 lines, checked by `wc -l`, 2026-11-27); generated by `scripts/omsi_event_census.py --names-out` (checked by `ls`, 2026-11-27). |
| **Evidence** | [C] (line count of the file; the census script is the command) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | `event-identifiers.txt` |
| **Not to be confused with** | [Variable list](#variable-list): variables are declared there; events are not declared anywhere. |
| **Verified** | 2026-11-27, file and script present, glossary writer. The census run itself was not repeated. |
| **Related** | [Event](#event), [Trigger](#trigger) |

Notes:

- The list has all name categories. The 2,150 raised names are all in it. 79 names that do not match the script's identifier rule are left out (`events.md`, section 6.4).
- The list does not give the class of each name or its parameter shape; `events.md` gives those in its tables.

---

### Head unit

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (usage only) |
| **Domain** | Vehicles and scripts |
| **Definition** | The first segment of a consist, from whose `.bus` the coupled chain is followed. |
| **Spec** | [`.bus` vehicle definition](../../src/formats/text/vehicles/bus.md) (chain example: "behind the head"); [OMSI events and triggers](../../src/formats/text/vehicles/events.md) (section 5.1, "head part") |
| **Report** | - |
| **Code home** | `crates/opts-consist-plan/src/lib.rs:1` (doc comment: "the head's `[couple_back]` chain"). No definition of the term is found. Checked by `grep`, 2026-11-27. |
| **Evidence** | ❓ Q-ART-13 |
| **Status** | 🔴 Not specified |
| **Open** | Q-ART-13 (chain semantics). The term needs a definition before it is final. |
| **Aliases** | "head" (in the spec pages). "Kopf" is not established. |
| **Not to be confused with** | The head of a train as a driver's cab: not established here. In [Event](#event) the spec uses "head part" for the part of a consist that receives key triggers. |
| **Verified** | 2026-12-14, spec and code (grep only), glossary editor |
| **Related** | [Consist](#consist), [Trailer](#trailer) |

Notes:

- No format page defines "head unit". The phrase does not occur in the spec pages (re-checked 2026-12-14); the spec uses "head" (`bus.md`, chain example) and "head part" (`events.md`, O10).
- The term is listed in the writer's brief as a vehicle term. It is kept as 🔴 until a page defines it.

---

### Hof file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (tab-separated tables with keyword blocks, file name `*.hof`) |
| **Domain** | Vehicles and scripts (the vehicle-side operating data). Routes and stops are maps-and-traffic terms; see the notes. |
| **Definition** | The operating data of one bus, kept apart from its model: destination list, bus-stop names, and route and trip definitions. |
| **Spec** | [`.hof` depot file](../../src/formats/text/vehicles/hof.md) |
| **Report** | [01](../reports/01-installation-inventory.md) (626 files, scan 2026-11-27); [02](../reports/02-format-coverage.md) (27,729 files, inventory 2026-10-04) |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs`; `crates/opts-omsi-vehicles/src/formats/vehicles/hof/parse.rs`; `crates/opts-omsi-vehicles/src/formats/vehicles/hof/rows.rs`. Checked by `ls`, 2026-11-27. |
| **Evidence** | [C] [H] [K] ❓ Q-I05 |
| **Status** | 🟢 Specified |
| **Open** | Q-I05 (whether the game reads `.hof` folders moved by the local scripts). Not blocking for the definition. |
| **Aliases** | `Hof`, German for depot or yard; "Depot (Hof)" in the spec title |
| **Not to be confused with** | **Depot** as a facility (maps-and-traffic glossary, not merged here). A hof is a data file; a depot is a place. Depot groups are AI groups (`lists.md`, per 03 §5). |
| **Verified** | 2026-12-14, spec and code (presence only), glossary editor |
| **Related** | [Callback](#callback) (the `.hof` callbacks), [Bus file](#bus-file) |

Notes:

- A hof is not referenced by any `.bus` [H] (`hof.md`, Relationship). One bus model can serve many cities by swapping the hof [H] (`hof.md`, Overview).
- The `.hof` count differs by a factor of about forty between 01 (626, scan 2026-11-27) and 02 (27,729, inventory 2026-10-04). Neither is re-counted here. The difference is not in ISS-107 and is recorded in the writer's report.
- Route codes (`line × 100 + course`) and the stop and terminus tables are used by callbacks [H] (`callbacks.md`, `.hof` group). Lines, courses and stops are defined in the maps-and-traffic glossary, which is not merged here; this entry does not define them.

---

### IBIS

| Field | Value |
| :--- | :--- |
| **Kind** | Abbreviation (the name of a display system and its script files). The expansion is not established. |
| **Domain** | Vehicles and scripts |
| **Definition** | The bus information and destination display system, driven by its own script files and fed with line, course and stop data. |
| **Spec** | [`.osc` language](../../src/formats/text/vehicles/osc.md) (sample files `IBIS.osc`, `IBIS-2.osc`); [Engine callbacks](../../src/formats/text/vehicles/callbacks.md) |
| **Report** | [03 §3](../reports/03-terminology-audit.md) (the expansion "Integrated Board Information System" has no source in the repository); strategy section 8.2 row "IBIS" |
| **Code home** | - (the display logic is in the `.osc` scripts of each vehicle; the callbacks are in `crates/opts-sim/src/script/callbacks/table.rs`) |
| **Evidence** | [H] (file names); ❓ IBIS (expansion) |
| **Status** | 🟡 Draft |
| **Open** | IBIS (strategy section 8.2): the expansion is not established. Needs a public source under ADR-0002 section 1. |
| **Aliases** | `IBIS` |
| **Not to be confused with** | The `IBIS` prefix of script file names, which is not a file type. |
| **Verified** | 2026-11-27, spec only, glossary writer |
| **Related** | [Callback](#callback), [Hof file](#hof-file), [Variable list](#variable-list) (string variables such as the terminus name) |

Notes:

- The string variables that IBIS writes include the terminus name and the current bus-stop name [H] (`varnamelist.md`, sample corpus; `callbacks.md`, notes). The names are not defined further here.
- `callbacks.md` describes the key sequence that selects line, course and destination on IBIS, and says it was verified on two MAN buses and one Hamburg display (M-0099). The entry cites no test ID, so the claim is ❓ (ISS-098).
- The old glossary's expansion is not used. The IBIS data is said to live in `.hof` files; the spec says it also reads timetable data and writes string variables [H] (`hof.md`; `callbacks.md`).

---

### Main script

| Field | Value |
| :--- | :--- |
| **Kind** | Script construct (one file of a script set, by role) |
| **Domain** | Vehicles and scripts |
| **Definition** | The `.osc` file of a script set that owns `{init}` and `{frame}` and calls the other files' macros in a fixed order. |
| **Spec** | [`.osc` language](../../src/formats/text/vehicles/osc.md) (Standard skeleton); [Script sets](../../src/formats/text/vehicles/script-sets.md); [Scripting guide](../../src/formats/text/vehicles/osc-guide.md) |
| **Report** | - |
| **Code home** | `crates/opts-sim/src/script/run.rs:16` (`run_frame`), which runs `{frame}` in script-list order. Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] (file names such as `MAN_GN92_main.osc`) |
| **Status** | 🟡 Draft |
| **Open** | Q-SS01 (does the order of the `[script]` list matter). 🔴 High in the spec. |
| **Aliases** | "main file" (osc-guide) |
| **Not to be confused with** | [Script set](#script-set): the whole group of files. The main script is one file of it. |
| **Verified** | 2026-12-14, spec and code (`run_frame` only), glossary editor |
| **Related** | [Script file](#script-file), [Script set](#script-set) |

Notes:

- In the five surveyed sets, exactly one file has `{frame}` and one has `{init}` [H] (`osc-guide.md`, The main file). The order question therefore rarely matters in practice, as that page says. Whether it matters at all is Q-SS01.
- The script-sets page gives counts of main-file names (for example 504 definitions for `main.osc`). They are dated 2026-10-04 with no recorded command, so they are ❓.

---

### Model config

| Field | Value |
| :--- | :--- |
| **Kind** | File format (keyword text, a `.cfg` of the model kind) |
| **Domain** | Vehicles and scripts |
| **Definition** | The rendering manifest of one vehicle part: meshes, materials, animations, lights, repaint hooks and level-of-detail bands. |
| **Spec** | [`model.cfg` model configuration](../../src/formats/text/vehicles/model_cfg.md) |
| **Report** | [04](../reports/04-reference-graph.md) (`[mesh]` and `[matl_*]` resolution, row 1 and row 2 of the mismatch table) |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/model/mod.rs:34` (`parse`); `crates/opts-mesh-dir/src/lib.rs:18` (`model_mesh_dir`, the base folder for `[mesh]`) and `:34` (`mesh_base_dir`, the rule). Checked by `grep`, 2026-12-14. |
| **Evidence** | [K] [H] [C] (04, scan 2026-11-27) ❓ Q-R01 |
| **Status** | 🟡 Draft |
| **Open** | Q-R01 (the in-game check: whether OMSI finds a mesh moved out of its config's folder, and whether OMSI prefers the config folder on a tie). Blocks the in-game confirmation of the `[mesh]` rule. ISS-099 settled the counted rule. Q-004 (the role of `[matl_item]`). Q-005 (the parameter count of `[light_enh]`). |
| **Aliases** | `model.cfg`, `model_*.cfg` (the file name varies by vehicle) |
| **Not to be confused with** | [Paths config](#paths-config) and [Passenger cabin config](#passenger-cabin-config), the other two configs a `.bus` names. [Sound config](#sound-config) is a third. |
| **Verified** | 2026-12-14, spec and code (`parse` and the base-folder function), glossary editor |
| **Related** | [Bus file](#bus-file), [CTC](#ctc), [CTCTexture](#ctctexture), [Callback](#callback) (script texture canvases), [Repaint](#repaint) |

Notes:

- The base folder for `[mesh]` is settled by counts (ISS-099, research note `docs/dev/research/iss099-mesh-base-2026-11-29.md`, quoted in the spec's `[mesh]` row, re-checked 2026-12-14). The base is the config's own folder when it resolves every mesh of the config; otherwise the vehicle's `model\` folder when it resolves strictly more meshes; ties go to the config folder. The spec's counts (352,723 references in 2,401 configs) give 94.5 % from the config folder, 98.5 % from `model\` and 98.8 % from the better of the two per config. These counts are the spec's and were not re-run here. The code implements the rule in `mesh_base_dir` (`opts-mesh-dir/src/lib.rs:34`) [K]. The in-game check (Q-R01) is still open. The earlier 04 shares (97.4 % and 4.3 %, scratch scan of 2026-11-27) are superseded by this count.
- `model_cfg.md` still names `opts-game` `omsi_world::mesh_dir` as the code home (re-checked 2026-12-14). That path is out of date: `opts_world_load::mesh_dir` is a re-export of the `opts-mesh-dir` crate (`crates/opts-world-load/src/lib.rs:28`), and the function is `model_mesh_dir` in `opts-mesh-dir` (`lib.rs:18`) [K].
- The texture extension chain for `[matl_*]` names is also open. The code tries `dds`, `bmp`, `tga`, `png` and `jpg` in each folder [K] (`crates/opts-bevy/src/model/texture_load.rs:85`, `find_texture`; the order is documented at lines 75-79), and then a same-named file anywhere under the install [K] (`crates/opts-bevy/src/install.rs:109`, `find_by_name`, not traced to the texture path). The spec says only a missing `.bmp` falls back to `.dds`. That is ISS-100; the chain is not stated as a rule here.
- The `[viewpoint]` bit rule is "any bit matches", recorded as resolved in the spec (2026-10-18). The implementation is cited to `opts_bevy::view_scope`, which is not checked here.
- Level-of-detail bands are "exclusive visibility bands" (spec, Q-010). The spec cites a milestone (M-0017) for that, not a test; the rule is ❓.
- Corpus count: 1,853 `model*.cfg` files in `Vehicles/` and `Addons/` [C] (`scripts/omsi_event_census.py`, run 2026-11-24, as recorded in `events.md`).
- The spec's section on `[interiorlight]` has an unfinished table and a self-correction in its body. Its resolved question (Q-007, 8 lines) is the one used here. The section needs repair by the spec owner.

---

### OVH file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (same keyword grammar as the bus file; file name `*.ovh`) |
| **Domain** | Vehicles and scripts |
| **Definition** | A vehicle definition for a non-player vehicle: AI road traffic, rail units, trailers used in trains, and parked vehicles. |
| **Spec** | [Miscellaneous extension types, `.ovh`](../../src/formats/text/misc-types.md) (section `.ovh`); [`.bus` vehicle definition](../../src/formats/text/vehicles/bus.md) (same grammar) |
| **Report** | [02](../reports/02-format-coverage.md) (coverage matrix row `.ovh`); [01](../reports/01-installation-inventory.md) (file count) |
| **Code home** | `crates/opts-world-load/src/rail/spec.rs:34` (a trainset built from a `.bus`/`.ovh` chain) and `crates/opts-world-load/src/traffic_variant/groups.rs:132` (file-name filter for `.bus` or `.ovh`). No `.ovh` parser module was found (`grep` for `ovh` in `crates`, 2026-12-14). Whether the `.bus` parser reads `.ovh` is not checked here: ❓. |
| **Evidence** | [C] (01) [H] ❓ (parser route) |
| **Status** | 🟡 Draft |
| **Open** | No Q-ID covers the `.ovh` parser route. The misc-types page is a draft. |
| **Aliases** | "other vehicle" (spec expansion, not sourced) |
| **Not to be confused with** | [Bus file](#bus-file): the player's vehicles. The spec says `.ovh` files never appear in the vehicle selection [H]. |
| **Verified** | 2026-12-14, spec and code (grep), glossary editor |
| **Related** | [Train consist file](#train-consist-file) (100 % of its vehicle references are `.ovh`, [H] `zug.md`), [Bus file](#bus-file) |

Notes:

- The install holds 1,265 `.ovh` files [C] (01, scan 2026-11-27). `misc-types.md` gives 1,061 files [C] with no command recorded (❓). 02's inventory gives 1,255. ISS-107 covers this kind of difference.
- The `[type]` keyword selects the simulation domain: road when omitted, 2 for rail and 3 for aircraft [H] (`bus.md`; `misc-types.md`). The spec says the same keyword grammar is used for both file kinds.

---

### Passenger cabin config

| Field | Value |
| :--- | :--- |
| **Kind** | File format (keyword text, a `.cfg` of the cabin kind) |
| **Domain** | Vehicles and scripts |
| **Definition** | The seats, standing places, driver seat, entry and exit points and ticketing equipment of one vehicle segment, referring to the paths config by pathpoint index. |
| **Spec** | [Passenger cabin configuration](../../src/formats/text/vehicles/passengercabin_cfg.md) |
| **Report** | [02](../reports/02-format-coverage.md) (coverage matrix, `passengercabin.cfg`) |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/cabin.rs:86` (`parse`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] |
| **Status** | 🟢 Specified |
| **Open** | - (the spec's Open Questions table says all questions are resolved; the resolutions are not re-checked here) |
| **Aliases** | `passengercabin.cfg`, `[passengercabin]` |
| **Not to be confused with** | [Paths config](#paths-config): the graph of walkable points. The cabin file places people; the paths file defines the graph they move on. |
| **Verified** | 2026-12-14, spec and code (`parse` only), glossary editor |
| **Related** | [Paths config](#paths-config), [Bus file](#bus-file), [Callback](#callback) (`GetHumanCountOnSeat`) |

Notes:

- Each segment of an articulated vehicle has its own cabin file. Cross-segment links are `[linkToPrevVeh]` and `[linkToNextVeh]` [H] (`passengercabin_cfg.md`, Overview).
- Entry and exit keywords name pathpoints by index [H]. The sample files include a `_2` ticket variant and a legacy double-deck layout [H].
- The spec says that in 25 of 28 vehicles the seat indices fit the `[passpos]` count [C] (`callbacks.md`, notes). No command is recorded, so the figure is ❓.

---

### Paths config

| Field | Value |
| :--- | :--- |
| **Kind** | File format (keyword text, a `.cfg` of the paths kind) |
| **Domain** | Vehicles and scripts |
| **Definition** | The passenger path graph of one vehicle segment: pathpoints as nodes and pathlinks as edges, with step-sound packs and door bindings. |
| **Spec** | [Model paths configuration](../../src/formats/text/vehicles/paths_cfg.md) |
| **Report** | [04](../reports/04-reference-graph.md) (`.bus` `[paths]` resolves 1,351 of 1,357, scan 2026-11-27) |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/paths.rs:15` (`PathPoint`), `:24` (`PathLink`), `:36` (`StepSoundPack`), `:43` (`DoorBinding`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] [C] (04) |
| **Status** | 🟢 Specified |
| **Open** | Q-003 in the spec (the value of `[next_roomheight]`): not blocking. |
| **Aliases** | `paths.cfg`, `[paths]` |
| **Not to be confused with** | [Passenger cabin config](#passenger-cabin-config) (see there). Not the "path" of a map: the `[path]` of a road profile is a maps-and-traffic term. |
| **Verified** | 2026-12-14, spec and code (types only), glossary editor |
| **Related** | [Passenger cabin config](#passenger-cabin-config), [Trailer](#trailer) (the pathpoint at a coupling) |

Notes:

- The spec says pathpoint 16 of the articulated front segment sits at the coupling joint, because its y-coordinate matches the `[coupling_back]` of the `.bus` [H] (`paths_cfg.md`, key observations). That is a file-level observation from three sample files, not a corpus count.
- The spec no longer names the facade path `opts_core::formats::paths_cfg` (re-checked 2026-12-14, after ISS-103). The module is `opts-omsi-vehicles` [K].

---

### Predefined variable

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (a name the engine provides to scripts) |
| **Domain** | Vehicles and scripts |
| **Definition** | A variable the engine provides to scripts for each object class (vehicle, system, scenery object, human, vehicle string), available without a declaration. |
| **Spec** | [Predefined variables, callbacks and accessor syntax](../../src/formats/text/vehicles/predefined-variables.md) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (term "Predefined variable"; term counts are noisy) |
| **Code home** | `crates/opts-sim/src/script/inputs/table.rs:41` (`INPUT_TABLE`, the host inputs with their units and producers); `crates/opts-sim/src/script/inputs/plan/output.rs:46` (`OUTPUT_TABLE`, the outputs and consumers). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] (program lists) ❓ Q-PV02 |
| **Status** | 🟡 Draft |
| **Open** | Q-PV02 (exact meaning and units beyond the examples; not blocking the name). Q-PV01 (callbacks). Q-PV05 (division by zero). |
| **Aliases** | "system variable" (for the system class); "vehicle variable" (for the vehicle class) |
| **Not to be confused with** | [Variable list](#variable-list): the variables a vehicle declares for itself. Whether predefined names need no declaration is unverified (see the Variable list entry). |
| **Verified** | 2026-12-14, spec and code (table names and counts), glossary editor |
| **Related** | [Script file](#script-file), [Callback](#callback), [Setvar](#setvar) |

Notes:

- The program lists name 138 vehicle, 22 system, 9 scenery-object, 4 human and 7 vehicle-string variables [H] (`predefined-variables.md`, Source files). 14 of the 180 names are used by no installed script [C] (the spec, scan date 2026-10-04, no command recorded: ❓).
- The code's tables carry the name, unit, producer, a write flag and whether a real value reaches the variable [K] (`inputs/table.rs`). The spec says the same (its "Machine-readable" note, 2026-10-18).
- Whether names are case-insensitive is ❓ (Q-VNL-003, and Q-CC01 in the community cross-check).
- The two callback counts disagree and are not reconciled in the spec. `predefined-variables.md` gives 66,767 `(M.V)` uses over 42 names; `callbacks.md` gives 64,792 `(M.V.*)` calls over 39 names (re-checked 2026-12-14). Neither is re-run here.
- The spec says the predefined name `Colorscheme` is the chosen repaint index [H]. The meaning is not verified here.

---

### Register

| Field | Value |
| :--- | :--- |
| **Kind** | Script construct (scratch slots of the stack machine) |
| **Domain** | Vehicles and scripts |
| **Definition** | A float scratch slot that carries a value between parts of an expression: `s0` to `s7` store, `l0` to `l7` load. |
| **Spec** | [`.osc` language](../../src/formats/text/vehicles/osc.md) (Registers); [Scripting guide](../../src/formats/text/vehicles/osc-guide.md) (Execution model) |
| **Report** | - |
| **Code home** | `crates/opts-sim/src/script/compiler.rs:98` (`REGISTERS = 32`); `crates/opts-sim/src/script/strings.rs:17` (`regs`, held per run); `crates/opts-sim/src/script/run.rs:104` (`run_top` starts an empty `Stacks` per top-level run). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] ❓ Q-OSC-002 |
| **Status** | 🟡 Draft |
| **Open** | Q-OSC-002 (OMSI side: are registers block-local or per run in OMSI). The OPTS side is settled by the corpus in `osc-guide.md` (per run) and by the code (`run.rs:104`). See the notes. |
| **Aliases** | "register file" (osc-guide) |
| **Not to be confused with** | CPU registers, Bevy resources and the `Register` of any other crate. None applies. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Script file](#script-file) |

Notes:

- The spec says there are eight registers [H] (`osc.md`). The compiler accepts names up to `s31` and `l31` (`REGISTERS = 32`) [K] (`compiler.rs:98`), because add-ons use `s8` and `s9` (osc-guide, Execution model).
- The spec says registers are local to a block run. The code gives one register file to each top-level run, shared by the macros that run calls [K] (`run.rs:104`; `strings.rs:17`). A top-level run is an `{init}`, one `{frame}`, or one trigger. This is a spec-code disagreement; the code is taken as the fact about OPTS (strategy section 3.3).
- The spec's statement that a store keeps its value on the stack, and its "verified 2026-10-12" underflow counts, have no recorded command and no test ID: ❓ (ISS-098 class).

---

### Repaint

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (a livery or equipment variant of one model's texture set) |
| **Domain** | Vehicles and scripts |
| **Definition** | A livery or equipment variant of one mesh set, chosen from the `.cti` preset files that a `[CTC]` switch names. |
| **Spec** | [Repaint system](../../src/formats/text/repaints.md) |
| **Report** | [02](../reports/02-format-coverage.md) (`opts-repaints` crate, not in `opts-omsi*`) |
| **Code home** | `crates/opts-repaints/src/lib.rs`; `crates/opts-repaints/src/discover.rs`; `crates/opts-repaints/src/folders.rs:9` (`dirs_ignoring_case`). Checked by `ls` and `grep`, 2026-11-27. |
| **Evidence** | [K] [H] ❓ Q-RP01 |
| **Status** | 🟡 Draft |
| **Open** | Q-RP01 (what the `[CTC]` name binds to, and whether the index is a position in a sorted list). 🔴 High. Q-RP03 (item-name comparison), Q-RP04 (merge order and duplicates), Q-RP05 (which setvars are predefined). |
| **Aliases** | "texture change" (the spec's wording for the selection); "livery" (informal) |
| **Not to be confused with** | [Setvar](#setvar): an equipment option that a repaint also sets. A repaint is a texture set; a setvar is a script value. |
| **Verified** | 2026-12-14, spec and code (`opts-repaints` presence and folder rule), glossary editor |
| **Related** | [CTC](#ctc), [CTCTexture](#ctctexture), [Repaint preset file](#repaint-preset-file), [Repaint template file](#repaint-template-file), [Setvar](#setvar) |

Notes:

- The chain is `[CTC]` in the model config, then a texture folder, then `.cti` files with `[item]` blocks that fill the `[CTCTexture]` slots [H] (`repaints.md`, The chain).
- The spec says that a repaint's name is the third line of the `.bus` `[friendlyname]` for the default paint [H] (`repaints.md`, selection implementation note, 2026-10-11). The code path is not checked here.
- The folder lookup that ignores case and merges every match is at `crates/opts-repaints/src/folders.rs:9` [K]. The spec no longer names the old `opts_game::new_game_screen::repaints` path (re-checked 2026-12-14, after ISS-103).
- A runtime swap now exists: `swap_base_textures` at `crates/opts-bevy/src/model/repaint_swap.rs:16` replaces the base-colour texture of a loaded vehicle's materials in place (M-0032, commit `1d7224ba`, 2026-12-05) [K]. Which repaint selections call it is not traced here.
- The spec says no `.bus` or `.ovh` keyword names a repaint [C] (a keyword search, 2026-10-04, no command recorded: ❓).

---

### Repaint preset file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (keyword text, file name `*.cti`) |
| **Domain** | Vehicles and scripts |
| **Definition** | A text file of `[item]`, `[setvar]` and `[visible]` blocks that define repaints of a texture folder. |
| **Spec** | [Miscellaneous types, `.cti`](../../src/formats/text/misc-types.md) (section `.cti`); [Repaint system](../../src/formats/text/repaints.md) |
| **Report** | [01](../reports/01-installation-inventory.md) (3,361 `.cti` files, scan 2026-11-27) |
| **Code home** | `crates/opts-omsi-text/src/formats/cti.rs:11` (`CtiItem`), `:22` (`CtiSetvar`), `:33` (`CtiFile`), `:43` (`parse`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] [C] (01) |
| **Status** | 🟡 Draft |
| **Open** | Q-RP03, Q-RP04 (see [Repaint](#repaint)). The file count conflicts with the repaints page (3,152, 2026-10-04); ISS-107. |
| **Aliases** | "Texturchange items" (the spec's expansion of the name, with no source given: ❓) |
| **Not to be confused with** | [Repaint template file](#repaint-template-file): an authoring template for the RepaintTool, not a preset. |
| **Verified** | 2026-12-14, spec and code (types and parser entry), glossary editor |
| **Related** | [Repaint](#repaint), [Setvar](#setvar), [CTCTexture](#ctctexture) |

Notes:

- A file is switched off by renaming it with the `.off` extension [H] (`repaints.md`, The chain). The `.off` format is an OMSI file and is not defined here.
- Several `[item]` blocks with the same name form one repaint [H] (`repaints.md`, The chain).
- A `[setvar]` line belongs to the repaint of the `[item]` before it [H] (`setvars.md`, section 1).

---

### Repaint template file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (plain text, file name `*.rpc`) |
| **Domain** | Vehicles and scripts |
| **Definition** | A text file read by the repaint authoring tool. Its first five lines name template bitmaps; the rest is ignored. |
| **Spec** | [Repaint system](../../src/formats/text/repaints.md) (section `.rpc` grammar) |
| **Report** | [02](../reports/02-format-coverage.md) (row `.rpc`: mention only, no reader) |
| **Code home** | - (no reader found; 02 found none by extension literal, 2026-10-04) |
| **Evidence** | [H] [C] (01) |
| **Status** | 🟡 Draft |
| **Open** | ISS-107 (the count: 143 in 01, 142 in `repaints.md`, 77 in the inventory). |
| **Aliases** | `.rpc` |
| **Not to be confused with** | [Repaint preset file](#repaint-preset-file): the `.cti` that the game reads. |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [Repaint](#repaint) |

Notes:

- The grammar is from the spec's reading of the shipped files [H]. It is a tool format, so its status in the game is "no reader found".
- The spec's count of 133 of 142 `.rpc` files with five template lines in their first six non-empty lines was not found in `repaints.md` on re-check (2026-12-14). It is not repeated here; the spec's file count of 142 `.rpc` files in the install (`repaints.md`, Sources) is the only `.rpc` count kept.

---

### Script file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (`.osc`, a stack-based script in CP1252 or UTF-16) |
| **Domain** | Vehicles and scripts |
| **Definition** | A text file of blocks, written in a postfix stack language, that a vehicle runs: `init`, `frame`, `frame_ai`, macros and triggers. |
| **Spec** | [`.osc` language](../../src/formats/text/vehicles/osc.md); [Scripting guide](../../src/formats/text/vehicles/osc-guide.md) (companion, Draft) |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (the old glossary said parsing was a future goal; that is wrong); [01](../reports/01-installation-inventory.md) (6,200 `.osc` files, scan 2026-11-27) |
| **Code home** | `crates/opts-sim/src/script/lexer.rs:17` (`tokenize`); `crates/opts-sim/src/script/compiler.rs` (`Compiler::add_source` at :51, `finish` at :74); `crates/opts-sim/src/script/vm.rs:10` (`MAX_STACK = 256`); `crates/opts-sim/src/script/run.rs` (`trigger` at :39, `run_frame` at :16); `crates/opts-sim/src/script/load.rs:51` (`load_script_files`); `crates/opts-sim/src/script/ai_response.rs:68-70` (`{frame_ai}`). Checked by `grep` and `ls`, 2026-11-27. |
| **Evidence** | [K] [H] [C] ❓ Q-OSC-003 |
| **Status** | 🟢 Specified |
| **Open** | Q-OSC-003 (exact stack effects of the `$` string operators). Not blocking the file; blocking the string operator entries. Q-OSC-006 (`$msg`), Q-OSC-007 (see [Event](#event)), Q-OSC-009 (values left by a trigger). |
| **Aliases** | `.osc`; "OMSI script" |
| **Not to be confused with** | [Script set](#script-set) (the group of files a vehicle runs). Scenery scripts are a separate form and are not defined here. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Script set](#script-set), [Main script](#main-script), [Variable list](#variable-list), [Constant file](#constant-file), [Callback](#callback), [Predefined variable](#predefined-variable), [Register](#register), [Event](#event), [Trigger](#trigger) |

Notes:

- **Correction of the old glossary.** The language is implemented: a lexer, a compiler and a stack VM exist in `opts-sim` [K] (`lexer.rs`, `compiler.rs`, `vm.rs`). Parsing is not a future goal (03 §2).
- The VM keeps up to 256 values on the float stack and trims to that size when it passes 512 [K] (`vm.rs:10`; `vm/exec.rs:35-41`). The spec says the community wiki gives an eight-slot stack [H]. Whether OMSI drops or wraps beyond eight is ❓.
- Blocks are `{init}`, `{frame}`, `{frame_ai}`, `{macro:name}` and `{trigger:name}` [H] (`osc.md`, Document structure). The header rule is in [K] (`compiler/header.rs:6`, `header`; the `init` and `frame` words are matched from line 39).
- Surplus `{endif}` and unclosed `{if}` are accepted with a warning [H] (`osc.md`, Error handling; M-0026 compile run recorded as "6,062 files compile", no command recorded: ❓).
- The `$msg` operator writes the top string to the debug console [K] (`crates/opts-sim/src/script/strings.rs:146`, `StrOp::Msg`).
- Counts of `.osc` files differ by scope: 6,200 install-wide (01, 2026-11-27), 4,918 under `Vehicles/` and `Addons/` (`scripts/omsi_event_census.py`, run 2026-11-24), 5,821 (the spec's 2026-10-04 count), and 4,783 vehicle files (script-sets, 2026-10-04). The scopes differ; no figure here is a replacement for another.
- The VM is in `opts-sim`, not in an `opts-omsi` format crate. The spec's `opts_core::formats::osc` path does not exist (02, mismatch 5).

---

### Script set

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (a group of files that a vehicle runs as one program) |
| **Domain** | Vehicles and scripts |
| **Definition** | The `.osc` files, variable lists and constant files that a vehicle lists in its `.bus` or `.ovh`, compiled into one program with one main script. |
| **Spec** | [Vehicle script sets](../../src/formats/text/vehicles/script-sets.md) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (term "Script set": 44 doc hits, 9 crate hits) |
| **Code home** | `crates/opts-sim/src/script/load.rs:51` (`load_script_files`, which reads the `[script]`, `[varnamelist]`, `[stringvarnamelist]` and `[constfile]` lists); `crates/opts-sim/src/script/compiler.rs` (all blocks of all files compile into one program, [K] per `osc-guide.md`, `Compiler::add_source`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] ❓ Q-SS01 |
| **Status** | 🟡 Draft |
| **Open** | Q-SS01 (does the order of `[script]` matter; 🔴 High). Q-SS02 (are macros global across one vehicle's files; 99.9 % of calls resolve to some macro in the corpus). Q-SS05 (per-script variable ownership). |
| **Aliases** | "script set" (spec); "script list" (informal) |
| **Not to be confused with** | [Main script](#main-script) (one file of the set). Scenery scripts of `.sco` objects (`scenery-scripts.md`), a separate form. |
| **Verified** | 2026-12-14, spec and code (`load_script_files` only), glossary editor |
| **Related** | [Bus file](#bus-file), [Script file](#script-file), [Variable list](#variable-list), [Constant file](#constant-file) |

Notes:

- A set is a list of up to a few dozen files, mostly one per subsystem [H] (`script-sets.md`, Overview). Player buses list a median of 26 scripts and AI vehicles a median of one [H] (`script-sets.md`). Both medians are dated 2026-10-04 with no recorded command: ❓.
- Scripts can live outside the vehicle's folder. The shared folder `Scripts/AI_Cars/` holds 32 files shared across vehicle packs [H] (`script-sets.md`, Shared AI scripts, re-checked 2026-12-14). An earlier figure of 353 definitions pointing at it is not in the spec on re-check and is not kept.
- The variant folders are `script`, `script-g`, `script_ki` and `script_117l` [H] (`script-sets.md`, Folder variants). What `script-g` means is open (Q-SS03).

---

### Setvar

| Field | Value |
| :--- | :--- |
| **Kind** | Script construct (a convention on a script variable) |
| **Domain** | Vehicles and scripts |
| **Definition** | A script variable that a repaint sets when the vehicle is created, so that the scripts switch an equipment option such as a display type or a seat layout. |
| **Spec** | [Setvars: equipment options of a vehicle](../../src/formats/text/vehicles/setvars.md) |
| **Report** | - |
| **Code home** | `crates/opts-omsi-vehicles/src/setvars/catalogue.rs:14` (`SetvarCatalogue`) and `:28` (`build`); re-exported by the facade `crates/opts-core/src/lib.rs:20` (`pub use opts_omsi::{formats, setvars}`); `crates/opts-omsi-text/src/formats/cti.rs:22` (`CtiSetvar`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] [C] ❓ Q-SV02 |
| **Status** | 🟡 Draft |
| **Open** | Q-SV02 (which setvars react to a change after the vehicle exists; blocks the live behaviour). Q-SV01 (undeclared names), Q-SV03 (accepted values beyond the repaints), Q-SV04 (inactive repaints). |
| **Aliases** | "equipment option" (spec) |
| **Not to be confused with** | [Repaint](#repaint): a texture set that sets setvars. A setvar is a value, not a texture. |
| **Verified** | 2026-12-14, spec and code (catalogue and parser presence), glossary editor |
| **Related** | [Repaint preset file](#repaint-preset-file), [Variable list](#variable-list), [Predefined variable](#predefined-variable) |

Notes:

- A setvar is a convention, not a file format of its own: the carrier is `[setvar]` in a `.cti` and the symbol table is the vehicle's variable list [H] (`setvars.md`, section 1).
- The spec's census figures (782 distinct names, 391,997 `[setvar]` lines, 2026-10-18) come from `setvar_census`. That example is **not in the repository** (`grep -rl setvar_census crates scripts` returns nothing, 2026-11-27). The figures are ❓ and cannot be re-run here.
- The live check (`scripts/setvars-check.py`) exists in the repository [K] (checked by `ls`, 2026-11-27). Its one run, on a single vehicle on 2026-10-18, is recorded in the spec; the result is not repeated here.
- The spec's catalogue location `opts_core::setvars::SetvarCatalogue` is a facade path. The type is in `opts-omsi-vehicles` [K].

---

### Sound config

| Field | Value |
| :--- | :--- |
| **Kind** | File format (keyword text, a `.cfg` of the sound kind) |
| **Domain** | Vehicles and scripts |
| **Definition** | The list of sounds a vehicle or scenery object can play, with the rules for when each one plays, where it is heard, and how its volume and pitch follow variables. |
| **Spec** | [Vehicle sound configuration](../../src/formats/text/vehicles/sound_cfg.md) |
| **Report** | [04](../reports/04-reference-graph.md) (`[sound]` resolves 98.8 % of WAV names, scan 2026-11-27) |
| **Code home** | `crates/opts-omsi-sound/src/parse.rs` and `crates/opts-omsi-sound/src/parse/conditions.rs`; `crates/opts-game/src/player_sound/triggers.rs:87` (`fire_player_triggers`). Checked by `ls` and `grep`, 2026-11-27. |
| **Evidence** | [K] [H] [C] (04, 01) ❓ Q-SND-001 |
| **Status** | 🟡 Draft |
| **Open** | Q-SND-001 (the meaning of the fifth parameter of `[loopsound]`, which controls the loop's pitch; blocks loop entries). Q-SND-004 (the numeric meanings of `[viewpoint]`; two of them are inferred from file names, so ❓). Q-SND-003 (`[conditionSingle]` parameters 2 and 3). |
| **Aliases** | `sound.cfg`, `sound_*.cfg`; `[sound]` and `[sound_ai]` in the `.bus` |
| **Not to be confused with** | [Event](#event): the names a `[trigger]` line lists. The sound config consumes events; it does not raise them. |
| **Verified** | 2026-12-14, spec and code (parser presence), glossary editor |
| **Related** | [Bus file](#bus-file), [Event](#event), [Variable list](#variable-list) |

Notes:

- Keywords: `[sound]` (WAV name and pitch factor), `[loopsound]` (WAV name, sample rate, a pitch variable, a reference value and a scale), `[3d]` (x, y, z and range), `[volcurve]`, `[trigger]`, `[conditionSingle]`, `[viewpoint]` and `[noloop]` [H] (`sound_cfg.md`, Keyword reference).
- A definition with a trigger plays once per raised event; without a trigger and without `[noloop]` it plays as a loop while it is active [H] (`sound_cfg.md`, activation). The spec's census (M-0102) gives counts with no recorded command: ❓.
- The corpus counts: 73,521 `[trigger]` entries and 1,035 sound configs under `Vehicles/` and `Addons/` [C] (`scripts/omsi_event_census.py`, run 2026-11-24).
- The spec's loop-pitch formula is one of two readings and is marked provisional (Q-SND-001). It is not stated as a rule here.

---

### Trailer

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (a segment coupled behind another segment) |
| **Domain** | Vehicles and scripts |
| **Definition** | A `.bus` or `.ovh` segment coupled behind another segment through a `[couple_back]` line, with its own model and axles. |
| **Spec** | [`.bus` vehicle definition](../../src/formats/text/vehicles/bus.md) (Coupling and articulation); [Keyword indentation](../../src/formats/text/keyword-indentation.md) (counts of `[couple_back]`) |
| **Report** | [04](../reports/04-reference-graph.md) (`[couple_back]`: 366 of 366 targets resolve, scan 2026-11-27) |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/bus.rs:177` (`couple_back_reversed`); `crates/opts-consist-plan/src/unit.rs:41` (reads the reversed flag of a parent). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] [C] (04) ❓ Q-003 |
| **Status** | 🟡 Draft |
| **Open** | Q-003 (the meaning of the second line of `[couple_back]`). The spec says a corpus count contradicts the older reading. Blocks the flag's definition. |
| **Aliases** | Segment (a trailer is one segment of a chain); "articulated trailer" |
| **Not to be confused with** | [Consist](#consist) (the whole coupled vehicle); [Head unit](#head-unit) (the first segment); [Train consist file](#train-consist-file) (a `.zug`, not a coupling). |
| **Verified** | 2026-12-14, spec and code (flag name and reader), glossary editor |
| **Related** | [Bus file](#bus-file), [Consist](#consist), [Paths config](#paths-config) |

Notes:

- The first line of `[couple_back]` names the trailer's file. The second line was read as "the trailer has a further trailer" and is now read by OPTS as "the trailer is coupled facing backwards" [H] (`bus.md`, Coupling directives). The spec says the corpus contradicts the first reading (1,035 raw lines, 158 links with `false` whose target has a `[couple_back]` itself) [H] (`bus.md`); that count has no recorded command: ❓.
- The OPTS reader uses the second reading [K] (`bus.rs:177`, `couple_back_reversed`).
- Coupling points are `[coupling_back]` and `[coupling_front]`, each three numbers [H] (`bus.md`).
- Indented `[couple_back]` lines are mostly disabled blocks whose targets do not exist: 3.6 % resolve [H] (`keyword-indentation.md`). The count is ❓ (no command recorded).

---

### Train consist file

| Field | Value |
| :--- | :--- |
| **Kind** | File format (positional line pairs, file name `*.zug`) |
| **Domain** | Vehicles and scripts (train consists are vehicle lists; the map that uses them is maps-and-traffic) |
| **Definition** | A list of the cars of one train, front to back, each with an orientation of 0 (forward) or 1 (turned round). |
| **Spec** | [`.zug` train consist files](../../src/formats/text/zug.md) |
| **Report** | [01](../reports/01-installation-inventory.md) (268 `.zug` files; 246 in `Trains/`, scan 2026-11-27); [02](../reports/02-format-coverage.md) (row `.zug`) |
| **Code home** | `crates/opts-omsi-scenery/src/formats/trains/zug.rs:58` (`from_zug`). Checked by `grep`, 2026-11-27. (The spec no longer names the facade path `opts_core::formats::trains`, re-checked 2026-12-14.) |
| **Evidence** | [K] [H] [C] (01) ❓ Q-ZUG-01 |
| **Status** | 🟢 Specified |
| **Open** | Q-ZUG-01 (how OMSI resolves a group name that no installed map defines), Q-ZUG-02 (whether timetables can name a `.zug`), Q-ZUG-03 (orientation of a multi-file vehicle). None blocks the definition. |
| **Aliases** | `.zug`; "Zug" (German for train) |
| **Not to be confused with** | [Consist](#consist): the vehicle the player drives. A `.zug` lists AI train cars. |
| **Verified** | 2026-12-14, spec and code (parser entry), glossary editor |
| **Related** | [OVH file](#ovh-file) (every vehicle reference of a `.zug` is an `.ovh`, [H]), [Trailer](#trailer) |

Notes:

- There are no keywords, no header and no comments [H] (`zug.md`, Syntax). A line is a vehicle file path or a group name; the next line is `0` or `1` [H].
- The spec's corpus count is 223 files in `Trains/` (2026-10-15, no recorded command: ❓). 01 gives 246 (2026-11-27). ISS-107 covers this kind of difference.
- The spec says the `.zug` is the vehicle in `ailists.cfg` of 53 maps [H] (`zug.md`, Overview). That count has no recorded command: ❓.

---

### Trigger

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (an input into a script) |
| **Domain** | Vehicles and scripts |
| **Definition** | A named input that runs a `{trigger:name}` block in a vehicle's script, raised by a key, a mouse hot-spot or the engine. |
| **Spec** | [`.osc` language](../../src/formats/text/vehicles/osc.md) (Calls, triggers, events); [OMSI events and triggers](../../src/formats/text/vehicles/events.md) (section 3.1) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (term "Trigger") |
| **Code home** | `crates/opts-sim/src/script/run.rs:39` (`trigger`, which runs each block of the name as its own top-level run); `crates/opts-bevy/src/vehicle_triggers.rs:57` (`raise`); `crates/opts-bevy/src/vehicle_triggers/keys.rs` (key bindings). Checked by `grep` and `ls`, 2026-11-27. |
| **Evidence** | [K] [C] ❓ Q-OSC-007 |
| **Status** | 🟡 Draft |
| **Open** | Q-OSC-007 (whether a script's `(T.L.name)` runs the trigger of the same name). Blocks the event-to-trigger rule. Q-EV-2 (whether engine triggers carry parameters). |
| **Aliases** | `{trigger:name}`; "key trigger" and "mouse trigger" (kinds of input) |
| **Not to be confused with** | [Event](#event): the output of a script. A sound config's `[trigger]` line is a list of event names, not a trigger. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Event](#event), [Event identifiers](#event-identifiers), [Script file](#script-file) |

Notes:

- Key triggers are named after the key's binding; a held key also raises `name_off` on release [H] (`events.md`, section 3.1). A mouse hot-spot raises `name`, its drag `name_drag` and its release `name_off` [H] (`model_cfg.md`, `[mouseevent]`).
- Engine triggers named in the spec are `collision`, `malfunction_reset`, `malfunction_gettime`, `ai_scheduled_settarget`, `veh_tank`, `veh_wash` and `parking_brake_*` [H] (`osc.md`; `events.md`). Their raise rule and parameters are ❓ (Q-EV-2).
- Each trigger runs as its own top-level run between steps, to completion [K] (`run.rs:39`, `run.rs:104`). All blocks of one name run in file order [H] (`osc-guide.md`, The events and triggers section).
- The census counts 5,633 distinct trigger-block names in the committed run of 2026-11-24, and 1,900 of them have no visible binding (`events.md`, section 6.4). The "no binding" class is a candidate list, not a finding.

---

### Variable list

| Field | Value |
| :--- | :--- |
| **Kind** | File format (plain list, one name per line; file name `*_varlist.txt` or `*_stringvarlist.txt`) |
| **Domain** | Vehicles and scripts |
| **Definition** | A plain list of the float or string variable names one vehicle's scripts may use, one name per line, with no types or values. |
| **Spec** | [Variable lists](../../src/formats/text/vehicles/varnamelist.md) |
| **Report** | [04](../reports/04-reference-graph.md) (`[varnamelist]` resolves 30,753 of 30,757, scan 2026-11-27) |
| **Code home** | `crates/opts-omsi-text/src/formats/varlist.rs:8` (`VarList`), `:16` (`parse`). Checked by `grep`, 2026-11-27. |
| **Evidence** | [K] [H] [C] (04) ❓ Q-VNL-003 |
| **Status** | 🟡 Draft |
| **Open** | Q-VNL-003 (is lookup case-insensitive; assumed yes). Q-VNL-001 (blank lines are skipped and take no index; assumed). Blocks the index rule. |
| **Aliases** | `[varnamelist]` (the `.bus` keyword), `[stringvarnamelist]` (string variables) |
| **Not to be confused with** | [Constant file](#constant-file): a separate namespace. [Predefined variable](#predefined-variable): the names the engine provides, which need no list. |
| **Verified** | 2026-12-14, spec and code (parser entry), glossary editor |
| **Related** | [Script file](#script-file), [Bus file](#bus-file), [Sound config](#sound-config) |

Notes:

- The list's position is the variable's index, and blank lines are not indexed [H] (`varnamelist.md`, Index assignment).
- `varnamelist.md` says a simulator-bound name (`AI_*`, `Axle_*`, `Wheel_*`) is declared like any other, and that a name used without declaration is a script error (re-checked 2026-12-14). An earlier reading that `predefined-variables.md` says a script may use any predefined name without declaring it was not found on re-check, so that disagreement is not stated as fact here. Whether predefined names need declaring is unverified (ISS-098 class; no Q-ID).
- The spec says the lookup is expected to be case-insensitive (Q-VNL-003). The code's lookup rule is not traced.

