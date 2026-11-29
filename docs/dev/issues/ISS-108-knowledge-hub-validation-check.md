# ISS-108: Build the knowledge hub validation check and make the counts re-runnable

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-108 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (process; gates the glossary phase) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open, reported 2026-11-27; not started |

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
