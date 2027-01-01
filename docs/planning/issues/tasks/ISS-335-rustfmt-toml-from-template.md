---
id: ISS-335
type: task
title: "Add rustfmt.toml with width 100 and Unix newlines; the edition stays 2021 until the owner decides"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: ISS-152
blocked_by: []
relates_to: [ISS-333]
commits: []
labels: [tooling, template]
created: 2027-01-01
updated: 2027-01-01
---

# ISS-335: Add rustfmt.toml with the template's settings (edition 2024, width 100, Unix newlines)
## Description

The template pins its formatter in `rustfmt.toml` (`edition = "2024"`, `max_width = 100`, `newline_style = "Unix"`). OPTS has no rustfmt file. Its crates use **edition 2021**, so the template's edition line must not be copied: it would format the crates by 2024 rules. This ticket adds `max_width = 100` and `newline_style = "Unix"` and pins `edition = "2021"` to match the crates. Moving the crates to edition 2024 is a separate decision (not yet raised). Found by [ISS-333](../../../dev/research/iss333-template-comparison-2027-01-01.md).

## Done when

- [ ] `cargo fmt --all -- --check` on master is run before the change and its result recorded.
- [ ] `rustfmt.toml` is added with `edition = "2021"`, `max_width = 100`, `newline_style = "Unix"`. If the check finds differences, the change is formatting only and it is listed in the commit.
- [ ] The merge check of CLAUDE.md §4 passes on the commit (`15-format` included).

## Notes

- Formatting only. It changes no behaviour.
