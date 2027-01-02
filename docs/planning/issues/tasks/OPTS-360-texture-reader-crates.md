---
id: OPTS-360
type: task
title: "Move texture decoding out of opts-bevy into reader crates"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-109, OPTS-095]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-360: Move texture decoding out of opts-bevy into reader crates

## Description

Give `.dds`, `.bmp` and `.tga` decoding a Bevy-free home on the binary branch of the reader foundation, so that
`opts-bevy` (`crates/opts-bevy/src/model/texture_load.rs` and the material code) no longer decodes file formats
([decision 0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md), OPTS-109 Q3).
The owner assigns the milestone.

## Done when

- [ ] The decoding lives in a crate with no Bevy dependency, with a crate-graph row
- [ ] `opts-bevy` only turns decoded data into engine assets
