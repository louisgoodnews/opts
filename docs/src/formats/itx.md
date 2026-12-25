# `.itx`: Internet Texture List

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text (line pairs) |
| **File Extensions** | `.itx` (10 files: 9 under `Texture/`, 1 under `Texture/PAD-Labs/`) |
| **Parser Crate** | `opts-omsi-itx` (`crates/opts-omsi-itx`) |
| **Parser Module** | `parse` in `src/lib.rs`; tests in `tests/parse.rs` |
| **Encoding** | ASCII (UTF-8 accepted; UTF-16 and invalid UTF-8 rejected) |
| **Line ends** | CRLF in every installed file; LF accepted by the reader |
| **Status** | 🟡 Draft: reader written from structure evidence; purpose and consumer unknown |
| **Last Updated** | 2026-12-25 |

> ⚠️ **Draft.** The structure below was observed on the 10 installed files (counts, sizes, encodings and key shapes only). Nothing was fetched and nothing was tested in OMSI. Statements marked ❓ are guesses.

---

## 📖 Overview

An `.itx` file is a list of **remote textures and their local destinations**. Each entry is a source URL followed by a destination path written with backslashes, relative to the installation root. The files are grouped by add-on (vehicle or scenery texture sets). Each `.itx` has a companion [`.ipr`](ipr.md) of the same base name. The list appears to be a **texture download list** ❓; no in-file documentation exists.

## 🔤 General Structure

- **Encoding:** plain ASCII in all 10 files; no byte order mark; no byte outside ASCII.
- **Line ends:** CRLF on every line of every non-empty file.
- **Shape:** line-based. Entries are two lines, then one blank line before the next entry:
  1. a source URL starting with `http://` (all observed URLs use this scheme; no `https://` seen);
  2. a destination path with `\` separators (no leading `\`).
  The blank line between entries is what the files show; the reader does not require it.
- **End of file:** the last destination line has no line break. The format has no end marker.
- **Empty file:** one file (`Bremen-Nord.itx`) is zero bytes and has no entries.

### Observed counts

Command used (run on the read-only install; counts only):

```
for f in $(find "OMSI 2" -iname '*.itx'); do
  echo "$f $(wc -c < "$f") bytes, $(grep -c '^http://' "$f") URLs"
done
```

| File group | Files | Entries per file | Total entries |
| :--- | :---: | :--- | :---: |
| Vehicle texture lists | 4 | 9 to 11 | 42 |
| `standard.itx` (root and `PAD-Labs/`) | 2 | 8 each | 16 |
| Large `va_*` lists | 3 | 20, 24, 24 | 68 |
| Empty | 1 | 0 | 0 |
| **All 10 files** | **10** | | **126** |

Run of the reader (`opts-omsi-itx` at commit 475545d2, from a scratch binary outside the repository, printing counts only): all 10 files return `Ok`; entries per file are 0, 8, 8, 9, 11, 11, 11, 20, 24, 24 (sum 126). No file produced an error.

Sizes range from 0 bytes (`Bremen-Nord.itx`) to about 2.7 KB (the two `va_wien_*` lists, 70 lines each). Every file has exactly one distinct URL host, and each destination's first path segment is one of two groups: `Vehicles` or `Sceneryobjects`. Destination extensions are one per file: `jpg` (vehicle lists), `tga` (`standard.itx`) and `dds` (`va_*`). These are counts of structure, not content.

Structure check (run on the install, counts only): every entry is a URL line, a destination line, then one blank separator, with no break between the pair; the final entry has no separator. Zero violations in all 10 files.

## 🧪 Parser

`opts-omsi-itx::parse(&[u8]) -> Result<ItxFile, ItxError>`. Behaviour:

- UTF-16 BOM, a NUL byte, or invalid UTF-8 → `ItxError::Encoding`.
- A line where a URL is expected does not start with `http://`, or contains whitespace → `UrlExpected`.
- A URL with no destination line after it, or with an empty or blank destination line (end of file, blank line, another URL, or only spaces) → `MissingPath`. A file cut right after a URL line has this shape.
- A destination that has no `\`, starts with `\`, or holds a control character → `BadPath`.
- Blank lines are skipped wherever an entry may start. A zero-byte file parses to zero entries.
- A file cut between entries parses to the entries before the cut.
- A file cut inside a destination line is **not detected**: the cut line still contains a `\` and no control character, so it parses with no error and a shortened path. The format has no end marker, so a reader cannot tell this cut from a complete entry.

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Who reads `.itx`: OMSI itself, an add-on installer, or a community tool? | 🟡 Medium |
| Q-02 | Is a missing or unreachable URL harmless? | 🟢 Low |
| Q-03 | Is `https://` valid? None of the 126 URLs uses it; the reader rejects it. | 🟢 Low |
| Q-04 | Is a zero-byte file a valid list or a leftover? The reader accepts it. | 🟢 Low |
| Q-05 | Are the destinations only ever under `Vehicles\` and `Sceneryobjects\`? Only those two were seen. | 🟢 Low |

## 📝 Provenance

- Structure observed on the 10 files in `Texture/` (`Bremen-Nord.itx` is zero bytes; `va_wien_1_texturen.itx` and `va_wien_2_texturen.itx` are the largest).
- No URL was fetched. No destination was checked on disk.
- Reader tests use synthetic fixtures built in code (`crates/opts-omsi-itx/tests/parse.rs`).

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed, and no install content was copied into the repository.

## 🔗 Related Documents

- [`.ipr`](ipr.md), [`.cti`](text/misc-types.md#cti) (texture-change items that select such adverts ❓)
