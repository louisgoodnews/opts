//! A DirectX `.x` mesh as plain values (M-0177 S8a): its frame hierarchy, sub-meshes and
//! materials. The importer copies the parser's output; the frame transforms are the file's own.

/// One vertex of a `.x` sub-mesh.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct XVertexRecord {
    /// Position in the sub-mesh's frame.
    pub position: [f32; 3],
    /// Surface normal.
    pub normal: [f32; 3],
    /// Texture coordinates (U, V).
    pub uv: [f32; 2],
}

/// One material of a `.x` file, either global or attached to a sub-mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XMaterialRecord {
    /// Material name, when the file gives one.
    pub name: Option<String>,
    /// Diffuse RGBA parameters.
    pub diffuse: [f32; 4],
    /// Specular power (shininess exponent).
    pub power: f32,
    /// Specular RGB highlight parameters.
    pub specular: [f32; 3],
    /// Emissive RGB self-illumination parameters.
    pub emissive: [f32; 3],
    /// Texture filename, when the material names one.
    pub texture_filename: Option<String>,
}

/// One `Mesh` block: its vertices, triangles and material slots.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XSubMeshRecord {
    /// Mesh name, when the file gives one.
    pub name: Option<String>,
    /// Vertex buffer, in file order.
    pub vertices: Vec<XVertexRecord>,
    /// Triangles as vertex indices (quads are already split by the parser).
    pub indices: Vec<[u32; 3]>,
    /// Material slot of each triangle in `indices`.
    pub face_materials: Vec<u32>,
    /// The sub-mesh's own material list (may be empty; the global list then applies).
    pub materials: Vec<XMaterialRecord>,
}

/// One `Frame` block: its transform, its meshes and its child frames.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XFrameRecord {
    /// Frame name, when the file gives one.
    pub name: Option<String>,
    /// Frame transform (`FrameTransformMatrix`), as the parser read it, when the file gives one.
    pub transform: Option<[[f32; 4]; 4]>,
    /// Meshes placed in this frame, in file order.
    pub meshes: Vec<XSubMeshRecord>,
    /// Child frames, in file order.
    pub children: Vec<XFrameRecord>,
}

/// A parsed `.x` file: its frame hierarchy and the materials declared at file level.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XMeshRecord {
    /// Top-level frames, in file order.
    pub frames: Vec<XFrameRecord>,
    /// Meshes declared outside any frame, in file order.
    pub top_level_meshes: Vec<XSubMeshRecord>,
    /// Materials declared at file level, in file order.
    pub global_materials: Vec<XMaterialRecord>,
}
