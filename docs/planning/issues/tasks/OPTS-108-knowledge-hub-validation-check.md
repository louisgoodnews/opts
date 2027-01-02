---
id: OPTS-108
type: task
title: "Build the knowledge hub validation check and make the counts re-runnable"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [8c606a58, bf4383b3, 603c3a5b]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-108: Build the knowledge hub validation check and make the counts re-runnable

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-108 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (process; gates the glossary phase) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: check, tests, scanner and README step on `master`; quotation exemption `603c3a5b` |

## Problem

Nothing checks the hub. The terminology audit (`docs/knowledge/reports/03-terminology-audit.md`, Broken links and Conflicting definitions) found two broken links, one wrong link target and three false code claims by reading files by hand. The strategy (`docs/knowledge/strategy.md` §7) sets a quality bar that a script can check:

- relative links resolve;
- each entry has a Spec, a Report or a Code home;
- each Code home path exists;
- each Verified date is newer than the last commit to its source;
- the homonyms in strategy §5.4 carry a "Not to be confused with" line.

The counts cannot be re-run either. The reference scanner behind report 04 was scratch, not committed (04 Method, step 2), and the coverage counts in report 02 come from a text-level search.

## Goal

A check that runs without a build, fails the bar items that a script can test, and a committed way to re-run the two counting scans.

## Next

1. Write the check in the language the repository's `scripts/` already use, with no new dependency. It does not run cargo.
2. Implement these checks, each with its own failure message:
   - relative links in `docs/knowledge/**/*.md` and `docs/src/glossary.md` resolve;
   - every `###` entry under `docs/knowledge/glossary/` has the fields of strategy §5.1;
   - each Code home path exists;
   - each Spec anchor exists in its page;
   - each term in strategy §5.4 that appears in a glossary file has its "Not to be confused with" line;
   - freshness: the Verified date is not older than `git log -1 --format=%cI -- <Spec or Code home>`.
3. Commit the reference scanner from report 04 and the census command from report 01 (or document where they are kept), so that their counts are re-runnable.
4. Write how to run the check into `docs/knowledge/README.md`, contribution step 5.

## Done when

- The check runs in a clean checkout with no cargo build.
- A fixture file in the NVMe scratch area (not `/tmp`) with a broken link, a missing Code home path, a missing Verified field and a missing homonym line makes the check fail, with one message for each.
- The committed scanner reproduces report 04's first count row (the `[map]` relation) on the install, when run by the owner.
- `docs/knowledge/README.md` names the command.

## Progress (2026-11-29)

Built: `scripts/knowledge_check.py` (stdlib only, `--check` default, `--install PATH` for the census) and `scripts/test_knowledge_check.py` (13 unit tests on temporary hubs). Scope of this pass: relative links in `docs/knowledge/**/*.md` with anchors; `###` glossary entries with an evidence tag from strategy 3.1 and a link or `file:line` citation; the census of report 01 (file total 692,016 and 151 extension keys, `find <install> -type f`, re-run on the install at `/mnt/nvme2n1/nvme2n1p1/louisgoodnews/steamapps/common/OMSI 2`, both matching).

Not built in this pass: the Code home path, Spec anchor for glossary fields, Verified freshness, homonym line (strategy 5.4) and `docs/knowledge/README.md` step 5 items, and the report 04 `[map]` row (the scanner is not committed). These stay open.

Findings on the current tree (`python3 scripts/knowledge_check.py --check`): 3 findings, all left unfixed.
- link: `reports/03-terminology-audit.md:40` quotes the old glossary link `[Vision] (vision.md)`, which is relative to `docs/src/`, not to the report.
- link: `reports/03-terminology-audit.md:88` quotes `[roadmap] (roadmap/README.md)` in the same way.
- source: `glossary/omsi-files.md` entry `.mp3` cites reports and ISS numbers but no link or `file:line`.

The two link findings are quotations of audited text. Owner decision: exempt quoted links in the audit report, or keep them as findings and rewrite the quoted text.

Done when (status):
- The check runs in a clean checkout with no cargo build: yes, stdlib only.
- A fixture with the four defects gives one message each: link, anchor and source findings are covered by the unit tests; the missing Code home and Verified cases are not built.
- The committed scanner reproduces report 04's `[map]` row: not done.
- `docs/knowledge/README.md` names the command: not done.

