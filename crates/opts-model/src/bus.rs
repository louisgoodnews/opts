//! The bus record: the manifest fields of a vehicle file (`.bus`) that the catalogue and the
//! importer read: identity, description, mass, cabin, sound and driver camera.

/// The friendly identity of a vehicle, as the manifest names it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BusIdentity {
    /// Manufacturer or brand (e.g. `MAN`).
    pub manufacturer: String,
    /// Model designation.
    pub model: String,
    /// Default livery name.
    pub livery: String,
}

/// A vehicle manifest as the scan sees it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BusRecord {
    /// Friendly identity, when the manifest sets one.
    pub identity: Option<BusIdentity>,
    /// Description lines, in file order.
    pub description: Vec<String>,
    /// Empty mass in tonnes, when set.
    pub mass_tonnes: Option<f32>,
    /// Passenger cabin config file name, when set.
    pub cabin: Option<String>,
    /// Sound config file name, when set.
    pub sound: Option<String>,
    /// Whether the manifest declares at least one driver camera.
    pub has_driver_cam: bool,
}
