# Files, Writers and Fidelity

| Metadata | Value |
| :--- | :--- |
| **Status** | 📝 Specification (revised 2026-12-09 for [ADR-0059](../adr/0059-native-formats-read-only-omsi.md)) |
| **Goal** | The editor writes OPTS-native files that change nothing it was not asked to change. OMSI files are read and imported; the editor never writes an OMSI-format file. |

## 1. Encodings and text conventions

OMSI files are read with the rules below. OPTS-native files use one encoding throughout.

| Aspect | OMSI files (read and imported) | OPTS-native files (written) |
| :--- | :--- | :--- |
| Character set | Detected on import: BOM, then strict UTF-8, then CP1252. UTF-16 LE with BOM occurs (`global.cfg`, `.map`, `.dsc`). | **UTF-8**, always. |
| Line endings | CRLF or LF, detected | **LF**. |
| Keywords and parameters | Read case-insensitively, as the readers do; the spelling found is recorded in the import record. | Native schema names; no OMSI keyword spellings are written. |
| Numbers | Decimal point, sometimes a comma in hand-edited files; read tolerant. | Shortest round-trip decimal, no exponent for common ranges. |
| Paths | Backslashes, relative to the OMSI root or the file, case-insensitive. | Forward slashes, relative to the project; never an absolute path. |
| Tool stamps and banner comments | Read; kept only in the import record. | Not written. Provenance (origin, author, licence) goes to the project manifest. |

## 2. Native writers by content kind

The native layout of each content kind is a specification item of its own ([`content-maps.md`](content-maps.md), [`content-assets.md`](content-assets.md), [`content-vehicles.md`](content-vehicles.md), [`content-transport.md`](content-transport.md)). The table lists the target and the rule the writer follows.

| Content kind | Native target | Writer rule |
| :--- | :--- | :--- |
| Map tiles (objects, splines, attachments, rules, markers) | ❓ native tile document (TOML, layout decided in `content-maps.md`) | One element per table; ids stable; an element change rewrites only that element |
| Terrain, water, light maps | ❓ native heightfield and image formats | Exact values; the light-map format is decided with the asset pipeline |
| Scenery and spline profiles | native TOML documents | Typed fields; open fields kept as `Raw` ([§6](#6-unknown-and-open-fields)) |
| Vehicles, configurations, sound and cabin files | native TOML documents | Typed fields; the equipment options keep their order |
| Lists, densities, timetables | native TOML for definitions; SQLite for bulk data (routes, timetables) | Stable order; SQLite for queries, TOML for review |
| Scripts | native script documents, owned by the user's project | The project's own text; installed scripts are never copied |
| Textures | ❓ modern texture format, decided with the asset pipeline | No OMSI texture format is written |
| Sound | ❓ modern audio format, decided with the asset pipeline | No OMSI sound format is written |

## 3. Binary meshes

OPTS writes its own mesh format. It never writes an OMSI `.o3d` file (ADR-0059).

A mesh that was *read through the decoder* (OPTS's reconstruction of a scrambled file) is marked `decoded` and cannot be saved in the native format, copied into another mesh, or exported. The reconstruction is not the author's data and the author protected it. The **Save** command is disabled for it with the explanation.

## 4. Safe writing

* **Atomic:** write to `<name>.tmp` in the same folder, fsync, rename over the target.
* **Backups:** the previous version is kept as `<name>.bak` in the project's `.opts-editor/backups/<timestamp>/`, never next to files in the OMSI install.
* **No partial states:** *Save all* writes in dependency order (textures, meshes, documents, manifest) and, on a failure, reports exactly what was written; the journal allows resuming.
* **Project layout (slice S3, as built):** `project.opts.toml` at the root (schema version, name, `next_free_id`); tiles in `content/<name>.toml`; `.opts-editor/journal.log` and `.opts-editor/backups/<stamp>-<seq>/<name>.toml`. Tile names are plain file names (letters, digits, `-`, `_`).
* **Journal:** each save appends `begin` (with the backup path, or `-` for a first save), writes atomically, then appends `commit`. A `begin` without a `commit` is an unfinished save. Opening a project recovers it: the leftover `<name>.toml.tmp` is removed, a damaged target is restored from its backup, and the save is marked `recovered`. A last journal line without a newline is ignored.
* **Case-insensitive collisions:** two files that differ only by case are refused on case-insensitive file systems and warned on others.

## 5. Round-trip guarantee and how it is tested

**R1 (native text).** For every native text document, `write(parse(bytes)) == bytes` for an unedited document.
**R2 (native text, touched).** Changing one element changes only the bytes of that element; all other bytes stay.
**R3 (native binary).** For every native binary document, `parse(write(parse(bytes))) == parse(bytes)`.
**R4 (import equivalence).** For every installed OMSI file the importer handles, the native copy produces the same loaded data as the OMSI reader: counts, bounding boxes, positions, and the values of every typed field. Checked by loader tests against the installation.

The corpus tests run over `$OMSI_PATH` and report per format: files, failures, and the first differing field. They are part of CI for releases with access to an installation. OMSI itself is not run as a test oracle; the manual checklist of earlier drafts is removed.

## 6. Unknown and open fields

Open fields (marked ❓ in the specifications) are modelled as `Raw(String)` in the typed layer, shown in the inspector as read-only text with a *Treat as number* option for exploration, and written back unchanged. A *Field research* mode records the values of an open field across the project to help specification work (statistics, no writes).

## 7. Schema versions

* Every native document carries its schema version. The editor writes the current version.
* An older native document opens read/write at its own version; *Upgrade* is an explicit command with a diff.
* OMSI version variants (`_2` keywords such as `[aigroup_2]`, `[path_2]`, `[light_enh_2]`) are read on import and mapped to the native schema. They are never written back as OMSI keywords.
