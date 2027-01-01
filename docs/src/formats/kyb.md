# `.kyb` — Keyboard Key-Name Tables

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text, line-based (one `index⇥name` pair per line) |
| **File Extensions** | `.kyb` (2 files: `Inputs/DEU.kyb`, `Inputs/ENG.kyb`) |
| **Parser Crate** | `opts-omsi-kyb` (OPTS-117) |
| **Parser Module** | `opts_omsi_kyb::parse` (`crates/opts-omsi-kyb/src/lib.rs`) |
| **Encoding** | CP1252 (DEU: not valid UTF-8); ASCII only (ENG) |
| **Status** | 🟡 Draft: structure confirmed on 2 files; the meaning of the indices is open (❓) |
| **Last Updated** | 2026-11-29 |

> ⚠️ **Sample size 2.** Both files are one interface language each. The structure is established for these two files only. Nothing was tested in OMSI. Statements marked ❓ are not established.

---

## 📖 Overview

One file per interface language. Each file maps a **numeric index to a display name**. It sits in `Inputs/` next to `keyboard.cfg`, `keyboard_reset.cfg` and `gamectrler.cfg`. `keyboard.cfg` is a different format (keyword blocks, see below), so the two are not the same file type. The indices are probably keyboard scan codes ❓: DirectInput (as a code comment in `engine_config.rs` says) or classic PC codes (see Q-03).

## 🔤 General Structure

Observed on both files with a scratch survey script (counts and byte classes only; no content recorded):

| Property | DEU.kyb | ENG.kyb |
| :--- | :--- | :--- |
| Size | 1,363 bytes | 1,305 bytes |
| Lines | 130 | 130 |
| Line ends | CRLF on all 130 lines | CRLF on all 130 lines |
| Tab-separated fields per line | 1 tab on every line | 1 tab on every line |
| Index field | whole numbers, all 130 distinct, ascending | whole numbers, all 130 distinct, ascending |
| Index range | 0 to 237 (108 indices absent) | 0 to 237 (108 indices absent) |
| Bytes ≥ 0x80 | 11, not valid UTF-8, valid CP1252 | 0 |
| NUL bytes / UTF-16 mark | 0 / none | 0 / none |
| First two bytes | `30 09` (`0`, TAB) | `30 09` (`0`, TAB) |

Structure of a line, by shape: `<index><TAB><name>`. The name is non-empty on every line. Index 0 holds a bracketed placeholder name rather than a key name. Names are localised; the German file carries the non-ASCII characters.

The format has no keyword blocks, no header and no end marker.

## 🧪 Reader

`opts_omsi_kyb::parse(bytes)` returns `KybFile { entries }`, each `KybEntry { index, name, line }`. Errors (`KybError`):

- `Empty`: no bytes.
- `Encoding`: a UTF-16 byte order mark or a NUL byte.
- `Truncated`: the final line has no line break. None of the 2 files is like this, so a missing final break means the file was cut off.
- `MissingTab`, `BadIndex`, `EmptyName`: the line is not `index⇥name`. These carry the 1-based line number.

Decoding is UTF-8 with a CP1252 fallback, from `opts-omsi-scan`.

## 🔀 Comparison with `keyboard.cfg`

Structure only (same folder; 655 lines, CRLF). `keyboard.cfg` is a keyword-block file: 132 `[section]` lines, and every other line is a bare integer (no tab, no `=`). `engine_config` reads it (`crates/opts-omsi-text/src/formats/engine_config.rs`). The two files are therefore different formats. Its scan codes may index into the tables of `.kyb` ❓: this is a reading of the doc comment on `KeyBinding::scan_code` in that file, not an established fact (see Q-03).

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | Are the gaps in the index range (108 absent indices) keys that cannot be bound? Not checkable from 2 files. Earlier notes said the codes in `keyboard.cfg` appear here; that was not re-checked in this pass. | 🟢 Low |
| Q-02 | Format of `gamectrler.cfg` and `keyboard_reset.cfg` (same folder). Not read. | 🟢 Low |
| Q-03 | Do the indices equal DirectInput or classic scan codes? Structure fits, meaning unconfirmed. | 🟡 Medium |
| Q-04 | Are there other interface languages with a `.kyb` in other installs? The sample is 2 files, both in this install. | 🟢 Low |
| Q-05 | Does the game reject a `.kyb` with a missing line break or a non-CP1252 name? Not observed; the reader treats a missing break as cut-off. | 🟢 Low |

## 📝 Provenance

- `Inputs/DEU.kyb` and `Inputs/ENG.kyb`: sizes, line counts, byte classes, index ranges and line shapes, by observation. No content is recorded here.
- `Inputs/keyboard.cfg`: line count, line ends, and line shapes only.

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed. The test fixtures are synthetic.

## 🔗 Related Documents

- [Inventory](inventory.md)
- [Engine config](text/engine-config.md)
