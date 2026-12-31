# Topic: scenery object

Source facts: `docs/src/formats/text/sco.md` (keyword reference, sections on mesh, matl and
collision). The facts below are restated in plain words, with no copied text.

## Layout

- A scenery object is a folder with a keyword file (`.sco`), a `model/` folder for meshes
  and a `texture/` folder for textures. Meshes resolve against `model/`. Textures resolve in
  `texture/` first, then in the global texture folder.
- The file is ASCII. Write it with flush-left keywords, one per line, in square brackets.
  A keyword that is indented, or follows an apostrophe, is a comment.

## Keywords an exporter must write

- `[friendlyname]` is required. Always write `[groups]` too: a count, then the names.
- One `[mesh]` block per mesh. Modifiers such as `[matl]` and `[visible]` apply to the most
  recent `[mesh]`, so write them directly after it.
- Each keyword has a fixed number of value lines. `[boundingbox]` takes 6 lines. `[path]`
  takes 12. `[matl]` takes 2. Match the count exactly.
- `[collision_mesh]` is the canonical collision keyword; `[nocollision]` removes it.
- `[boundingbox]` is written as half-extents for scenery (see the conflict note in
  `docs/src/formats/text/sco.md` and in the research report 202, gap G3).

## Parse rule

Every warning from the reader counts as a failed export. A round trip through the reader
must pass before the object is accepted.

## Clean-room note

Keyword facts come from the OPTS format pages. Do not paste example object files, tutorial
text or any text from an OMSI installation.
