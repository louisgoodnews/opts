//! Texchange masters in the texture lookup (OPTS-130): a name with no file of its own that the
//! vehicle's `[newtexchangemaster]` table defines resolves to the master's default entry.

use std::path::PathBuf;

use super::ContentLoader;

impl ContentLoader<'_> {
    /// The default entry of `name` when it is a texchange master with no file of its own and the
    /// entry is a file (decision 0046). `None` when `name` is no master, has a file, or its entry
    /// is missing.
    pub(super) fn texchange_entry(
        &self,
        name: &str,
        dirs: &[PathBuf],
        snow: bool,
    ) -> Option<String> {
        let entry = self.cache.texchange.get(&name.to_lowercase())?;
        if self.find_texture(name, dirs, snow).is_some() {
            return None;
        }
        self.find_texture(entry, dirs, snow).map(|_| entry.clone())
    }
}
