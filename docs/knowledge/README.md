# OPTS Knowledge Hub

The knowledge hub is the project's vocabulary and research base for OMSI 2 files, transit terms and the engine's own concepts. It replaces the single glossary at [`docs/src/glossary.md`](../src/glossary.md) with domain glossaries that cite their sources, and it keeps the research behind them.

Who it is for: OMSI modders who need to know what a file and its keys mean, OPTS developers who need the code home and status of a concept, and readers of transit simulation who need correct transit terms.

Every definition cites a spec page, a research report or a code location. Claims that are not verified are marked and name the question that would settle them. The rules are in the [strategy](strategy.md).

## Table of contents

| Part | Status | Link |
| :--- | :--- | :--- |
| **Strategy**: purpose, scope, source policy, entry format, priorities, maintenance, open questions | 🟡 Draft v1, for owner review | [strategy.md](strategy.md) |
| **Glossary: Engine and project** (coordinate frames, crates, evidence tags, IDs, status markers) | 🟡 Draft, first pass merged | [`glossary/engine-and-project.md`](glossary/engine-and-project.md) |
| **Glossary: Maps and traffic** (tiles, paths, lanes, AI traffic, timetables and transit) | 🟡 Draft, first pass merged | [`glossary/maps-and-traffic.md`](glossary/maps-and-traffic.md) |
| **Glossary: Vehicles and scripts** (vehicle files, script constructs, repaints, sound, passengers) | 🟡 Draft, first pass merged | [`glossary/vehicles-and-scripts.md`](glossary/vehicles-and-scripts.md) |
| **Glossary: OMSI files** (file types, keys and structure words) | 🟡 Draft, first pass merged | [`glossary/omsi-files.md`](glossary/omsi-files.md) |
| Report 01: installation inventory (692,016 files, census of 151 extension keys) | 🟡 Draft, read-only observation | [reports/01-installation-inventory.md](reports/01-installation-inventory.md) |
| Report 02: format coverage (spec status against code, uncovered file types) | 🟡 Research, read-only | [reports/02-format-coverage.md](reports/02-format-coverage.md) |
| Report 03: terminology and docs audit (errors in the current glossary, conflicting terms) | 🟡 Draft, research only | [reports/03-terminology-audit.md](reports/03-terminology-audit.md) |
| Report 04: file reference graph (which file names which, and how many resolve) | 🟡 Draft, one scan | [reports/04-reference-graph.md](reports/04-reference-graph.md) |
| Report 05: base folder of `[mesh]` in vehicle configs | 🟡 Draft, one scan | [reports/05-mesh-base.md](reports/05-mesh-base.md) |
| Report 07: dangling bump-map and scenery texture references | 🟡 Draft, one scan | [reports/07-texture-dangling.md](reports/07-texture-dangling.md) |
| Report 08: readers of `.prt`, `.hole`, `.dsc` and `.mp3` | 🟡 Draft, code trace | [reports/08-reader-trace.md](reports/08-reader-trace.md) |
| Report 09: install count reconciliation (report 02 mismatch 9) | Closed from committed documents | [reports/09-install-count-reconciliation.md](reports/09-install-count-reconciliation.md) |
| Current glossary (to be corrected and redirected to this hub; OPTS-097) | 🟡 Legacy, contains known errors | [../src/glossary.md](../src/glossary.md) |

Status words: **complete** means reviewed and merged with every entry cited; **draft** means written but not yet reviewed or with open questions; **not started** means the file does not exist yet. The glossary files are linked once they exist.

## Reading an entry

Each term has a block with these fields: Kind, Domain, Definition, Spec, Report, Code home, Evidence, Status, Open, Aliases, Not to be confused with, Verified and Related. The full template and the meaning of each field are in [strategy section 5](strategy.md#5-entry-format).

The evidence tags are:

| Tag | Meaning |
| :---: | :--- |
| [C] | counted over the whole install or repository |
| [S] | statistics over a sample |
| [H] | seen in individual files |
| [K] | what the OPTS code does (file and line) |
| [M] | result of a Mutation Kit test (with its test ID) |
| [R] | item from the 2026-10-13 field report |
| 📚 | community wiki fact, restated |
| 🌐 | external public literature |
| ❓ | unverified; names its open question |

## How to contribute

1. Read the [strategy](strategy.md), section 3 (source policy) and section 5 (entry format), before writing anything.
2. Check the term first: search the glossary files and the spec pages; if it exists, extend it rather than adding a second entry.
3. Cite a source for every claim, using the template in strategy section 5. Mark anything unverified with ❓ and its question ID.
4. Do not quote OMSI scripts, text or assets, and do not open OMSI executables (ADR-0002). File names and key names are fine.
5. Run `python3 scripts/knowledge_check.py --check` (stdlib only, no build) and fix every finding before you open a pull request against `master` with the entry's `Verified` date. The check covers relative links and anchors, the source tag and citation of each entry, the strategy 5.1 fields, the strategy 5.4 "Not to be confused with" lines, that each Code home path and Spec anchor exists, and that no `Verified` date is older than the last commit to its Spec page or Code home path (this last check needs git; without it the check prints a note). Add `--install PATH` to re-run the report 01 census on an OMSI install (read-only).
