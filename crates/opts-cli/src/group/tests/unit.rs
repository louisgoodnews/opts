//! Unit tests of `opts-cli/src/group.rs`.

use super::*;

#[test]
fn local_groups_match_their_words() {
    assert_eq!(CommandGroup::from_word("app"), Some(CommandGroup::App));
    assert_eq!(
        CommandGroup::from_word("version"),
        Some(CommandGroup::Version)
    );
    assert_eq!(
        CommandGroup::from_word("completions"),
        Some(CommandGroup::Completions)
    );
    assert_eq!(
        CommandGroup::from_word("config"),
        Some(CommandGroup::Config)
    );
    assert_eq!(CommandGroup::from_word("log"), Some(CommandGroup::Log));
    assert_eq!(CommandGroup::from_word("debug"), Some(CommandGroup::Debug));
    assert_eq!(CommandGroup::from_word("state"), None);
    assert_eq!(CommandGroup::from_word("meta.version"), None);
}
