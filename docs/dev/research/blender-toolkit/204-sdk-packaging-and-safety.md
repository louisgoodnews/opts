# R-204: SDK packaging, agent context, safety and licensing

Story: [OPTS-204](../../../planning/issues/tasks/OPTS-204-sdk-packaging-agent-context-and-safety.md) · Milestone [M-0201](../../../src/roadmap/phase-21/M-0201.md) · Epic [OPTS-200](../../../planning/issues/epics/OPTS-200-blender-agent-toolkit-epic.md)

## Summary

1. Ship a small, versioned SDK: a primer of about 8 KB plus on-demand topic files; do not ship the full format docs (about 1 MB) or any Blender binary.
2. An agent gets four tools: `doc_read`, `doc_search`, `blender_run` (sandboxed) and `asset_validate`; the Blender run is the only step with real risk.
3. Run every Blender job in a no-network, single-output-directory sandbox with a pinned Blender and Python version; treat a `bpy` script as untrusted code.
4. Licensing: the `bpy` wheel is GPL-3.0 per PyPI, so OPTS calls it as an external tool and never bundles it; third-party add-ons are not bundled.
5. Owners must decide the sandbox target OS, the Blender pin and whether OPTS docs under CC BY-SA sources may be restated; see Owner decisions.

## SDK contents

Sizes are estimates unless marked "measured". Token figures use about 4 characters per token.

| Item | Source | Est. size | Ship? |
| :--- | :--- | :--- | :--- |
| Primer: workflow, rules, tool list, definition of done | new, written for agents | 6–10 KB | Yes, always loaded |
| Content index: one line per content type and file | generated from `docs/src/formats/` | 2–4 KB | Yes, always loaded |
| Object / vehicle / interior specs (excerpts) | `docs/src/formats/` | 20–60 KB each | Yes, retrieved per type |
| O3D chunk reference | `docs/src/formats/binary/o3d.md` (measured 66 KB) and `o3d-chunks.md` (measured 3.7 KB) | about 70 KB | Yes, retrieved on demand |
| Texture rules | `docs/src/formats/textures.md` (measured 18 KB) | about 18 KB | Yes, on demand |
| Blender API cheat sheet for OPTS (own words) | new | 15–25 KB | Yes, on demand |
| Validator error catalogue | from OPTS-203 | about 10 KB | Yes, on demand |
| Example scripts (3–5 short ones, own code) | new | 5–20 KB | Yes, on demand |
| Full format docs (`docs/src/formats/`, measured 0.99 MB) | repo | about 250k tokens | No: too large; index only |
| Blender binary, `bpy` wheel | Blender Foundation / PyPI | 200–380 MB per platform (PyPI release about 1.2 GB) | No: user installs; OPTS pins a version |
| Third-party add-ons | various | varies | No |
| OMSI assets or binaries | none | none | Never (ADR-0002) |

Total always-loaded payload: about 10–14 KB. Total shipped docs excluding the index: about 200–250 KB.

## Context budget

- An agent can hold the always-loaded primer and index (about 3–4k tokens) plus a few retrieved topics (each 5–15k tokens) without crowding out the task. Estimate: keep the working set under about 40k tokens.
- Retrieve on demand: any format spec, the O3D chunk tables, texture rules, the API cheat sheet and validator messages. Each `doc_read` returns one section, not a whole file.
- Never load: the full format tree, the bpy API reference (use `doc_search` and the installed `bpy` introspection), or the Blender manual.
- Size guard: a CI check (new module in `scripts/ci/checks/`) fails when the always-loaded payload exceeds 16 KB or a single topic exceeds 60 KB.

## Tool API (proposed)

| Tool | Input | Output | Side effects |
| :--- | :--- | :--- | :--- |
| `doc_read` | topic id, optional section | Markdown, max 60 KB | None |
| `doc_search` | query | up to 10 hits: topic, section, one line | None |
| `blender_run` | script path inside the job folder, timeout, seed | exit code, stdout/stderr (truncated), output file list with hashes | Writes only to the job output folder |
| `asset_validate` | output file path, content type | pass/fail, error list with codes | Read only |

