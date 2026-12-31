---
id: ISS-285
type: task
title: "Settings registry: controls.rebind and gameplay.time_scale rows"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0063
epic: null
blocked_by: []
relates_to: [ISS-049]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-285: Settings registry: controls.rebind and gameplay.time_scale rows
## Description

The last "not available yet" rows of the settings registry. Audio (M-0027), view distance (M-0029) and keyboard bindings (M-0142) are real since 2026-10-20.

On 2026-12-31 the missing l10n keys for `set-bk-tempomat` and `set-bk-lane_assist` were added and `docs/src/reference/settings.md` was regenerated.

Open: `controls.rebind` (gamepad and wheel, M-0035; see ISS-049) and `gameplay.time_scale`.

## Done when

- [ ] The `controls.rebind` row is real, for gamepad and wheel bindings (M-0035; see ISS-049).
- [ ] The `gameplay.time_scale` row is real.
- [ ] `docs/src/reference/settings.md` is regenerated after the change, and the settings registry tests pass.
