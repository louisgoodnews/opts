//! Which placed `[depot]` objects are depot places (decision 0031, after 0013 and 0023).

use super::*;

/// Words that mark a road crossing in a `.sco` path or `[groups]` name, matched without case.
const CROSSING_WORDS: [&str; 2] = ["kreuz", "crossing"];

fn names_a_crossing(text: &str) -> bool {
    let lower = text.to_lowercase();
    CROSSING_WORDS.iter().any(|word| lower.contains(word))
}

impl SceneryObject {
    /// Whether a placed object of this `.sco` is a depot place.
    ///
    /// It must carry `[depot]` and must not be `[onlyeditor]` anywhere in the file (a placeholder
    /// that draws nothing; an `[onlyeditor]` after a `[mesh]` hides that mesh, and counts too). An
    /// object with a `[path]` is a road junction when its file path `sco_file` (relative to
    /// `Sceneryobjects`) or its top editor category (the first `[groups]` name) says crossing
    /// (`Kreuz`, `Kreuzungen`, `crossing`). A depot with a `[path]` and no crossing words is kept.
    #[must_use]
    pub fn is_depot_place(&self, sco_file: &str) -> bool {
        if !self.depot || self.is_only_editor_anywhere() {
            return false;
        }
        let top_group = self.groups.first().map_or("", String::as_str);
        let is_crossing =
            !self.paths.is_empty() && (names_a_crossing(sco_file) || names_a_crossing(top_group));
        !is_crossing
    }

    /// Whether `[onlyeditor]` occurs in the file: before any mesh (the whole object) or after one
    /// (that mesh only).
    fn is_only_editor_anywhere(&self) -> bool {
        self.only_editor || self.meshes.iter().any(|m| m.only_editor)
    }
}

#[cfg(test)]
#[path = "depot/tests/unit.rs"]
mod tests;
