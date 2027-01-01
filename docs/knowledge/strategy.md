# Knowledge Hub Strategy

| Metadata | Value |
| :--- | :--- |
| **Document** | Strategy for the OPTS knowledge hub (`docs/knowledge/`) |
| **Status** | 🟡 Draft v1, for owner review; no glossary entries written in this pass |
| **Date** | 2026-11-27 |
| **Branch** | `agent/kb-strategy` (from `agent/kb-research-merge`) |
| **Evidence base** | Reports [01](reports/01-installation-inventory.md), [02](reports/02-format-coverage.md), [03](reports/03-terminology-audit.md), [04](reports/04-reference-graph.md) |
| **Decision owner** | Project lead (the ADR-0002 deciders); roles below are assigned to people by the owner |

Section references like "03 §2" point to a section of the report named by the number.

---

## 1. Purpose and audience

The hub replaces the single glossary at [`docs/src/glossary.md`](../src/glossary.md) with a small project: a set of domain glossaries, the research behind them, and a strategy that says how they are kept correct. The current glossary has at least 12 wrong or stale entries (03 §2), no source for most of its definitions, and broken links (03 §3). The hub has to fix that and stay fixed.

Three readers, in order of how often they need the hub:

| Reader | What they need | What they should not need to read |
| :--- | :--- | :--- |
| **OMSI modder** (knows OMSI, may not know Rust) | What a file type is, what its keys mean, which files it points to, and how sure we are. Plain definitions of OMSI words such as Line, Course, Trip, Script set. | Rust crate names, Bevy types, the ISS and M-number process. |
| **OPTS developer** | The code home of each concept, its status (what the code does and does not do), and the open question that blocks a change. | Long OMSI background, transit theory. |
| **Transit-sim reader** (not a modder, not a developer) | Short, correct meanings of transit terms, with a note where OMSI's meaning differs from everyday use. | Format internals. |

The hub is not a manual. It defines terms and points to the spec pages (`docs/src/formats/`), which stay the place for format detail. A glossary entry never repeats a spec page; it cites it.

## 2. Scope

**In scope**

- OMSI 2 file types and their structure, at the level the specs cover (the 151 extension keys of 01 Extension census, and the spec pages behind them).
- Vocabulary of vehicles and scripts (script sets, callbacks, events, triggers, consists), maps and traffic (tiles, lines, lanes, AI groups), and timetables.
- Engine and project terms that appear in the specs, code or ISS files: coordinate frames, crate names, evidence tags, status markers, the Q, ISS, M and R identifiers.

**Out of scope**

- Asset content. No OMSI script line, texture, mesh, sound or text is quoted or reproduced (ADR-0002 §5). File names and key names are allowed; they are how the hub refers to structure.
- Executables and DLLs. They are not opened, and their version resources are not read (ADR-0002 §1, 01 Scope). Authoring-tool files (`.psd`, `.blend`, `.pdn`, `.xcf`) appear only in a one-line "not OMSI data" note.
- Third-party add-on content, beyond stating that an add-on exists.
- Game play and UI help for OMSI or OPTS.
- Rust and Bevy API terms, except where OPTS uses them with a project meaning. Those link to the upstream documentation and state the Bevy version the project uses.
- Legal text. ADR-0002 is cited for its policy only; the hub gives no legal advice.

**Scope test.** A term is in scope when it has an OMSI meaning (in a spec, a key name, or an install file) or when OPTS code or ISS/M/Q/R files use it with a project meaning. A term that only exists in a third-party wiki is out of scope unless a spec restates it with a 📚 tag.

## 3. Source policy

### 3.1 Evidence tags

The tags in [`docs/src/formats/overview.md`](../src/formats/overview.md) (lines 8–13) are the base. The corpus also uses four tags the legend does not define (`[K]`, `[M]`, `[R]`, `🌐`); the hub defines all nine here, and OPTS-098 adds the four to the overview.

