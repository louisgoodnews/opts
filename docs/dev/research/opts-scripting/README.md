# OPTS scripting language and editor: research reports

Research for [Epic ISS-215](../../../planning/issues/epics/ISS-215-epic-opts-scripting-language-and-built-in-editor.md) and [milestone M-0202](../../../src/roadmap/phase-22/M-0202.md). Each report states what it could not verify.

| Report | Story | Question |
| :--- | :--- | :--- |
| [216-language-design.md](216-language-design.md) | [ISS-216](../../../planning/issues/tasks/ISS-216-research-scripting-language-design.md) | The language: families, syntax, safety, learnability |
| [217-runtime-and-engine.md](217-runtime-and-engine.md) | [ISS-217](../../../planning/issues/tasks/ISS-217-research-scripting-runtime-and-engine-integration.md) | The runtime, the ECS bindings, determinism and limits |
| [218-editor.md](218-editor.md) | [ISS-218](../../../planning/issues/tasks/ISS-218-research-built-in-ide-like-editor-for-the-scripting-language.md) | The built-in IDE-like editor |
| [219-strategy.md](219-strategy.md) | [ISS-219](../../../planning/issues/tasks/ISS-219-strategy-scripting-design-first-slice-and-owner-decisions.md) | One design, the first slice, the owner decisions |
| [225-editor-spike.md](225-editor-spike.md) | [ISS-225](../../../planning/issues/tasks/ISS-225-editor-spike-500-line-multi-line-buffer-on-bevy-editabletext-written-v.md) | Spike: `EditableText` as a multi-line code buffer |
| [252-modern-language-survey.md](252-modern-language-survey.md) | [ISS-252](../../../planning/issues/epics/ISS-252-epic-vbl-as-a-complete-language.md) | What modern languages offer Anima |
| [253-content-language-definition.md](253-content-language-definition.md) | [ISS-253](../../../planning/issues/tasks/ISS-253-research-one-definition-of-the-language.md) | One definition of the content language for both compilers (partial: Python side not readable) |

Clean-room (ADR-0002): the language is designed by OPTS. OMSI's script syntax and text are not reused; the vehicle and const files may be read only to infer behaviour, and the findings are written in our own words.
