# OPTS scripting language and editor: research reports

Research for [Epic ISS-215](../../issues/ISS-215-epic-opts-scripting-language-and-built-in-editor.md) and [milestone M-0202](../../../src/roadmap/phase-22/M-0202.md). Each report states what it could not verify.

| Report | Story | Question |
| :--- | :--- | :--- |
| [216-language-design.md](216-language-design.md) | [ISS-216](../../issues/ISS-216-research-scripting-language-design.md) | The language: families, syntax, safety, learnability |
| [217-runtime-and-engine.md](217-runtime-and-engine.md) | [ISS-217](../../issues/ISS-217-research-scripting-runtime-and-engine-integration.md) | The runtime, the ECS bindings, determinism and limits |
| [218-editor.md](218-editor.md) | [ISS-218](../../issues/ISS-218-research-built-in-ide-like-editor-for-the-scripting-language.md) | The built-in IDE-like editor |
| [219-strategy.md](219-strategy.md) | [ISS-219](../../issues/ISS-219-strategy-scripting-design-first-slice-and-owner-decisions.md) | One design, the first slice, the owner decisions |
| [225-editor-spike.md](225-editor-spike.md) | [ISS-225](../../issues/ISS-225-editor-spike-500-line-multi-line-buffer-on-bevy-editabletext-written-v.md) | Spike: `EditableText` as a multi-line code buffer |

Clean-room (ADR-0002): the language is designed by OPTS. OMSI's script syntax and text are not reused; the vehicle and const files may be read only to infer behaviour, and the findings are written in our own words.
