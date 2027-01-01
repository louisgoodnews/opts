//! Unit tests of `opts-game/src/first_run/decision.rs`.

use super::*;

fn p(s: &str) -> PathBuf {
    PathBuf::from(s)
}

#[test]
fn explicit_choices_are_used_without_asking_and_not_saved() {
    let facts = StartupFacts {
        explicit: Some(p("/a")),
        steam: Some(p("/steam")),
        interactive: true,
        ..Default::default()
    };
    assert_eq!(
        decide(&facts),
        StartupDecision::Adopt {
            root: p("/a"),
            remember: false
        }
    );
    let env = StartupFacts {
        env: Some(p("/e")),
        saved: Some(p("/s")),
        interactive: true,
        ..Default::default()
    };
    assert!(matches!(decide(&env), StartupDecision::Adopt { root, .. } if root == p("/e")));
}

#[test]
fn a_confirmed_saved_folder_is_used_without_asking_again() {
    let facts = StartupFacts {
        saved: Some(p("/s")),
        steam: Some(p("/steam")),
        interactive: true,
        ..Default::default()
    };
    assert!(
        matches!(decide(&facts), StartupDecision::Adopt { root, remember: false } if root == p("/s"))
    );
}

#[test]
fn an_installation_found_through_steam_is_used_and_remembered_without_asking() {
    for interactive in [true, false] {
        let facts = StartupFacts {
            steam: Some(p("/steam")),
            interactive,
            ..Default::default()
        };
        assert_eq!(
            decide(&facts),
            StartupDecision::Adopt {
                root: p("/steam"),
                remember: true
            },
            "interactive {interactive}"
        );
    }
    assert_eq!(decide(&StartupFacts::default()), StartupDecision::Missing);
}

#[test]
fn nothing_found_asks_the_user_to_choose() {
    let facts = StartupFacts {
        interactive: true,
        ..Default::default()
    };
    assert_eq!(decide(&facts), StartupDecision::Choose);
}

#[test]
fn answers_are_judged_with_the_reason() {
    assert_eq!(check_choice(None), Err(ChooseError::Cancelled));
    let scratch = std::env::current_exe()
        .unwrap()
        .with_file_name("test-scratch");
    assert_eq!(
        check_choice(Some(scratch.clone())),
        Err(ChooseError::NotInstallation(scratch.clone()))
    );
    let root = scratch.join(format!("opts-firstrun-{}", std::process::id()));
    std::fs::create_dir_all(root.join("maps/M")).expect("mkdir");
    std::fs::create_dir_all(root.join("Vehicles")).expect("mkdir");
    assert_eq!(check_choice(Some(root.join("maps/M"))), Ok(root.clone()));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_welcome_shows_once_for_a_fresh_start_with_content() {
    assert!(welcome_due(false, false, true));
    assert!(!welcome_due(true, false, true), "already shown");
    assert!(!welcome_due(false, true, true), "an upgrade with history");
    assert!(
        !welcome_due(false, false, false),
        "content still being read"
    );
}