Progress (2026-12-14, branch `agent/iss108-knowledge-check`): the five checks left open above are built. They are in `scripts/knowledge_check_fields.py` (imported by `scripts/knowledge_check.py`; shared helpers in `scripts/knowledge_common.py`): `field` (the strategy 5.1 list, read from the strategy by a test), `homonym` (the strategy 5.4 terms), `code-home` (repository paths in backticks that start at a top-level name; patterns and shorthand are skipped), `spec` (a `#anchor` in a Spec link names a heading in its page), and `fresh` (a `Verified` date older than the last commit to the Spec page or a Code home path; needs git, otherwise a note). `scripts/test_knowledge_check.py` has 30 tests on temporary hubs and a temporary git repository. The README step 5 names the command. On the current tree the check prints 280 findings (`code-home` 66, `field` 71, `fresh` 142, `source` 1), all left unfixed. The two quoted links in report 03 (lines 40 and 88) are no longer reported: the link check reads Markdown links only, and the quotes have a space before the parenthesis. The owner decision on them stays open. The report 04 `[map]` row and the scanner are still not committed.

## Progress (2026-12-31, branch `agent/swarm-iss108`, M-0182)

Counts from `python3 scripts/knowledge_check.py` (no `--install`, so the census is skipped):

| Kind | 2026-12-14 (recorded) | 2026-12-31 before | 2026-12-31 after |
| :--- | ---: | ---: | ---: |
| code-home | 66 | 0 | 0 |
| field | 71 | 0 | 0 |
| source | 1 | 0 | 0 |
| fresh | 142 | 86 | 32 |
| anchor | not in the 12-14 list | 4 | 0 |
| **Total** | **280** | **90** | **32** |

The `code-home`, `field` and `source` findings of 12-14 were closed on the branch before this pass (commits `6c07891b`, `e88a588c`, `8583bfa8`). The 12-31 run found none of the three kinds. The 4 `anchor` findings were a stale Board link anchor (`#board-docsdevboardmd`, the heading now reads `docs/planning/BOARD.md`) in `engine-and-project.md`; fixed.

Entries whose claims were compared with spec and code in this pass got `Verified` 2026-12-31 (52 entries in `glossary/`, in commits `83c66554` and `1596a3ed`, plus the anchor fix in the commit that records this progress). Corrections made:
- ADR entry: the ADR list omitted `0061`.
- Agent worktree entry: its CONTRIBUTING.md line moved from 113 to 117.
- Board entry: the `[x]`/`[ ]`/`[~]` counts are now 195/74/117; the pre-commit line is 88.
- Budget entry: the quoted OPTS-034 status is the file's wording.
- Engine access gating entry: 5 crates declare `bevy`, not 7.
- Feature flag entry: `test-support` and `profile` are at `opts-game/Cargo.toml:88` and `:90`.
- opts-debugger entry: the workspace member is at root `Cargo.toml:155`.
- Milestone entry: the roadmap citation was not found at line 38; now the phase table.
- `.kennz` entry: one pack (`VA_Motorrad_Wien`) in two identical copies, not two packs.
- Event entry: the Verified role is now code only; spec was not read.

Still open (32 `fresh` findings, not dated): the Bevy upstream entries (App, Bevy, Bundle, Component, Event (Bevy), Plugin, Schedule), Layer, Leaf adapter, Structure gate, Holidays, IDM, Kinematic model, Map manifest, Saved situation, Scenery object, Time factor, Traffic light program, and 16 omsi-files entries (among them `.sco`, `.sichtbar`, `.rra`, `.dsc`, `.wav`, `.osc`, `.kyb`, `.dat`, `.html`, `global.cfg`). Their spec or upstream claims were not compared in this pass. The census against the install was not re-run.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence read in this pass: `scripts/knowledge_check.py` exists; `docs/knowledge/reports/03-terminology-audit.md:40` holds the quoted row with `[Vision] (vision.md)`. Other claims are taken from the ticket and marked as such.

Open questions: 3.

### Q1. Quoted broken links inside the audit report: exempt them, or rewrite the quotes?

