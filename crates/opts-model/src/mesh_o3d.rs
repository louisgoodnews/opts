//! An OMSI `.o3d` mesh as plain values (M-0177 S8b): its vertices, faces, materials and the
//! vertex layout the parser decided. The importer copies the parser's output; nothing is
//! re-derived here.

/// One decoded vertex of an `.o3d` mesh, in mesh space (+X right, +Y up, +Z forward).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct O3dVertexRecord {
    /// Position in metres.
    pub position: [f32; 3],
    /// Surface normal, typically unit length.
    pub normal: [f32; 3],
    /// Texture coordinates (U, V); V increases downwards.
    pub uv: [f32; 2],
    /// Optional RGBA vertex colour (`None` in the standard 32-byte format).
    pub color: Option<[f32; 4]>,
}

/// One material of an `.o3d` mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct O3dMaterialRecord {
    /// Diffuse RGBA parameters; the fourth value is opacity.
    pub diffuse: [f32; 4],
    /// Specular RGB highlight parameters.
    pub specular: [f32; 3],
    /// Emissive RGB self-illumination parameters.
    pub emissive: [f32; 3],
    /// Specular power (shininess exponent).
    pub power: f32,
    /// Texture file references (zero or one filename), in file order.
    pub textures: Vec<String>,
}

/// A chunk the parser kept without decoding (for example bone weights, tag `0x54`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct O3dChunkRecord {
    /// Chunk tag byte.
    pub tag: u8,
    /// Raw chunk payload.
    pub data: Vec<u8>,
}

/// How the vertex data of an `.o3d` has to be read, as the parser decided it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MeshVertexLayout {
    /// Positions and normals agree: `x` lateral, `y` up, `z` forward.
    #[default]
    Standard,
    /// Positions are intact and Y-up, but the stored normals are unusable; recompute them from
    /// the faces.
    RecomputedNormals,
    /// Positions are coherent but the normals do not match them (`x` is height, `z` the long
    /// axis); recompute the normals from the faces.
    AxisCycled,
    /// Positions are permuted per vertex; the mesh cannot be reconstructed.
    Unreadable,
}

/// A parsed `.o3d` mesh: the buffers, the material table and the parser's layout decision.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct O3dRecord {
    /// File format version (1, 3, 4, 5 or 7).
    pub version: u32,
    /// Header flags (bit 0 marks 32-bit face indices).
    pub header_flags: u32,
    /// Decoded vertex buffer, in file order.
    pub vertices: Vec<O3dVertexRecord>,
    /// Triangles as vertex indices.
    pub indices: Vec<[u32; 3]>,
    /// Material index of each triangle in `indices`.
    pub face_materials: Vec<u16>,
    /// Material table, in file order.
    pub materials: Vec<O3dMaterialRecord>,
    /// Optional 4x4 transform from chunk `0x79`.
    pub transform: Option<[[f32; 4]; 4]>,
    /// Per-file key of a scrambled mesh (versions 4 and later), when the file has one.
    pub encryption_key: Option<u32>,
    /// Whether the parser reproduced a keyed mesh's original data.
    pub exact_decoded: bool,
    /// Chunks the parser kept unparsed, in file order.
    pub unknown_chunks: Vec<O3dChunkRecord>,
    /// The vertex layout the parser chose for this mesh.
    pub vertex_layout: MeshVertexLayout,
}

/// The weights of one bone from the bone-weight chunk (`0x54`): the bone's name and the
/// `(vertex index, weight)` entries, in the order the chunk gives them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoneInfluenceRecord {
    /// Bone name (`Hip`, `Head`, `OS_L`, ...).
    pub name: String,
    /// `(vertex index, weight)` entries.
    pub entries: Vec<(u16, f32)>,
}

impl O3dMaterialRecord {
    /// The primary texture filename if one was declared: the first of `textures`, as the parser's
    /// `Material::primary_texture`.
    #[must_use]
    pub fn primary_texture(&self) -> Option<&str> {
        self.textures.first().map(String::as_str)
    }
}
