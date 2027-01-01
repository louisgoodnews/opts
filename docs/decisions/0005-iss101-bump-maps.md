# 0005: Bump-map loading is built inside OPTS-101

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | owner |
| **Scope** | OPTS-101 |

## Context
`[matl_bumpmap]` was parsed but never loaded, so a dangling bump map had no fallback to test.

## Options
1. Report-only for now; bump-map loading later as its own issue.
2. Build bump-map loading inside OPTS-101 and test its fallback and report-once paths.

## Decision
Option 2, the owner's answer. Commit dfc7c169 binds the bump map through the same lookup as diffuse textures.

## Consequences
The bump factor is not applied, and the texture is decoded as sRGB. The look is an open in-game check, because affected vehicles may look different.
