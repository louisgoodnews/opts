//! The spline record: the texture files a spline cross-section profile names.

/// A spline cross-section profile as the scan sees it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SplineRecord {
    /// Preloaded texture file names, in file order (empty names kept as the file has them).
    pub textures: Vec<String>,
}
