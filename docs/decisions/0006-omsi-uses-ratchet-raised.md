# 0006: The OMSI-use ratchet is raised for opts-bevy and opts-traffic

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | owner (chose "raise the recorded counts") |
| **Scope** | `docs/dev/omsi-uses-known.txt` |

## Context
The ratchet fails on integration as well as on the repair branch: opts-bevy has 136 uses of OMSI types against 130 recorded, and opts-traffic 15 against 14. The uses were already on integration; the repair added none.

## Options
1. Reduce the uses (about seven) first.
2. Raise the recorded counts with a dated reason. Chosen.
3. `--no-verify`. Rejected: forbidden.

## Decision
Option 2. Commit 63cd5bcf records 136 and 15, with a dated note in the file.

## Consequences
The ratchet's header says the numbers may only fall; the note beside the raised lines explains the exception. Reducing these uses is still the aim.
