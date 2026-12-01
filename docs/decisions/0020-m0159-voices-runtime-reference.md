# 0020: Passenger greetings reference the user's own installed voice files at runtime

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research recommendation (option c, with option b as fallback) |
| **Scope** | M-0159 (passenger greetings and voices); the audio path in opts-audio |

## Context
Nothing plays voices today (passengers.md says voices are not played). The voice clips are OMSI assets in the installation (`hello_<n>` under the ticket pack's voice folders). ADR-0002 bars copying or distributing OMSI assets; it is not a legal opinion on reading them at runtime. The audio engine already plays installation files at runtime for vehicle and AI sounds.

## Options
a. Original recordings or synthesis made in the repository. Clean, but high cost and it would not match the OMSI feel.
b. A neutral tone or cue set made in the repository. Clean and cheap, but does not deliver voices.
c. Runtime reference to the user's own installation, nothing copied or shipped. Same path as the existing vehicle sounds.
d. Defer. GAP-16 stays open.

## Decision
Option c for the first slice (one greeting per ticket pack), with option b cues for tests and for installations without the pack. Clips are never copied into the repository or into a pull request. The choice of `hello_<n>` (Q-TP01) is stated as a modelling rule so the acceptance test has a defined input.

## Consequences
The licence terms of the installed voice files are not checked here; that is an open item to record before the first public build. The first slice must not ship any clip.
