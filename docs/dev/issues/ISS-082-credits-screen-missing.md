# ISS-082: There is no Credits screen

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-082 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | Phase 4 checklist item "The Game Binary" (decided 2026-11-26 on the owner's deferral; no new milestone card) |
| **Status** | open, in scope (owner 2026-11-26); milestone to be assigned by the owner; not started; a Credits tab exists on the Help page (`c782b47b`), owner decides whether that is enough ([research note](../research/iss082-2026-12-24.md)) |

## Problem

The main menu, loading screens and in-game HUD exist. The checklist records that there is no
Credits screen. No milestone card covers it.

## Evidence

- `grep -rl "Credits" crates --include="*.rs"` returns no file (2026-11-26).
- `docs/src/roadmap/README.md`, Phase 4 "The Game Binary" item: "there is no Credits screen".

## Next

1. Decide with the owner whether it belongs to a milestone (for example the menu work in Phase 4 or
   a later phase).
2. Write the content from the project's own credits list; do not copy text from the game installation.

## Done when

- The owner has assigned it a milestone or closed it as out of scope.
- If built: the menu opens the screen and a test covers its navigation.

## Research (2026-12-24)

Desk research: [Credits screen](../research/iss082-2026-12-24.md). A Credits tab already exists on the Help page (commit `c782b47b`, on `master`); the owner must decide whether that suffices or a main-menu screen is wanted, and the build state is unverified.
