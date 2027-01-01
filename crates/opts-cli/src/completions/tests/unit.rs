//! Unit tests of `opts-cli/src/completions.rs`.

use super::*;

#[test]
fn only_bash_and_zsh_are_shells() {
    assert_eq!(shell_named("bash"), Some(Shell::Bash));
    assert_eq!(shell_named("zsh"), Some(Shell::Zsh));
    assert_eq!(shell_named("fish"), None);
    assert_eq!(shell_named(""), None);
}

#[test]
fn the_words_hold_methods_and_local_groups() {
    let words = command_words();
    assert!(words.contains(&"state"));
    assert!(words.contains(&"input.key"));
    assert!(words.contains(&"completions"));
    assert!(words.contains(&"version"));
    assert_eq!(words.iter().filter(|w| **w == "version").count(), 1);
}

#[test]
fn scripts_name_the_binary_and_its_methods() {
    for shell in [Shell::Bash, Shell::Zsh] {
        let text = script(shell);
        assert!(text.contains("opts-cli"), "{shell:?}");
        assert!(text.contains("input.key"), "{shell:?}");
    }
}
