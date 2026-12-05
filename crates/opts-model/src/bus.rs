//! The bus record: the manifest fields of a vehicle file (`.bus`) that the catalogue and the
//! importer read: identity, description, mass, cabin, sound, driver camera, couplings and the
//! file references (model, paths, cabin, sound, scripts, constants and variable lists).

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
    /// Vehicle type from `[type]`: `None`, `0` or `1` road, `2` rail-bound, `3` aircraft.
    pub vehicle_type: Option<u32>,
    /// Whether the manifest declares `[scriptshare]` (inherits scripts from the leading unit).
    pub script_share: bool,
    /// File name of the trailer coupled behind this vehicle (`[couple_back]`), as written.
    pub couple_back: Option<String>,
    /// File name of the unit coupled in front of this vehicle (`[couple_front]`), as written.
    pub couple_front: Option<String>,
    /// 3D model configuration file (`model.cfg`), as written.
    pub model_cfg: Option<String>,
    /// Passenger path network file (`paths.cfg`), as written.
    pub paths_cfg: Option<String>,
    /// Passenger cabin layout file (`passengercabin.cfg`), as written.
    pub passengercabin_cfg: Option<String>,
    /// AI audio configuration file (`sound_ai.cfg`), as written.
    pub sound_ai_cfg: Option<String>,
    /// OMSI bytecode script files (`.osc`), in file order.
    pub scripts: Vec<String>,
    /// Constant parameter files, in file order.
    pub constfiles: Vec<String>,
    /// Float variable definition files (`.txt` / `.var`), in file order.
    pub varnamelists: Vec<String>,
    /// String variable definition files, in file order.
    pub stringvarnamelists: Vec<String>,
    /// First `[type]` parameter as written, trimmed; the first block wins and the keyword
    /// matches ignoring ASCII case. Empty counts as absent.
    pub vehicle_type_raw: Option<String>,
    /// First `[couple_back]` file name as written (first block wins, keyword ignoring case).
    pub couple_back_raw: Option<String>,
    /// First `[couple_front]` file name as written (first block wins, keyword ignoring case).
    pub couple_front_raw: Option<String>,
    /// Whether any `[scriptshare]` block is present (keyword matched ignoring ASCII case).
    pub script_share_block: bool,
}
