//! Help overlay keys: tabs, groups, key rows, and the about text.

/// Declares message keys as `pub const NAME: &str = "message-id";` plus an `ALL` list of them.
/// Exported so that `opts-shell-keys` can use it for its own key groups (OPTS-091).
#[macro_export]
macro_rules! keys {
    ($($(#[$m:meta])* $name:ident = $text:literal),* $(,)?) => {
        $($(#[$m])* pub const $name: &str = $text;)*
        /// Every key above; the completeness tests iterate it.
        pub const ALL: &[&str] = &[$($name),*];
    };
}

keys! {
    /// Message `help-tab-controls`.
    HELP_TAB_CONTROLS = "help-tab-controls",
    /// Message `help-tab-guides`.
    HELP_TAB_GUIDES = "help-tab-guides",
    /// Message `help-tab-report`.
    HELP_TAB_REPORT = "help-tab-report",
    /// Message `help-tab-about`.
    HELP_TAB_ABOUT = "help-tab-about",
    /// Message `help-tab-credits`.
    HELP_TAB_CREDITS = "help-tab-credits",
    /// Message `help-group-driving`.
    HELP_GROUP_DRIVING = "help-group-driving",
    /// Message `help-group-rail`.
    HELP_GROUP_RAIL = "help-group-rail",
    /// Message `help-group-vehicle-keys`.
    HELP_GROUP_VEHICLE_KEYS = "help-group-vehicle-keys",
    /// Message `help-vehicle-keys-note`.
    HELP_VEHICLE_KEYS_NOTE = "help-vehicle-keys-note",
    /// Message `help-group-mouse-driving`.
    HELP_GROUP_MOUSE_DRIVING = "help-group-mouse-driving",
    /// Message `help-mouse-driving-note`.
    HELP_MOUSE_DRIVING_NOTE = "help-mouse-driving-note",
    /// Message `help-group-cockpit`.
    HELP_GROUP_COCKPIT = "help-group-cockpit",
    /// Message `help-cockpit-note`.
    HELP_COCKPIT_NOTE = "help-cockpit-note",
    /// Message `help-cockpit-none`.
    HELP_COCKPIT_NONE = "help-cockpit-none",
    /// Message `help-group-camera`.
    HELP_GROUP_CAMERA = "help-group-camera",
    /// Message `help-group-viewpoint`.
    HELP_GROUP_VIEWPOINT = "help-group-viewpoint",
    /// Message `help-group-menus`.
    HELP_GROUP_MENUS = "help-group-menus",
    /// Message `help-group-map`.
    HELP_GROUP_MAP = "help-group-map",
    /// Message `help-key-minimap`.
    HELP_KEY_MINIMAP = "help-key-minimap",
    /// Message `help-key-minimap-zoom`.
    HELP_KEY_MINIMAP_ZOOM = "help-key-minimap-zoom",
    /// Message `help-key-fullmap`.
    HELP_KEY_FULLMAP = "help-key-fullmap",
    /// Message `help-key-fullmap-esc`.
    HELP_KEY_FULLMAP_ESC = "help-key-fullmap-esc",
    /// Message `help-key-lanes`.
    HELP_KEY_LANES = "help-key-lanes",
    /// Message `help-key-door-camera`.
    HELP_KEY_DOOR_CAMERA = "help-key-door-camera",
    /// Message `help-key-throttle`.
    HELP_KEY_THROTTLE = "help-key-throttle",
    /// Message `help-key-steer`.
    HELP_KEY_STEER = "help-key-steer",
    /// Message `help-key-parking`.
    HELP_KEY_PARKING = "help-key-parking",
    /// Message `help-key-refuel`.
    HELP_KEY_REFUEL = "help-key-refuel",
    /// Message `help-key-tempomat`.
    HELP_KEY_TEMPOMAT = "help-key-tempomat",
    /// Message `help-key-lane-assist`.
    HELP_KEY_LANE_ASSIST = "help-key-lane-assist",
    /// Message `help-key-gears`.
    HELP_KEY_GEARS = "help-key-gears",
    /// Message `help-key-tram`.
    HELP_KEY_TRAM = "help-key-tram",
    /// Message `help-key-rail-direction`.
    HELP_KEY_RAIL_DIRECTION = "help-key-rail-direction",
    /// Message `help-key-rail-zero`.
    HELP_KEY_RAIL_ZERO = "help-key-rail-zero",
    /// Message `help-key-rail-switch`.
    HELP_KEY_RAIL_SWITCH = "help-key-rail-switch",
    /// Message `help-key-rail-cab`.
    HELP_KEY_RAIL_CAB = "help-key-rail-cab",
    /// Message `help-key-rail-lever`.
    HELP_KEY_RAIL_LEVER = "help-key-rail-lever",
    /// Message `help-key-camera`.
    HELP_KEY_CAMERA = "help-key-camera",
    /// Message `help-key-camera-prev`.
    HELP_KEY_CAMERA_PREV = "help-key-camera-prev",
    /// Message `help-key-camera-reset`.
    HELP_KEY_CAMERA_RESET = "help-key-camera-reset",
    /// Message `help-key-camera-view`.
    HELP_KEY_CAMERA_VIEW = "help-key-camera-view",
    /// Message `help-key-viewpoint`.
    HELP_KEY_VIEWPOINT = "help-key-viewpoint",
    /// Message `help-key-virtual-mirrors`.
    HELP_KEY_VIRTUAL_MIRRORS = "help-key-virtual-mirrors",
    /// Message `help-key-pause-menu`.
    HELP_KEY_PAUSE_MENU = "help-key-pause-menu",
    /// Message `help-key-sim-pause`.
    HELP_KEY_SIM_PAUSE = "help-key-sim-pause",
    /// Message `help-key-vehicle-menu`.
    HELP_KEY_VEHICLE_MENU = "help-key-vehicle-menu",
    /// Message `help-key-help`.
    HELP_KEY_HELP = "help-key-help",
    /// Message `help-key-theme`.
    HELP_KEY_THEME = "help-key-theme",
    /// Message `help-key-dev`.
    HELP_KEY_DEV = "help-key-dev",
    /// Message `help-key-zones`.
    HELP_KEY_ZONES = "help-key-zones",
    /// Message `help-guides-body`.
    HELP_GUIDES_BODY = "help-guides-body",
    /// Message `help-report-body`.
    HELP_REPORT_BODY = "help-report-body",
    /// Message `help-report-action`.
    HELP_REPORT_ACTION = "help-report-action",
    /// Message `help-about-version`.
    HELP_ABOUT_VERSION = "help-about-version",
    /// Message `help-about-licence`.
    HELP_ABOUT_LICENCE = "help-about-licence",
    /// Message `help-about-clean`.
    HELP_ABOUT_CLEAN = "help-about-clean",
    /// Message `help-about-third`.
    HELP_ABOUT_THIRD = "help-about-third",
    /// Message `help-credits-title`.
    HELP_CREDITS_TITLE = "help-credits-title",
    /// Message `help-credits-licence`.
    HELP_CREDITS_LICENCE = "help-credits-licence",
    /// Message `help-credits-scope`.
    HELP_CREDITS_SCOPE = "help-credits-scope",
    /// Message `help-credits-licence-files`.
    HELP_CREDITS_LICENCE_FILES = "help-credits-licence-files",
    /// Message `help-close`.
    HELP_CLOSE = "help-close",
    /// Message `help-overlay-title`.
    HELP_OVERLAY_TITLE = "help-overlay-title",
    /// Help: heading.
    HELP_TITLE = "help-title",
    /// Help: about text.
    HELP_ABOUT = "help-about-text",
    /// Help: the quick-switch key of the session vehicles.
    HELP_KEY_SWITCH_VEHICLE = "help-key-switch-vehicle",
    /// Help: the quick save key.
    HELP_KEY_QUICK_SAVE = "help-key-quick-save",
    /// Help: the quick load key.
    HELP_KEY_QUICK_LOAD = "help-key-quick-load",
}