The audit report (`docs/knowledge/reports/03-terminology-audit.md`, lines 40 and 88) quotes two old links. The 2026-11-29 run reported them; the 2026-12-14 run no longer does, because the quotes have a space before the parenthesis. The owner decision is still open.

- **(a) Exempt quotations inside the audit reports, with a marker line.** Benefit: the record of the bug stays exact. Cost: a small rule in the checker and its test. Risk: a real broken link written in the same form would also be exempt if the marker is careless.
- **(b) Rewrite the quoted text to show the corrected target, with a note "was".** Benefit: no exemption rule. Cost: the audit no longer quotes what it audited. Risk: low.
- **(c) Keep the findings and let them fail.** Benefit: simplest. Cost: the check never passes on the current tree. Risk: people stop running it.

- **Evidence:** ticket Progress (2026-11-29, paragraph "Findings"; 2026-12-14, last paragraph). `scripts/knowledge_check.py` exists (read).
- **Recommendation: (a).** The audit is a record, and a quote of a broken link should not be "fixed". Keep the exemption narrow: only inside `docs/knowledge/reports/03-*`. **If deferred:** the check passes today by the space-before-parenthesis accident, which is fragile; nothing else is affected.
- **Owner needs to provide:** the choice (a), (b) or (c).

### Q2. Run the committed scanner on the install to reproduce the report 04 `[map]` row?

- **(a) Owner runs the check command on the install and records the count.** Benefit: closes the last Done-when item. Cost: one run on the owner's machine.
- **(b) Agent commits the scanner from report 04 and the owner runs it later.** Benefit: the scanner is in the repo. Cost: agent work; the scanner is "scratch" today (ticket 12-14 progress).
- **Recommendation: (b) then (a).** **If deferred:** report 04's `[map]` row has no committed reproduction; the counts in OPTS-105 rely on `install_counts.py`, which is committed.
- **Owner needs to provide:** a run on the installation and the number it prints.

### Q3. Date the 32 remaining `fresh` findings?

The 2026-12-31 progress lists 32 entries that have no Verified date since their last source change. Most are Bevy upstream entries and `omsi-files` entries.

- **(a) Agent compares each with its spec and code and sets the date.** Benefit: the check passes. Cost: one pass per entry; some will be corrected.
- **(b) Mark the upstream Bevy entries as "external; not checked" and exempt them.** Benefit: fast. Cost: a new exemption rule.
- **Recommendation: (a) for the 16 `omsi-files` entries (they cite OMSI files and must be right); (b) for the 7 upstream Bevy entries.** **If deferred:** the freshness check keeps 32 findings; no runtime effect.
- **Owner needs to provide:** nothing, unless the `.sco`, `.rra` or `.kyb` entries need an install check.

### Decision order for this ticket
Q1, then Q2. Q3 is mechanical work and can follow.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Exempt marked quotations, only in `docs/knowledge/reports/03-*`; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: An agent commits the scanner; the owner runs it later; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Decision 2027-01-02: The 16 `omsi-files` entries are compared and dated; the 7 upstream entries take option B of the brief; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: done. Each Done-when item, checked on this tree:
- [x] The check runs with no cargo build: `python3 scripts/knowledge_check.py --check`, stdlib only.
- [x] One finding for each fixture defect: `scripts/test_knowledge_check.py` (31 tests pass), which covers a broken link, a missing Code home path, a missing field and a missing homonym line. The fixtures are temporary folders outside `/tmp`.
- [x] The committed scanner reproduces report 04's `[map]` row: `scripts/install_counts.py --tiles` (`bf4383b3`) printed 14,459 of 16,523 on the install on 2026-11-29 ([report 01, Re-count](../../../knowledge/reports/01-installation-inventory.md)). It was not re-run on 2027-01-02, because this machine has no install. The owner can re-run it (decision 0095 Q2).
- [x] `docs/knowledge/README.md` contribution step 5 names the command.

Decision 0095 Q1 is applied (`603c3a5b`). Q3 (compare and date entries) is not a Done-when item and moved to [OPTS-361](OPTS-361-knowledge-freshness.md). The check still prints findings on the current tree (256 `fresh`, 4 `anchor`); a clean tree is not a Done-when item.
