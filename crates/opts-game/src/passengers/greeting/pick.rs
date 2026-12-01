//! The choice of the greeting clip (M-0159, decision 0020).
//!
//! OPTS's rule, until OMSI's rule for `<n>` is known (Q-TP01): the voice folders of the pack
//! (`[voicepath]`, one folder per voice id such as `M1` or `F2`) are taken in name order, and the
//! first one that holds a `hello_<n>.wav` gives the greeting, the file with the lowest `<n>`.
//! The clip is read from the installation at runtime; nothing is copied into the repository.

use std::path::{Path, PathBuf};

/// What a boarding plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Greeting {
    /// A clip of the pack's voice, by path in the installation.
    Clip(PathBuf),
    /// The cue made in the repository (no voice, or no voice file to play).
    Cue,
}

/// The greeting of a boarding with the ticket pack's `voice` folder (as written in the `.otp`,
/// with backslashes, relative to `root`). A missing root, a missing pack voice or a folder with
/// no `hello_` file gives [`Greeting::Cue`].
#[must_use]
pub fn pick(root: Option<&Path>, voice: Option<&str>) -> Greeting {
    let (Some(root), Some(voice)) = (root, voice) else {
        return Greeting::Cue;
    };
    let folder = root.join(voice.replace('\\', "/"));
    first_hello(&folder).map_or(Greeting::Cue, Greeting::Clip)
}

/// The first voice folder in name order with a `hello_` file, and its lowest greeting.
fn first_hello(folder: &Path) -> Option<PathBuf> {
    let mut voices = entries(folder)?;
    voices.retain(|p| p.is_dir());
    voices.sort();
    voices.iter().find_map(|dir| lowest_hello(dir))
}

/// The `hello_<n>.wav` of `dir` with the lowest `n`.
fn lowest_hello(dir: &Path) -> Option<PathBuf> {
    entries(dir)?
        .into_iter()
        .filter_map(|p| hello_number(&p).map(|n| (n, p)))
        .min_by_key(|(n, _)| *n)
        .map(|(_, p)| p)
}

/// The paths in a folder; `None` when it cannot be read.
fn entries(folder: &Path) -> Option<Vec<PathBuf>> {
    let read = std::fs::read_dir(folder).ok()?;
    Some(read.filter_map(|e| e.ok().map(|e| e.path())).collect())
}

/// `n` of a file named `hello_<n>.wav` (the extension in any case).
fn hello_number(path: &Path) -> Option<u32> {
    let name = path.file_name()?.to_str()?.to_ascii_lowercase();
    name.strip_prefix("hello_")?
        .strip_suffix(".wav")?
        .parse()
        .ok()
}
