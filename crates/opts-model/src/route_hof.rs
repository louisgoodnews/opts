//! Depot (`.hof`) records: the destinations, bus stops and routes of a depot file, the native
//! form of the parser's `HofFile` (S12). `opts-importer` copies them field by field; the lookup
//! indexes of the parser are not part of the record (a consumer builds its own).

/// A parsed depot file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HofFile {
    /// Display name of the depot (`[name]`).
    pub name: String,
    /// Destination string for out-of-service trips (`[servicetrip]`).
    pub service_trip: String,
    /// Global depot string slots (`[global_strings]`).
    pub global_strings: Vec<String>,
    /// Vehicle directory names this depot file applies to (`[HOF_SUITE_DIRECTORIES]`).
    pub suite_directories: Vec<String>,
    /// Number of string columns per terminus row (`stringcount_terminus`).
    pub stringcount_terminus: usize,
    /// Number of string columns per bus stop row (`stringcount_busstop`).
    pub stringcount_busstop: usize,
    /// Terminus / destination list.
    pub termini: Vec<HofTerminus>,
    /// Bus stop list.
    pub busstops: Vec<HofBusStop>,
    /// Route definitions (`[infosystem_trip]` + `[infosystem_busstop_list]`).
    pub routes: Vec<HofRoute>,
}

/// A terminus (destination) entry in a depot file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HofTerminus {
    /// Numeric destination code as keyed on the IBIS.
    pub code: i32,
    /// Internal identifier / display name.
    pub ident: String,
    /// Display and roller blind strings (length matching `stringcount_terminus`).
    pub strings: Vec<String>,
    /// Whether all passengers must exit at this terminus (`[addterminus_allexit]` or `{ALLEX}`).
    pub all_exit: bool,
}

/// A bus stop entry in a depot file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HofBusStop {
    /// Lookup key used by routes.
    pub ident: String,
    /// Stop display strings (length matching `stringcount_busstop`).
    pub strings: Vec<String>,
}

/// A route (trip) entry in a depot file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HofRoute {
    /// Route code as keyed on the IBIS (e.g. `13001` for Line 130 Route 01).
    pub route_code: i32,
    /// Route name string (e.g. `URUH-NERV`).
    pub route_string: String,
    /// Destination code pointing to a terminus.
    pub terminus_code: i32,
    /// Line string shown on line displays (e.g. `130`).
    pub line_string: String,
    /// Ordered list of bus stop idents along the route.
    pub busstops: Vec<String>,
}
