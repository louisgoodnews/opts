# `.dat` — Star Catalogue (`helper/stars.dat`)

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text (tab-separated table, one row per star) |
| **File Extensions** | `.dat`. The install holds 5 `.dat` files (count 2026-11-30, see Provenance). Only one is OMSI's own; the other four are Java runtime, OMSI-Tools and installer files that share no structure with it (report 01) |
| **Parser Crate** | `opts-omsi-dat` (OPTS-124) |
| **Parser Module** | `crates/opts-omsi-dat/src/lib.rs`, `parse_star_table(&[u8]) -> Result<StarTable, DatError>` |
| **Encoding** | ASCII only; CRLF line ends (LF also accepted by the reader) |
| **Status** | 🟡 Draft: structure confirmed on the one OMSI file; field meanings open. Sample: 1 file of the 1 that is OMSI's own |
| **Last Updated** | 2026-11-30 |

> ⚠️ **Draft.** Everything below is observation from the OMSI 2 installation (counts, sizes, encodings and value ranges only). Nothing was tested in OMSI. Statements marked ❓ are guesses. The sample for the shared structure is one file.

---

## 📖 Overview

OMSI's own `.dat` file is `helper/stars.dat` (140,576 bytes). It is a plain text table of **5,079 stars**, one per line, with four tab-separated columns. It lives in OMSI's `helper` folder next to other engine helper data, and is presumably the source of the night-sky star field ❓ (no in-file documentation exists).

## 🔤 General Structure

Four columns on every one of the 5,079 rows (observed: 5,079 rows with exactly four fields; no blank lines; the file ends with a line break):

| Col | Content (observed) | Observed range | Reader name |
| ---: | :--- | :--- | :--- |
| 1 | a plain decimal number ❓ right ascension in degrees | 0.27 – 359.98 | `ra` |
| 2 | a plain decimal number ❓ declination in degrees | −88.96 – +89.26 | `dec` |
| 3 | a plain decimal number ❓ brightness (Q-01) | 0 – 3.84 | `brightness` |
| 4 | one uppercase letter ❓ spectral class | see below | `class` |

Class letters observed (row counts): K 1,268 · B 1,056 · A 990 · G 710 · F 669 · M 335 · O 37 · C 9 · S 3 · N 1 · W 1. The earlier draft listed eight classes; `N`, `S` and `W` were missing.

Decimal places: column 1 has two on 4,554 rows and one on 464; column 2 has two on 4,550 and one on 484; column 3 has nine on 4,547 rows. The decimal counts of the remaining rows (61 in column 1, 45 in column 2, 532 in column 3) were not recorded. The reader accepts any count of decimals.

The column 1 and 2 reading is consistent with the coordinates of a few bright stars the author knows from astronomy. That identification is not documentation in the file ❓.

## 🧱 Format Rules Applied by the Reader

| Rule | Behaviour |
| :--- | :--- |
| Encoding | Every byte must be printable ASCII, tab, CR or LF. Otherwise `NotText` with the offset. |
| Row | Split on LF; a trailing CR is dropped; a final row without a line end is accepted. |
| Columns | Exactly four tab-separated fields, else `ColumnCount` with the line number. |
| Numbers | Optional `-`, digits, at most one `.`. No `+`, exponent, `NaN` or `inf`. |
| Class | Exactly one uppercase ASCII letter. |
| Empty file | A zero-byte file is `Empty`. A file holding only a line end is `ColumnCount` (line 1, found 1). |

Error values carry line, column and byte offset only, never file content (ADR-0002).

## 🧪 Example (synthetic)

```
<ra>	<dec>	<brightness>	<class>
```

A synthetic row with CRLF line end is what the tests build (`crates/opts-omsi-dat/tests/parse.rs`). No installation row is quoted here (ADR-0002).

## 🗂️ The Other `.dat` Files (Not Read)

The four other files are not this format. Each was identified by its first bytes and by the `file` tool; no content was read beyond that.

| File (folder) | Size (bytes) | Observed kind | Reader result |
| :--- | ---: | :--- | :--- |
| `OMSI-Tools/installer.dat` | 48 | binary (leading zero bytes) | `NotText` |
| `OMSI-Tools/OMSI-Tools_Updater.dat` | 134,044 | Qt resource archive (binary signature) | `NotText` |
| `OmniNavigation/jre/lib/tzdb.dat` | 105,500 | Java time-zone database (binary) | `NotText` |
| `OmniNavigation/jre/lib/security/public_suffix_list.dat` | 125,803 | zip archive (`PK` signature) | `NotText` |

Sizes total 494.1 KiB for the five files (inventory, report 01). None of the four is a text table, so they share no structure with `stars.dat` beyond the `.dat` extension. The reader does not parse them; a separate format per file type (OPTS-104 policy) would cover any of them if the owner wants it.

## 📏 Counts and How They Were Made

| Count | Value | Command |
| :--- | ---: | :--- |
| `.dat` files in the install | 5 | `find "<install>" -iname '*.dat' \| wc -l` (2026-11-30) |
| Rows in `helper/stars.dat` | 5,079 | Python count of non-empty CRLF-split lines (scratch script, not committed) |
| Fields per row | 4 on all 5,079 rows | same script |
| Non-ASCII bytes | 0 | byte scan (same script) |
| Bare LF (not part of CRLF) | 0 | byte count, `b"\n"` minus `b"\r\n"` |

## 🧪 Test Coverage (Reader)

Synthetic fixtures only: a valid CRLF table; an LF table without a final line break; a truncated last row (`ColumnCount`); every prefix of the fixture (no panic); a UTF-16 byte-order-mark file (`NotText` at offset 0); a binary file (`NotText`); non-numeric and non-plain numbers (`BadNumber`); bad class letters (`BadClass`); a zero-byte file (`Empty`); and a CRLF-only file (`ColumnCount`).

**Truncation limit:** the file has no row count or trailer. A cut at a line boundary parses as a shorter catalogue and is not detected. A cut inside a row is detected when the row is left with fewer than four fields (`ColumnCount`) or, just after the third tab, with an empty class (`BadClass`). A cut inside one of the three numbers therefore never parses.

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Exact meaning and scale of column 3 (linear brightness? magnitude? flux?). | 🟡 Medium |
| Q-02 | Epoch of the coordinates (columns 1 and 2) and how OMSI maps them to sky position and colour. | 🟢 Low |
| Q-03 | Meaning of the class letter in column 4 and whether OMSI uses it for colour. | 🟢 Low |
| Q-04 | Whether OMSI reads `stars.dat` as CRLF only, and what it does with a truncated file. | 🟢 Low |
| Q-05 | Whether the other four `.dat` files belong to this crate at all (they are not text tables; the crate does not read them). | 🟢 Low |

## 📝 Provenance

- `helper/stars.dat` (the only OMSI-owned `.dat`; fully tallied for the counts above).
- Structure of the four other files: size, kind and signature only.
- Counts were taken on 2026-11-30 from the read-only install.

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets or installation lines were committed; the earlier draft's quoted example rows were removed.

## 🔗 Related Documents

- [Inventory](inventory.md)
- [Installation inventory (report 01)](../../knowledge/reports/01-installation-inventory.md)
- OPTS-124 (`docs/planning/issues/tasks/OPTS-124-reader-dat.md`)
