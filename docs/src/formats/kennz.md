# `.kennz` — Number-Plate Pattern List

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text, line-based records (one fixed-layout record per line) |
| **File Extensions** | `.kennz` (2 files, byte-identical: `Vehicles/VA_Motorrad_Wien_1/Honda.kennz`, `Vehicles/VA_Motorrad_Wien_2/Honda.kennz`) |
| **Parser Crate** | `opts-omsi-kennz` |
| **Parser Module** | `opts_omsi_kennz::parse` (crate root; typed result `KennzFile`, typed error `KennzError`) |
| **Encoding** | Single-byte, printable ASCII after the first byte of each line; the first byte is `0x80` |
| **Line ends** | CRLF; the last line has none |
| **Status** | 🟡 Draft — structure measured on the 2-file sample (one distinct file); reader parses both; OMSI behaviour not tested |
| **Last Updated** | 2026-11-29 |

> ⚠️ **Draft.** The structure below is measured on the two installed files. The two files are byte-identical, so the sample is one file of 13 records. Counts, sizes and byte positions only; no content is copied. Nothing was tested in OMSI. Statements marked ❓ are guesses.

---

## 📖 Overview

`.kennz` ("Kennzeichen", licence plate) lists number-plate patterns for the motorcycle pack `VA_Motorrad_Wien`. Both installed copies are the same 206-byte file with 13 records. No in-file documentation exists. Only these two packs use it.

## 🔤 General Structure

The file is a sequence of records, one per line. Each record has a fixed layout (all 13 records of the sample match it):

| Field | Bytes (0-based, within the line) | Observed |
| :--- | :--- | :--- |
| Marker | 0 | `0x80` in 13 of 13 records |
| Code field | 1–2 | two characters, each an ASCII letter or a space; 4 distinct values in the sample ❓ meaning |
| Brace | 3 | `{` (0x7B) in 8 records, `}` (0x7D) in 5 records ❓ meaning |
| Gap | 4–5 | two spaces in 13 of 13 records |
| Number | after the gap, after spaces | 2 digits in 7 records, 3 digits in 6 records; 10 distinct values ❓ meaning |
| Separator | one space | present in 13 of 13 records |
| Letter code | after the separator | 1 letter in 6 records, 2 letters in 7 records; 10 distinct values ❓ meaning |
| Padding | to the end of the line | spaces only in 13 of 13 records |

The record length is 14 bytes in all 13 records, before the line end. The number is right-aligned in its column, so its position moves by one byte between the 2-digit and 3-digit records; a reader therefore tokenises after the brace rather than indexing fixed columns.

The whole file is 206 bytes: 12 CRLF-terminated lines of 14 bytes each plus a 13th line of 14 bytes with no line end. The file has no byte order mark, no NUL byte and no byte above `0x7F` other than the 13 marker bytes. Bare LF and bare CR do not occur.

## 🧩 Parser (`opts-omsi-kennz`)

The reader is line-based and self-contained. Its shape comes from the structure above: every line is one record with a marker, a code field, a brace, a number and a letter code. The shape is decided on the 13-record sample; no keyword or binary structure appears in it.

- Input: bytes. A UTF-16 or UTF-8 byte order mark, or a byte outside printable ASCII (a NUL byte included) after the marker, is a `KennzError::Encoding`. A NUL byte at the start of a line is a `KennzError::Record`, because the marker check fails first.
- A line that does not match the record layout (no marker, a missing brace, no number, no letter code, extra text, or a blank line) is a `KennzError::Record` with its line number. A file cut inside a record has this shape when the last line is left without its brace, number or letter code. A cut after the first letter of a two-letter code still parses, with a one-letter code.
- The reader enforces neither the gap width nor the record length of the table above: both are observations, not rules.
- A file cut at a line boundary parses. The format has no end marker and no record count ❓, so a cut at a boundary cannot be detected.
- Fixtures are synthetic and built in code (`crates/opts-omsi-kennz/tests/parse.rs`).

## 🧪 Measurement

Counts come from a read-only pass over the two installed files (byte counts, byte-pattern counts, and per-line token counts; no content kept). The reader was also run once over both files: each returned 13 records and no error.

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Meaning of the two-character code field (style, colour, font, or a plate-class code?). | 🟢 Low |
| Q-02 | How a vehicle references a `.kennz` (keyword in the `.ovh`). | 🟢 Low |
| Q-03 | Meaning of the brace (`{` or `}`) and whether it changes the record. | 🟢 Low |
| Q-04 | Meaning of the number and the letter code (district, country, or plate pattern). | 🟢 Low |
| Q-05 | Whether the record length is always 14 bytes, or only in this pack. Needs a second pack. | 🟢 Low |

## 📝 Provenance

- `Vehicles/VA_Motorrad_Wien_1/Honda.kennz` and `Vehicles/VA_Motorrad_Wien_2/Honda.kennz`: 206 bytes each, same digest, 13 records.

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed.
- No content of the install file is in this page or in the repository.

## 🔗 Related Documents

- [`.org`](text/org.md) (plate lists referenced by `[registration_list]`)
