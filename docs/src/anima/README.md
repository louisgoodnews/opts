# Anima: Language Specification

Anima is the language for all OPTS content. The reasons and the big picture are in [ADR-0061](../adr/0061-anima-language.md). These pages say exactly what is correct Anima. Where they and the ADR differ in a detail of the syntax, these pages count.

**Status:** draft, edition `2027`. Nothing on these pages is implemented yet.

| Part | Content | State |
| :--- | :--- | :--- |
| [1. Types and objects](01-types-and-objects.md) | files, names, values, units, types, `struct`, `trait`, `impl`, functions, ownership | reviewed draft 2026-12-31, [OPTS-255](../../planning/issues/tasks/OPTS-255-anima-specification-part-1-types-and-objects.md) |
| [2. Instances](02-instances.md) | `variant`, `fleet`, `instance`, options, modules, places, the order of changes, default instances | reviewed draft 2026-12-31, [OPTS-256](../../planning/issues/tasks/OPTS-256-anima-specification-part-2-instances.md) |
| [3. World](03-world.md) | phases, permissions, budget, shared things, saving and replays, host interface | reviewed draft 2026-12-31, [OPTS-257](../../planning/issues/tasks/OPTS-257-anima-specification-part-3-world.md) |
| [4. Time and rules](04-time-and-rules.md) | results in full, `sequence`, handshakes, state machines, `rules`, `speech`, connections | reviewed draft 2026-12-31, [OPTS-258](../../planning/issues/tasks/OPTS-258-anima-specification-part-4-time-and-rules.md) |

## How to read these pages

- **Must** and **must not** are rules that a compiler checks. Each one names its error code, such as `A104`.
- Code marked `// error A104` must be rejected with exactly this code. These examples become the conformance tests.
- **Open** marks a point that is not decided yet.
- Every need that comes from the behaviour of OMSI content names its source in our own documentation ([ADR-0002](../adr/0002-clean-room-policy.md)). Part 1 has none: it follows from ADR-0061 alone. Part 2 uses the census of set variables.

## Error codes

Anima codes start with `A`, so they cannot be mistaken for the codes of `opts-script-lang` (`L`, `P` and others). The first digit is the part of this specification; `0` stands for text that cannot be read at all (part 1, section 1.13). A code is never reused for another meaning.
