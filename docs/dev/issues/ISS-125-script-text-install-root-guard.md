# ISS-125: Script-text path resolver ignores the install root

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-125 (found while applying the ISS-109 reject-not-clamp decision, 2026-11-27) |
| **Severity** | minor (a script reference could read a file outside the install; no known case does) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | fixed in `f7646d92` (`fix(opts-bevy): guard the script-text resolver at the install root`), recorded in `fc02f7c3` (`docs(ISS-125)`); both on `master` (decision [0052](../../decisions/0052-issue-status-and-adr-0016-corrections.md)) |

## Problem

`resolve_path` in `crates/opts-bevy/src/script_text.rs` resolved a script's texture or text
reference (`STLoadTex`, the `[matl_freetex]` variables, the colour textures of script textures)
by walking its components from a search folder. A `..` called `parent()` with no check, so a
reference could climb above the OMSI install root and read a file outside the install. It was the
one resolver that did not go through `opts-omsi-reader`, which rejects such an escape (ISS-109).

## Goal

The script-text resolver applies the ISS-109 rule: a `..` that climbs above the install root is
rejected (`None`, logged on `opts_omsi_reader::escape`), never clamped.

## Fix

- `resolve_path(root, base, rel)` takes the install root. It composes the base crate's
  `escapes`, `reject_escape` and `find_file` against the root, the same rule as
  `OmsiInstall::find_in`.
- Callers pass the root they already hold: `VehicleHostContext::install_root` (the `STLoadTex`
  path, from the vehicle and AI-script engines' `job.install`); `FreeTextureBinding::root`; and
  `ColourSource::root` (`opts-vehicle-script-texture`).
- `STLoadTex` with a texture base but no root resolves nothing (fail closed).

## Evidence

From the ISS-109 survey: 66 escaping references in 20 files in the install. 45 of them would land
on a real file inside the install if clamped; none resolves to an existing file outside the
install. Rejection is therefore the safe rule.

## Done when

- `resolve_path` takes the root, and no `..` in a script reference climbs above it (grep: no
  `parent()` call left in `script_text.rs`).
- Tests in `crates/opts-bevy/tests/script_text_paths.rs`: an in-root `..` resolves; an escape
  above the root returns `None` although a file of that name exists outside the root. The
  resolver returns a path and never file contents, so a `None` means nothing outside was read.
