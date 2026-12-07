//! Overlay plan of a Chrono map date: which overlay files a tile reads and how they are applied.

use super::*;

impl WorldLoadJob {
    /// The overlay files of a tile, in application order.
    pub(crate) fn chrono_overlays(&self, key: (i32, i32)) -> &[PathBuf] {
        self.chrono.plan.overlays(key)
    }

    /// The overlay a tile without a base file comes from.
    pub(crate) fn chrono_new_tile(&self, key: (i32, i32)) -> Option<PathBuf> {
        self.chrono.new_tiles.get(&key).cloned()
    }

    /// Reads the active overlay files of `key`, in application order, for the importer to apply
    /// to the tile (`opts_importer::map_tile_overlay`). A file that cannot be read becomes its
    /// warning there.
    pub(crate) fn chrono_overlay_files(&self, key: (i32, i32)) -> Vec<OverlayFile> {
        self.chrono_overlays(key)
            .iter()
            .map(|path| match std::fs::read(path) {
                Ok(bytes) => OverlayFile::Read {
                    folder: path
                        .parent()
                        .and_then(|p| p.file_name())
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
                    bytes,
                },
                Err(e) => OverlayFile::Unreadable(format!(
                    "Chrono overlay {} unreadable: {e}",
                    path.display()
                )),
            })
            .collect()
    }
}
