# `.html` — Tutorial Menu and Documentation Pages

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text (HTML pages, minimal markup) |
| **File Extensions** | `.html` (1,318 files: 1,317 under `Tutorials/` and `Addons/`, plus one readme under `OmniNavigation/`) |
| **Parser Crate** | `opts-omsi-html` (structural reader, OPTS-116) |
| **Parser Module** | `opts-omsi-html::parse` → `HtmlDocument` or `HtmlError` |
| **Encoding** | UTF-8 without a BOM (737 files), UTF-8 with a BOM (288), UTF-16 with a BOM (291), single-byte (2); see Structure |
| **Status** | 🟡 Draft — structure from the installation (counts below) and a structural reader; nothing tested in OMSI |
| **Last Updated** | 2026-11-29 |

> ⚠️ **Draft.** The structure below is counted over all files of the installation. What the game does with the pages is not known; nothing was tested in OMSI. Statements marked ❓ are guesses.

---

## 📖 Overview

OMSI ships small **HTML pages** as localised text: 1,140 under `Tutorials/<n>/<LANG>/` (tutorial instruction texts; `n` = 1–4, four languages), 20 `menu_<k>_<LANG>.html` pages directly in `Tutorials/` (scenario menu texts; `k` = 1–4, four languages), and 157 documentation pages of one add-on under `Addons/`. One further readme sits in `OmniNavigation/` and is not part of the 1,317 of the inventory. The pages are not a rendering target; they matter if OPTS wants to show tutorial or menu text.

## 🔤 Structure (2026-11-29 census)

Counts over all 1,318 files. The census is a one-off local run (not committed): each file's bytes were decoded in Python, and `opts-omsi-html::parse` was run over every file.

| Measure | Result |
| :--- | :--- |
| Files | 1,318 (1,160 under `Tutorials/`, 157 under `Addons/`, 1 under `OmniNavigation/`) |
| Size | min 158 B, median 782 B, max 32,209 B |
| Encoding | UTF-8: 737 (ASCII-only or UTF-8 text); UTF-8 with BOM: 288; UTF-16 LE with BOM: 291; not UTF-8 (single-byte): 2 |
| Line endings | CRLF: 1,317; LF: 1 |
| Declared charset (`<meta>`) | `iso-8859-1`: 1,160; `utf-8`: 157; none: 1 |
| `<!DOCTYPE>` | 157 files; 1,161 without |
| Root element | `<html>` in all 1,318; no fragments |
| Distinct tag names | 23 (see below); one name is not a standard HTML element and occurs in one file |
| Attribute names (occurrences) | `class` 6,316; `http-equiv` 1,160; `content` 1,160; `type` 1,160; `charset` 1,317; `lang` 157; `id` 157; `style` 24; `href` 1 |
| Reader result | 1,314 parsed; 2 Encoding errors (single-byte files, both under `Tutorials/`); 1 `MismatchedEndTag` (the non-standard tag name; a file under `Tutorials/`); 1 `UnclosedElement` (a file under `Tutorials/` that ends with `<body>` and `<html>` still open) |

Tag names (occurrences; number of files containing the name):

| Tag | Occurrences | Files |
| :--- | ---: | ---: |
| `span` | 20,204 | 157 |
| `p` | 9,295 | 1,121 |
| `li` | 5,074 | 317 |
| `h6` | 3,158 | 157 |
| `html`, `head`, `body` | 1,318 each | 1,318 |
| `meta`, `style` | 1,317 each | 1,317 |
| `ul` | 604 | 317 |
| `b` | 1,041 | 371 |
| `strong` | 785 | 157 |
| `h2` | 193 | 193 |
| `title` | 158 | 158 |
| `section`, `header`, `div`, `article`, `footer` | 157 each | 157 |
| `i` | 21 | 20 |
| `br` | 3 | 3 |
| `a` | 1 | 1 |
| one non-standard name | 1 | 1 |

What the structure shows: every file is one `<html>` element with `<head>` and `<body>`. The 157 `Addons/` pages all carry a `<!DOCTYPE>`, a `<title>`, a `<style>` and sectioning elements (`section`, `header`, `article`, `footer`) with `span` text. The 1,160 `Tutorials/` pages carry a `<style>` but no `<!DOCTYPE>` and no `<title>`, and use `<p>` and `<li>` text in `<body>`. 1,316 of 1,318 files pass a strict nesting check; the two exceptions are the `Tutorials/` files with `MismatchedEndTag` and `UnclosedElement` in the reader result. The count of 1,316 includes the 2 single-byte files. The reader rejects those two with an Encoding error before its own nesting check, so 1,314 files pass in the reader; how the census checked the other two is not recorded. The readme under `OmniNavigation/` has a `<title>` and no `<style>`.

## 🔤 General Structure

The `Tutorials/` pages are minimal: a `<head>` with a content-type meta tag and a small inline `style` (background colour, font family, text colour) and a `<body>` with one or two sentences. The tutorial files are named by number and exist once per language folder; how a number is chosen at run time is unknown ❓.

## 🧩 Reader (`opts-omsi-html`)

`opts-omsi-html::parse(bytes)` returns an `HtmlDocument` with these fields, each named by the tag it comes from:

| Field | Meaning |
| :--- | :--- |
| `kind` | `Html` when the first element is `<html>`, else `Fragment` |
| `doctype` | a `<!DOCTYPE>` declaration is present |
| `title` | text of the first `<title>`, whitespace collapsed; `None` if there is none |
| `body_children` | number of elements whose parent is `<body>` (`0` when there is no body) |

Errors: `Empty`; `Encoding { reason }` (accepted: UTF-8 with or without BOM, UTF-16 with a BOM; a single-byte file or a NUL byte without a mark is an error); `NoElement`; `Malformed { line, kind }` with `kind` one of `UnexpectedEndTag`, `MismatchedEndTag`, `UnclosedElement`, `UnterminatedTag`, `UnterminatedComment`, `UnterminatedRawText`. A truncated file is `Malformed` (its open elements never close). No panic was found by reading the source; truncation is tested only on the prefixes of one fixture.

**Not parsed:**
- The content of `<script>` and `<style>` (skipped as raw text up to their end tag).
- Comments and declarations (skipped; `<!DOCTYPE>` only sets the `doctype` flag).
- Entities (`&amp;` and the like): kept as written in `title`.
- Attribute values: checked for quotes only, not returned.
- Implied end tags (`</p>`, `</li>` may not be omitted); the installed files close every element.
- Void elements are recognised by name; `/>` is accepted on any element.
- Text content of elements, except `<title>`.

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-01 | How scenarios reference the numbered pages, and which HTML subset OMSI renders. | 🟢 Low |
| Q-02 | What the game reads these pages for (no reader in OPTS or the game is known to load them). | 🟡 Medium |
| Q-03 | The non-standard tag name in one file: a typo in the page, or a construct OMSI handles. | 🟢 Low |

## 📝 Provenance

- Counts from the census above (command: a one-off local run of `opts-omsi-html` over the installation, decoding each file with the rules of the reader; the census is not committed).
- The earlier counts in this page (869 files with `iso-8859-1`, 448 with no charset, from the P-100 sample) do not match the 2026-11-29 census and are superseded by it.

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed. Fixtures in `crates/opts-omsi-html/tests/` are synthetic.

## 🔗 Related Documents

- [`global-cfg`](map/global-cfg.md) (`.osn` scenarios), [inventory](inventory.md)
- OPTS-116 (`docs/planning/issues/tasks/OPTS-116-reader-html.md`)