| Tag | Meaning | Required detail |
| :---: | :--- | :--- |
| **[C]** | Counted over the whole install or repository by a scan. | Scan date, scope, and the command or script that made the count. |
| **[S]** | Statistics over a random sample. | Sample size and rule. |
| **[H]** | Seen in individual files (hex or text view). | File name (not content). |
| **[K]** | A fact about what OPTS code does. | `crate/path.rs:line` at the commit checked. |
| **[M]** | A result of a Mutation Kit test (behavioural, in the game). | Test ID, for example `T01`, `T204`. |
| **[R]** | An item from the field report of 2026-10-13. | The R-number, for example `R-17`. |
| 📚 | A community wiki fact, restated in our own words. Facts only, never code. | Source name in the community cross-check page. |
| 🌐 | External public literature (documentation, papers). | Title and URL. |
| **❓** | Unverified or a hypothesis. Always carries a Q-ID. | The Q-ID. |

Two corrections to the reports:

- 03 defines `[M]` as "measured with repository tools". The corpus uses `[M]` for Mutation Kit results (`coordinates.md`, `o3d.md`, `x.md`, roadmap README). The hub follows the corpus. Measured counts are `[C]` or `[S]`.
- The mutation-test status of the spec corpus is inconsistent (section 8, risk R1). Until OPTS-098 closes, a `[M]` tag is accepted only with a test ID, and a claim that a spec header says "no mutation tests" is treated as stale until checked.

### 3.2 Every entry cites a source

- Each entry cites at least one of: a spec page section (`Spec` field), a report section (`Report` field, for example `reports/04 §Resolution statistics`), or a code location (`Code home` field).
- An entry with no citation is not merged. A draft entry may exist, but its status is 🔴 and it stays out of the domain index until cited.
- A claim that is not verified is marked ❓ and names the Q-ID that would settle it. "Not established" is an allowed definition when the spec lists the fact as open (03 rule 3).
- A sentence that says "future goal" or "planned" must link to an ISS file or a milestone (03 rule 1). The current glossary breaks this rule on `.osc` (03 §2).

### 3.3 Precedence when sources disagree

- For **what OPTS does**: the code at the commit checked wins over the spec. The spec is then marked for update (OPTS-099 to OPTS-103 are examples).
- For **what OMSI does**: `[M]` (mutation test with ID) beats `[C]`, `[S]` and `[H]` observation, which beat 📚, which beats ❓. A spec header that contradicts a dated `[M]` resolution is a stale claim to fix, not a disagreement to keep.
- For **how a file is laid out**: `[C]`, `[S]`, `[H]` beat a spec's narrative.
- A disagreement that the rules above do not settle is recorded as an open question with a Q-ID, never resolved by the glossary editor alone.

### 3.4 Clean-room constraints for every entry

These restate ADR-0002 for the hub's own writers:

1. No OMSI binary is opened, disassembled, or read for version resources. Version questions use text evidence only (`logfile.txt`, release notes). See OPTS-106.
2. No OMSI script, text, or asset content is quoted. A key name such as `[matl_bumpmap]` is fine; a line of a vehicle script is not.
3. No asset is redistributed. Counts and file names are fine.
4. German and OMSI spellings are given as the file's own key name, in backticks. The hub does not translate OMSI text.
5. The 📚 tag gives facts only; no code, layout or structure is copied from a community project.

## 4. Structure

```
docs/knowledge/
  README.md                       hub index: what it is, TOC, status, how to contribute
  strategy.md                     this file
  glossary/
    omsi-files.md                 OMSI file types, keys and structure words
    vehicles-and-scripts.md       vehicle, script, repaint, sound and passenger vocabulary
    maps-and-traffic.md           maps, tiles, paths, lanes, AI traffic, timetables and transit
    engine-and-project.md         coordinates, crates, evidence tags, IDs, status markers
  reports/
    01-installation-inventory.md  (existing; research)
    02-format-coverage.md         (existing; research)
    03-terminology-audit.md       (existing; research)
    04-reference-graph.md         (existing; research)
    05-... onward                 new research, numbered in order
docs/src/glossary.md              kept as a short redirect to the hub (OPTS-097)
```

