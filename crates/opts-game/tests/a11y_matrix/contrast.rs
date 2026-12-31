//! Accessibility matrix tests: contrast, size rules and text fit for every screen.
use super::*;

#[test]
fn every_screen_has_contrast_in_every_theme_and_accent() {
    let mut measured = 0;
    for screen in Screen::ALL {
        let mut app = build(screen, 1280, 720, ThemeKind::Dark, AccentPreset::default());
        for kind in KINDS {
            for accent in AccentPreset::ALL {
                set_theme(&mut app, kind, accent);
                let scheme = MaterialTheme::new(kind, accent).scheme;
                // the theme really in force is the one being measured
                let live = app.world().resource::<MaterialTheme>();
                assert_eq!(live.kind(), kind);
                assert_eq!(live.scheme, scheme, "{kind:?}/{accent:?} not applied");
                let r = rules::text_contrast(app.world_mut(), &scheme);
                measured += r.checked;
                assert!(
                    r.violations.is_empty(),
                    "{} / {kind:?} / {accent:?}:\n{}",
                    screen.name(),
                    r.violations.join("\n")
                );
            }
        }
    }
    assert!(measured > 1500, "only {measured} pairs measured");
}

#[test]
fn every_screen_holds_the_size_rules_at_three_window_sizes() {
    for (w, h) in [(1024, 640), (1280, 720), (1920, 1080)] {
        for screen in Screen::ALL {
            let mut app = build(screen, w, h, ThemeKind::Dark, AccentPreset::default());
            let what = format!("{} at {w}x{h}", screen.name());
            let small = rules::small_targets(app.world_mut());
            assert!(small.is_empty(), "{what}: {}", small.join("\n"));
            let text = rules::small_text(app.world_mut());
            assert!(text.is_empty(), "{what}: {}", text.join("\n"));
            let why = rules::disabled_without_reason(app.world_mut());
            assert!(why.is_empty(), "{what}: {}", why.join("\n"));
        }
    }
}

#[test]
fn text_survives_the_pseudo_locale_and_german_at_three_window_sizes() {
    let mut findings = Vec::new();
    for (w, h) in [(1024, 640), (1280, 720), (1920, 1080)] {
        for screen in Screen::ALL {
            let mut app = build(screen, w, h, ThemeKind::Dark, AccentPreset::default());
            for locale in ["en", "de", "en-XA"] {
                set_locale(&mut app, locale);
                for f in rules::text_overflow(app.world_mut(), Vec2::new(w as f32, h as f32)) {
                    findings.push(format!("{} {w}x{h} {locale}: {f}", screen.name()));
                }
            }
        }
    }
    assert!(
        findings.is_empty(),
        "{} findings:\n{}",
        findings.len(),
        findings.join("\n")
    );
}

/// The label of a disabled Reset button on the screen, when there is one.
fn disabled_reset_label(world: &mut World) -> Option<Entity> {
    let mut q = world.query::<(Entity, &Text)>();
    let texts: Vec<Entity> = q
        .iter(world)
        .filter(|(_, t)| !t.0.trim().is_empty())
        .map(|(e, _)| e)
        .collect();
    texts.into_iter().find(|&e| {
        let mut cur = Some(e);
        while let Some(c) = cur {
            let reset = world
                .get::<opts_gui::ui_id::UiId>(c)
                .is_some_and(|u| u.0.ends_with("/reset"));
            if reset
                && world
                    .get::<opts_gui::interaction::state::Disabled>(c)
                    .is_some()
            {
                return true;
            }
            cur = world.get::<ChildOf>(c).map(|p| p.parent());
        }
        false
    })
}

#[test]
fn a_disabled_reset_label_is_measured_and_a_weak_one_is_reported() {
    let kind = ThemeKind::Light;
    let mut app = build(Screen::Settings, 1280, 720, kind, AccentPreset::default());
    let scheme = MaterialTheme::new(kind, AccentPreset::default()).scheme;
    let label = disabled_reset_label(app.world_mut())
        .expect("the Settings screen shows a disabled Reset label");
    // the colour a disabled Reset label is drawn in: the blend of decision 0018
    let drawn = opts_gui::components::button::text_label_color(&scheme, kind, true);
    app.world_mut().entity_mut(label).insert(TextColor(drawn));
    let clean = rules::text_contrast(app.world_mut(), &scheme);
    assert!(
        clean.violations.is_empty(),
        "{}",
        clean.violations.join("\n")
    );
    // a label drawn almost in the surface colour must be reported by the disabled-label rule
    app.world_mut()
        .entity_mut(label)
        .insert(TextColor(Color::srgb(0.9, 0.9, 0.9)));
    let weak = rules::text_contrast(app.world_mut(), &scheme);
    assert!(
        weak.violations
            .iter()
            .any(|v| v.starts_with("disabled reset label")),
        "a weak disabled Reset label was not reported:\n{}",
        weak.violations.join("\n")
    );
}
