//! Resolving content paths inside the installation: relative lookups, folder case and the listing index.
//!
//! The walk and the directory listing are `opts-omsi-reader`'s; this module adds the index hook and the
//! cache of listings.

use super::*;

impl OmsiInstall {
    /// Resolves `rel` (backslash or slash separated) against the installation root.
    #[must_use]
    pub fn find_file(&self, rel: &str) -> Option<PathBuf> {
        self.find_in(&self.root, rel)
    }

    /// Resolves `rel` against an arbitrary base directory, ignoring case.
    #[must_use]
    ///
    /// A `..` is resolved against the installation root: a path that climbs above the root is
    /// rejected (`None`, logged on the `opts_omsi_reader::escape` target), never clamped.
    pub fn find_in(&self, base: &Path, rel: &str) -> Option<PathBuf> {
        let Some(prefix) = self.relative_to_root(base) else {
            // A base outside the installation: only what lies below it is reachable.
            if opts_omsi_reader::escapes(rel) {
                opts_omsi_reader::reject_escape(rel, base);
                return None;
            }
            let start = self.existing_dir_ignoring_case(base)?;
            return opts_omsi_reader::walk(&start, rel, |dir| self.listing(dir));
        };
        let joined = format!("{}/{}", prefix.to_string_lossy(), rel);
        if opts_omsi_reader::escapes(&joined) {
            opts_omsi_reader::reject_escape(rel, base);
            return None;
        }
        if let Some(found) = self.lookup.as_ref().and_then(|lookup| lookup(&joined)) {
            return Some(found);
        }
        opts_omsi_reader::walk(&self.root, &joined, |dir| self.listing(dir))
    }

    /// `base` relative to the installation root, whether it is spelled through the root as given
    /// or through the root with symlinks resolved (the spelling catalogue paths use).
    pub(super) fn relative_to_root(&self, base: &Path) -> Option<PathBuf> {
        base.strip_prefix(&self.root)
            .ok()
            .or_else(|| base.strip_prefix(self.canonical_root.as_ref()?).ok())
            .map(Path::to_path_buf)
    }

    /// `base` itself when it exists, otherwise the existing directory that equals it up to the
    /// case of its folder names (authors write `texture`, the folder is `Texture`).
    pub(super) fn existing_dir_ignoring_case(&self, base: &Path) -> Option<PathBuf> {
        if base.exists() {
            return Some(base.to_path_buf());
        }
        let mut tail = Vec::new();
        let mut head = base;
        while !head.exists() {
            tail.push(head.file_name()?.to_string_lossy().into_owned());
            head = head.parent()?;
        }
        let mut cur = head.to_path_buf();
        for name in tail.iter().rev() {
            let listing = self.listing(&cur)?;
            cur = listing.get(&name.to_lowercase())?.clone();
        }
        Some(cur)
    }

    /// The entries of `dir`, read once and cached for the life of this handle.
    pub(super) fn listing(&self, dir: &Path) -> Option<opts_omsi_reader::Listing> {
        let mut cache = self.dir_cache.lock().ok()?;
        if let Some(found) = cache.get(dir) {
            return Some(found.clone());
        }
        let map = opts_omsi_reader::list_dir(dir)?;
        cache.insert(dir.to_path_buf(), map.clone());
        Some(map)
    }
}
