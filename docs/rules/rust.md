# Rust rules

The full text is [standards.md](../src/contributing/standards.md), parts 2 and 3. This page is the list to
check a change against.

## Format, lints, size

- `cargo fmt` formats the code, and Clippy passes with `-D warnings` on all targets and features. *(script)*
- `#[allow(...)]` is scoped to the smallest item and has a comment with the reason.
  `#[allow(dead_code)]`, `#[allow(clippy::all)]` and crate-level allows are forbidden.
- A `.rs` file has at most 150 lines of code (comments and blank lines not counted, tests counted), a
  function at most 80. Files and functions that were over the limit are listed in
  `docs/dev/structure-known.txt` and `docs/dev/function-known.txt` and may only shrink. *(script)*

## Errors, panics, unsafe

- Library code MUST NOT panic on bad input: no `unwrap()`, `expect()` or `todo!()` outside tests (2.1).
- Library errors are `thiserror` enums. `Box<dyn Error>` and strings are not public error types (2.2).
- `unsafe_code` is denied for the workspace. The exceptions and their conditions are in standards 2.10.
- Log with `tracing`, never with `println!` (2.9).

## Ownership and API

- Take `&str` and `&[T]`, not `&String` and `&Vec<T>` (2.8). A `.clone()` is a choice, not a way around the borrow
  checker (2.5).
- Items are private by default. Every public item has rustdoc, and every module starts with `//!`
  (Definition of Done 4 and 5). Rustdoc passes with `-D warnings`. *(script)*

## Crates and layers

- Dependencies follow the layers and the crate table of [CONTRIBUTING.md](../../CONTRIBUTING.md): L0 logging,
  L1 types and formats, L2 engine-agnostic crates, L3 executables. `scripts/crate_graph.py` checks the graph
  page. *(script)*
- `opts-omsi` and `opts-model` never depend on each other.
- Bevy is a direct dependency only of the crates that CLAUDE.md section 9 and CONTRIBUTING.md name.
- `opts-core` is a temporary facade. Do not add code to it.
- New uses of OMSI types outside the importer fail `scripts/omsi_uses.py`. *(script)*

## Dependencies

- Add a crate only when the standard library or a crate already in the workspace cannot do the job. Record
  the choice in [docs/decisions/](../decisions/README.md).
- Licences, bans, sources and advisories are checked by `cargo deny`. *(script)*
- `Cargo.lock` is committed and matches the manifests. *(script)*

The three standard crates of the template exist as `opts-cli`, `opts-logging` and `opts-debugging`
([OPTS-152](../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md)).
