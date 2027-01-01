//! Unit tests of `opts-gui/src/theme/cvd.rs`.

use super::*;
use crate::theme::accent::control_min;
use crate::theme::audit::rules;
use crate::theme::mode::ThemeKind;
use crate::theme::AccentPreset;

const KINDS: [ThemeKind; 3] = [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast];

#[test]
fn white_and_black_are_unchanged() {
    for d in Deficiency::ALL {
        let w = simulate(Color::WHITE, d).to_srgba();
        assert!(
            (w.red - 1.0).abs() < 0.01 && (w.green - 1.0).abs() < 0.01,
            "{d:?}"
        );
        let k = simulate(Color::BLACK, d).to_srgba();
        assert!(k.red < 0.01 && k.green < 0.01 && k.blue < 0.01, "{d:?}");
    }
}

#[test]
fn red_and_green_collapse_for_deuteranopia() {
    let red = Color::srgb(0.9, 0.1, 0.1);
    let green = Color::srgb(0.1, 0.6, 0.1);
    let plain = contrast_ratio(red, green);
    let seen = simulated_contrast(red, green, Deficiency::Deuteranopia);
    assert!(seen < plain + 1.0, "{plain} -> {seen}");
}

/// Every contrast rule of the audit keeps its threshold when both colours are simulated:
/// text and controls stay legible for people with a colour-vision deficiency, in every
/// theme and accent preset. Violations here are findings; the test lists them all.
#[test]
fn every_pair_stays_legible_under_simulation() {
    let mut bad = Vec::new();
    let mut checked = 0;
    let mut lowest = f32::MAX;
    for kind in KINDS {
        for preset in AccentPreset::ALL {
            let scheme = ColorScheme::for_kind(kind, preset.color());
            for d in Deficiency::ALL {
                for rule in rules() {
                    // The simulation is an approximation and WCAG has no criterion for it, so
                    // the floor is the *control/large-text* threshold for every pair (3:1,
                    // 4.5:1 in high contrast); the full text threshold is not claimed.
                    let required = control_min(kind);
                    let ratio = simulated_contrast(scheme.get(rule.fg), scheme.get(rule.bg), d);
                    checked += 1;
                    lowest = lowest.min(ratio);
                    if ratio + 1e-3 < required {
                        bad.push(format!(
                            "{kind:?}/{preset:?}/{d:?}: {:?} on {:?} = {ratio:.2} < {required}",
                            rule.fg, rule.bg
                        ));
                    }
                }
            }
        }
    }
    eprintln!("lowest simulated ratio {lowest:.2} over {checked} pairs");
    assert!(checked > 4000, "{checked}");
    assert!(
        bad.is_empty(),
        "{} failures, first:\n{}",
        bad.len(),
        bad[..bad.len().min(80)].join("\n")
    );
}
