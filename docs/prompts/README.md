# Prompts

Prompts that set up a whole session, taken over from the template project. The prompts for single steps of the
milestone workflow (P-000 to P-1015) are in [docs/dev/prompts/](../dev/prompts/README.md) and stay there.

| Prompt | Use it to |
| :--- | :--- |
| [deploy-continuously.md](deploy-continuously.md) | Work through the board and the priority list with deployed agents until it is done |
| [standard-crates.md](standard-crates.md) | Create the three standard crates (`opts-cli`, `opts-logging`, `opts-debugging`) for a project or a new one |

A prompt never overrides [CLAUDE.md](../../CLAUDE.md), the [rules](../rules/README.md) or the
[agent contract](../agents/CONTRACT.md). It delegates work within them.