Scripts go in as files, not as inline strings, so the run log names what ran.

## Safety model

| Risk | Control | Residual risk |
| :--- | :--- | :--- |
| Script reads user files (SSH keys, documents) | Run in a sandbox with only the job folder and read-only SDK mounted; no home directory | Sandbox escape bugs in the sandbox tool; mitigated by the OS (see below) |
| Script writes outside the job folder | Job folder is the only writable mount; output path checked after the run | Symlink tricks inside the folder; reject symlinks in output |
| Network access (exfiltration, downloading code) | No network namespace (`--network none` in a container; `unshare -n` on Linux); disable add-on auto-loading | Blender may open no sockets, but on Windows and macOS the no-network control is weaker; needs testing |
| Subprocess (`os.system`, `subprocess`) | Sandbox has no shell and a minimal PATH; seccomp or `no_new_privs` on Linux; process limit | A script can still run Blender's own binaries inside the sandbox |
| Auto-run of embedded Python in `.blend` files | Start Blender with factory settings and `--python-use-system-env` off; never open a user `.blend` through the tool | Low if the flag is honoured in the pinned version (verify) |
| Resource exhaustion (CPU, memory, disk) | Wall-clock timeout, memory limit (cgroup or job object), output size cap | Denial of the local machine, bounded by limits |
| Malicious or buggy script output corrupts content | Validator runs before any file leaves the job folder; the agent cannot promote an unvalidated file | Validator gaps (OPTS-203) |
| Prompt injection from docs or assets | Docs are data; tools never execute doc content | Model may still be misled into bad scripts; review by validator and human |
| Licence contamination | Only OPTS-written scripts and docs; no add-on code; checks in section Licensing | Community legal opinion on add-on derivative works is unsettled |

Static pre-scan of scripts (flag `import os`, `subprocess`, `socket`) is a hint for the reviewer, not a security boundary.

## Licensing

