//! The greeting clip of a boarding (M-0159, decision 0020): the first `hello_` file of the ticket
//! pack's voice folders in name order, else the cue. The fixtures are made under the target
//! directory; no installed game data is read.

use std::fs;
use std::path::{Path, PathBuf};

use opts_game::passengers::greeting::pick::{pick, Greeting};

/// A fresh folder for one test.
fn scratch(tag: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("greeting-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("mkdir");
    root
}

/// An empty file at `path`, with its folders.
fn touch(path: &Path) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, b"").expect("write");
}

#[test]
fn a_boarding_picks_the_lowest_hello_of_the_first_voice_folder() {
    let root = scratch("first-voice");
    touch(&root.join("TicketPacks/Test/M2/hello_3.wav"));
    touch(&root.join("TicketPacks/Test/M2/hello_1.wav"));
    touch(&root.join("TicketPacks/Test/M1/ticket_0_1.wav"));
    let got = pick(Some(&root), Some("TicketPacks\\Test\\"));
    assert_eq!(
        got,
        Greeting::Clip(root.join("TicketPacks/Test/M2/hello_1.wav")),
        "M1 has no greeting, so the first greeting is the lowest hello_ of M2"
    );
}

#[test]
fn a_pack_without_a_voice_folder_picks_the_cue() {
    let root = scratch("no-folder");
    touch(&root.join("TicketPacks/Other/M1/hello_1.wav"));
    assert_eq!(
        pick(Some(&root), Some("TicketPacks\\Missing\\")),
        Greeting::Cue,
        "a pack whose voice folder is not in the installation plays the cue"
    );
}

#[test]
fn a_voice_folder_without_a_greeting_picks_the_cue() {
    let root = scratch("no-hello");
    touch(&root.join("TicketPacks/Quiet/F1/pardon_1.wav"));
    assert_eq!(
        pick(Some(&root), Some("TicketPacks\\Quiet\\")),
        Greeting::Cue
    );
}

#[test]
fn no_pack_or_no_installation_picks_the_cue() {
    let root = scratch("no-pack");
    touch(&root.join("TicketPacks/Test/M1/hello_1.wav"));
    assert_eq!(
        pick(Some(&root), None),
        Greeting::Cue,
        "pack without [voicepath]"
    );
    assert_eq!(
        pick(None, Some("TicketPacks\\Test\\")),
        Greeting::Cue,
        "no installation found"
    );
}
