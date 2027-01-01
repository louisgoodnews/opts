# `.ipr` — Internet Texture Dates

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text, line-based (one date per line; no keyword blocks) |
| **File Extensions** | `.ipr` (10 files: 9 under `Texture/`, 1 under `Texture/PAD-Labs/`; each next to an `.itx` of the same base name) |
| **Parser Crate** | `opts-omsi-ipr` (reader, OPTS-121) |
| **Parser Module** | `opts_omsi_ipr::parse` (`crates/opts-omsi-ipr/src/lib.rs`; dates in `src/date.rs`) |
| **Encoding** | ASCII (all 8 non-empty installed files are ASCII; the reader also accepts UTF-8 and a UTF-8 BOM, and rejects UTF-16 and NUL bytes) |
| **Status** | 🟡 Draft: structure observed on the installation (sample: 10 files, 114 date records); reader and tests in `opts-omsi-ipr`; meaning of the dates unverified (❓) |
| **Last Updated** | 2026-11-29 |

> ⚠️ **Observation only.** Everything below comes from counts, sizes, byte-level checks and the reader run over the installation (ADR-0002). Nothing was tested in OMSI. Statements marked ❓ are guesses.

---

## 📖 Overview

An `.ipr` file accompanies an [`.itx`](itx.md) of the same base name (10 of 10 pairs). Each non-blank line is an **HTTP date** in the RFC 1123 form used by HTTP `Last-Modified` headers, always in GMT. The dates are most likely a "last modified" record per texture URL, used to decide whether a download is up to date ❓.

## 🔤 General Structure

- **Line ends:** CRLF in every non-empty file; no lone LF or CR.
- **Records:** blank lines separate records. Each of the 8 non-empty files starts with a blank line pair (`0D 0A 0D 0A`), then the first date line, then blank lines and further date lines.
- **Date lines:** the weekday name always matches the calendar date (114 of 114 records).
- **No keywords, no other line shapes:** every non-blank line is a date.
- **Empty files:** 2 of the 10 files are 0 bytes (`Texture/Bremen-Nord.ipr`, `Texture/Palma.ipr`).

## 📊 Structure census (2026-11-29)

Counts from the installation, read only. Command: a stdlib Python scan of the install's `.ipr` and `.itx` files (byte checks, regex on date lines, weekday check against the calendar), then `opts-omsi-ipr::parse` over the same 10 files through a temporary example that was not committed. Both agree: 10 files parse, 0 errors, 114 records.

| Measure | Value |
| :--- | :--- |
| `.ipr` files | 10 (9 in `Texture/`, 1 in `Texture/PAD-Labs/`) |
| `.ipr` files with a sibling `.itx` | 10 of 10 |
| Empty `.ipr` files | 2 |
| Non-empty `.ipr` files | 8, sizes 280 to 840 bytes |
| Date records (total) | 114 |
| Date records that fail the reader | 0 |
| Records with a weekday that does not match the date | 0 |
| Years covered | 2013 to 2023 |
| Byte values present | ASCII only; the highest byte is 0x79 |

**Date count against `.itx` URL count (lines that contain `http`):**

| `.itx` pair | `.ipr` dates | `.itx` URL lines | Equal |
| :--- | ---: | ---: | :---: |
| `Texture/Gladbeck` | 11 | 11 | ✓ |
| `Texture/MANCitybus` | 9 | 9 | ✓ |
| `Texture/PAD-Labs/standard` | 8 | 8 | ✓ |
| `Texture/RUHR_BUS` | 10 | 11 | ✗ |
| `Texture/standard` | 8 | 8 | ✓ |
| `Texture/va_texturen` | 20 | 20 | ✓ |
| `Texture/va_wien_1_texturen` | 24 | 24 | ✓ |
| `Texture/va_wien_2_texturen` | 24 | 24 | ✓ |
| `Texture/Palma` | 0 | 11 | ✗ |
| `Texture/Bremen-Nord` | 0 | 0 | ✓ |

So the counts match in 8 of 10 pairs. The two mismatches are `RUHR_BUS` (one date short) and `Palma` (no dates).

**Repeated dates:** `Texture/MANCitybus` has 9 records with one distinct date; `Texture/PAD-Labs/standard` has 8 records with 5 distinct dates; `Texture/standard` has 8 records with 7 distinct dates; `Texture/va_texturen` has 20 records with 19 distinct dates. The others have all-distinct dates.

## 🧪 Examples

A synthetic record (not install content):

```
Wed, 01 Jan 2020 00:00:00 GMT
```

## 🦀 Reader

`opts-omsi-ipr` parses the file line by line:

- `parse(bytes) -> Result<IprFile, IprError>`; `IprFile.records` holds one `IprRecord { line, date: HttpDate }` per non-blank line, with a typed `HttpDate` (weekday, day, month, year, hour, minute, second).
- Errors: `IprError::Encoding` (UTF-16 byte order mark, NUL byte, invalid UTF-8) and `IprError::MalformedDate { line, reason }` (a line that is not a valid date, including a line cut off by truncation, a day that does not exist, or a weekday that does not match the date).
- A whitespace-only or empty file parses to zero records, without error.
- Tests: `crates/opts-omsi-ipr/tests/parse.rs`, synthetic fixtures built in code.

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Meaning of each date and what a consumer does with it (the "last modified" reading is unconfirmed). | 🟢 Low |
| Q-02 | Why `Texture/Palma.ipr` is empty although `Palma.itx` lists 11 URLs, and why `Texture/Bremen-Nord.ipr` is empty (its `.itx` is also empty). | 🟢 Low |
| Q-03 | Why `Texture/RUHR_BUS.ipr` has one date fewer than its 11 URLs, and which URL has no date. | 🟢 Low |
| Q-04 | Whether the repeated dates (for example one distinct date across nine `MANCitybus` records) are meaningful or a copy artefact. | 🟢 Low |

## 📝 Provenance

- Sample: all 10 `.ipr` files of the installation inventoried on 2026-11-27, under `Texture/` and `Texture/PAD-Labs/`; sibling `.itx` files for the pair counts.
- Corrected in this revision: the earlier stub grouped `Bremen-Nord` with `Palma` as a pair with URLs; `Bremen-Nord.itx` is empty (0 URLs), so that pair is consistent. The stub's example line was an install date and is replaced by a synthetic one.

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed.
- No install content is quoted in this page or in the repository; fixtures are synthetic.

## 🔗 Related Documents

- [`.itx`](itx.md)
