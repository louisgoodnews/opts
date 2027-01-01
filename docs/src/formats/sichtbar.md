# `.sichtbar` / `.unsichtbar` — Visible/Invisible Spline Variants

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Keyword-block text (the `.sli` shape: `[keyword]` lines, values below, CRLF) |
| **File Extensions** | `.sichtbar`, `.unsichtbar` (3 + 3 files; one reader, the variant is a typed flag) |
| **Parser Crate** | `opts-omsi-sichtbar` (OPTS-123) |
| **Parser Module** | `parse(bytes, Visibility)` in `crates/opts-omsi-sichtbar/src/lib.rs`; block scan from `opts-omsi-scan` |
| **Encoding** | UTF-8 (all 6 files; no BOM, no CP1252 bytes outside the credit line) |
| **Line endings** | CRLF |
| **Status** | 🟡 Draft — structure from observation of 6 installed files; reader built and tested on synthetic fixtures; not yet checked in OMSI |
| **Last Updated** | 2026-11-29 |

> ⚠️ **Draft.** The structure below is observed from the 6 installed files (counts, sizes, key names, one differing line). Nothing was tested in OMSI. Statements marked ❓ are guesses.

---

## 📖 Overview

Three pairs in `Sceneryobjects/PAD-Labs/Streets/` (`Colide_K`, `Human_Duo`, `Human_Solo`): `<name>.sli.sichtbar` and `<name>.sli.unsichtbar` next to a plain `<name>.sli`. Each file is a complete [`.sli`](text/sli.md)-shaped spline file. The two variants of a pair **differ in exactly one line** (checked line by line for all three pairs: exactly one differing line each). The differing line is the value line under `[matl_alpha]`: integer `0` in the `.sichtbar` file and `1` in the `.unsichtbar` file.

The names suggest "visible" and "invisible" ❓; the name pair is the only evidence for that reading. The structure does not say what the variants are for.

## 📐 Structure (evidence, 2026-11-29)

**Sample:** all 6 files found with `find <install> \( -iname '*.sichtbar' -o -iname '*.unsichtbar' \)`. Sizes are 300 bytes (`Colide_K` pair) and 261 bytes (`Human_Duo` and `Human_Solo` pairs).

| Property | Observed | How |
| :--- | :--- | :--- |
| Encoding | UTF-8, no BOM, no NUL bytes | `file -b`; byte scan for `0x00` |
| Line ends | CRLF on every line; file ends with CRLF | `od -tx1` on the last 4 bytes; CR count equals line count |
| Lines | 36 (`Colide_K`), 30 (`Human_Duo`, `Human_Solo`) | `wc -l` |
| Keyword lines | 8 (`Colide_K`), 7 (the other two pairs) | `grep -o '^\[[^]]*\]'` |
| Keyword blocks | 8 blocks (`Colide_K`), 7 blocks (the other two pairs), per the reader | `opts-omsi-sichtbar::parse`, run over the 6 files |
| Differing lines per pair | 1 in each of the 3 pairs (`diff` of `.sichtbar` against `.unsichtbar`, after CR removal) | `diff` |

**Key names seen** (the same in all 6 files, apart from the next row): `[texture]`, `[matl]`, `[matl_alpha]`, `[path]`, `[profile]`, `[profilepnt]` (2 per file). `[heightprofile]` appears only in the `Colide_K` pair.

**Credit line:** the first line of every file is a credit in `°°…°°` marks (UTF-8 bytes `C2 B0`). It is not a keyword and the reader ignores it.

**Block shape:** a keyword line, then value lines until the next keyword line. Not every line in between is a value: indented lines are comments, lines beginning `#` or `//` are dropped, and blank lines are skipped. Value lines seen are integers, decimals, file names, and lines with two numbers separated by a space (the profile points). ❓ The meaning of each value is not established.

**Alpha mode:** the one differing value is `[matl_alpha]`, `0` or `1`. Reading `0` as "ignore alpha" and `1` as "honour alpha" is a guess ❓ — see [`community-crosscheck`](community-crosscheck.md) Q-CC02.

## 🧩 Parser

`opts-omsi-sichtbar` reads both extensions with one function. The variant comes from the extension the caller passes, as a typed `Visibility` field; the content does not carry it.

- `parse(bytes, Visibility) -> Result<SichtbarFile, SichtbarError>`
- Errors: empty input; UTF-16 mark or NUL byte (`Encoding`); a keyword line cut off before `]` (`UnterminatedKeyword`); a bracketed name that is not a keyword (`BadKeyword`); no keyword at all (`NoKeyword`).
- A file cut off at a line boundary parses, because the format has no end marker.
- Value lines are typed by shape: integer, decimal, or text (kept as written). The meaning of the keywords is not decided by the reader.

**Installation result:** all 6 files parse without error (`Colide_K`: 8 blocks; the other two pairs: 7 blocks each). Counted with a temporary example binary, since removed; the reader's own tests use synthetic fixtures only.

## 🧪 Example (synthetic)

A made-up file with the same shape. The values are not from the installation.

```
<credit line in °° marks>

[texture]
Demo_Alpha.dds
[matl]
Demo_Alpha.dds
0
[matl_alpha]
0
[path]
1.5
```

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Does OMSI treat `[matl_alpha] 0` as "ignore alpha" and `1` as "alpha test"? (Test in the mutation kit.) | 🟡 Medium |
| Q-02 | Why is `[heightprofile]` present only in the `Colide_K` pair? | 🟢 Low |
| Q-03 | Is the copy-over use (replacing the `.sli` with one variant) how the pair is meant to work? | 🟡 Medium |

## 📝 Provenance

- Install census (2026-11-29): 6 files in 3 pairs under `Sceneryobjects/PAD-Labs/Streets/`.
- Observation only: counts, sizes, encodings, key names, line-by-line comparison of one pair. No line content is quoted here.

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed. The repository fixtures are synthetic.

## 🔗 Related Documents

- [`.sli`](text/sli.md), [`[matl_alpha]` in `.sco`](text/sco.md), [textures](textures.md)
