# `.off` — Disabled Texture-Change Lists

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text (keyword-block) |
| **File Extensions** | `.off` |
| **Parser Crate** | `opts-omsi-off` (OPTS-118; reader `e131497a` and spec `c0f432f5`, both on `master`) |
| **Parser Module** | `opts-omsi-off::parse` (`crates/opts-omsi-off/src/lib.rs`) |
| **Encoding** | UTF-8 (2 files) or CP1252 (5 files) ; no BOM; no UTF-16 |
| **Status** | 🟡 Draft — structure established from the installation by observation (counts, sizes, shapes); the meaning of the fields is ❓ |
| **Last Updated** | 2027-01-02 |

> ⚠️ **Draft.** Everything below is observed structure. Counts and shapes come from the 7 `.off` files on disk on 2026-11-29; no content is quoted (ADR-0002). Nothing was tested in OMSI. Statements marked ❓ are not established.

---

## 📖 Overview

An `.off` file is a keyword-block text file that lists texture changes disabled by renaming. It has a free-text part (a banner and notes) and then one `[item]` block per texture change. Each `[item]` block is exactly three lines: the item name, the `[CTCTexture]` name it belongs to, and the texture file name.

The in-file free text describes the `.cti` syntax and says that OMSI searches the chosen folder for `*.cti` files and merges their `[item]` commands. A `.off` file is therefore not picked up by that search ❓ (inferred from the text; not tested in OMSI).

## 📦 Installation sample (2026-11-29)

Command used (names and sizes only):

```
find "OMSI 2" -iname '*.off' -printf '%s\t%p\n'
```

| Folder group | Files | Sizes (bytes) | Items (non-indented `[item]`) | Encoding |
| :--- | ---: | :--- | ---: | :--- |
| `Sceneryobjects/Ruede`, `Sceneryobjects/Lemmental`, `Sceneryobjects/Neuenbreid` (`…/texture/werbungen/werbungen_originale.off`, folder spelling varies) | 3 | 1081 each | 10 each | CP1252 |
| `Sceneryobjects/St-Servan/Arret`, `…/Lorient-Objets/Arret` (`…/texture/werbungen/werbungen_originale.off`) | 2 | 582 each | 3 each | CP1252 |
| `Vehicles/MAN_NL_NG/Texture/Werbung_EN92/testanstrich.cti.off` | 1 | 221 | 2 | UTF-8 (ASCII only) |
| `Vehicles/MAN_NL_NG/Texture/Werbung_GN92/testanstrich.cti.off` | 1 | 348 | 4 | UTF-8 (ASCII only) |

- **Total:** 7 files, 42 active `[item]` blocks. The earlier census said 5 files; the 5 `werbungen_originale.off` files are the ones counted there, and the 2 `testanstrich.cti.off` files were not explained then and are still not explained ❓.
- **Line ends:** CRLF in all 7 files. No lone LF, no lone CR. The two 582-byte files end without a final line break; the three 1081-byte files end with one.
- **Byte order marks:** none. No NUL bytes.
- **First 4 bytes (hex):** werbungen files `48 69 65 72` (ASCII text); testanstrich files `0D 0A 2A 2A` (CRLF, then asterisks).
- **Non-ASCII:** the werbungen files have 5 bytes above 0x7F each, which are not valid UTF-8 and are valid CP1252, so they decode through the CP1252 fallback. The testanstrich files are ASCII.

## 🔤 General Structure

Line-based keyword blocks, the same shape as `.cti` in `docs/src/formats/text/misc-types.md#cti`:

- Lines before the first active keyword are free text (a banner of asterisks, notes). They are not parsed.
- `[item]` must start in column 0. The installed werbungen files each open with one **indented** `[item]` block (the example in the banner, with its three lines also indented). An indented keyword is not a keyword; the reader ignores it, as it ignores indented `.oop` comments.
- Each active `[item]` is followed by exactly three non-empty parameter lines. Blank lines between blocks are ignored.
- Parameter line 1: item name. Line 2: `[CTCTexture]` name ❓. Line 3: texture file name; every active item's third line ends in `.tga`, `.bmp` or `.dds`. The third line of the indented example in the werbungen files has no extension ❓.
- The scanner trims the parameter lines. In all five werbungen files the indent is on the example block only; active items have no leading whitespace.
- No end marker. The count of items is the count of blocks.

## 🧪 Examples

A synthetic example (not install content):

```
[item]
Example Sign
example_class
example.dds
```

## 🧭 Skip-rule finding

The free text of each werbungen file mentions the `*.cti` search twice; the two testanstrich files do not mention it. All seven names end in `.off`, so none of them matches a `*.cti` search. The rule is consistent with the names. It was not tested in OMSI; see Q-01.

## 🧱 Parser

- Crate `opts-omsi-off`: `parse(&[u8]) -> Result<OffFile, OffError>`. `OffFile { items: Vec<OffItem> }`; `OffItem { line, name, texture_class, texture_file }`.
- Built on `opts-omsi-scan` (`decode_bytes`, `scan_blocks_with` with arity 3 for `item`).
- Errors: `Empty`, `Encoding` (UTF-16 mark or NUL byte), `NoItem`, `TruncatedItem` (fewer than three parameter lines), `EmptyField`.
- The reader does not check the keyword name: any keyword line in column 0, not only `[item]`, starts a block that is read as an item. Lines after the third parameter are dropped without an error, and lines beginning `//` or `#` are never parameters. The installed files give 42 items for 42 `[item]` blocks, so the sample holds no other keyword.
- Result on the 7 installed files: 7 parsed without error; 42 items in total (the table above).
- Tests: `crates/opts-omsi-off/tests/parse.rs` (synthetic fixtures only).

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Confirm in OMSI that only `*.cti` is scanned, so that `.off` files are ignored. | 🟢 Low |
| Q-02 | Meaning of the second line (`[CTCTexture]` name) and the texture-file lines; which texture is replaced when the `.off` file is renamed back. | 🟡 Medium |
| Q-03 | Why the two `testanstrich.cti.off` files exist and whether they are still wanted (not explained by the free text). | 🟢 Low |
| Q-04 | Whether an indented `[item]` block is ignored by OMSI too (the reader ignores it; OMSI behaviour not tested). | 🟢 Low |

## 📝 Provenance

- Structure observed on 2026-11-29 from the 7 files listed above; smallest `testanstrich.cti.off` (221 bytes), largest `werbungen_originale.off` (1081 bytes).
- The earlier census: `docs/knowledge/reports/02-format-coverage.md` (stub list).

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed. No install content is quoted; the repository fixtures are synthetic.

## 🔗 Related Documents

- [`.cti` in misc types](text/misc-types.md#cti)
