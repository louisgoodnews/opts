//! The camera values of a vehicle manifest (`.bus`) as plain records: the driver and passenger
//! view presets, the mirror cameras, the default driver camera and the exterior pivot. No OMSI
//! type is named here; `opts-importer` fills them from the parser's manifest.

/// A driver or passenger view camera preset (`[add_camera_driver]`, `[add_camera_pax]`).
#[derive(Debug, Clone, PartialEq)]
pub struct BusCamera {
    /// Lateral offset in metres (OMSI: positive = left).
    pub x: f32,
    /// Longitudinal offset in metres (positive = forward).
    pub y: f32,
    /// Vertical offset in metres (positive = up).
    pub z: f32,
    /// Eye distance from the pivot point in metres (slightly negative for driver cameras).
    pub dist: f32,
    /// Horizontal field of view in degrees.
    pub fov_deg: f32,
    /// Horizontal viewing direction in degrees (-120 full left, 0 forward, +120 full right).
    pub yaw_deg: f32,
    /// Vertical viewing direction in degrees (negative = down).
    pub pitch_deg: f32,
    /// Whether this is a driver view camera.
    pub is_driver: bool,
    /// Whether marked as timetable schedule view (`[view_schedule]`).
    pub is_schedule_view: bool,
    /// Whether marked as ticket selling view (`[view_ticketselling]`).
    pub is_ticket_view: bool,
}

/// A mirror or monitor camera (`[add_camera_reflexion]`, `[add_camera_reflexion_2]`).
///
/// The Nth tag of the file renders into the texture `reflexion<N>.bmp` of the vehicle.
#[derive(Debug, Clone, PartialEq)]
pub struct BusMirrorCamera {
    /// Lateral offset in metres (the files label negative values as the left side).
    pub x: f32,
    /// Longitudinal offset in metres (positive = forward).
    pub y: f32,
    /// Vertical offset in metres (positive = up).
    pub z: f32,
    /// Fourth number: `0` in all but a few files, meaning unknown.
    pub param4: f32,
    /// Field of view in degrees.
    pub fov_deg: f32,
    /// Viewing direction around the vertical axis in degrees (about 180 = backwards).
    pub yaw_deg: f32,
    /// Pitch in degrees (negative = down).
    pub pitch_deg: f32,
    /// Eighth number, only present on `[add_camera_reflexion_2]`; meaning unknown.
    pub param8: Option<f32>,
}

/// All camera values of one vehicle manifest, in file order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BusCameraSet {
    /// Driver view camera presets, in file order.
    pub driver: Vec<BusCamera>,
    /// Passenger view camera presets, in file order.
    pub pax: Vec<BusCamera>,
    /// Mirror cameras in file order: entry N renders `reflexion<N>.bmp`.
    pub mirror: Vec<BusMirrorCamera>,
    /// Index of the default driver camera (`[set_camera_std]`), as the parser kept it.
    pub std_camera_index: Option<usize>,
    /// Orbit pivot centre of the external exterior camera (`[set_camera_outside_center]`),
    /// as `[x, y, z]` in the vehicle frame.
    pub outside_camera_center: Option<[f32; 3]>,
}
