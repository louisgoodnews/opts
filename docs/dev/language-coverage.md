# Language coverage register

Every new OPTS feature must be controllable from the scripting language (Definition of Done, item 12 in the
[board](../planning/BOARD.md); design in [ADR-0061](../src/adr/0061-vbl-as-a-language.md)). The host interface does not
exist yet. Until it does, whoever builds a feature adds a row here. The rows become the `opts` library.

One row per feature:

- **Reads**: what a script can ask for, with units.
- **Operations**: what a script can make it do.
- **Options**: what is fixed when a thing is loaded.
- **Phase**: `build`, `tick` or `event`.

| Date | Feature (milestone) | Domain | Reads | Operations | Options | Phase |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |

No feature has been entered since the rule began on 2026-12-31. Features from before that date are collected when their
domain is built (ADR-0061, order of work, step 5).
