# Topic: interior

Source facts: `docs/src/formats/text/vehicles/model_cfg.md`, `passengercabin_cfg.md`; the
research report 202, section 1.3 and gaps G12 and G13. There is no interior format page yet.

## What an interior is

An interior has no format of its own. It is a subset of the vehicle files: cabin meshes
listed in the model config, plus seat, light and passenger-cabin lines.

## Rules an exporter must follow

- `[viewpoint]` is a bit mask: 1 means outside, 2 means inside, 4 means AI bus. A value of 3
  means both sides. Mark cabin meshes 2. Use 6 for AI-only cabins.
- `[interiorlight]` takes exactly 8 lines: a variable, a second value, then red, green and
  blue from 0 to 255, then x, y, z. The second value is named differently in two places;
  record which one you used (gap G12).
- `[illumination_interior]` takes four light indices. The value -1 means "not affected".
  Indices refer to the order of the interior light list in the model config.
- `[passpos]` and `[drivpos]` take x (metres, right positive), y (metres, forward positive),
  z (metres, contact point) and a rotation in degrees, where 0 points forward. Positions are
  relative to the vehicle origin; the scope of one question is open (gap G13).
- Do not emit `[matl_allcolor]`. It is used only by AI interiors at LOD and is not understood.

## Open points

- The viewpoint of a standing player inside a bus is unclear. Do not rely on viewpoint for
  character-only cabins.
