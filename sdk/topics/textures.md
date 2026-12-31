# Topic: textures

Source facts: `docs/src/formats/textures.md`, research report 202 section 4 and gap G11.
Restated in plain words.

## Lookup

- A mesh's texture is found in the pack's `texture/` folder first, then in the global
  texture folder.
- The runtime fallback is `.bmp` to `.dds`, and nothing else is verified.

## What to export

- Export `.dds` and keep sizes at powers of two until the open texture questions are settled
  (Q-TX04 mip chains and non-power-of-two sizes; Q-TX05 sRGB or linear; Q-TX07 the UV origin,
  tested only for `.bmp`).
- Use ASCII file names. Keep one texture per material where possible.
- Do not ship OMSI texture files with the SDK (ADR-0002).

## Checks

- A texture that fails to open is an error, not a warning.
- Record the size and format of each texture in the job log, so a result can be reproduced.
