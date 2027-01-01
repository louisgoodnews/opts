---
id: OPTS-335
type: task
title: "Add rustfmt.toml with width 100 and Unix newlines; the edition stays 2021 until the owner decides"
status: done
resolution: completed
priority: low
severity: null
milestone: null
epic: OPTS-152
blocked_by: []
relates_to: [OPTS-333]
commits: [e2241058]
labels: [tooling, template]
created: 2027-01-01
updated: 2027-01-01
---

# OPTS-335: Add rustfmt.toml with width 100 and Unix newlines; the edition stays 2021 until the owner decides
## Description

The template pins its formatter in `rustfmt.toml` (`edition = "2024"`, `max_width = 100`, `newline_style = "Unix"`). OPTS has no rustfmt file. Its crates use **edition 2021**, so the template's edition line must not be copied: it would format the crates by 2024 rules. This ticket adds `max_width = 100` and `newline_style = "Unix"` and pins `edition = "2021"` to match the crates. Moving the crates to edition 2024 is a separate decision (not yet raised). Found by [OPTS-333](../../../dev/research/iss333-template-comparison-2027-01-01.md).

## Done when

- [x] `cargo fmt --all -- --check` on master is run before the change and its result recorded: zero differences with the default settings (`/home/user/opts-scratch-logs/report/iss335-fmt-before.txt`).
- [x] `rustfmt.toml` is added with `edition = "2021"`, `max_width = 100`, `newline_style = "Unix"`. The check finds zero differences with these settings, so the change is settings only and no file is reformatted.
- [ ] The merge check of CLAUDE.md §4 passes on the commit (`15-format` included).

## Notes

- Formatting only. It changes no behaviour.
