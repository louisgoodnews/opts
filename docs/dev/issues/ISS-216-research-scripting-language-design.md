# ISS-216: Research: scripting language design

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../src/roadmap/phase-22/M-0202.md) |
| **Status** | open: proposed 2026-12-25 |
| **Area** | scripting language, runtime, editor (no code yet) |
| **Kind** | research |

## Summary

Design a language that is versatile and easy to learn: syntax, types, error model, how a script names game objects, how it is kept safe, and how beginners and experts both use it. Compare at least three families (for example a Lua-like, a Python-like and a declarative rule language). OMSI's script syntax is out of bounds: use the existing vehicle and const files only to infer what behaviour is needed (ADR-0002).

## Acceptance criteria

- A report compares at least three language families with a recommendation.
- The recommended syntax is written as examples for three cases: a vehicle script, a person script, an object script.
- Every OMSI-derived fact is named with its source and how it was obtained.
