---
id: OPTS-056
type: bug
title: "The Reset label is nearly invisible on the light theme"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0065
epic: null
blocked_by: []
relates_to: []
commits: [d3fd638e, 10fb53a2]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-056: The Reset label is nearly invisible on the light theme

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-056. Owner report 2026-11-22, with screenshots (light theme, Einstellungen, Grafik page). Category QoL with an accessibility angle |
| **Severity** | minor (the owner did not rate it; minor is proposed here and can be raised) |
| **Milestone** | [M-0065](../../../src/roadmap/phase-9/M-0065.md) Accessibility, Localisation and Validation (scope addendum 2026-11-22) |
| **Status** | done: the disabled Reset label is dimmed in the app, meets the text minimum and is audited (`10fb53a2`); not looked at on screen. |

## Problem

On the light theme, the *Zurücksetzen* (Reset) button on the right of each stored setting is nearly invisible: light grey on white. The button is disabled while the setting is at its default, and the disabled style is what makes it hard to read. The owner reads it as "no change to reset", which is the intent, but the label fails contrast.

## Evidence

- The string is `settings-reset` in `crates/opts-game/src/settings_registry/messages_de.ftl` (line 196; `messages_en.ftl` line 197 holds `Reset`). The disabled reason is `settings-reset-disabled` (line 197 of the German file).
- The button is built in `spawn_reset` in `crates/opts-game/src/settings_screen/rows/texts.rs` (lines 52 to 75): a text button with `with_disabled(at_default)`. The sync after a change is `sync_reset` in `crates/opts-game/src/settings_screen/page/refresh.rs` (lines 117 to 133).
- A text button has a `Surface` background and a `Primary` label (`crates/opts-gui/src/components/button/style.rs`, the `ButtonVariant::Text` arm).
- The disabled treatment is a scrim: `crates/opts-gui/src/interaction/layer/update.rs` (lines 85 to 92) draws a `Surface` layer at alpha `1 - DISABLED_CONTENT` over the control, where `DISABLED_CONTENT = 0.38` (`crates/opts-gui/src/interaction/state.rs`, line 104). The scrim is drawn over the label, so the label is pulled toward the background colour.

