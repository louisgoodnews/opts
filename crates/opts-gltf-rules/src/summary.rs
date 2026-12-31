//! The measurements of one exported mesh that the importer rules read.

/// Size and position of one mesh, read from the glTF accessor headers (metres, Y up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshSummary {
    /// Lowest corner of the bounding box.
    pub min: [f32; 3],
    /// Highest corner of the bounding box.
    pub max: [f32; 3],
    /// Number of vertices in the position accessor.
    pub vertices: u32,
    /// Number of triangles: indices divided by three, or vertices divided by three when unindexed.
    pub triangles: u32,
}

impl MeshSummary {
    /// Extent along X and Z, the ground footprint, in metres.
    #[must_use]
    pub fn footprint(&self) -> [f32; 2] {
        [self.max[0] - self.min[0], self.max[2] - self.min[2]]
    }
}
