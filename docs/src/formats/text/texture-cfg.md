# Texture Property Files — `<texture>.<ext>.cfg`

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text (keyword-based) |
| **File Names** | `<texture file name>.cfg`, e.g. `str_asphdrk.bmp.cfg`, `gras1.dds.cfg` |
| **Parser Crate** | `opts-bevy` (outside the OMSI crates) |
| **Parser Module** | `src/texture/cfg_flags.rs` (`TextureFlags`; reads three keywords) |
| **Encoding** | UTF-8 / ASCII (12,000 of 12,000) |
| **Status** | 🟡 Draft (set 2026-12-31, down from 🟢 Specified): the reader reads three of the four keywords this page specifies; `[terrainmapping]` has no reader. Back to 🟢 needs a reader for it (or a narrower page) and the maintainer review (M-0004, acceptance 4). |
| **Last Updated** | 2026-12-31 |

---

## 📖 Overview

A texture property file sits **next to a texture** and carries the texture's name plus `.cfg`. It does not describe the image; it attaches **behaviour** to it: what kind of surface it is (for tyre sound, grip, rain), whether it gets wet, and whether the terrain maps it.

There are **12,000** of them: `*.bmp.cfg` 7,071, `*.dds.cfg` 4,696, `*.png.cfg` 75, `*.jpg.cfg` 108, `*.tga.cfg` 50. They live in the `Texture` folder and in the `texture` subfolder of scenery objects and splines (`Sceneryobjects/<Pack>/texture/`, `Splines/<Pack>/texture/`). The same name often appears in many packs (`str_asphdrk.bmp.cfg` 441×). A few property files in texture folders carry the `.sli` extension instead (`15m_Pflaster8.bmp.sli`); they use the same keywords. See [`sco-sli-audit.md`](sco-sli-audit.md).

Evidence tags: **[C]** counted over the whole corpus, **[H]** seen in individual files, ❓ unverified. No mutation test in OMSI has been run.

---

## 🔤 General Structure

Keyword file as in [`.sco`](sco.md): `[keyword]` on its own line, parameters on following lines. Whole-file layout varies only by which keywords are present [C]:

| Keyword set | Files |
| :--- | ---: |
| `[surface]` only | 4,623 |
| `[moisture]` + `[surface]` | 2,574 |
| `[moisture]` + `[puddles]` + `[surface]` | 2,372 |
| `[moisture]` + `[puddles]` | 1,876 |
| `[terrainmapping]` only | 314 |
| `[moisture]` only | 216 |
| `[puddles]` + `[surface]` | 18 |
| no keyword (comment only) | 5 |

Some files embed a tutorial (indented lines) listing the surface types; indented keywords there are comments.

---

## 📚 Field Reference

| Keyword | Lines | Uses | Meaning |
| :--- | :--- | ---: | :--- |
| `[surface]` | 1 | 9,588 | **Surface type** number (table below). |
| `[moisture]` | 0 | 7,040 | Flag: the texture **gets wet** (darker/shinier) in rain. |
| `[puddles]` | 0 | 4,266 | Flag: puddles may form on this texture. |
| `[terrainmapping]` | 0 | 312 | Flag: the texture is used as terrain mapping (ground texture). ❓ |

(The census also counts 10, 11 or 19 "lines" for some `[moisture]`/`[puddles]` entries; those are the pasted tutorial text, not parameters.)

### Surface types

From the legend that authors pasted into the files [H]:

| Value | Surface |
| ---: | :--- |
| 0 | asphalt (default) |
| 1 | concrete |
| 2 | cobblestone |
| 3 | dirt |
| 4 | grass |
| 5 | gravel |
| 6 | snow |
| 7 | deep snow |
| 8 | slush |

Distribution of the values actually used (9,588 `[surface]` lines): `6` 2,900; `8` 2,230; `1` 1,883; `0` 1,140; `2` 642; `7` 569; `4` 101; **`15` 44; `5` 23; `16` 20; `3` 14; `11` 8** ❓ — values **above 8** (`11`, `15`, `16`) are not in the legend. [C]

A texture without a property file defaults to ❓ (probably asphalt / dry).

### OPTS handling (M-0121, partial)