| Component | Licence | May bundle | May call | Source |
| :--- | :--- | :--- | :--- | :--- |
| OPTS docs and scripts | MIT OR Apache-2.0 | Yes | Yes | `LICENSE-MIT`, `LICENSE-APACHE` in repo |
| Blender application | GPL (Blender's page states GPL-2.0-or-later; not re-verified: blender.org unreachable) | No | Yes, as a separate program run in a job | Blender licence page (not fetched) |
| `bpy` PyPI module | GPL-3.0 (PyPI metadata for 5.0.0; Python `==3.11.*`) | No | Yes, as an installed external tool; do not vendor it into the SDK | [pypi.org/project/bpy/5.0.0](https://pypi.org/project/bpy/5.0.0/) |
| Blender add-ons and extensions | Blender FAQ: scripts that use the Python API must be GPL if shared; the extensions platform requires GPL (manual wording differs by version) | No | Only if installed by the user; never bundle | [WebSearch summary of Blender FAQ and devtalk](https://devtalk.blender.org/t/about-licensing-google-v-oracle-and-blender-addons-is-this-true/18358/43) (blender.org not fetched) |
| OPTS's own `bpy` scripts | Chosen by OPTS (MIT OR Apache-2.0) | Yes, if they use no Blender code copied in; they call the API, which is the open question | Yes | Decision needed (see Owner decisions) |
| Blender-O3D-IO add-on | GPL (per ADR-0002 and `docs/src/formats/binary/o3d.md`) | No: read for structure only | Only as an external reference | ADR-0002 |
| OMSI community wiki (facts) | CC BY-SA 4.0 (per `docs/src/formats/textures.md`) | Facts restated only, no copied text | Link | `textures.md` line 207 |
| Blender manual text | CC BY-SA 4.0 (from memory; not verified this session) | No verbatim text | Link | not fetched |
| Python runtime (inside `bpy`) | PSF licence (from memory) | Only via the wheel | Yes | not verified |
| NumPy, if used by scripts | BSD-3-Clause (from memory) | Only if shipped; prefer not to | Yes | not verified |

Position for the report: an OPTS SDK may bundle its own docs and its own scripts. It must not bundle `bpy`, Blender, any add-on, the Blender manual text or OMSI material. It may call Blender and `bpy` as separate tools that the user installs. Whether OPTS's own scripts that call `bpy` must be GPL is not settled. The conservative path is to keep those scripts in a separate, GPL-compatible package if the owner wants to ship them.

## Determinism

- Pin the Blender version and the Python version in the SDK manifest (for `bpy` 5.0.0, Python 3.11 only).
- Set `random.seed` and `mathutils` noise seeds from the job's seed argument; fix Cycles sample counts and seed.
- Export with fixed options; sort every list before writing; strip timestamps and absolute paths from files.
- Record SHA-256 of each output in the job log; a re-run with the same inputs must give the same hashes on the same platform.
- Residual: floating point and GPU drivers can differ across OS and hardware, so the CI check compares hashes per platform, not across platforms.

## Recommendation

1. Package the SDK as a versioned folder: `sdk/primer.md`, `sdk/index.json`, `sdk/topics/*.md`, `sdk/examples/`. Enforce the size budget in CI.
2. Expose the four tools in section Tool API; all Blender runs go through `blender_run`.
3. Run Blender only in a no-network sandbox with one writable job folder. On Linux use a container or `unshare`; on Windows and macOS, test the no-network control before claiming it.
4. Pin Blender and `bpy` by version and hash; the SDK installs them on demand and never redistributes them.
5. Ship only OPTS-written docs and scripts; reference the wiki, manual and add-ons by link.
6. Add a licence check to the SDK build: fail on any file from `docs/src/formats` copied verbatim beyond a short quote, and on any binary or wheel in the SDK tree.

## Owner decisions

1. Which OSes must the sandbox support on day one? Recommendation: Linux first; Windows and macOS only after a tested no-network control.
2. Is OPTS willing to ship its own `bpy` scripts under MIT OR Apache-2.0, given the open GPL question? Recommendation: ship them in a separate package, or call them as user-run scripts, until a lawyer reviews it (ADR-0002 says a lawyer must be consulted before distribution).
3. Blender version pin and upgrade policy. Recommendation: one pinned version per OPTS release.
4. Are restated facts from CC BY-SA sources acceptable in the SDK? Recommendation: yes for facts, with attribution in the topic file.

## What I could not verify

- blender.org, projects.blender.org and docs.blender.org did not resolve from this session, so the Blender licence, the FAQ text and the extension licence rules are from search summaries, not the pages.
- The `bpy` licence is GPL-3.0 per PyPI for 5.0.0; the Blender application licence version (GPL-2.0-or-later vs GPL-3.0) is unresolved and needs the official page.
- Licences of Python and NumPy, and the Blender manual's CC BY-SA version, are from memory.
- Sandbox behaviour (no-network, subprocess blocking) was not tested; no Blender was run and no build was made.
- Token and size figures for proposed topics are estimates; only the listed docs were measured.
- Whether `bpy` honours auto-run blocking in the pinned version is unverified.

## Sources

- Repo: `LICENSE-MIT`, `LICENSE-APACHE`; `docs/src/adr/0002-clean-room-policy.md`; `docs/src/formats/binary/o3d.md` (66 KB), `docs/src/formats/binary/o3d-chunks.md` (3.7 KB), `docs/src/formats/textures.md` (18 KB, line 207 on CC BY-SA); `docs/src/formats/` (0.99 MB total, measured); `CONTRIBUTING.md` line 157 (GPL add-ons not copied); `docs/dev/issues/OPTS-200` to `OPTS-204`; `docs/src/roadmap/phase-21/M-0201.md`.
- [PyPI: bpy 5.0.0](https://pypi.org/project/bpy/5.0.0/) (licence GPL-3.0; Python 3.11; wheel sizes).
- [Blender devtalk: About licensing, Google v. Oracle and Blender add-ons](https://devtalk.blender.org/t/about-licensing-google-v-oracle-and-blender-addons-is-this-true/18358/43) (summary of Blender FAQ position and open dispute).
- [Blender FAQ](https://www.blender.org/support/faq/) (cited via search summary only; not fetched).
- [Blender manual issue 104850](https://projects.blender.org/blender/blender-manual/issues/104850) (not fetched; search result only).
