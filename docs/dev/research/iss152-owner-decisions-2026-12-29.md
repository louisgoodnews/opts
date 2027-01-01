# OPTS-152: Recommendations for Remaining Owner Decisions

| Metadata | Value |
| :--- | :--- |
| Issue | [OPTS-152](../../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md), [OPTS-192](../../planning/issues/stories/OPTS-192-opts-cli-command-groups.md) |
| Date | 2026-12-29 |
| Base commit | `1d5821c5b` + working-tree Story C/D/L changes |
| Scope | Research & recommendations aligned with `CLAUDE.md`, decisions `0058` / `0059`, and layer boundaries |
| Status | Accepted 2026-12-29 (`app` group, `CrashContext::with_report_sink`, and epic structure implemented; `opts-game` / `opts-bevy` wiring queued as follow-up) |

Tags: `[K]` code fact, `[D]` documented rule or decision.

---

## 1. Context & Constraints

- **Decision 0058 (D4)** `[D]`: `opts-logging` keeps `tracing` and adds no crate; `opts-debugging` is **std-only**; `opts-cli` adds only `clap_complete`.
- **Layer rules (`CLAUDE.md` §9)** `[D]`: `opts-logging` and `opts-debugging` are **L0** crates (never depend on internal OPTS crates). `opts-cli` is **L3** (with `default-features = false` for game crates).
- **2026-12-20 decision (OPTS-152 Story C)** `[D]`: existing control-protocol commands stay under the `control` group; `app` is a separate group whose subcommands are still undecided.

---

## 2. Decision 1: Subcommands of the `app` Group in `opts-cli`

### Question
What belongs in `opts-cli app` now that the 185 control-protocol methods stay under `control`?

### Options
1. **Local lifecycle & status facade (`app status`, `app paths`, `app help`).**
   - `app status`: pings the control socket (exits `0` if reachable, `3` if not) with no extra protocol changes.
   - `app paths`: prints platform data/log/crash/config paths used by OPTS locally (no server needed).
   - `app info`: aliases `version` + `config show` into one summary.
   - Pros: Matches the template's `app` group without duplicating all 185 `control` methods; works cleanly with `--format human|json` and `--dry-run`.
2. **Forward `app` directly to `control` methods (`app start`, `app stop`, `app state`).**
   - Pros: Single entry point for operators.
   - Cons: Duplicates `control`/`shutdown`/`state` and blurs the 2026-12-20 decision separating `app` from `control`.
3. **Drop `app` as a local group and record `control` as OPTS's equivalent in `OPTS-152`.**
   - Pros: Zero speculative surface area; honors the existing 185-method protocol.
   - Cons: Diverges from the template's literal group name `app`.

### Recommendation
**Option 1 (minimal `app status` and `app paths`)**, keeping `control` untouched as the protocol client. It satisfies the template's 5-group contract (`app`, `debug`, `log`, `config`, `version`) with minimal, non-duplicative code and respects `--format json` and exit codes `0..4`.

---

## 3. Decision 2: `opts-debugging` → `opts-logging` Panic & Timing Forwarding

### Question
Story D asks that panics and errors from `opts-debugging` be logged through `opts-logging`, while Decision 0058 (D4) keeps `opts-debugging` **std-only** with zero internal dependencies `[K]`.

### Options
1. **Callback / sink injection (keep `opts-debugging` std-only).**
   - `opts-debugging` exposes callback hooks (already done for `TimingSpan::with_sink` and `timed` `[K]`; add an optional `on_report: Box<dyn Fn(&str) + Send + Sync>` on `CrashContext`).
   - `opts-game` (L3, already depends on both L0 crates) passes a closure that logs via `opts-logging` / `tracing::error!`.
   - Pros: **Fully preserves D4** (zero new dependencies in `opts-debugging`), keeps both L0 crates independent, and avoids circular risk.
2. **Add an optional `opts-logging` dependency behind a Cargo feature in `opts-debugging`.**
   - Cons: Contradicts D4 ("std-only") and adds a cross-L0 dependency edge.
3. **Have `opts-logging` depend on `opts-debugging`.**
   - Cons: Couples logging to debugging for all callers; unnecessary weight when `opts-logging` already has its own `panic.rs` `[K]`.

### Recommendation
**Option 1 (callback/sink injection wired in `opts-game`).** It preserves Decision 0058 (D4) and L0 independence with almost no code.

---

## 4. Decision 3: Umbrella Epic (`OPTS-152`) vs. Three Per-Crate Epics

### Question
Story E0 leaves open whether to keep `OPTS-152` as one umbrella epic or split it into one epic per crate.

### Options
1. **Keep `OPTS-152` as a single umbrella epic** and link `OPTS-192` for `opts-cli`.
   - Pros: Low bookkeeping overhead; most Stories C, D, and L items are now implemented and tested on the branch.
2. **Split into three new epics (`OPTS-xxx` per crate) now.**
   - Pros: Matches the template rule literally.
   - Cons: Creates churn across `BOARD.md`, `ROADMAP.md`, and `M-0182.md` when only a handful of integration items remain.

### Recommendation
**Option 1 (keep `OPTS-152` as the umbrella epic)** and close `OPTS-192` once `app` is decided and merged. Splitting now adds documentation churn with little remaining work left to schedule.

---

## 5. Decision 4: Game-Side `opts-debugging` Wiring in `opts-game`

### Question
`opts-game` currently uses `opts-logging::install_panic_hook` (`panics.log`) rather than `opts-debugging`'s panic hook, and does not yet expose `SnapshotRegistry` or `HealthCheckRegistry` over the control protocol `[K]`.

### Recommendation
Implement in two small follow-up commits once Decision 2 is approved:
1. In `opts-game` startup, install `opts-debugging`'s panic hook writing to the platform crash directory, passing `CrashContext` with redacted settings, `RecentLines` fed from `opts-logging`, and an `on_report` sink forwarding a summary to `tracing::error!`.
2. In `opts-bevy::control`, add read-only `debug.dump` and `debug.check` handlers backed by registered `opts-debugging` providers, and let `opts-cli debug dump --remote` / `check --remote` (or `control debug.dump`) query the live game.

---

## 6. Summary Table

| Decision | Recommended Choice | Aligns With |
| :--- | :--- | :--- |
| `app` group subcommands | Minimal `app status` + `app paths` (keep `control` for protocol) | 2026-12-20 decision, D1, D5, D6 |
| `opts-debugging` → `opts-logging` | Callback/sink injection in `opts-game` (keep `opts-debugging` std-only) | Decision 0058 (D4), L0 boundary |
| Epic structure (Story E0) | Keep `OPTS-152` as umbrella + `OPTS-192` for `opts-cli` | Minimal `BOARD.md` / `ROADMAP.md` churn |
| `opts-game` wiring | Two small commits: panic hook + `debug.dump`/`debug.check` handlers | Incremental merge flow (`CLAUDE.md` §2) |
