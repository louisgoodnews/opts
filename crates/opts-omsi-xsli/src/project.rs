//! The typed model of a `SplineProject` document. The mapping from the element tree is in `map.rs`.

/// The root element name every `.xsli` file has.
pub(crate) const ROOT: &str = "SplineProject";

/// A parsed `.xsli` spline project. The same shape repeats for the `History` snapshots, which
/// are nested projects; the top-level one also carries `FileName`.
#[derive(Debug, Clone, PartialEq)]
pub struct SplineProject {
    /// The `IndexId` of this project (the id counter of the editor).
    pub index_id: i64,
    /// The `FileName` element. Present on the top level only, in every installed file.
    pub file_name: Option<String>,
    /// The `Author` element as written, when present. Absent on the top level in every installed
    /// file (present in the `History` snapshots); personal text, so keep it out of logs and fixtures.
    pub author: Option<String>,
    /// The `DefaultLength` element: the default segment length of the editor.
    pub default_length: i64,
    /// The `HalfCantWidth` element: half the width of the cant (the banking), as the editor stores it.
    pub half_cant_width: i64,
    /// The `UnsavedChanges` flag.
    pub unsaved_changes: bool,
    /// The `HeightProfiles` list, in file order.
    pub height_profiles: Vec<HeightProfile>,
    /// The `Textures` list, in file order.
    pub textures: Vec<Texture>,
    /// The `TextureWraps` list, in file order.
    pub texture_wraps: Vec<TextureWrap>,
    /// The `History` snapshot: the state before the last edit, itself a project. `None` when absent.
    pub history: Option<Box<SplineProject>>,
}

/// One `HeightProfile`: a height ramp across the spline's cross-section.
#[derive(Debug, Clone, PartialEq)]
pub struct HeightProfile {
    /// The `IndexId` of the profile.
    pub index_id: i64,
    /// The `Name` of the profile. The names in the installation are German words; kept as written.
    pub name: String,
    /// The `StartPoint` coordinate (across the section; units ❓).
    pub start_point: f64,
    /// The `EndPoint` coordinate (units ❓).
    pub end_point: f64,
    /// The `StartHeight` value (units ❓, presumably metres).
    pub start_height: f64,
    /// The `EndHeight` value (units ❓, presumably metres).
    pub end_height: f64,
}

/// One `Texture` entry: a texture file name and its flags.
#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    /// The `IndexId` of the texture entry.
    pub index_id: i64,
    /// The `Filename` element, as written (a texture file name, relative to the project).
    pub filename: String,
    /// The `HasTransparency` flag.
    pub has_transparency: bool,
    /// The `HasDamageTexture` flag.
    pub has_damage_texture: bool,
    /// The `Puddles` flag.
    pub puddles: bool,
    /// The `Moisture` flag.
    pub moisture: bool,
}

/// One `TextureWrap`: a texture laid along a range of the spline.
#[derive(Debug, Clone, PartialEq)]
pub struct TextureWrap {
    /// The `IndexId` of the wrap.
    pub index_id: i64,
    /// The `Texture` child, when the wrap carries one.
    pub texture: Option<Texture>,
    /// The `StartPoint` coordinate.
    pub start_point: f64,
    /// The `EndPoint` coordinate.
    pub end_point: f64,
    /// The `StartHeight` value.
    pub start_height: f64,
    /// The `EndHeight` value.
    pub end_height: f64,
    /// The `TextureStartPt` coordinate (position along the texture; units ❓).
    pub texture_start_pt: f64,
    /// The `TextureEndPt` coordinate.
    pub texture_end_pt: f64,
}