The link from `docs/src/glossary.md` to the hub is part of OPTS-097. It is not made in this pass, because that file still holds the errors that OPTS-097 corrects, and the pass is docs-only with two commits.

### 4.1 Why four glossary files

03 §4 gives every term a "Home domain" and names five domains: OMSI files, vehicles and scripts, maps and traffic, engine and project, and transit. The hub uses four files. Transit has about seven terms (Line, Course, Tour, Run, Trip, Ticket pack, Money pack, TTData). They are timetable and money files that live inside each map's folder, so they go under a "Timetables and transit" heading in `maps-and-traffic.md`. A fifth file for seven terms would be too thin to be a file, and the split would separate `.ttl` from `.map`, which the reader needs together.

The domain counts are uneven. Vehicles and scripts is the largest group in 03 §4 and holds most of the conflicts (Callback, Event, Trigger, Consist, Setvar, Repaint). It gets a file of its own so that the largest one can be split later without moving the others. Engine and project holds the identifiers and tags that every other file cites, so it is read first by new writers.

### 4.2 Conventions inside the files

- One file per domain, one `###` heading per term, terms in alphabetical order under a short index at the top of the file.
- Each term's anchor is its heading, so `README.md` and other files can link to `glossary/vehicles-and-scripts.md#callback` style anchors.
- Cross-domain links use relative paths. A term in another domain is linked, not defined twice.
- A term with a homonym (section 5.4) is defined once, with a "Not to be confused with" line in each place it appears.

## 5. Entry format

### 5.1 Template

Refines 03 "Recommended entry format". Copy this block; the angle-bracket parts are the only things to change.

```markdown
### <Term>

| Field | Value |
| :--- | :--- |
| **Kind** | <format, file-name pattern, script construct, OMSI concept, Bevy concept, OPTS concept, project process, abbreviation> |
| **Domain** | <OMSI files, Vehicles and scripts, Maps and traffic, Engine and project> |
| **Definition** | <one sentence, at most 25 words, in our own words> |
| **Spec** | [<page title>](<relative path>#<anchor>) or `-` |
| **Report** | <reports/NN §N.N> or `-` |
| **Code home** | `<crate>` / `<module path>` (checked by <ls or grep>, <YYYY-MM-DD>) or `-` |
| **Evidence** | <tags from section 3.1, for example [C] [H] ❓> |
| **Status** | <🟢 Specified, 🟡 Draft, 🔴 Not specified, ⚪ Not used in code> |
| **Open** | <Q-IDs that stop this definition from being final, or `-`> |
| **Aliases** | <other names; German or OMSI spellings in backticks; or `-`> |
| **Not to be confused with** | <homonyms with links; or `-`> |
| **Verified** | <YYYY-MM-DD, spec, code or both, and the role that checked> |
| **Related** | <links to related entries and spec pages; or `-`> |
```

### 5.2 Field rules

- **Kind**: the first matching value in the list above. "Bevy concept" and "OPTS concept" are never used for an OMSI word.
- **Definition**: one sentence, at most 25 words, in our own words. It defines the word; it does not describe a behaviour that has no `[M]` or `[C]` tag. Behaviour claims go in a note with their tags.
- **Spec**: link with an anchor when the spec has one. A spec that only names the term gives a `-` here and a `Report` instead.
- **Code home**: a real path, checked with `ls` or `grep` on the day of writing. A term with no code is `-` and its status is ⚪ or 🔴, not 🟢.
- **Status**: describes the term as OPTS sees it, not the status of the page.
  - 🟢 Specified: the spec defines it, its key facts carry `[C]`, `[S]`, `[H]` or `[M]`, and no open Q-ID blocks the definition.
  - 🟡 Draft: defined, but a Q-ID in `Open` stops it from being final, or the spec is still a draft.
  - 🔴 Not specified: the term is named in the install or in code, but no spec or code defines it.
  - ⚪ Not used in code: the term is an OMSI concept OPTS does not read or model, or a planned concept with no code.