`opts_bevy::texture::TextureFlags::parse` reads the keyword lines (`[moisture]`, `[puddles]`, `[surface]` with the value on the next non-empty line), ignores indented lines (the pasted tutorial), and is case-insensitive. `texture_wetness` gives a texture the global wetness only with `[moisture]`. Parsing is covered by synthetic fixtures only; no OMSI file is committed. Not yet wired into model materials (see [weather.md](../../architecture/weather.md) §6).

**Keyword coverage (checked 2026-12-31).** The match in `TextureFlags::parse` has arms for `[moisture]` (`crates/opts-bevy/src/texture/cfg_flags.rs:29`), `[puddles]` (`:30`) and `[surface]` (`:31`) only. `[terrainmapping]` (312 files, Field Reference above) has no arm, so the reader does not read it and nothing in `crates/` names it. This is why the page is 🟡 Draft and not 🟢 Specified. `[terrainmapping]` is out of scope: no milestone needs a reader for it ([decision 0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md), OPTS-103 Q1).

---

## OPTS handling

OPTS reads the file next to each texture the model loader loads (`<texture>.cfg`, `model/moisture.rs`). `[moisture]` makes the material take the global wetness on the model's opaque materials (vehicles and scenery alike); a texture without the flag stays dry. `[puddles]` and `[surface]` are parsed (`TextureFlags`) but not yet used for non-ground objects. ❓ Repaint-replaced textures are keyed by the replacement's name only.

## 🧪 Examples

```
[surface]
6
```

Snow surface (e.g. `WinterSnow/str_gehweg05.bmp.cfg`).

```
[moisture]
[puddles]
```

Wet-capable texture with puddles, surface left at default (e.g. `str_asphdrk.bmp.cfg`).

---

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-TC01 | ~~Meaning of surface values 11, 15 and 16~~ — resolved by the community wiki (see below). | ✅ |
| Q-TC02 | Default surface when no property file exists. | 🟡 Medium |
| Q-TC03 | What `[terrainmapping]` changes. | 🟢 Low |
| Q-TC04 | Are `[moisture]` / `[puddles]` independent? (`[puddles]` without `[moisture]` occurs in only 18 files.) | 🟢 Low |

---

## 🌐 Community Cross-Check (M-0006)

Facts marked 📚 come from the OMSI community wiki (`reboot.omsi-webdisk.de`, CC BY-SA 4.0; facts restated, nothing copied), surface-structure page.

The in-file legend stops at 8; the wiki defines the full range 📚: **0** asphalt, **1** concrete, **2** cobblestone, **3** dirt, **4** grass, **5** gravel, **6** snow, **7** deep snow, **8** slush, **9** ice, **10** water, **11** mud, **12** sand, **13** metal, **14** wood, **15** small cobblestone, **16** interlocking pavers. ✅ Every `[surface]` value in the corpus lies in 0–16, so the previously unexplained values 11 (8 uses), 15 (44) and 16 (20) are mud, small cobblestone and pavers. The type affects vehicle handling, force feedback and sound; a companion `.surf` bitmap (red channel only, ±2 cm) adds fine unevenness (see [community cross-check](../community-crosscheck.md)).

## ✅ Resolved Questions

| ID | Resolution |
| :--- | :--- |
| Q-TC01 | Surface values 9–16 = ice, water, mud, sand, metal, wood, small cobblestone, interlocking pavers (📚). |

---

## 📝 Provenance

- **Community cross-check (M-0006, 2026-10-04):** wiki page `7-oberflaechenstrukturen`; corpus check that all `[surface]` values lie in 0–16.

- **Corpus:** `/…/steamapps/common/OMSI 2/`, entire tree, scanned 2026-10-04. 12,000 files matching `*.{bmp,dds,tga,jpg,png}.cfg`.
- **Techniques:** keyword census (counts, keyword-set tally, `[surface]` value tally) over all of them; hex/text dump of representative files including one with the embedded legend.
- **Not done:** no mutation test (e.g. changing the surface type and driving across it).

---

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed.

## 🔗 Related Documents

- [`.sco`](sco.md), [`.sli`](sli.md), [corpus audit](sco-sli-audit.md)
- [Texture Formats](../textures.md)
