# 0029: The greeting clip is the lowest hello of the first voice folder, a cue otherwise

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator (rule for the first slice of M-0159; OMSI's own rule is still open, Q-TP01) |
| **Scope** | M-0159; `crates/opts-game/src/passengers/greeting/pick.rs` |

## Context
Decision [0020](0020-m0159-voices-runtime-reference.md) plays one greeting per boarding from the user's installed voice files. The ticket pack gives the voice folder (`[voicepath]`); each voice id has its own folder with `hello_<n>` files. How OMSI chooses `<n>` and the voice id is not known (Q-TP01 in [ticketpacks.md](../src/formats/text/ticketpacks.md)). 27 packs have no `[voicepath]` (Q-TP02). The acceptance test needs a defined input.

## Decision
OPTS's rule, stated as OPTS's and not as OMSI's:

1. The voice folders under the pack's `[voicepath]` are taken in name order (`F1` before `M1`).
2. The first folder with a `hello_<n>.wav` file gives the greeting: the file with the lowest `<n>`. The `hallo_` spelling is not used.
3. The same clip is used for every boarding of that pack (no random or age-based choice in the first slice).
4. A pack without `[voicepath]`, a voice folder that is missing or has no `hello_` file, or a missing installation gives the **cue**: a 0.2 s, 660 Hz tone made in the repository (`PcmClip::tone`). No clip is ever copied into the repository.

## Consequences
- The greeting a user hears is the lowest `hello_` of the first voice id in name order. It may not match what OMSI plays; that is expected until Q-TP01 is answered.
- Replacing this rule is a change to `pick.rs` and to the acceptance test in `crates/opts-game/tests/passenger_greeting.rs`; record the new rule here.
- The licence terms of the installed voice files are not checked here (decision 0020).