- **Verified**: a date and a role, for example `2026-11-27, spec and code, glossary editor`. An entry whose `Verified` date is older than the last commit touching its Spec or Code home is stale (section 7).
- **Open**: a Q-ID here means the definition is not final. A non-blocking Q-ID is written in the definition's note, not here (section 8 gives the rule).

### 5.3 Worked shape (not an entry)

A definition line states the thing and the source. Good: "A `.map` tile is one 300 m square listed in `global.cfg`; the tile grid is the map's terrain." Bad: "Tiles are the building blocks of the simulated world." The bad one cannot be checked against a source.

### 5.4 Homonyms that must carry a "Not to be confused with" line

These come from 03 "Conflicting definitions" and must be in place before the domain files are merged:

| Term | Homonyms | Resolution (03 section 5, adopted) |
| :--- | :--- | :--- |
| **Route** | line (OMSI), lane path (OPTS) | Route is the OPTS lane path; Line and Course are OMSI terms. |
| **Trip** | template `.ttp` (OMSI), one journey (glossary today) | Trip (template), Run (instance), Tour (sequence of runs). |
| **OMSI** | OMSI 1 expansion, OMSI 2 | The entry is OMSI 2; the series is an alias. The OMSI 1 expansion is open (section 8). |
| **Event** | script output `(T.L.name)`, Bevy `Event` | Two entries: OMSI event and Bevy event. |
| **Plugin** | Bevy plugin, OMSI native plug-in (`.opl`) | Two entries. |
| **Agent** | AI road user (simulation), coding agent | Agent (simulation) only; the hub never uses bare "agent" for a coding session. |
| **Chrono** | OMSI dated overlay, Rust `chrono` crate | One entry, with a note on the crate. |
| **Depot** | facility; `.hof` (`Hof`, the bus operating-data file, titled "Depot (Hof)") | Depot (facility) and Hof (file); note the homonym. |
| **Spline / Profile / Path** | `.sli` profile, typed sub-spline `[path]` | Spline (editor meaning), Profile and Path (OMSI terms). |
| **Lane / Path** | OPTS traffic unit, OMSI `[path]` | Lane is the OPTS unit built from paths; the mapping is documented in the lane entry. |

## 6. Priorities

### 6.1 Work order

Ordered by what the evidence says is most wrong or most missing. The numbers match the issue numbers, so OPTS-097 is the first thing to do. "Owner" is a role; the project lead assigns the person.

