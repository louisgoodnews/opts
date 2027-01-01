# 0008: Bundle the font licence texts; migrate rusqlite now

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | owner (both answers) |
| **Scope** | OPTS-010 |

## Context
`cargo deny check advisories` fails on ten advisories. Two have a semver-compatible fix (`url` 2.5.9, `bevy_image` 0.20.1 for `ruzstd` 0.9.1). RUSTSEC-2026-0459 (libsqlite3-sys via rusqlite 0.31) has no compatible fix. The bundled fonts (OFL 1.1, Bitstream Vera) are named in Help > About, but their full licence texts are not shipped with the binary, which OFL 1.1 requires.

## Options
- Licences: bundle the full texts (chosen) or defer and record the gap.
- rusqlite: defer and document (research memo) or migrate now (chosen).

## Decision
Bundle the full licence texts with the binary and in Help > About. Migrate rusqlite now. Keep documented exceptions for the unmaintained crates, with their reasons in deny.toml.

## Consequences
A breaking rusqlite migration touches the catalogue, settings and game save code; round-trip tests are required.
