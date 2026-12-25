# `.xsli` — Spline Project (XML)

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text (XML) |
| **File Extensions** | `.xsli` (5 files) |
| **Parser Crate** | `opts-omsi-xsli` |
| **Parser Module** | `opts_omsi_xsli::parse` (crate root; typed result `SplineProject`) |
| **Encoding** | UTF-8, no byte order mark, CRLF line ends |
| **Status** | 🟡 Draft — structure measured on the 5-file sample; reader parses all 5; OMSI behaviour not tested |
| **Last Updated** | 2026-12-25 |

> ⚠️ **Draft.** The structure below is measured on the five installed files (counts, sizes, element names, value shapes only; no content copied). Nothing was tested in OMSI. Statements marked ❓ are guesses.

---

## 📖 Overview

An `.xsli` file is an **XML document of a spline project**: the root is `SplineProject`, and its children describe the cross-section that the spline editor works with (height profiles, textures, texture wraps, paths) plus editor state (undo `History`, file name, default segment length). Five files sit in the installation, beside the spline sets they describe. OMSI is not known to read them ❓.

## 🔤 Structure (measured)

| Measure | Value |
| :--- | :--- |
| Files | 5: three of 34,856 bytes (828 lines), two of 1,048,295 bytes (7,840 lines) |
| Encoding | UTF-8 in all five; no BOM; no NUL byte |
| Line ends | CRLF only (no LF-only, no CR-only) |
| First bytes | `3c 3f 78 6d 6c 20 76 65 72 73 69 6f 6e 3d 22 31 2e 30 22 3f 3e` (`<?xml version="1.0"?>`), then CRLF, then the `SplineProject` start tag with the XML Schema instance namespace declarations |
| Root | `SplineProject`, with an XML declaration; no comments, no CDATA |
| Distinct element paths | 80 after collapsing the recursive `History` nesting (same paths in all five files) |
| `History` nesting | a `History` snapshot holds the same kinds of children as the top level, including a further `History`; depth 14 in the small files, 132 in the large ones |
| Element depth | 17 (small) and 135 (large) |

### Element census (collapsed paths)

| Element | Where | Value shape |
| :--- | :--- | :--- |
| `IndexId` | project, snapshot, every list item | whole number (2,049 leaves) |
| `HeightProfiles` / `HeightProfile` | project, snapshot | `IndexId`, `Name` (text), `StartPoint`, `EndPoint`, `StartHeight`, `EndHeight` (numbers, whole or decimal) |
| `Textures` / `Texture` | project, snapshot | `IndexId`, `Filename` (text), `HasTransparency`, `HasDamageTexture`, `Puddles`, `Moisture` (`true` / `false`) |
| `TextureWraps` / `TextureWrap` | project, snapshot | `IndexId`, optional `Texture` child, `StartPoint`, `EndPoint`, `StartHeight`, `EndHeight`, `TextureStartPt`, `TextureEndPt` (numbers) |
| `Pathes` | project, snapshot | always empty in the sample (311 empty elements) |
| `UnknownLines` | project, snapshot | always empty in the sample |
| `DefaultLength`, `HalfCantWidth` | project, snapshot | whole numbers |
| `UnsavedChanges` | project, snapshot | `true` / `false` |
| `Author` | snapshots only (not at the top level) | text; personal, not recorded here |
| `FileName` | top level only | text (an export name) |

Top-level counts per file (measured by the reader): height profiles 7, 7, 3, 3, 3; textures 1 each; texture wraps 2, 2, 3, 3, 3. ❓ Whether `Pathes` and `UnknownLines` ever carry content is not known from this sample; the reader ignores their children.

## 🧩 Relation to `.sli`

| Question | `.xsli` (measured) | [`.sli`](text/sli.md) |
| :--- | :--- | :--- |
| Grammar | XML elements | keyword lines (`[keyword]`) |
| Encoding | UTF-8 | Windows-1252 (a few UTF-8) |
| Line ends | CRLF | not compared here |
| Shared vocabulary | height profiles and textures by name, not by keyword | the same concepts, as keywords and blocks |
| Keyword mapping | not established (Q-02) | — |

The `.sli` keyword format and the `.xsli` XML are different grammars with overlapping concepts, so the `.sli` reader (`opts-omsi-scenery`) is **not reused**. `opts-omsi-xsli` has its own small strict XML reader (no XML crate; its only dependency is `thiserror`, for the error type) that parses the subset the files use into a typed `SplineProject`. The `.sli` keyword scan (`opts-omsi-scan`) is not used either.

## ✅ Reader

`opts_omsi_xsli::parse(&[u8]) -> Result<SplineProject, XsliError>` reads the bytes and returns the typed project, with `History` as a nested `SplineProject`. Errors: `Encoding` (UTF-16 mark, NUL byte, not UTF-8), `UnexpectedEnd` (truncated input), `Malformed` and `Unsupported` (markup problems, comments, CDATA, other entities), `WrongRoot`, `MissingElement`, `BadValue` (typed-value problems; the text is not reported). The result for the five sample files: all five parse without error.

Field meanings, units and the `Pathes` contents are ❓ and are documented as such in the reader's doc comments.

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Which tool writes `.xsli`, and does OMSI ignore it? | 🟢 Low |
| Q-02 | Mapping of every `.xsli` field to `.sli` keywords (`Pathes`, `TextureWrap`). | 🟢 Low |
| Q-03 | Units of `StartPoint`, `EndPoint`, `StartHeight`, `EndHeight`, `TextureStartPt`, `TextureEndPt`, and the meaning of `HalfCantWidth`. | 🟢 Low |
| Q-04 | Whether `Pathes` or `UnknownLines` ever carry content. | 🟢 Low |

## 📝 Provenance

- Structure: the five installed files, measured with counts, sizes and element names (a scratch census, not committed). The reader was run over the five files as a check, which printed only counts.
- Sizes and line counts: three files of 34,856 bytes (828 lines) and two of 1,048,295 bytes (7,840 lines).

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed. The repository fixtures are synthetic.

## 🔗 Related Documents

- [`.sli`](text/sli.md), [texture property files](text/texture-cfg.md)
