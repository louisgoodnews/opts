# Editing and Creating Assets

| Metadata | Value |
| :--- | :--- |
| **Status** | 📝 Specification |
| **Formats** | [`.o3d`](../formats/binary/o3d.md) / [`.x`](../formats/binary/x.md), [textures](../formats/textures.md), [`.sli`](../formats/text/sli.md), [`.sco`](../formats/text/sco.md), [scripts](../architecture/script-vm.md), [fonts](../formats/text/fonts.md) |
| **Phase** | E3 |

> **Native layout ([ADR-0059](../adr/0059-native-formats-read-only-omsi.md), [ADR-0060](../adr/0060-editor-implementation-decisions.md)).** OPTS never writes an OMSI mesh, texture, sound, profile or script file. The OMSI formats in the table above are **import sources**. The native formats for meshes, textures and sound are ❓ open: the owner has not decided them. PNG textures decoded from installed textures, kept in the user's own project only, are proposed (strategy [§7](implementation-strategy.md#7-open-questions-not-yet-answered) item 3); WAV is proposed for sound (item 4). Where this page names one of them it is marked ❓ and does not decide it.

## 1. Meshes

**Reading.** Plain `.o3d` (and `.x`) meshes are imported through the importer's readers. Scrambled meshes are imported *read-only* ([README §6](README.md#6-protected-content-and-clean-room-rules)): the viewport shows OPTS's reconstruction, the inspector marks it *protected*, every edit tool refuses it with the reason.

