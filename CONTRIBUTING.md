# 🤝 Contributing to OPTS

First off, thank you for considering contributing to OPTS! It is people like you who will make an open-source public transport simulator a reality.

This document outlines the philosophy, standards, and processes for contributing to the project. By participating, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

---

## 📖 The OPTS Way: Documentation-Driven Development

OPTS is not just a coding project; it is a reverse-engineering and documentation project. We follow **Documentation-Driven Development (DDD)**.

**The golden rule:** *Write the specification before the implementation.*

If you want to add a new feature, parse a new OMSI format, or change the architecture, you must first write or update the corresponding documentation in `docs/`. Once the documentation is approved, you can write the code to implement it.

---

## 🚀 Getting Started

### Prerequisites
- **Rust:** Install [rustup](https://rustup.rs/); it installs the toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml).
- **Python 3.11 or newer:** for the local CI.
- **Git:** For version control.
- **OSM/GTFS Data (Optional):** Useful for testing simulation logic.

### Setup
1. **Fork the repository** on GitHub.
2. **Clone your fork** locally:
   ```bash
   git clone https://github.com/louisgoodnews/opts.git
   cd opts
   ```
3. **Build the workspace** to ensure everything compiles:
   ```bash
   cargo check
   ```
4. **Run the documentation server** to read the specs:
   ```bash
   cargo install mdbook
   mdbook serve docs
   ```

---

## 🗂️ Workspace Structure

OPTS is organized as a Cargo workspace. Please ensure your contributions go into the correct crate:

| Crate | Layer | Purpose | Dependencies Allowed |
| :--- | :---: | :--- | :--- |
| `opts-logging` | L0 | Structured logging, non-blocking writers, subsystem routing, panic hook. | Zero internal OPTS dependencies |
| `opts-types` | L1 | Shared geometry, tile-grid and install-relative path rules used by both the legacy readers and the native model. No file formats. | `glam`, `tracing` |
| `opts-l10n` | L1 | Localisation without the engine: Fluent-subset parser, language packs, checks. | `serde_json`, `directories` |
| `opts-gltf-rules` | L1 | OPTS glTF importer rules (OPTS-213): pure checks of a Blender-exported `.glb` (bounds, pivot, footprint, counts, budgets). No Bevy, no file access. | `serde_json`, `thiserror` |
| `opts-omsi` | L1 | **Leaf adapter**: the legacy OMSI readers and the OMSI-shaped data they fill. Zero Bevy, zero file I/O. | `glam`, `opts-wav`, the `opts-omsi-*` reader crates |
| `opts-model` | L1 | The native content model and its TOML form. Knows nothing of OMSI. | `opts-types`, `serde`, `toml`, `thiserror` |
| `opts-edit` | L2 | The editor's document layer: native tile documents, moves with undo, the native load and the atomic save (`io` is the only module with file access). No Bevy. | `opts-model`, `thiserror` (dev: `opts-importer`, `sha2`, `tempfile`) |
| `opts-importer` | L1 | Turns `opts-omsi` output into `opts-model` values; the only crate that knows both. Also the install-relative lookup (`install`: `find_file`, `walk`, `list_dir`, re-exported from `opts-omsi-reader`). | `opts-omsi`, `opts-model`, `opts-omsi-reader`, `glam` |
| `opts-core` | L1 | **Temporary facade** re-exporting `opts-omsi` and `opts-l10n` at the old paths. No code of its own; do not add any. | `opts-omsi`, `opts-l10n` |
| `opts-sim` | L2 | Engine-agnostic vehicle simulation logic, kinematics, drivetrain; re-exports the script VM. Zero Bevy. | `opts-model`, `opts-sim-passengers`, `opts-sim-pedestrian`, `opts-sim-powertrain`, `opts-sim-rail`, `opts-sim-script`, `glam`, `serde`, `bincode`, `tracing` (dev: `opts-importer`, `opts-kinematic`, `serde_json`) |
| `opts-sim-powertrain` | L2 | Electric drive as a pure model: traction battery, inverter, electric motor, brake blending (decision 0102). Zero Bevy, no file I/O. | `serde`, `thiserror`; no OPTS crate |
| `opts-sim-script` | L2 | The OMSI script engine (compiler and stack machine), split out of `opts-sim` (OPTS-066). Zero Bevy. | `opts-importer`, `opts-model` |
| `opts-script-lang` | L2 | Language service of the OPTS scripting language (M-0202): lexer, parser and diagnostics. No Bevy, no file I/O. | `thiserror` |
| `opts-traffic` | L2 | AI road traffic, lane graph from OMSI paths, car following, conflict zones. Zero Bevy. | `opts-types`, `opts-traffic-lanes`, `opts-traffic-weather`, `opts-car-following`, `opts-signals`, `opts-vehicle-traits`, `glam` |
| `opts-catalogue` | L2 | Scans local OMSI directories into a searchable asset catalogue. Zero Bevy. | `opts-importer`, `opts-model`, `opts-types`, `rusqlite`, `rayon`, `thiserror`, `tracing` |
| `opts-hardware` | L2 | Privacy-respecting hardware capability detection and preset defaults. Zero Bevy. | `serde`, `serde_json`, `sysinfo` |
| `opts-gui` | L2 | Material Design 3 GUI widget library, design tokens, layout primitives. | `bevy`, `opts-l10n`, `accesskit`, `arboard`, `chrono`, `image`, `ron`, `serde`, `tracing` |
| `opts-bevy` | L2/L3 | Bevy plugin, 3D asset loaders, coordinates, ECS vehicle physics bridge, control server. | `bevy`, `opts-core`, `opts-importer`, `opts-model`, `opts-sim`, `opts-traffic`, `opts-cli`, `opts-logging`, its helper crates (see its `Cargo.toml`) |
| `opts-game` | L3 | The main interactive simulator executable that ties everything together. | Any engine crate (see its `Cargo.toml`); `opts-importer` as a dev-dependency only |
| `opts-cli` | L3 | Command-line client for remote controlling a running simulator via JSON-RPC; also holds the game's arguments and the protocol types, which `opts-bevy` and `opts-game` use. | `clap`, `clap_complete`, `rustyline`, `directories`, `serde`, `serde_json` |
| `opts-tools` | L3 | Developer CLI utilities: `opts-tools inspect`, `hardware report`, `image-metrics` and `l10n`. | `opts-core`, `opts-hardware`, `opts-l10n`, `image`, `serde_json` |
| `opts-benchmark` | L3 | Performance profiling harness and off-screen scenery object verification. | Any engine crate, including `opts-game` (see its `Cargo.toml`) |

**Keeping the code navigable:** the maximum is **150 lines of code per `.rs` source file** (comments and blank lines not counted; test code counts) and **80 lines of code per function**, both measured by `scripts/structure_audit.py` ([standards 3.7](docs/src/contributing/standards.md)). The 150-line limit covers test and example files too (`crates/*/tests/`, `crates/*/examples/`). Existing files over 150 lines are grandfathered in `docs/dev/structure-known.txt`. `./scripts/local-ci.sh` runs `scripts/structure_audit.py check`, a ratchet over `docs/dev/structure-known.txt`: known big files may only shrink, a new file over the limit fails. At the end of every development cycle, and before every public release, a **refactoring cycle** ([Phase 999](docs/src/roadmap/phase-999/README.md), prompt [P-1015](docs/dev/prompts/process/P-1015-refactoring-cycle.md)) cleans up without changing behaviour; its release gate is in [`release-process.md`](docs/src/contributing/release-process.md). Do not refactor while implementing a feature: note a structural problem on the BOARD.

**⚠️ Important Boundary Invariants:**
- `opts-types`, `opts-omsi`, `opts-model`, `opts-sim`, `opts-traffic`, `opts-catalogue`, and `opts-hardware` must **never** depend on Bevy. `opts-types`, `opts-omsi` and `opts-traffic` also perform no file I/O.
- **Legacy vs. native ([ADR-0014](docs/src/adr/0014-data-model-separation.md)):** `opts-omsi` is a leaf adapter and `opts-model` knows nothing of OMSI; they never depend on each other, only on `opts-types`. `opts-bevy`, `opts-sim`, `opts-traffic`, `opts-gui` and `opts-catalogue` must **never** depend on `opts-omsi` (directly or through the `opts-core` facade) in new code: a new import of `opts_omsi` or `opts_core::formats` in those crates fails `scripts/omsi_uses.py`, which counts the **uses** of OMSI types (occurrences, so moving code does not change the number) against `docs/dev/omsi-uses-known.txt` (the numbers may only fall). `opts-game` is the composition root and may wire the OMSI source through `opts-importer`.
- `opts-logging` must **never** depend on any OPTS internal crate.
- Bevy is a direct dependency only of `opts-bevy`, `opts-gui`, `opts-game`, `opts-bevy-core` (which re-exports it for the leaf crates), `opts-game-state`, `opts-ambient-occlusion` and `opts-anti-alias`.

---

## 🛠️ How Can I Contribute?

### 🐛 Reporting Bugs
- Check the existing GitHub Issues to see if the bug has already been reported.
- If not, open a new issue using the **Bug Report** template.
- Include: Steps to reproduce, expected behavior, actual behavior, and your OS/Rust version.

### 💡 Suggesting Enhancements
- Open a GitHub Issue using the **Feature Request** template.
- Explain *why* this feature is useful and *how* it aligns with the [Roadmap](ROADMAP.md).

### 📝 Writing Specifications (Docs-First)
- If you discover how an OMSI format works, document it in `docs/src/formats/`.
- Follow the "Two-Phase" process outlined in [ADR-0002](docs/src/adr/0002-clean-room-policy.md).
- Include a **Provenance** section at the bottom of your spec citing exactly how you learned the information.
- Follow the **[Defect Tracking Protocol](docs/src/quality/README.md#defect-tracking-protocol-dual-documentation)** when logging undocumented keywords, scrambled meshes, or parser failures discovered in OMSI assets: document technical details in the format spec's Open Questions table (`Q-NNN`) and record the discovery in the content quality registry.

### 💻 Writing Code
- Ensure there is an approved specification or issue for the code you are writing.
- Write unit tests for your code. For parsers, use self-authored (non-copyrighted) test fixtures.
- Run the local CI suite before submitting or committing:
  ```bash
  ./scripts/local-ci.sh      # Linux / macOS
  ./scripts/local-ci.sh --fast   # checks that compile nothing, about 20 seconds
  .\scripts\local-ci.ps1     # Windows PowerShell, same options
  ./scripts/local-ci.sh --os all # also checks the code for Linux, macOS and Windows
  ```
  The modules, options and logs are described in [scripts/ci/README.md](scripts/ci/README.md).
- **Disk:** `target/` grows to over 100 GB with several worktrees. Share one with `CARGO_TARGET_DIR`, and trim it with `cargo clean -p <crate>` or `cargo sweep --time 14` (`cargo install cargo-sweep`).

### 🤖 AI Agent Sessions: One Work Station Each

Several agent sessions may work on the repository at the same time. **Each session must have its own work station**: a separate `git worktree` with its own branch.

```sh
scripts/agent-worktree.sh <topic> [base-branch]   # creates ../opts-wt-<topic> on branch agent/<topic>
```

- Never edit or build in the main checkout while another session might be using it, and never check out a branch that another worktree holds.
- Commit only files your session changed. Before committing, check `git status` and `git diff --cached` for hunks that aren't yours.
- When done, hand the branch back (merge or pull request); the maintainer merges it into `master` ([decision 0009](docs/decisions/0009-merge-flow-master.md)). Remove the worktree afterwards (`git worktree remove ../opts-wt-<topic>`).
- `python3 scripts/checkout_status.py` reports every checkout (main and worktrees) that is behind `origin/master`, and which branches are merged and can be removed (`--fetch` updates the ref first, `--main` checks only the main checkout). It only reports; the owner fast-forwards the main checkout with the command it prints.
- Build directories are large (the shared `target/` was 116 GB on 2026-10-11). A worktree gets its own `target/` by default; point `CARGO_TARGET_DIR` at a shared directory only when no other session is building, because Cargo serialises builds on one directory.

Background: on 2026-10-11 two sessions shared one working tree, and one of them committed the other's unfinished hunks, which did not compile (`7f24124`). See the [critical review 2026-10-11](docs/src/meta/critical-review-2026-10-11.md) (F-001) and [M-0052](docs/src/roadmap/phase-5/M-0052.md).

### 📥 Intake: Every Piece of Work Starts at a Milestone

Nothing is implemented before it has a place on the roadmap. This holds for people and for agents, for a feature request, a field-report item and a defect an agent finds on the way.

1. **Write it down as a numbered item.** A request from the project lead or a tester becomes a row in the current field report (`docs/src/quality/`, `R-nn`); a GitHub issue keeps its number; a defect found during other work is a task in the milestone it was found in. A rough idea is not an item until it is written with what is wanted and how it will be checked.
2. **Give it a milestone.** Either it is a task (or an addendum) of an existing milestone file, or it gets a new milestone: the file under `docs/src/roadmap/phase-N/`, a line in that phase's README, a checklist entry in `ROADMAP.md` (then `python3 scripts/gen_roadmap_copy.py`), and a board entry. `scripts/roadmap_audit.py --check` fails when a field-report row names no milestone (`F01`) or a milestone is missing from its phase page or `ROADMAP.md`.
3. **Put it on the board** (`docs/planning/BOARD.md`) in the same change, and move it to *In Progress* when work starts (the [board rules](docs/planning/BOARD.md)).
4. **Name it in the commit.** A commit that changes behaviour, a format, a spec or the roadmap names its milestone (`M-0123`) in the subject or the body; a fix for a field-report row may name the row (`R-26`) as well. Exempt are formatting-only commits (`style:`), merge commits and commits that only update the board. An agent task that comes from a `P-nnnn` prompt names the milestone the prompt works on.
5. **No milestone, no start.** An agent that is asked for something that fits no milestone first writes the item and the milestone (steps 1 and 2) and says so; it does not implement first and file afterwards. The only exception is a defect that stops the current work: fix it, then file it in the same branch.

To see how well this holds, count the commits that name a milestone:

```sh
git log --no-merges --since=<date> --format=%s | grep -cE 'M-[0-9]{4}'    # named
git log --no-merges --since=<date> --format=%s | wc -l                     # all
```

On 2026-10-18 only 19 of the last 200 non-merge commits on `master` named a milestone ([drift audit](docs/dev/roadmap-audit-2026-10-18.md)); on 2026-10-29 it is 107 of 200. The remaining ones are mostly formatting, board bookkeeping and fixes of reported defects.

### 🔭 Roadmap Review

The dev agent periodically runs a roadmap review (see [`docs/dev/prompts/process/P-1010-roadmap-review.md`](docs/dev/prompts/process/P-1010-roadmap-review.md)) that reconciles the roadmap with the project's current state and suggests new features or improvements. It runs after each phase closes, after every 10 merged milestones, or on request. Suggestions are proposed via checkpoint for maintainer approval before being added to the roadmap, so the roadmap stays a living document.

---

## ⚖️ Legal & Ethical Guidelines (Crucial)

OPTS is strictly bound by **[ADR-0002: Clean-Room Reverse Engineering Policy](docs/src/adr/0002-clean-room-policy.md)**. 

By contributing to this project, you **affirm** that:
1. You have **not** decompiled, disassembled, or reverse-engineered the OMSI 2 executable (`OMSI.exe`) or any of its proprietary binaries.
2. You have **not** copied code from GPL-licensed community projects (like `Blender-O3D-IO`) into OPTS.
3. You are writing your code based solely on the specifications in `docs/src/formats/` or your own black-box observations.
4. You are **not** distributing any copyrighted OMSI assets (`.o3d`, `.sco`, `.dds`, map files) in your Pull Requests.

**If you are unsure whether your contribution violates this policy, please ask in the GitHub Discussions before opening a Pull Request.** We take this very seriously to protect the project and its contributors.

---

## 🎨 Style Guide

### Rust
- **Formatting:** Run `cargo fmt` on all code.
- **Linting:** Run `cargo clippy --all-targets --all-features -- -D warnings`. Fix all warnings.
- **Error Handling:** Use `thiserror` for the error types of library crates (for example `opts-model`, `opts-catalogue`); `anyhow` is used only in `opts-benchmark`.
- **Documentation:** All public items must have rustdoc comments (`///`). Use `#![warn(missing_docs)]` in `lib.rs`.

### Markdown & Documentation Standards
- **Headings:** Use ATX-style headings (`#`, `##`, `###`).
- **Emojis:** Use them in top-level documents (like the Roadmap and Glossary) to improve visual scanning.
- **Links:** Use relative links for internal docs (e.g., `../glossary.md`) and absolute links for external resources.
- **Character Encoding:** All Markdown files (`*.md`) must strictly be encoded in **UTF-8 without BOM** with `LF` line endings. Never save documentation using legacy single-byte encodings (such as Windows-1252, CP866, or CP1251) which causes mojibake.
- **EditorConfig Recommendation:** Configure your editor to enforce UTF-8:
  ```ini
  [*.md]
  charset = utf-8
  end_of_line = lf
  insert_final_newline = true
  ```
- **Encoding Verification:** You can verify all Markdown files in the repository using:
  ```bash
  find docs/ -name "*.md" -exec sh -c 'file "$1" | grep -q "UTF-8" || echo "Not UTF-8: $1"' _ {} \;
  ```

---

## 📬 Pull Request Process

1. **Create a branch:** Use a descriptive name (e.g., `feat/o3d-parser`, `docs/sco-spec`).
2. **Commit your changes:** Write clear, concise commit messages. Reference the issue number if applicable (e.g., `Fixes #42`).
3. **Push to your fork** and open a Pull Request against the `master` branch. (Agents do not push or merge; the maintainer merges into `master` as decision [0009](docs/decisions/0009-merge-flow-master.md) describes.)
4. **Describe the pull request:**
   - Link to the relevant issue or milestone.
   - **Confirm the legal affirmation** of *Legal & Ethical Guidelines* above.
   - Describe how you tested the changes.
5. **Wait for review:** A maintainer will review your PR. We may request changes.
6. **Merge:** Once approved and `scripts/local-ci.sh` passes on the commit, your PR will be merged. GitHub CI is extra information, not the gate. The steps above are run with `scripts/pr-lifecycle.py` (open, advance, merge, reject; see `scripts/prflow/README.md`), which runs the same gate on the exact commit.

**Pre-merge gate:** Before any merge into `master`, a code change is recorded in the build queue: run `python3 scripts/queue/queue.py add` on the commit and commit the entry (CLAUDE.md section 2, [docs/queue/README.md](docs/queue/README.md)). The compile gate is the batch run on `master`, at 250 open entries. `python scripts/local_ci.py --fast --strict` must exit 0 on the merged commit. `scripts/premerge_gate.sh` is the shorter form without tests (Clippy and Rustdoc with `-D warnings` on the HEAD tree) and does not replace the batch run. A change that touches no code needs only the fast check (CLAUDE.md section 2).

---

## 💬 Community

- **GitHub Discussions:** For general questions, ideas, and help.
- **Discord:** [Placeholder for a future Discord invite link]
- **Matrix:** [Placeholder for a future Matrix room]

---

Thank you again for your interest in OPTS. Let's build something amazing together! 🚌
