# Topic: mesh (.o3d, binary)

Source facts: `docs/src/formats/binary/o3d.md` and `o3d-chunks.md`; `docs/src/editor/README.md`.
The SDK does not write `.o3d`. The export path writes glTF. This topic says what OPTS reads,
so that a converted mesh can be checked against it. It is in plain words, with no copied text.

## Structure

- A file starts with a two-byte magic and a version byte. Version 7 is the one to know: it has
  a flags byte and a 4-byte stamp. The plain stamp value marks an unprotected file.
- Chunks come in a fixed order: vertices, faces, materials, then optional matrix and bone
  chunks. Chunks have no length fields, so the reader walks them in order.
- Counts are 32-bit in version 3 and later. Indices are 16-bit unless the flags say otherwise.
- A vertex is 32 bytes: position, normal and texture coordinates. The frame is left-handed,
  Y up, with the texture origin at the top left. Labels disagree between pages (gap G1).
- Faces are counter-clockwise in mesh space, and back faces are culled. The import rule for
  winding is not settled (gap G2).
- A material is 44 bytes of floats plus a length-prefixed texture name. Floats 0 to 3 are
  diffuse RGBA, 4 to 6 specular, 7 to 9 emissive, 10 the power.

## Rules for any converter

- A protected (keyed) file has a stamp other than the plain value. Never decode or write such
  a file (gaps G8 and G9).
- The reader salvages damaged files and ignores trailing bytes. A validator must be stricter:
  exact end of file, every index below the vertex count, every material index below the
  material count (gaps G6 and G7).
- Bake all transforms into the vertices. Write no matrix chunk, because the matrix rule is
  undefined (gap G4).
- Do not author bone weights yet (gap G5).
