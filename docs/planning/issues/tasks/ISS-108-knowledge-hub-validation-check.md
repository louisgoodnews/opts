---
id: ISS-108
type: task
title: "Build the knowledge hub validation check and make the counts re-runnable"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [8c606a58]
labels: []
created: 2026-11-27
updated: 2026-12-25
---

# ISS-108: Build the knowledge hub validation check and make the counts re-runnable

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-108 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (process; gates the glossary phase) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in progress: validation check and tests on `master` (`8c606a58`, decision [0052](../../../decisions/0052-issue-status-and-adr-0016-corrections.md)); quoted-count and bar items partly done |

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
