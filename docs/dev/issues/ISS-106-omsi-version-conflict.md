# ISS-106: Settle the OMSI version scheme used by the hub

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-106 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (documentation; the OMSI 2 glossary entry cannot give a version until this is settled) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open, reported 2026-11-27; not started |

## Problem

Three version figures are in the install and the docs, and they may not use one scheme.

- `logfile.txt` at the install root: the header of each run says `Version: 2.3.004` (report 01, Install-level files; last run 2026-11-17).
- The release notes `Readme_Liesmich_2.00.0NN.txt`: patch builds 2.00.006 to 2.00.024 (report 01; nine files).
- `Change-Log_Patch_1.1_EN.txt`: the add-on was built for "OMSI version 2.1" (report 01).
- `docs/src/architecture/coordinates.md` line 14: the mesh-space mutation tests were run on "OMSI 2.3.004".

Report 01 Q-I01 asks which engine version is installed. The executable was not opened, as ADR-0002 requires. The version question is also one of the sources the hub must cite for its OMSI 2 entry.

## Goal

The hub states one version rule: which string names the build, and which build each spec observation came from.

## Next

1. Compare the release-note series (2.00.x) with the logfile header (2.3.004) using text evidence only. Decide whether they are the same scheme or two schemes. Record the reasoning in a new report, in our own words.
2. For each spec that gives a version, state in its header which build the observation came from (`[M]` results, census, or inventory).
3. Write the version rule that the OMSI 2 glossary entry will cite.
4. Do not read `Omsi.exe`, any other executable, or any version resource inside a binary. ADR-0002 §1 forbids it, and the reviewer checks this.

## Done when

- A new report records the scheme, with the text evidence that supports it.
- Q-I01 is closed with that evidence, or marked "not established: executable not inspected, by policy".
- Every spec header that cites a version names the observation source.
- The OMSI 2 glossary entry, when written, cites this report and does not quote a version the scheme does not support.