| Order | Issue | What is wrong or missing | Evidence | Owner (role) |
| :---: | :--- | :--- | :--- | :--- |
| 1 | OPTS-097 | The current glossary has wrong entries (`.osc` "future goal", `nom`, `binrw`, Z-up, Route, Trip, OMSI expansion) and broken links | 03 §2 (about 12 wrong rows), 03 §3 rows 3, 4, 15 | Glossary editor |
| 2 | OPTS-098 | The spec corpus says "no mutation tests have been run" in four places and cites Mutation Kit 2 results in others; the evidence legend lacks four tags in use | `overview.md` line 15; `tiles.md` lines 31 and 299; `textures.md` line 19; `tiles.md` Q-M01; `coordinates.md` lines 16–24 (this pass, not in the reports) | Spec owner |
| 3 | OPTS-099 | The `model.cfg` `[mesh]` base rule says the vehicle `model\` folder. The install resolves 97.4 % from the config folder. The spec gives two counter-examples | 04 Code-vs-spec row 1; 04 Q-R01; `model_cfg.md` line 104 | Spec owner with code owner (`opts-mesh-dir`) |
| 4 | OPTS-100 | The code tries five texture extensions and a global name search; the spec says only `.bmp` to `.dds` | 04 Code-vs-spec row 2; 04 Q-R03; `opts-bevy` `texture_load.rs` line 79 | Code owner (`opts-bevy`) with spec owner |
| 5 | OPTS-101 | Bump-map references dangle in 63 % of cases, and 17.6 % of scenery texture names dangle | 04 Resolution statistics; 04 Q-R02, Q-R09 | Spec owner |
| 6 | OPTS-102 | `.prt`, `.hole` and `.dsc` have "no reader" by grep; `.mp3` has no spec and no parser. The `.prt` count is large (16,071 files) | 02 Coverage matrix; 02 Code-vs-spec row 8; 02 Uncovered types A | Code owner |
| 7 | OPTS-103 | About 50 spec pages name `opts-core` as the parser; five draft pages name modules that do not exist; `texture-cfg.md` is 🟢 with a three-keyword reader | 02 §Structural finding; 02 mismatches 1, 2, 4, 5 | Spec owner |
| 8 | OPTS-104 | Six spec types (`.rdy`, `.rra`, `.ocu`, `.amf`, `.oop`, `.olf`) have a spec and no reader; `.rdy` is the largest | 02 mismatch 7; 02 Uncovered types B; 01 Extension census | Spec owner |
| 9 | OPTS-105 | Tile existence is 87.5 % in the reference scan and 68.9 % in the spec (Q-G04), with different denominators | 04 Code-vs-spec row 5; 04 Q-R05; `global-cfg.md` line 202 | Spec owner |
| 10 | OPTS-106 | OMSI's version is given as 2.3.004, 2.00.024 and "2.1"; the glossary's OMSI 2 entry needs one rule | 01 Q-I01; 03 open question 3 | Project lead |
| 11 | OPTS-107 | Counts for the same extension differ between 01 and 02 (`.rdy` 8,198 vs 5,590; `.prt` 16,071 vs 13,344); the `.bus` count differs inside 01 (1,492 vs 1,497) | 02 mismatch 9; 01 Content counts vs census | Spec owner |
| 12 | OPTS-108 | No check guards links, source citations or count freshness; the reference scanner is scratch, not committed | 03 Broken links method; 04 Method step 2; 02 Scope (text-level check) | Project lead with glossary editor |

OPTS-108 is ranked 12 by the evidence, but it gates the glossary phase: it lands before the first domain file is merged. The owner can move it up.

### 6.2 Glossary work order

Once the corrections are in, the glossary is written in this order:

1. **Engine and project** first. Every other file cites its identifiers, tags and coordinate frames. Its entries are the most checkable (they cite code and IDs).
2. **Homonym entries** from section 5.4 (Route, Trip, Event, Plugin, Agent, Chrono, Depot, Spline, Lane). They fix the most visible errors.
3. **Vehicles and scripts**. Largest domain; Callback, Event, Trigger, Consist and Setvar are the terms most used and most often misread.
4. **Maps and traffic, including timetables and transit**. Line, Course, Tour, Run and Trip are the transit core.
5. **OMSI files**. Many entries are for stub pages (`.kennz`, `.sichtbar`, `.kyb`, `.itx`, `.ipr`, `.xsli`, `.html`, `.dat`, `.off`). Those are written as ⚪ or 🔴 with a Spec link to the stub. They are not filled with guesses.

## 7. Quality bar and maintenance

### 7.1 The bar

An entry is accepted when:

1. Every relative link resolves.
2. It has a Spec, a Report, or a Code home (section 3.2).
3. Every Code home path exists at the commit checked.
4. Its Evidence tags match its claims: a number has `[C]` or `[S]` and a scan date; a behaviour has `[M]` with a test ID or ❓ with a Q-ID.
5. Its Status matches section 5.2.
6. It passes the homonym rule (section 5.4).
7. It has a `Verified` line.

Items 1–3 and 6 are checkable by a script (OPTS-108). Items 4, 5 and 7 are checked by a reviewer.

### 7.2 Who updates what

- **Spec owner** keeps the Spec column right: when a spec page changes, the glossary editor updates every entry that cites it. The spec owner reviews OMSI facts in glossary entries.
- **Code owner** keeps Code home paths right: a renamed or moved module changes every entry that names it. Renaming a module is also a grep for the old path in help tables, `include_str!` tests and allow-lists (project memory note on moved code).
- **Glossary editor** writes and merges entries, checks the bar, and keeps the index in `README.md` current. One editor at a time per domain file, to avoid conflicting edits.
- **Project lead** decides Open questions that need the owner, and decides when a Q-ID counts as closed.

### 7.3 How a stale claim is caught

A claim goes stale when its source moves or its count is re-run. The hub uses these checks, in order of cost:

1. **Freshness.** Compare each entry's `Verified` date with `git log -1 --format=%cI -- <Spec or Code home path>`. If the source is newer, the entry is stale until re-checked. (OPTS-108.)
2. **Count re-run.** Every count in the hub is tagged with its scan date. A count is re-run when its source scan is re-run; the reference scanner (04 Method) must be committed or documented so that the run is repeatable (OPTS-108). Known examples: Q-G04 and reports 04 row 5 (OPTS-105); `.rdy` and `.prt` counts (OPTS-107).
3. **Contradiction scan.** A grep for "not run", "no mutation", "future goal" and "planned" finds claims that a later result has overtaken (the OPTS-098 class of error).
4. **Release review.** At each phase close, the glossary editor re-reads the entries for the domains that changed in that phase.

### 7.4 Corrections and research

- Reports are frozen once merged. A correction is an issue (OPTS-xxx) that cites the report section. A new study is a new numbered report.
- A glossary entry never cites "the glossary" as a source. It cites the spec, the report or the code.

## 8. Risks and open questions

### 8.1 Blocking rule

- **Blocking**: the entry cannot be 🟢 until the Q-ID closes. The entry can still be written as 🟡 with the gap stated.
- **Not blocking**: the entry can be final now, with the gap stated in its note.

### 8.2 Open questions carried forward

Every Q-ID from the four reports, plus the new ones the reports did not list. Rows marked "new" come from this pass.

| ID | Question | Source | Blocking? | What it blocks | Route |
| :--- | :--- | :--- | :---: | :--- | :--- |
| Q-I01 | Which OMSI version is installed? Settled in report 06: engine build 2.3.004 (the engine's log header); 2.00.x is the base release's patch notes and "2.1" is an add-on's compatibility figure. Open: the Steam build and the rail claim that cites 2.2.032 | 01, 06 | Settled | The version line of the OMSI 2 entry | OPTS-106 |
| Q-I02 | What does `laststn.osn.owt` do, compared with `Weather/*.owt`? | 01 | Not blocking | Weather entries | Behavioural test |
| Q-I03 | Does the engine read `addons.ini`, which is zero bytes? | 01 | Not blocking | Add-on entry | Behavioural test |
| Q-I04 | Which add-ons does each map need? | 01 | Not blocking | Add-on and map entries | Notes only; no manifest exists |
| Q-I05 | Does the game read the `.hof` folders moved by the local scripts? | 01 | Not blocking | `.hof` location note | Behavioural test |
| Q-I06 | What are `Karte.bmp`, `Netzplan.bmp` and `ReadMe_Waldhofen.pdf` for? | 01 | Not blocking | None | Not in scope unless needed |
| Q-I07 | Do `Valiant_Citybus_Family` and `Valiant Citybus Family` duplicate each other? | 01 | Not blocking | None | Content comparison (names, file lists) |
| Q-I08 | Is the `RUH` language pack complete? | 01 | Not blocking | Language note | Notes only |
| Q-TX07 | UV V-convention against image origin (BMP and TGA bottom-up) | 02 (🔴 High) | **Blocking** for the texture coordinate definitions | Texture and UV entries | `[M]` T02 (claimed; see OPTS-098) |
| Q-TX02, Q-TX04 | Texture container and non-power-of-two handling | 02 | **Blocking** for texture container entries | `.dds`, `.bmp` definitions | Spec work |
| Q-WAV01 | MPEG content inside `.wav` | 02 | Not blocking | `.wav` entry note | Spec work |
| Q-CC02 | `[matl_alpha]` modes 0 to 3 and 16 | 02 | Not blocking for the key; blocking for the alpha definitions | Alpha entries | Mutation kit (roadmap M-0006) |
| (not numbered) | Count of open Open Questions rows: about 188 of 229 | 02 | Not blocking | Nothing directly; a backlog measure | Track per page |
| Q-R01 | Does OMSI resolve `[mesh]` against the config folder or `model\`? | 04 | **Blocking** for the `[mesh]` entry and for OPTS-099 | Mesh and model entries | OPTS-099 |
| Q-R02 | Why do 63 % of `[matl_bumpmap]` names point at absent files? | 04 | Not blocking for the key; blocking for any claim that bump maps render | Bump map note | OPTS-101 |
| Q-R03 | Which texture fallbacks does OMSI run at load time? | 04 | **Blocking** for the `.dds` fallback entry | `.dds` fallback entry | OPTS-100 |
| Q-R04 | Does `Sound\` act as a base for `[sound]` names? | 04 | Not blocking | Sound config note | Behavioural test |
| Q-R05 | Which scope gives the tile count (11,471 of 16,639 or 14,459 of 16,523)? | 04 | Not blocking; blocks citing a number | Tile entry count | OPTS-105 |
| Q-R06 | Do 79 stale `ailists.cfg` lines make OMSI skip an entry or the group? | 04 | Not blocking | Ailist entry note | Behavioural test |
| Q-R07 | Is `[couple_front]` used outside this install? | 04 | Not blocking | Coupling note | Notes only |
| Q-R08 | Does OMSI accept the leading apostrophe in two `[script]` lines? | 04 | Not blocking | Script list note | Behavioural test |
| Q-R09 | Do the 5,274 scenery `[matl]` names resolve through the `.dds` fallback? | 04 | Not blocking; blocks citing a number | Scenery texture note | OPTS-101 |
| Q-M01 | World-space handedness and up axis (tile origin and axis signs) | 03 open 4; `tiles.md` | **Blocking** for the Z-up and world-space entries | Coordinate frame entries | Mutation test (not yet a ticket) |
| IBIS | Expansion of IBIS ("Integrated Board Information System") | 03 open 1 | Not blocking; the expansion stays "not established" | IBIS entry | Public source (ADR-0002 §1) |
| CTC | Expansion of `[CTC]` | 03 open 2 | Not blocking | `[CTC]` entry | Spec check |
| OMSI 1 | Is "Omnibus Simulator" the expansion of OMSI 1 only? | 03 open 3 | Not blocking | OMSI series alias | Public source |
| Route field | `Agent` has no route field yet; the lane path is a design target | 03 open 5 | Not blocking | Route entry note | Code state (ai-traffic design) |
| Bevy API | `Mesh` and `Texture` as assets; `SpriteBundle` removed (Bevy 0.20) | 03 open 6 | Not blocking | Bevy concept entries | Check against Bevy source before publish |
| Plugin root | Does any root plugin exist outside `opts-bevy`? | 03 open 7 | Not blocking | Plugin entry | Grep `opts-game` |
| `.osc` coverage | Does the parser cover the whole corpus? Q-OSC-003 (string operators) is open | 03 open 9 | Not blocking; the entry says "parser and VM exist" | `.osc` entry | Corpus run |
| Mutation Kit location | Where are Mutation Kit 2 results recorded, and are T-IDs resolvable from the repo? | new (this pass) | **Blocking** for any `[M]` tag | All `[M]` citations | OPTS-098 |
| `.mp3` | Does OMSI read `.mp3` at all? | 02 | **Blocking** for an `.mp3` entry | `.mp3` entry | OPTS-102 |
| `.prt`, `.hole`, `.dsc` | Is there a reader (grep found none)? | 02 mismatch 8 | **Blocking** for those entries | Three entries | OPTS-102 |
| `.rdy` | Is the cached terrain mesh needed, given it can be rebuilt from `.map.terrain`? | 02 | Not blocking | `.rdy` entry | OPTS-104 |

### 8.3 Risks

| # | Risk | Likelihood and effect | Control |
| :-: | :--- | :--- | :--- |
| R1 | Spec headers contradict `[M]` results (section 3.1). A reader cannot tell which claim is current. | High; affects every mutation-based entry. | OPTS-098 |
| R2 | Counts cannot be re-run. The reference scanner and the grep counts are not committed, and 02 counts are text-level. | High; stale counts stay in use. | OPTS-108; tag every count with its scan date |
| R3 | The install changes (add-ons, patches). The 2026-10-04 and 2026-11-27 censuses already differ. | Medium; counts drift without a record. | Scan date on every count; 01 is the reference census |
| R4 | Clean-room breach by quotation. A writer copies a script line or a binary value into an entry to make it concrete. | Low probability, high legal cost. | Section 3.4; owner review of any quoted OMSI text; the hub quotes key names only |
| R5 | Scope creep into a general OMSI wiki. | Medium; the hub becomes unmaintainable. | Scope test (section 2); 📚 facts only |
| R6 | One glossary editor is a bottleneck and a single point of error. | Medium. | One editor per domain file; reviewers per section 7.2 |
| R7 | Evidence tags are applied loosely. A ❓ claim gets a `[C]` because a count exists nearby. | Medium. | Section 7.1 item 4; reviewer check |

## 9. Where this strategy disagrees with the reports

The hub follows the reports in most places. These are the points where it does not, and why:

1. **04 says the code is ahead of the spec for the mesh base rule** ("fix the spec; the code's rule matches the data"). The data does not settle it yet. 97.4 % from the config folder and 4.3 % from `model\` add up to more than 100 %, so the two rules overlap, and the spec names two families (Studio Polygon Lite, MB C2 BVG) whose configs sit outside the `model\` folder. Changing either document before a per-family count is taken would repeat the error the spec has. OPTS-099 asks for that count first.
2. **02 calls `.prt`, `.hole` and `.dsc` "unverified" on an extension-literal grep.** A grep can miss a reader that builds the name from a stem, a list or a constant. The correct status is "no literal match; loader not traced". OPTS-102 asks for the trace.
3. **02 says one of two inventories is "stale"** (`.rdy` 5,590 vs 8,198; `.prt` 13,344 vs 16,071). Both are dated. The 2026-10-04 inventory and the 2026-11-27 census are both correct for their dates. The hub uses 01 as the reference census and states the date on every count. OPTS-107 covers the one real discrepancy inside 01 (`.bus` 1,492 against 1,497, and `.map` 18,307 against 18,309), which is probably a case-sensitive `find -name` against a case-insensitive census. That has to be checked, not assumed.
4. **03 defines `[M]` as "measured with repository tools"**, but the corpus uses `[M]` for Mutation Kit results. The hub follows the corpus (section 3.1).
5. **03 has five domains; the hub has four files.** Transit goes under maps and traffic (section 4.1). IDM and the kinematic and dynamic modes move from "engine and project" to "maps and traffic", because they describe AI traffic, not the engine.
6. **04 treats the `.dds` fallback as a deviation to fix** in the code. Whether OMSI's rule is the spec's narrow one is itself unverified (Q-R03); the fix is a behavioural test first (OPTS-100), not a code change.
7. **03 treats mesh space as resolved** (its Z-up and Left-handed rows cite T01 and T02). The result is only checkable if the T01 and T02 records can be found from the repository, and the spec headers say no mutation test has been run (section 3.1). OPTS-098 asks for that. Until then the mesh-space row is `[M]` with a citation a reader cannot yet follow.
8. **Report 01's extension census and 04's references are not in the same units.** The census counts files; the reference scan counts references per line. The hub never mixes them in one sentence.

## 10. Sequence

1. This pass: `strategy.md`, `README.md` (commit 1); twelve issues OPTS-097 to OPTS-108 (commit 2).
2. Owner review of this strategy and of the issue order. The owner assigns milestones and owners (the issues say "none yet").
3. OPTS-108 (validation) lands before any domain file is merged.
4. OPTS-097 and OPTS-098 land next: the public corrections and the evidence legend.
5. The four domain files, in the order of section 6.2.
6. Issues 099 to 107 run in parallel where their owners differ; each closes a Q-ID in section 8.2.
