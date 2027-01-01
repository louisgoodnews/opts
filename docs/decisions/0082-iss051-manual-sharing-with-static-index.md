# 0082: OPTS-051: the first version of community sharing is manual files plus a static index; nothing is hosted

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-051](../planning/issues/tasks/OPTS-051-community-content-sharing.md); [Phase 6](../src/roadmap/phase-6/README.md) (modding ecosystem), its M-0031 (modding architecture and packaging)

## Context
The vision says modders publish vehicles, maps and scenarios ([vision](../src/vision.md)). Phase 6 is planned, not started. The research compared four first-version options on cost, account, licence, moderation, integrity and offline use. No Steam Workshop for OMSI 2 was confirmed (medium-low confidence). A hosted channel adds an external service, which the ticket says needs its own owner decision.

## Options
- **A.** Manual file sharing only; no account, no service.
- **B.** A static git index that lists packages (name, version, hash and a link the author gives). No asset is hosted. Low cost; ADR-0002 risk of repackaged OMSI assets is handled by not hosting any.
- **C.** mod.io or the Workshop. External service, account, moderation. Not decided here: it needs a separate owner decision.

## Decision
Option B for the first version: people share packages by hand, and a static index in git lists them with their hashes. The repository hosts no OMSI-derived asset. mod.io and the Steam Workshop are deferred; they need the owner's decision as the ticket says.

## Consequences
- The sharing section for M-0031 is written when Phase 6 starts. M-0031's page is not under `docs/src/roadmap/phase-6/` in this repository, so the section cannot be added in this change; this is an open step.
- The Workshop question stays open until a source for OMSI 2's Workshop support is verified (the store page and SteamDB were not reached).
- The owner decision on any hosting, and the mitigation of repackaged OMSI assets under ADR-0002, stay open.
