# OPTS-333: OPTS against the Agentic Starter for Rust, 2027-01-01

Template: `louisgoodnews/agentic-starter-for-rust` at commit `e422ec3`, `TEMPLATE_VERSION` 0.2.0
(cloned to `local/agentic-starter-for-rust`, not tracked). OPTS: `origin/master` at `d01712ba`.
Scope: the top level, the folders decision [0093](../../decisions/0093-template-structure-adopted.md) adopted
(`docs/planning`, `docs/rules`, `docs/agents`, `docs/prompts`, `docs/templates`, `docs/guides`, `scripts/planning`,
`scripts/agents`), and the template's unreleased changes. The template's own sample crates (`crates/cli`,
`crates/logging`, `crates/debugging`, and their sub-folders) are compared in [OPTS-152](../../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md)
and not here.

## 1. Top level

| Item | Template | OPTS | Status | Reason |
| :--- | :--- | :--- | :--- | :--- |
| `.githooks/pre-push` | full check on push | no hook (decision 0077) | **not wanted** | Superseded: CLAUDE.md §2 and the build queue (OPTS-334) replace the per-push gate. |
| `rustfmt.toml` (edition 2024, max width 100, Unix newlines) | present, `edition = "2024"` | missing | **missing, wanted, edition differs** | OPTS crates use edition **2021** (`Cargo.toml` lines 4 and 164). The template's `edition = "2024"` in rustfmt would format differently from the crates. Take only max width and newline rule now; the edition move is a separate owner decision (OPTS-335). |
| `project.toml` (project name for the template scripts) | present | missing | **not wanted** | Read by the template's `scripts/project/`, which is not adopted (0093). |
| `TEMPLATE_VERSION`, `TEMPLATE_CHANGELOG.md` | present | missing | **not wanted** | They version the template, not a project built from it. |
| `examples/`, `benches/`, `tests/` (top level) | present | missing at top level | **not wanted** | Sample code of the template. OPTS keeps tests next to its crates (decision 0059 D3). |
| `CLAUDE.md`, `ROADMAP.md`, `SECURITY.md`, `deny.toml`, `.gitleaksignore` | absent | present | **OPTS-only** | OPTS rules, roadmap and gates. |

## 2. Folders adopted by 0093

| Folder | Template files not in OPTS | OPTS files not in template | Status |
| :--- | :--- | :--- | :--- |
| `docs/planning/` | `ROADMAP.md`, empty `.gitkeep` placeholders, `templates/milestone.md`, `templates/subtask.md` | `ISSUES.md`, `PRIORITY-LIST.md`, `BOARD.md`, `board-intro.md`, `archive/`, the issue files | **adapted**: milestones live in `docs/src/roadmap/` (decision in `docs/planning/README.md`, table row "Milestones are files"); the template's `milestones/` folder is not used. Subtasks are not used (no `issues/tasks/subtasks/`). |
| `docs/rules/` | none | none | **adopted** (same nine files in the template's list, with OPTS text) |
| `docs/agents/` | none | none | **adopted** |
| `docs/prompts/` | `standard-crates.md` | none | **missing, wanted**: the prompt that creates the three standard crates. Rule text exists in `docs/rules/rust.md` (line 46) but not the prompt. See OPTS-336. |
| `docs/templates/` | `item-doc.md` (rustdoc template for items) | `README.md`, `decision.md` | **missing, wanted**: see OPTS-336. OPTS has no item-doc template. |
| `docs/guides/` | `start-a-new-project.md` | none | **not wanted**: it describes building a new project from the template. |
| `scripts/planning/` | `test_planning.py` | `board_view.py`, `migrate_issues.py`, `planning.py` | **adapted**: OPTS runs its planning tests from `scripts/test_planning.py`. |
| `scripts/agents/` | `test_forum.py`, `test_worktrees.py` | their tests in `scripts/` | **adapted**: same tests, other folder. |
| `scripts/` top level | `check.sh`, `check.ps1`, `check-changed.sh`, `generate/`, `template/`, `project/`, `source/`, `merge/` | `local_ci.py`, `locked.py`, `ci/`, and others | **adapted**: OPTS has its own gate (`local_ci.py`, decision 0092 and the `ci/checks` modules). `generate/`, `template/`, `project/` serve the template itself and are **not wanted**. |

## 3. Unreleased template changes (after 0.2.0)

- **Generator** `scripts/generate/generate.py` (creates a new project from the template): **not wanted**; OPTS is not a copy of the template.
- **Two check profiles** (`check.sh --fast` runs all checks except release tests; `--fast` is recorded by the merge gate; the full check runs on push through `.githooks/pre-push`): **adapted**. OPTS has `local_ci.py --fast` and `--changed --strict`, with the merge check of CLAUDE.md §4. The full-on-push part is **not wanted** (see the pre-push row).

## 4. Findings the owner should know

1. The template's full-check-on-push and OPTS's build queue (OPTS-334) pull in opposite directions. The queue wins: CLAUDE.md §2 and §4 already say code is batched.
2. The template's `project.toml` and `scripts/project/` keep the project name in one place. OPTS does not have that; it has no rename task. Not needed now.
3. Version: 0093 does not record which template version it adopted. The template is at 0.2.0 (released 2026-12-25, before 0093 on 2026-12-31), so the adopted state is the 0.2.0 layout plus the unreleased changes above.

## 5. Tickets created from the wanted gaps

- [OPTS-335](../../planning/issues/tasks/OPTS-335-rustfmt-toml-from-template.md): add `rustfmt.toml` with the template's settings, after checking `cargo fmt --check` on master.
- [OPTS-336](../../planning/issues/tasks/OPTS-336-template-prompt-and-item-doc.md): adopt `docs/prompts/standard-crates.md` and `docs/templates/item-doc.md` in OPTS's words, or record why not.

## 6. Decision lines for the not-wanted items

The not-wanted items above are recorded in [0093](../../decisions/0093-template-structure-adopted.md) as an addendum (section "Addendum 2027-01-01, OPTS-333"), so that no one asks again.
