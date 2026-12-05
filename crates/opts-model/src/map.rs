//! The map record: the name and the display information of a map folder (`global.cfg`).

/// One named entry point of a map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapEntryPointRecord {
    /// Entry point name as the file has it.
    pub name: String,
}

/// A map as the scan sees it: its names, description, size and entry points.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapRecord {
    /// Internal map name (the `name` field of `global.cfg`).
    pub name: String,
    /// Friendly name, when the map sets one.
    pub friendly_name: Option<String>,
    /// Description lines, in file order.
    pub description: Vec<String>,
    /// Number of `[map]` tile entries.
    pub tile_count: usize,
    /// Standard depot name, when set.
    pub standard_depot: Option<String>,
    /// First and last year of the map, when set.
    pub years: Option<(i32, i32)>,
    /// Entry points, in file order.
    pub entry_points: Vec<MapEntryPointRecord>,
    /// Vehicle files named in `ailists.cfg` (`.bus` or `.ovh`, first column), as written, in file
    /// order. Duplicates are kept.
    pub ailist_vehicles: Vec<String>,
}
