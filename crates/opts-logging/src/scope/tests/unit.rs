//! Unit tests of `opts-logging/src/scope.rs`.

use super::*;

#[test]
fn most_specific_scope_wins_over_broader_rules() {
    let rules = vec![
        ScopeRule::new(ScopeTarget::Application, Level::WARN),
        ScopeRule::new(ScopeTarget::Crate("opts_sim".into()), Level::INFO),
        ScopeRule::new(ScopeTarget::Module("opts_sim::engine".into()), Level::DEBUG),
        ScopeRule::new(
            ScopeTarget::Module("opts_sim::engine::turbo".into()),
            Level::TRACE,
        ),
        ScopeRule::new(
            ScopeTarget::File("crates/opts-sim/src/engine/fuel.rs".into()),
            Level::ERROR,
        ),
    ];

    assert_eq!(
        resolve_level(&rules, "opts_game::menu", "crates/opts-game/src/menu.rs"),
        Some(Level::WARN)
    );
    assert_eq!(
        resolve_level(&rules, "opts_sim::doors", "crates/opts-sim/src/doors.rs"),
        Some(Level::INFO)
    );
    assert_eq!(
        resolve_level(
            &rules,
            "opts_sim::engine::idle",
            "crates/opts-sim/src/engine/idle.rs"
        ),
        Some(Level::DEBUG)
    );
    assert_eq!(
        resolve_level(
            &rules,
            "opts_sim::engine::turbo",
            "crates/opts-sim/src/engine/turbo.rs"
        ),
        Some(Level::TRACE)
    );
    assert_eq!(
        resolve_level(
            &rules,
            "opts_sim::engine::fuel",
            "crates/opts-sim/src/engine/fuel.rs"
        ),
        Some(Level::ERROR)
    );
    assert!(!is_enabled(
        &rules,
        "opts_sim::engine::fuel",
        "crates/opts-sim/src/engine/fuel.rs",
        Level::WARN
    ));
}
