---
id: OPTS-300
type: bug
title: "F-TEXT-NOT-SHOWN (408): text textures fed by named string variables"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0054
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-300: F-TEXT-NOT-SHOWN (408): text textures fed by named string variables
## Observed behaviour

Text textures fed by named string variables are not shown (finding F-TEXT-NOT-SHOWN, 408). Missing font bitmaps are asset defects.

## Expected behaviour

Text textures fed by named string variables are shown. Owner: E3 in M-0054 phase E.

## Done when

- [ ] Each affected object is checked, and its cause is recorded: missing font bitmap, asset defect or code.
- [ ] Code defects are fixed and covered by a test.
- [ ] Asset defects are recorded with the object names.

## Investigation note (2026-12-31, branch agent/iss300)

- Code path checked by reading (no code change yet): `.sco` `[texttexture_enh]` source name
  (`opts-omsi-scenery` `sco/texts.rs`) → `script_template` / `template_and_names`
  (`opts-world-load` `scenery_objects/template.rs`, `tile/finish.rs`) takes the `[stringvarnamelist]`
  names → `texture_overrides` (`tile/meshes/overrides.rs`) → `resolve_text` (`opts-bevy` `text_texture/files.rs`).
  The name list is passed through; the triage note that `tile.rs` passes no name list
  (`docs/src/meta/scenery-benchmark-triage-2026-10-12.md`) no longer matches the code.
- The "no string on this object instance" error is still reachable when the `.sco` has no
  `[stringvarnamelist]`, when the list file is not found (`load_script_files` warning), or when the
  name is not in the list. Which of these causes the 408 objects needs the installed game data.
- Not reproduced: no OMSI installation is available on the build machine, so the per-object cause
  (missing font bitmap, asset defect or code) is not recorded yet. Done-when item 1 is open.

## Decision brief (2026-12-31)

**Number of open questions: 2.**

### Q1. Which cause applies to each of the 408 objects: missing font bitmap, asset defect, or code?

- **A. Owner runs the benchmark on the installed game data and records the cause per object.** Benefit: exact; it is the only way to split the 408. Cost: one run with the install. Risk: none beyond the run time.
- **B. Static pre-check first, then A.** Read each `.sco` for a `[stringvarnamelist]` and for the named string variable, and count the objects that cannot have a name list. Benefit: narrows the run and finds asset defects without the game. Cost: a small script. Risk: the check reads files the game may load differently.
- **C. Change code now on the investigation note.** Benefit: none shown. Cost: code churn on an unknown cause. Risk: high; the note says the name-list path is in place, so a code change would be a guess.

**Evidence.**
- The investigation note in the ticket says the name list is passed through (`template_and_names`, `texture_overrides`, `resolve_text`), and the triage note in `docs/src/meta/scenery-benchmark-triage-2026-10-12.md` no longer matches the code. Those function paths were cited by the ticket; I did not re-read them (unverified).
- The finding is produced in `crates/opts-benchmark/src/scenery/diag.rs` and judged in `crates/opts-benchmark/src/scenery/verdict/rules.rs` (grep confirmed the reference).
- No OMSI install is available here, so no object was reproduced.

**Recommendation: B, then A for the residue.** Code fixes should wait for a per-object cause. If the owner defers, the ticket stays at backlog with 408 unexplained objects, and the phase E owner (E3 in M-0054) has nothing to act on.

### Q2. Should the fix for code defects (if any) land under this ticket or a new one?

- **A. Under this ticket** (the ticket's Done-when item 2 already asks for a test per code fix). Benefit: one record. Cost: the ticket grows if the causes differ.
- **B. One ticket per distinct cause**, opened after Q1. Benefit: clean closure. Cost: more tickets.

**Recommendation: A** until Q1 names more than one code cause; then split.

**Owner needs:** the game install and the benchmark run (Q1); a decision on the split only after the run.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Static check first, then a look at the rest; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Under this ticket until there is more than one code cause; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
