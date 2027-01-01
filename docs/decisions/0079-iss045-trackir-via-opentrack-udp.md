# 0079: OPTS-045: head tracking is in scope, through an opentrack UDP receiver; no native TrackIR SDK in the first version

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-045](../planning/issues/gaps/OPTS-045-trackir-head-tracking.md); milestone [M-0166](../src/roadmap/phase-18/M-0166.md); the TrackIR row of the [parity matrix](../audit/omsi-parity-matrix-2026-11-18.md)

## Context
The owner put head tracking in scope on 2026-11-22 (M-0166, proposed). The question left open was the device route. The head-tracking code exists (`crates/opts-bevy/src/head_track/`), but its device is a no-op, so no pose arrives. The TrackIR SDK is Windows-only in practice, and its terms were not read. opentrack is a UDP source that runs on all three platforms. The memo of 2026-12-27 recommends option A.

## Options
- **A.** A UDP receiver for opentrack data. Works on Linux, Windows and macOS on the OPTS side; small cost. Risks: the opentrack licence and the packet layout are not yet checked.
- **B.** A native TrackIR SDK backend in addition. Windows only; SDK terms not read.
- **C.** Out of scope; one line in the matrix and the register.

## Decision
Option A. Head tracking is in scope. The first version has a UDP receiver fed by opentrack, behind the existing no-op device. No native TrackIR SDK backend in the first version.

## Consequences
- The TrackIR row of the parity matrix records "in scope (owner 2026-11-22, decision 0079): opentrack UDP receiver; no native SDK in the first version".
- The receiver is built inside M-0166. No code is written here.
- Before the receiver is built: the packet layout is confirmed from the opentrack source, and the opentrack licence files are read (the README says ISC; the files were not read). Both are open next steps.
- A native SDK backend is a new decision, with its own record, if the owner wants it.
- The device interface is designed together with the desk interface (OPTS-049, M-0168), as M-0166 already says.