**Writing.** OPTS writes its own native mesh format and never an OMSI `.o3d` (ADR-0059). The native layout is ❓ open; it is decided with the asset pipeline, not on this page. Whatever the layout, a native mesh stores vertices (position, normal, UV), faces, material slots and bone weights exactly as imported, with no matrix applied ([Addendum 4](../formats/binary/o3d.md)), and carries a schema version. The OMSI chunks (`0x17` vertices, `0x49` faces, `0x26` materials, `0x79` matrix, `0x54` bone weights) are the import source, documented in [`o3d.md`](../formats/binary/o3d.md). The native writer is validated by the round-trip rule R3 and the import equivalence R4 of [files and fidelity §5](files-and-fidelity.md#5-round-trip-guarantee-and-how-it-is-tested).

**Import.** glTF 2.0 and OBJ (+MTL) become native meshes. Y-up right-handed input is converted to the frame the game loader uses (x lateral, y up, z forward, left-handed, with the winding reversed; the native frame is ❓ open with the layout), units metres, materials → native material slots (base colour texture → texture reference; alpha mode → alpha mode), multiple meshes → material slots (the game draws one mesh per material slot), smoothing normals optional (OMSI meshes store vertex normals; hard edges need duplicated vertices — the importer splits by angle). Skinned glTF is mapped onto the 13-bone character rig (bone-name table, weights normalised to four influences).

**Checks while importing:** triangle count and vertex budget (per object class), degenerate and flipped triangles, non-manifold edges for collision meshes, texture coordinates outside `0…1` flagged as tiling, units (a 2 m door that measures 2,000 is flagged), pivot at the object's ground contact.

**Mesh tools** (kept small on purpose): move/rotate/scale the whole mesh, recentre pivot, merge/split by material, flip normals/winding, recompute normals, LOD generation by edge collapse (automatic, user reviews), collision mesh from convex decomposition, bounding box fit (writes the bounding box of the native object or vehicle — full extents for vehicles, see [Addendum 9](../formats/binary/o3d.md)). Sculpting and UV unwrapping are external.

## 2. Textures and materials

* **Formats.** `.dds` (DXT1/3/5 and uncompressed), `.tga`, `.bmp`, `.png` and `.jpg` are import sources. The native texture format is ❓ open (item 3). The export rules for OMSI texture files (mip maps, BC1 and BC3 choice, the 24-bit TGA descriptor quirk) are removed: OPTS does not write OMSI texture files. The editor warns about textures larger than 4096 pixels in any native format.
* **Alpha is not transparency by default.** OMSI uses a texture's alpha only where the material asks for it (`[matl_alpha]`, `[matl_transmap]`); paint textures carry other data there ([Addendum 9](../formats/binary/o3d.md)). The material inspector therefore shows alpha mode (*opaque / cutout / blend*) and whether the texture's alpha is used, with a preview of both.
* **Texture properties** `<texture>.<ext>.cfg` (surface type for sound/physics, [texture-cfg](../formats/text/texture-cfg.md)) are edited as a dropdown plus raw fields and stored in the native texture record.
* **Repaint templates.** For vehicles, the editor ships a *Repaint* panel: the template bitmaps of a `.rpc` set (Basic, Alpha, Mask, Add, Multiply, [repaints](../formats/text/repaints.md)), a layered preview and an export of the final texture; registered liveries become native repaint entries (the `.cti` is an import source; the native repaint form is ❓ open, see [vehicles](content-vehicles.md#5-repaints)).
* **Material slots** per mesh: texture, envmap (`[matl_envmap]` + strength), bump map (`[matl_bumpmap]` + strength), light map and night map (`[matl_lightmap]`, `[matl_nightmap]` with the switching variable), transmap, free textures, noZ flags, alpha scale variable. A preview ball shows day/night.

## 3. Spline profiles (`.sli`)

A **Profile** panel edits the cross-section. The import source is [`.sli`](../formats/text/sli.md); native profiles are TOML documents with the same typed fields:

* **Graphical profiles** (`[profile]` + `[profilepnt]`): points (x lateral, z height, u texture coordinate, v gradient per metre) on a 2D canvas with snapping and mirror editing, texture index per profile, ribbon preview with tiling; winding direction (left to right) checked — a ribbon laid right to left is a bottom face ([winding rules](../meta/bugs/f17228d9-3bc0-4830-8f25-3bc9465f63d2_2026-10-10_16-44-31-spline-winding.md)).
* **Height profile** (`[heightprofile]`): strips that carve the terrain — shown as the terrain section under the profile; *terrain may not cover the road* is verified against the carve algorithm.
* **Paths** (`[path]`, `[path_2]`): lanes for road vehicles (0), pedestrians (1), rail (2), aircraft (3) with offset, height, width, direction; drawn on the canvas with arrows; the preview spawns a test vehicle/pedestrian on the lane.
* **Textures** list, `[onlyeditor]` helper profiles (invisible path-only splines), rail extras, terrain holes, `[patchwork_chain]`.
* **From scratch** the panel offers templates (two-lane road with sidewalks, tram track, footpath, fence, embankment) that are starting points, not stored defaults.

## 4. Scenery objects (`.sco`)

The **Object wizard** creates a native scenery object from a mesh and a purpose. Every page fills typed fields that correspond to the documented keyword groups of the import source ([`.sco` structure](../formats/text/sco.md)); the keywords in the table name those sources:

| Page | Fields (import keywords) |
| :--- | :--- |
| Identity | `[groups]` (editor tree), `[friendlyname]`, `[complexity]` |
| Behaviour | `[fixed]`, `[absheight]`, `[surface]`, `[nocollision]`, `[noshadow]`, `[NightMapMode]`, `[LightMapMapping]`, `[rendertype]`, `[onlyeditor]`, `[joinable]` |
| Geometry | `[mesh]` groups with their `[matl*]`, `[visible]`, `[shadow]`, LOD |
| Collision | `[boundingbox]` (with the unreliable-extents note: scenery boxes mix half and full extents between authors; the editor writes the convention the specification fixes and validates it against the mesh), `[collision_mesh]`, `[cog]` |
| Lights and effects | `[light_enh*]`, `[maplight]`, `[smoke]`, `[particle_emitter]` — previewed in the viewport |
| Animation and scripts | `[newanim]` (origin, rotation, translation by variable), `[script]`, `[varnamelist]`, `[constfile]`, `[sound]`, `[mouseevent]` |
| Traffic | `[traffic_lights_group]`, `[traffic_light]` + `[phase]`, `[use_traffic_light]`, `[path]` lanes, `[splinehelper]` arms |
| Strings | `[stringvarnamelist]`, text textures (`[useTextTexture]`, `[texttexture]`, fonts) |
| Trees and signs | `[tree]` billboards (textures, size ranges), sign templates with text textures |

Generators: **Junction** (arm angles/profiles → plate + paths + helpers), **Crossing**, **Bus stop** (shelter, pole, sign with string variables), **Parking row** (`car_park` markers), **Fence/wall** (spline profile + posts as attachments).

## 5. Scripts (`.osc`, variable lists, constants)

Installed `.osc` scripts stay hash-only in the installation ([ADR-0059](../adr/0059-native-formats-read-only-omsi.md)). Script text is stored only in the user's own project, under the clean-room rule of CLAUDE.md §8. The native script document format is ❓ open.

* The script editor is a text editor with the VM's **compiler diagnostics** inline (`opts_sim::script`: every one of the 6,062 corpus scripts compiles), symbol lookup (`{trigger:…}`, `{var}`, macros, `constfile` names), find-all-references, go to definition across the script set, and a *variable inspector* that runs the script on a stub vehicle/object ([Variables panel](workspace-ui.md#2-panels)).
* Variable lists (`varnamelist`) are edited as a table with usage counts (which scripts/meshes/animations read or write each name) so unused or undefined variables are visible.
* Stack-underflow-style problems that the VM reports at run time (`macro:*_frame`) are reproduced as diagnostics when the script is run in the preview; they point to the macro and operation.

## 6. Fonts, sounds, ticket packs

* **Bitmap fonts** (`.oft`: `[newfont]`, `[char]`): a generator rasterises a TrueType font to the two bitmaps (colour and alpha) and stores the character metrics natively; manual per-character adjustment; preview with the text-texture renderer used by the game.
* **Sounds** (`sound.cfg` of vehicles and objects, `.wav`): the cfg editor lists sound slots with their trigger variables and previews playback (once audio exists, [M-0027](../roadmap/phase-4/M-0027.md)); WAV import checks sample rate/channels. The native sound format is ❓ open: WAV is proposed and not decided (item 4).
* **Ticket packs** (`TicketPacks/<pack>/…`, [ticketpacks](../formats/text/ticketpacks.md)): ticket meshes, native ticket tables (import source: the `.otp` `[ticket_2]` price, ages and day tickets) and voice folders — table editors with validation of prices against the map's money system.
