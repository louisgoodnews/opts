//! The schema registry: every key of the native documents that OPTS writes, by document kind,
//! with the schema version. A coverage test (`schema_registry_tests.rs`) checks the registry
//! against the serialised structs in both directions, so a key cannot be added or removed
//! without the registry changing too.

use crate::native_tile::NATIVE_TILE_SCHEMA;
use crate::project_manifest::PROJECT_SCHEMA;

/// One key of a native document: the table it sits in (`""` for the top level) and its name.
pub type KeyPath = (&'static str, &'static str);

/// One native document kind and the keys its schema defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaEntry {
    /// The document kind, as the editor names it.
    pub kind: &'static str,
    /// The file the document is stored in, relative to its folder.
    pub file: &'static str,
    /// The schema version the keys belong to.
    pub version: u32,
    /// Every key the schema defines.
    pub keys: &'static [KeyPath],
}

/// The native document kinds, in the order of the editor's specification.
pub const REGISTRY: &[SchemaEntry] = &[
    SchemaEntry {
        kind: "project",
        file: "project.opts.toml",
        version: PROJECT_SCHEMA,
        keys: &[("", "schema"), ("", "name"), ("", "next_free_id")],
    },
    SchemaEntry {
        kind: "tile",
        file: "content/<name>.toml",
        version: NATIVE_TILE_SCHEMA,
        keys: &[
            ("", "schema"),
            ("object", "id_code"),
            ("object", "sco_file"),
            ("object", "position"),
            ("object", "heading_deg"),
            ("object", "pitch_deg"),
            ("object", "roll_deg"),
            ("object", "flag"),
            ("object", "string_vars"),
        ],
    },
];

/// The registry entry for a document kind.
#[must_use]
pub fn entry(kind: &str) -> Option<&'static SchemaEntry> {
    REGISTRY.iter().find(|e| e.kind == kind)
}

#[cfg(test)]
#[path = "schema_registry_tests.rs"]
mod tests;
