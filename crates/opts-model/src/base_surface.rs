//! The base surface of a `[crossing_heightdeformation]` object as plain triangles (M-0177 S4a).
//! The triangles are the base mesh's, in mesh axes; the caller reads the mesh file.

/// The height surface of a crossing's base mesh: its triangles, each as three `[x, y, z]` points.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BaseSurfaceRecord {
    /// Triangles of the base mesh, in mesh axes, in mesh order.
    pub triangles: Vec<[[f32; 3]; 3]>,
}

impl BaseSurfaceRecord {
    /// Whether the base has no triangles (it bends nothing).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }
}