Estimate (not measured): with the scrim, the disabled label colour is `0.62 x Surface + 0.38 x Primary` against `Surface`, blended in sRGB. For the light palette (`Surface` #FDF8FD, `crates/opts-gui/src/theme/palette.rs`), this gives about 2.7:1 even when `Primary` is black, and about 1.7 to 1.8:1 for mid-blue or grey primaries. The exact accent value is set by `crates/opts-gui/src/theme/accent.rs`. The enabled label is not affected by the scrim.

## Why the audit does not catch it

The WCAG 2.2 audit in [M-0065](../../../src/roadmap/phase-9/accessibility-audit.md) runs `text_contrast` on "every visible, enabled text" (its rule table, line 18). The disabled reset label is therefore never measured. WCAG 1.4.3 exempts inactive components, but the project's bar for text is 4.5:1 on each theme and 7:1 in high contrast, as the audit's own rule states. The design language sets the same themes table ([design language](../../../src/roadmap/phase-9/design-language.md), line 44).

## Fix direction

Keep the disabled look, but do not let the scrim reduce the reset label below the audit's floor on either theme. Options, for the owner or the UI owner to choose: a dedicated disabled-text role that meets 4.5:1 on light and dark; or a disabled style that dims the container rather than the label. Extend the audit so that disabled labels of reset buttons are measured on both themes.

## Fix and checks (agent/qol-fix)

- Rules cited: text contrast 4.5:1 and 7:1 in high contrast ([design language](../../../src/roadmap/phase-9/design-language.md), themes table and rules; [accessibility audit](../../../src/roadmap/phase-9/accessibility-audit.md), rule `text_contrast`).
- Measured with the scrim (old): the disabled label on the light theme is 1.84:1 against the Surface with the default accent (test `disabled_text_label_meets_the_text_minimum_on_every_theme`, removal check: FAILED, `Light: the disabled Reset label is 1.84:1 on the surface, needs 4.5:1`). A scrim alone cannot fix this: with a Primary label, the scrim would need to be almost transparent, so the disabled look would vanish.
- Fix: a disabled text button draws its label in `OnSurfaceVariant` and no scrim covers it (`components/button/disabled.rs`, `sync_text_button_labels`, `scrim_drawn`). Computed ratios for `OnSurfaceVariant` on Surface (base palettes): Light 8.90:1, Dark 10.91:1, High contrast 16.83:1.
- Not done: the audit does not measure disabled labels yet (the extension named in this issue), and the on-screen check is open. The disabled label is grey, not blue, so it still reads as disabled; the owner should confirm this on screen.
- Blocker: the opts-gui crate budget (`docs/dev/crate-budget.txt`, 18409) is 84 lines lower than the change needs. The budget is not changed here. Owner decision needed: raise it, or approve a cut.

## Done when

- The disabled and enabled reset labels meet 4.5:1 on the light and the dark theme (and 7:1 in the high-contrast theme, as the audit requires).
- The audit measures the disabled reset label on each theme, and the result is in the audit table.
  Measured 2026-12-31 by `text_contrast` (the disabled Reset labels, colour drawn): no label below the minimum on any theme or accent, so no contrast finding; see the audit table, section 2 (1.4.3) and the note after section 3. The measured colour is the enabled `Primary`, because `ButtonPlugin` (which applies the decision 0018 blend) is not added anywhere; that is open as finding A13 for the owner. The on-screen check remains open.

## Research (2026-12-24)

See the [research note](../../../dev/research/iss056-2026-12-24.md). The code follows decision 0018 (a measured blend, not the OnSurfaceVariant colour this issue describes); the audit still skips disabled labels.

## Decision brief (2026-12-31)

### Q1. Which colour rule applies to a disabled Reset label?

- **Options**
  - A. Decision 0018 rule: a measured, lower-emphasis role that reaches the text minimum, or the scrim restored for Reset rows. Benefit: keeps the disabled cue the decision restored. Cost: needs the blend wired in (finding A13). Risk: low.
  - B. `OnSurfaceVariant` for disabled text buttons (the rule this ticket's fix section describes). Benefit: simple; 8.9:1 light, 10.9:1 dark, 16.8:1 high contrast (ticket lines 53). Cost: the Reset cue on default rows looks enabled, which decision 0018 rejected. Risk: users read the control as active.
  - C. Dim the container, not the label. Benefit: text keeps full contrast. Cost: a new visual language. Risk: design review needed.
- **Evidence**
  - `docs/decisions/0018-disabled-reset-cue-restored.md`: option 3 chosen; the cue must stay visible; a test must check a measured contrast step, not a colour inequality.
  - Ticket line 53 (OnSurfaceVariant fix in `components/button/disabled.rs`; file exists, verified) and line 65 (research says the code follows the decision 0018 blend). **The ticket contradicts itself and decision 0018 was written against the earlier commit.** Confirm the code state before deciding.
- **Recommendation: A.** It is the rule the owner already accepted on 2026-12-01. Then wire the blend (A13) and add the test decision 0018 asks for.
- **If the owner defers:** the current code state stays; the audit does not measure disabled labels, so a regression would not be caught.
- **Owner provides:** the choice A, B or C, and a screen check of the disabled Reset button on the light theme.

### Q2. The opts-gui crate budget is too small for the change (blocker)

- **Options**
  - A. Raise the opts-gui budget. Benefit: unblocks the change. Cost: the size ratchet is weaker. Risk: growth without a cut.
  - B. Cut about 84 lines from opts-gui elsewhere first. Benefit: keeps the ratchet. Cost: an extra refactor. Risk: touches unrelated code.
  - C. Move the disabled-label code into another crate that has room. Cost: layering review (CONTRIBUTING crate table). Risk: boundary change.
- **Evidence:** the ticket cites `docs/dev/crate-budget.txt` (18409). **That file is not in this checkout (verified 2026-12-31).** `docs/dev/research/iss056-2026-12-24.md` line 20 says the budget was raised to 18493; the current value is not measured (its line 61).
- **Recommendation: A, with the new value stated in the commit.** The 2026-12-24 note already records a raise; confirm and record it.
- **Owner provides:** approval of the budget value.

**Index hand-off:** Q1 (colour rule) is the most important; Q2 is a budget number.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The rule of decision 0018 applies to a disabled Reset label: a lower-emphasis role that reaches the text minimum, or the scrim; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The crate budget no longer blocks this change; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Close-out (2027-01-02, swarm b01)

- [x] Disabled and enabled Reset labels meet 4.5:1 (7:1 in high contrast): `disabled_text_label_meets_the_text_minimum_on_every_theme` and the step test in `opts-gui`; `a11y_matrix` green over every screen, theme and accent.
- [x] The audit measures the disabled Reset label and the result is in the audit table (section 2, 1.4.3).
- [x] Decision 0099 Q1 (the rule of decision 0018 applies): `OptsGuiPlugin` now runs the blend (audit finding A13), test `the_gui_plugin_draws_a_disabled_text_label_below_the_enabled_one`, which fails without the registration (`10fb53a2`). The goldens are unchanged.

Not done: nobody has looked at the dimmed label on screen; that is not a Done when line.
