# Texchange Masters — `chtex` files and `[newtexchangemaster]`

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Texture swap configuration referenced from a vehicle `model.cfg` |
| **File Extensions** | `.cfg` (`chtex_*.cfg`, by convention; the name is not fixed) |
| **Parser Crate** | `opts-omsi-vehicles` |
| **Parser Module** | `opts_omsi_vehicles::formats::vehicles::texchange` (`parse_texchange`, `texchange_defaults`) |
| **Encoding** | CP1252 header text; names are ASCII |
| **Status** | 🟡 Draft: format and the default entry evidenced; the value-to-entry mapping for values other than 0 is ❓ |
| **Last Updated** | 2026-12-02 |

---

## Overview

A vehicle model can show one of several pictures on a material. The model does not name the picture directly. It names a **master**: a texture name that no file carries. A `chtex` file defines the masters. Each master lists its candidate texture files (its **entries**) and a **variable**, a script variable whose value picks the entry shown.

The chain:

1. the vehicle `model.cfg` has a `[texchanges]` block with one line, the path of a `chtex` file (relative to the vehicle folder);
2. the model's materials name a master as their texture (`[matl_change]` lines, and the mesh material itself);
3. the chtex master with that name gives the entry to show.

OPTS reads step 1 and the master table of step 3 (OPTS-130, decision [0046](../../../decisions/0046-texchange-default-entry.md)). It does not read the variable; it always uses the default entry (see [Selection](#selection)). Evidence tags: **[H]** seen in the installed files (read-only; the files are not copied here), **[I]** inferred, ❓ unknown.

## Model reference: `[texchanges]`

- A block keyword with one parameter line: the chtex path, written with backslashes. [H] `model_SD80.cfg` line 3477 with the path on the next line; `model_SD77.cfg` line 3278 refers to a file in the shared `Vehicles/Anzeigen` folder.
- The path is relative to the **vehicle folder** (the folder that holds `Model/` and `Texture/`), not to `Model/`. [I] A path written as `..\Anzeigen\…` only exists from the vehicle folder, since the shared folder sits next to the vehicle folders.
- A model may have several `[texchanges]` blocks. [H] `model_SD81.cfg` lines 3461 and 3559.

## File layout

A chtex file is a free-text header, then one or more blocks. The header describes the format in German and is skipped. [H] (`chtex_SD.cfg`, first lines.)

```
[newtexchangemaster]
<master texture name>
<variable name>

[entries]
<count>
<entry texture name>      (count lines)

[newtexchangemaster]
...
```

- The block starts at the keyword line. The next two non-empty lines are the master name and the variable name.
- `[entries]` follows, then the number of entries, then one texture file name per entry, in order.
- Blank lines carry no meaning. Line endings may be CRLF.
- The header says the variable is an integer. [H] The files name it as a script variable (for example `vis_SD80_polster`), so the value is read from the script state, not written in the chtex file.

Concrete example (synthetic, not OMSI content): a master `SD80_02_texchange.bmp` with the variable `vis_example` and entries `SD80_02.bmp`, `SD81_02.bmp` has two entries; entry 0 is `SD80_02.bmp`.

Installed masters that the MAN SD80/SD81 family uses: `SD80_02_texchange.bmp`, `SD81-82_02_texchange.bmp` ([H] `chtex_SD.cfg`), and the destination-sign bands `linienband1.bmp` to `linienband3.bmp` ([H] `Vehicles/Anzeigen/Rollband_SD79/chtex_rollband.cfg`, 16 entries each). Entries may be shared between masters: the band masters list entries from several bands ([H] `chtex_rollband.cfg`).

## Selection

The variable's value chooses the entry. Values are the variable's state at run time, so OPTS cannot know them at load time. The rule OPTS uses:

**The default entry is entry 0, the first entry in the file.** No variable value is in scope, so the first entry is shown.

Evidence:

1. [I] The master's own variant is entry 0. The master for `SD80_02` lists `SD80_02.bmp` first and `SD81-82_02.bmp` second; the master for `SD81-82_02` lists them the other way round ([H] `chtex_SD.cfg`). Each model shows its own picture when it is at rest.
2. [H] In the saved map states the variable sits at 0 (for example `vis_SD80_polster` with value 0 in a `laststn.osn` of a map, stored as UTF-16 text). A variable that a script has not set is 0 and selects entry 0.
3. ❓ The mapping for values 1 and up (integer index into `entries`, or a scaled float for the band variables, which store values such as 0.001 in the same saved states) is not verified here. It is not needed for the load-time default.

## OPTS behaviour

- `texchange_defaults(text)` gives each master's entry 0, keyed by the lower-case master name.
- The vehicle load reads the `[texchanges]` files and stores the table on the loader cache (`ContentCache::texchange`).
- A texture name with no file of its own that is in the table resolves to its entry 0 before the material colour is used. A file with the master's own name wins.
- If the entry 0 file is missing too, the lookup fails as before and the report names the master.

## Not in scope

- The variable and `[matl_change]` index semantics (see [sco](sco.md) and M-0120). A master is a texture name, not a `[matl_change]` index.
- `zielband1.bmp` and `zielband2.bmp`: `model_SD80.cfg` names both in `[matl_change]` (lines 3630 to 3663), but no `chtex` file in the install defines either name (a search of every `.cfg` under `Vehicles/` finds them only in model files), and the chtex file the model reaches (`chtex_rollband.cfg`, line 3575) does not list them. They are missing install content for this model, not masters. OPTS adds no fallback for them. ❓ Whether the `[matl_freetex]` line that also names `zielband1.bmp` (line 3663) supplies it is not checked here.
