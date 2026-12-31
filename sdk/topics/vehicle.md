# Topic: vehicle

Source facts: `docs/src/formats/text/vehicles/bus.md`, `model_cfg.md`, `sound_cfg.md`,
`passengercabin_cfg.md`; `docs/src/editor/content-vehicles.md`. Restated in plain words.

## Layout

- The bus file (`<Name>.bus`, plus an `.ovh` file for AI use), a `Model/` folder with one
  model config (`model*.cfg`) and its meshes in subfolders, and `Texture/`, `Script/`,
  `Sound/` folders.
- Mesh paths in the model config resolve from the config's folder, or from `model\`. Write
  paths relative to the config folder and check each one exists.
- The repaint folder (`[CTC]`) must exist. The default repaint must be defined by a `.cti` file.

## Units and frame

- Use SI units throughout: metres, tonnes for mass, and metres for the wheel diameter and
  the centre-of-gravity height.
- Vehicle frame: x to the right, y forward, z up. Convert a Blender Z-up scene to this frame
  in the exporter, and write the conversion into the job log.

## Box and materials

- `[boundingbox]` in a bus file takes 12 lines. The first values are width, length, height,
  then the offset x, y, z. These are full extents, not half-extents. Fit them to the body mesh.
- `[matl]` gives a texture and a 0-based slot index. `[matl_*]` modifiers apply until the next
  `[matl]`. Write one `[matl]` per material slot of each mesh.

## Animation blocks

- `[newanim]` blocks nest: the first declared block is the innermost one. Order the wheel
  spin, then suspension, then steering.
- The factor 57.2957… converts radians to degrees. Use it only where the reference says so.

## Parse rule

Parse-check every `.bus` file and every `model*.cfg` file with the importer before a file is
accepted.
