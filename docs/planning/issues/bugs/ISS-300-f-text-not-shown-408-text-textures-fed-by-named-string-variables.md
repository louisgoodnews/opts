---
id: ISS-300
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
updated: 2026-12-31
---

# ISS-300: F-TEXT-NOT-SHOWN (408): text textures fed by named string variables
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
